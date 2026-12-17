#!/usr/bin/env python3
"""Exercise the built terminal application through a real Linux PTY."""

import atexit
import base64
import csv
from collections import deque
import fcntl
import gzip
import json
import math
import os
import pathlib
import pty
import re
import select
import signal
import statistics
import subprocess
import struct
import sys
import termios
import time
import unicodedata


ANSI_CONTROL = re.compile(
    rb"\x1b(?:\[[0-?]*[ -/]*[@-~]|\][^\x07]*(?:\x07|\x1b\\)|\([A-Za-z0-9]|\)[A-Za-z0-9])"
)
CSI = re.compile(r"\x1b\[([0-?]*)([ -/]*)?([@-~])")


def terminal_snapshot(data, rows, columns, initial=None):
    """Apply terminal updates, preserving prior contents when requested on resize."""
    cells = [[" "] * columns for _ in range(rows)]
    if initial is not None:
        for old_row, line in enumerate(initial[:rows]):
            for old_column, character in enumerate(line[:columns]):
                cells[old_row][old_column] = character
    row = column = 0
    alternate_charset = False
    text = data.decode("utf-8", errors="replace")
    index = 0
    while index < len(text):
        character = text[index]
        if character == "\x1b":
            if index + 2 < len(text) and text[index + 1] in "()":
                alternate_charset = text[index + 2] == "0"
                index += 3
                continue
            if text.startswith("\x1b]", index):
                end = text.find("\x07", index + 2)
                string_end = text.find("\x1b\\", index + 2)
                ends = [position for position in (end, string_end) if position >= 0]
                if ends:
                    terminator = min(ends)
                    index = terminator + (2 if terminator == string_end else 1)
                else:
                    index = len(text)
                continue
            match = CSI.match(text, index)
            if match:
                parameters, _, final = match.groups()
                values = [int(value) for value in re.findall(r"\d+", parameters)]
                first = values[0] if values else 0
                if final in ("H", "f"):
                    row = max(0, (values[0] if values and values[0] else 1) - 1)
                    column = max(0, (values[1] if len(values) > 1 and values[1] else 1) - 1)
                elif final == "A":
                    row = max(0, row - (first or 1))
                elif final == "B":
                    row = min(rows - 1, row + (first or 1))
                elif final == "C":
                    column = min(columns - 1, column + (first or 1))
                elif final == "D":
                    column = max(0, column - (first or 1))
                elif final == "G":
                    column = max(0, (first or 1) - 1)
                elif final == "d":
                    row = max(0, (first or 1) - 1)
                elif final == "J" and first in (0, 2, 3):
                    if first == 2 or first == 3:
                        cells = [[" "] * columns for _ in range(rows)]
                        row = column = 0
                    else:
                        for clear_row in range(row, rows):
                            start = column if clear_row == row else 0
                            cells[clear_row][start:] = [" "] * (columns - start)
                elif final == "K":
                    start = column if first == 0 else 0
                    end = columns if first in (0, 2) else column + 1
                    cells[row][start:end] = [" "] * max(0, end - start)
                index = match.end()
                continue
            index += 1
            continue
        if character == "\r":
            column = 0
        elif character == "\n":
            row = min(rows - 1, row + 1)
        elif character == "\t":
            column = min(columns - 1, ((column // 8) + 1) * 8)
        elif character == "\b":
            column = max(0, column - 1)
        elif character >= " " and character != "\x7f" and row < rows and column < columns:
            if alternate_charset:
                character = {
                    "l": "┌",
                    "m": "└",
                    "k": "┐",
                    "j": "┘",
                    "q": "─",
                    "x": "│",
                    "t": "├",
                    "u": "┤",
                    "w": "┬",
                    "v": "┴",
                    "n": "┼",
                }.get(character, character)
            width = (
                0
                if unicodedata.combining(character)
                else (2 if unicodedata.east_asian_width(character) in "WF" else 1)
            )
            if width:
                cells[row][column] = character
                if width == 2 and column + 1 < columns:
                    # A wide glyph occupies both cells; the continuation
                    # cell contributes no extra character when rows are
                    # reconstructed for text-contiguity assertions.
                    cells[row][column + 1] = ""
                column += width
            elif column:
                cells[row][column - 1] += character
        index += 1
    return ["".join(line).rstrip() for line in cells]


def assert_visible_sentence(data, rows, columns, sentence, context):
    screen = terminal_snapshot(data, rows, columns)
    if not any(sentence in line for line in screen):
        raise AssertionError(
            f"{context}: expected contiguous prose was absent from the rendered screen; "
            f"screen rows: {screen!r}"
        )


def assert_sgr_style_before(data, text, style_code, context):
    """Check the actual SGR state emitted before a rendered word in the PTY."""
    encoded = text.encode("utf-8")
    offset = data.rfind(encoded)
    if offset < 0:
        raise AssertionError(f"{context}: {text!r} was absent from PTY output")
    active = False
    for match in re.finditer(rb"\x1b\[([0-9;]*)m", data[:offset]):
        codes = [int(value) for value in match.group(1).split(b";") if value]
        if not codes or 0 in codes:
            active = False
        if style_code in codes:
            active = True
        elif style_code == 1 and 22 in codes:
            active = False
        elif style_code == 3 and 23 in codes:
            active = False
    if not active:
        raise AssertionError(
            f"{context}: terminal did not emit SGR {style_code} for {text!r}; "
            f"nearby output: {data[max(0, offset - 100):offset + len(encoded) + 40]!r}"
        )


def assert_sample_prose_visible(data, rows, columns, context):
    for sentence in (
        "The opening paragraph remains readable.",
        "Maqrara opened the old bok and found a note inside.",
        "Élodie waved beside 한글 🧭.",
    ):
        assert_visible_sentence(data, rows, columns, sentence, context)


def set_size(fd, rows, columns):
    fcntl.ioctl(fd, 0x5414, struct.pack("HHHH", rows, columns, 0, 0))


def main():
    binary, project, isolated_home, *modes = sys.argv[1:]
    create_fiction = modes == ["create-fiction"]
    create_fiction_paste = modes == ["create-fiction-paste"]
    create_nonfiction = modes == ["create-nonfiction"]
    locked_project = modes == ["locked-project"]
    continue_fiction = modes == ["continue-fiction"]
    tutorial_navigation = modes == ["tutorial-navigation"]
    no_function_authoring = modes == ["no-function-authoring"]
    dirty_find_navigation = modes == ["dirty-find-navigation"]
    scene_rename = modes == ["scene-rename"]
    scene_subtree_removal = modes == ["scene-subtree-removal"]
    heading_rename = modes == ["heading-rename"]
    card_chapter_rename = modes == ["card-chapter-rename"]
    previous_position = modes == ["previous-position"]
    previous_position_history = modes == ["previous-position-history"]
    external_conflict = modes == ["external-conflict"]
    project_save_recovery = modes in (["project-save-recovery"], ["project-save-recovery-reopen"])
    scratch_exit_discard = modes == ["quit-scratch-discard"]
    scratch_exit_save = modes == ["quit-scratch-save"]
    manuscript_crash_recovery = modes in (["manuscript-crash"], ["manuscript-crash-reopen"])
    scratch_view_identity = modes == ["scratch-view-identity"]
    cached_pane_focus = modes in (
        ["cached-pane-focus-create"], ["cached-pane-focus-restore"],
        ["shared-pane-display-create"], ["shared-pane-display-restore"],
    )
    removal_dialogs = modes == ["removal-dialogs"]
    chapter_creation = modes == ["chapter-creation"]
    split_document = modes == ["split-document"]
    merge_scenes = modes == ["merge-scenes"]
    outline_insert_shortcuts = modes == ["outline-insert-shortcuts"]
    structural_synopsis_display = modes == ["structural-synopsis-display"]
    revision_snapshot = modes == ["revision-snapshot"]
    revision_document = modes == ["revision-document"]
    revision_unsaved = modes == ["revision-unsaved"]
    backup_archive = modes == ["backup-archive"]
    backup_preferences = modes == ["backup-preferences"]
    backup_status = modes == ["backup-status"]
    backup_exit = modes == ["backup-exit"]
    backup_close = modes == ["backup-close"]
    backup_close_failure = modes == ["backup-close-failure"]
    backup_exit_failure = modes == ["backup-exit-failure"]
    restore_backup = modes == ["restore-backup"]
    authoring_audit = modes == ["authoring-audit"]
    cross_document_clipboard = modes == ["cross-document-clipboard"]
    bulk_outline_insert = modes == ["bulk-outline-insert"]
    bulk_hierarchical_outline = modes == ["bulk-hierarchical-outline"]
    outline_subtree_copy_paste = modes == ["outline-subtree-copy-paste"]
    bulk_recursive_outline = modes == ["bulk-recursive-outline"]
    scene_status_picker = modes == ["scene-status-picker"]
    bulk_scene_status = modes == ["bulk-scene-status"]
    bulk_scene_planned_words = modes == ["bulk-scene-planned-words"]
    bulk_scene_pov = modes == ["bulk-scene-pov"]
    bulk_scene_locations = modes == ["bulk-scene-locations"]
    bulk_scene_characters = modes == ["bulk-scene-characters"]
    bulk_scene_character_create = modes == ["bulk-scene-character-create"]
    inline_character_pending = modes == ["inline-character-pending"]
    bulk_scene_synopsis = modes == ["bulk-scene-synopsis"]
    bulk_scene_planning_text = modes == ["bulk-scene-planning-text"]
    bulk_scene_custom_clear = modes == ["bulk-scene-custom-clear"]
    bulk_scene_plotlines = modes == ["bulk-scene-plotlines"]
    bulk_scene_plotline_create = modes == ["bulk-scene-plotline-create"]
    manuscript_status_settings = modes == ["manuscript-status-settings"]
    scene_planning_fields = modes == ["scene-planning-fields"]
    empty_scene_associations = modes == ["empty-scene-associations"]
    inline_plotline_pending = modes == ["inline-plotline-pending"]
    outliner_columns = modes == ["outliner-columns"]
    outliner_columns_restore = modes == ["outliner-columns-restore"]
    outliner_custom_column = modes == ["outliner-custom-column"]
    outliner_custom_column_restore = modes == ["outliner-custom-column-restore"]
    outliner_saved_view = modes == ["outliner-saved-view"]
    outliner_saved_view_restore = modes == ["outliner-saved-view-restore"]
    save_scene_query_dialogue = modes == ["save-scene-query-dialogue"]
    project_save_indicator = modes == ["project-save-indicator"]
    outline_sort = modes == ["outline-sort"]
    outline_sort_restore = modes == ["outline-sort-restore"]
    outline_sort_planned = modes == ["outline-sort-planned"]
    outline_sort_planned_restore = modes == ["outline-sort-planned-restore"]
    outline_sort_custom = modes == ["outline-sort-custom"]
    outline_sort_custom_restore = modes == ["outline-sort-custom-restore"]
    outline_filter = modes == ["outline-filter"]
    outline_filter_restore = modes == ["outline-filter-restore"]
    scene_card_pov = modes == ["scene-card-pov"]
    reference_removal = modes == ["reference-removal"]
    compile_docx = modes == ["compile-docx"]
    quick_compile = modes in (["quick-compile"], ["quick-compile-conflict"])
    quick_compile_conflict = modes == ["quick-compile-conflict"]
    compile_configuration = modes == ["compile-configuration"]
    compile_diagnostic_navigation = modes == ["compile-diagnostic-navigation"]
    scrivener_import = modes == ["scrivener-import"]
    scrivener_current_exclude = modes == ["scrivener-current-exclude"]
    save_as_populated = modes == ["save-as-populated"]
    save_as_new_folder = modes == ["save-as-new-folder"]
    keybinding_manager_shortcut = modes == ["keybinding-manager-shortcut"]
    backup_switch_failure = modes == ["backup-switch-failure"]
    recent_projects = modes == ["recent-projects"] or backup_switch_failure
    insert_edit_actions = modes == ["insert-edit-actions"]
    outline_enter = modes == ["outline-enter"]
    special_character = modes == ["special-character"]
    named_layouts = modes == ["named-layouts"]
    split_navigation = modes in (
        ["split-navigation"],
        ["split-navigation-tmux"],
        ["split-navigation-screen"],
    )
    split_independent_scenes = modes == ["split-independent-scenes"]
    shared_buffer_peer_edit = modes in (["shared-buffer-peer-edit"], ["shared-buffer-peer-formatted"])
    three_pane_author_journey = modes == ["three-pane-author-journey"]
    three_pane_reopen = modes == ["three-pane-reopen"]
    three_pane_character_metadata = modes == ["three-pane-character-metadata"]
    three_pane_character_reopen = modes == ["three-pane-character-reopen"]
    research_context_menu = modes == ["research-context-menu"]
    split_research_context = modes == ["split-research-context"]
    split_workspace_switch = modes == ["split-workspace-switch"]
    pane_buffer_workflow = modes == ["pane-buffer-workflow"]
    prefix_release_create = modes == ["prefix-release-create"]
    prefix_release_restore = modes == ["prefix-release-restore"]
    pane_close_unsaved = modes == ["pane-close-unsaved"]
    challenge_buffer = modes == ["challenge-buffer"]
    challenge_setup = modes == ["challenge-setup"]
    challenge_kamikaze = modes == ["challenge-kamikaze"]
    challenge_recovery = modes == ["challenge-recovery"]
    external_in_pane_one = modes == ["external-in-pane-one"]
    editor_scenes_pane_focus = modes == ["editor-scenes-pane-focus"]
    startup_project_open = modes == ["startup-project-open"]
    startup_chooser_restored = modes == ["startup-chooser-restored"]
    pty_wrapper = (
        "tmux" if modes == ["split-navigation-tmux"]
        else "screen" if modes == ["split-navigation-screen"]
        else None
    )
    prefix_startup = modes == ["prefix-startup"]
    input_diagnostic = modes == ["input-diagnostic"]
    edit_menu = modes == ["edit-menu"]
    outline_unfocused_selection = modes == ["outline-unfocused-selection"]
    chapter_sibling_insertion = modes == ["chapter-sibling-insertion"]
    format_menu = modes == ["format-menu"]
    date_time_insertion = modes == ["date-time-insertion"]
    date_time_unavailable = modes == ["date-time-unavailable"]
    find_replace_focus = modes == ["find-replace-focus"]
    find_replace_zero_matches = modes == ["find-replace-zero-matches"]
    find_replace_case_whole_word = modes == ["find-replace-case-whole-word"]
    find_replace_replace_all_undo = modes == ["find-replace-replace-all-undo"]
    find_replace_session_restore = modes == ["find-replace-session-restore"]
    find_replace_review = modes == ["find-replace-review"]
    find_replace_one_shot = modes == ["find-replace-one-shot"]
    find_replace_regex = modes == ["find-replace-regex"]
    find_replace_invalid_regex = modes == ["find-replace-invalid-regex"]
    find_replace_wildcard = modes == ["find-replace-wildcard"]
    find_replace_zero_width_regex = modes == ["find-replace-zero-width-regex"]
    delete_sentence = modes == ["delete-sentence"]
    same_chapter_move = modes == ["same-chapter-move"]
    structural_move = modes == ["structural-move"]
    collapsed_outline_scene_move = modes == ["collapsed-outline-scene-move"]
    cross_parent_scene_container_move = modes == ["cross-parent-scene-container-move"]
    cross_chapter_scene_move = modes == ["cross-chapter-scene-move"]
    scene_parent_mixed_sibling_move = modes == ["scene-parent-mixed-sibling-move"]
    scene_parent_boundary_move = modes == ["scene-parent-boundary-move"]
    cross_parent_outline_move = modes == ["cross-parent-outline-move"]
    uat108_populated_cross_parent_move = modes == ["uat108-populated-cross-parent-move"]
    mixed_structural_outline_move = modes == ["mixed-structural-outline-move"]
    book_root_hierarchy = modes == ["book-root-hierarchy"]
    cross_parent_section_move = modes == ["cross-parent-section-move"]
    section_owned_prose_move = modes == ["section-owned-prose-move"]
    convert_outline_item = modes == ["convert-outline-item"]
    convert_outline_item_reverse = modes == ["convert-outline-item-reverse"]
    convert_card_outline_item = modes == ["convert-card-outline-item"]
    delete_card_chapter = modes == ["delete-card-chapter"]
    card_outline_depth = modes == ["card-outline-depth"]
    duplicate_outline_scene = modes in (
        ["duplicate-outline-scene"],
        ["duplicate-outline-scene-recursive"],
    )
    duplicate_outline_scene_recursive = modes == ["duplicate-outline-scene-recursive"]
    duplicate_outline_prose = modes == ["duplicate-outline-prose"]
    duplicate_outline_branch_scene_parent = modes == ["duplicate-outline-branch-scene-parent"]
    duplicate_outline_branch_recursive = modes == ["duplicate-outline-branch-recursive"]
    duplicate_outline_branch = (
        modes == ["duplicate-outline-branch"]
        or duplicate_outline_branch_scene_parent
        or duplicate_outline_branch_recursive
    )
    inspect_unicode = modes in (["inspect-unicode"], ["inspect-unicode-all"], ["activity-escape"])
    inspect_unicode_all = modes == ["inspect-unicode-all"]
    activity_escape = modes == ["activity-escape"]
    external_unicode_review = modes == ["external-unicode-review"]
    external_unicode_adopt = modes == ["external-unicode-adopt"]
    seed_session = modes == ["seed-session"]
    unicode_policy = modes == ["unicode-policy"]
    editor_preferences_dialog = modes == ["editor-preferences-dialog"]
    review_thesaurus = modes in (["review-thesaurus"], ["review-thesaurus-cursor"], ["review-thesaurus-manual"], ["review-thesaurus-whitespace-selection"])
    review_menu = modes == ["review-menu"] or review_thesaurus
    review_spellcheck_suggestions = modes == ["spellcheck-suggestions"]
    review_spellcheck_dictionary_add = modes == ["spellcheck-dictionary-add"]
    review_spellcheck_dictionary_recheck = modes == ["spellcheck-dictionary-recheck"]
    review_spellcheck_no_suggestions = modes == ["spellcheck-no-suggestions"]
    review_spellcheck_scope = modes == ["spellcheck-scope"]
    review_spellcheck_origin_close = modes == ["spellcheck-origin-close"]
    analytics_plot_coverage = modes == ["analysis-plot-coverage"]
    analytics_recursive_hierarchy = modes == ["analysis-recursive-hierarchy"]
    analytics_media_inventory = modes == ["analysis-media-inventory"]
    analytics_issue_coverage = modes == ["analysis-issue-coverage"]
    analytics_research_coverage = modes == ["analysis-research-coverage"]
    analytics_metadata_completeness = modes == ["analysis-metadata-completeness"]
    analytics_character_events = modes == ["analysis-character-events"]
    analytics_scene_purpose = bool(modes and modes[0] == "analysis-scene-purpose")
    analytics_scene_purpose_svg = modes == ["analysis-scene-purpose-svg"]
    analytics_heading_hierarchy = modes == ["analysis-heading-hierarchy"]
    analytics_publication_inclusion = modes == ["analysis-publication-inclusion"]
    analytics_document_readability = modes == ["analysis-document-readability"]
    analytics_selection_readability = modes == ["analysis-selection-readability"]
    analytics_purpose_target_index = int(modes[1]) if analytics_scene_purpose and len(modes) > 1 else 0
    analytics_conflict_profile = modes == ["analysis-conflict-profile"]
    word_budget_workflow = modes == ["word-budget-workflow"]
    publication_heading_toc = modes == ["publication-heading-toc"]
    structural_custom_metadata = modes == ["structural-custom-metadata"]
    structural_metadata_filter = modes == ["structural-metadata-filter"]
    book_root_workflow = modes == ["book-root-workflow"]
    nested_scene_outline = modes == ["nested-scene-outline"]
    keybinding_menu_route = modes == ["keybinding-menu-route"]
    grammar_unfocused_outline = modes == ["grammar-unfocused-outline"]
    character_role_label = modes == ["character-role-label"]
    review_spellcheck_current = modes in (
        ["spellcheck-current"],
        ["spellcheck-suggestions"],
        ["spellcheck-dictionary-add"],
        ["spellcheck-dictionary-recheck"],
        ["spellcheck-no-suggestions"],
        ["spellcheck-scope"],
        ["spellcheck-origin-close"],
    )
    review_proofread = modes == ["review-proofread"]
    removed_scenes = modes == ["removed-scenes"]
    removed_scenes_panes = modes in (
        ["removed-scenes-panes"],
        ["removed-scenes-panes-restored"],
    )
    removed_outline_panes = modes in (
        ["removed-outline-panes"],
        ["removed-outline-panes-restored"],
    )
    outline_scope_panes = modes in (
        ["outline-scope-panes"],
        ["outline-scope-panes-restored"],
    )
    live_counts = modes in (["live-counts"], ["live-counts-restored"])
    recent_confirmation = modes in (
        ["recent-confirmation-save"],
        ["recent-confirmation-discard"],
        ["recent-confirmation-save-as"],
    )
    outline_view = modes == ["outline-view"]
    container_own_prose = modes == ["container-own-prose"]
    switch_view_from_cards = modes == ["switch-view-from-cards"]
    last_scene_card_pane = modes == ["last-scene-card-pane"]
    search_outline_restore = modes == ["search-outline-restore"]
    editor_viewport = modes == ["editor-viewport"]
    editor_viewport_restore = modes == ["editor-viewport-restore"]
    desktop_paste = modes == ["desktop-paste"]
    rendered_tabs_off = modes == ["rendered-tabs-off"]
    rendered_tabs_on = modes == ["rendered-tabs-on"]
    rendered_markdown_default = modes == ["rendered-markdown-default"]
    rendered_fallback_format = modes in (
        ["rendered-fallback-bold"],
        ["rendered-fallback-italic"],
        ["rendered-fallback-underline"],
        ["rendered-fallback-strikethrough"],
        ["rendered-remove-existing-bold"],
        ["rendered-remove-existing-italic"],
        ["rendered-remove-existing-underline"],
        ["rendered-remove-existing-strikethrough"],
    )
    active_insertion_format = modes == ["active-insertion-format"]
    rendered_remove_existing_format = modes[0].startswith("rendered-remove-existing-") if modes else False
    rendered_fallback_bold = modes in (["rendered-fallback-bold"], ["rendered-remove-existing-bold"])
    rendered_fallback_italic = modes in (["rendered-fallback-italic"], ["rendered-remove-existing-italic"])
    rendered_fallback_underline = modes in (["rendered-fallback-underline"], ["rendered-remove-existing-underline"])
    rendered_newlines = modes == ["rendered-newlines"]
    startup_chooser = modes == ["startup-chooser"]
    startup_auto_resume = modes == ["startup-auto-resume"]
    latency_probe = modes == ["latency-probe"]
    cursor_timeout_delayed = modes == ["cursor-timeout-delayed"]
    cursor_timeout_missing = modes == ["cursor-timeout-missing"]
    mouse_input_isolation = modes == ["mouse-input-isolation"]
    outline_mouse_selection = modes == ["outline-mouse-selection"]
    editor_mouse_selection = modes == ["editor-mouse-selection"]
    chapter_removal = modes in (
        ["chapter-removal"],
        ["chapter-removal-target"],
        ["chapter-removal-delete"],
        ["chapter-removal-cancel"],
        ["chapter-removal-undo-redo"],
    )
    chapter_removal_undo_redo = modes == ["chapter-removal-undo-redo"]
    chapter_removal_target = modes == ["chapter-removal-target"]
    chapter_removal_delete = modes in (["chapter-removal-delete"], ["chapter-removal-undo-redo"])
    chapter_removal_cancel = modes == ["chapter-removal-cancel"]
    section_removal_delete = modes == ["section-removal-delete"]
    section_removal_rehome = modes == ["section-removal-rehome"]
    os.makedirs(isolated_home, exist_ok=True)
    os.makedirs(os.path.join(isolated_home, "tmp"), exist_ok=True)
    if pane_buffer_workflow or external_in_pane_one:
        with open(os.path.join(isolated_home, "reference.org"), "w", encoding="utf-8") as reference:
            reference.write("#+TITLE: Reference notes\n\nCopied from the external reference.\n")
    if (
        create_fiction
        or create_fiction_paste
        or create_nonfiction
        or recent_projects
        or keybinding_manager_shortcut
        or backup_archive
        or restore_backup
        or review_proofread
        or pty_wrapper is not None
        or split_workspace_switch
        or three_pane_author_journey
        or three_pane_reopen
        or three_pane_character_metadata
        or three_pane_character_reopen
        or research_context_menu
        or split_research_context
        or no_function_authoring
        or rendered_markdown_default
        or rendered_newlines
        or cross_document_clipboard
        or bulk_outline_insert
        or bulk_hierarchical_outline
        or outline_subtree_copy_paste
        or bulk_recursive_outline
        or scene_status_picker
        or bulk_scene_status
        or manuscript_status_settings
        or scene_planning_fields
        or outliner_columns
        or outliner_columns_restore
        or outliner_custom_column
        or outliner_custom_column_restore
        or outline_sort
        or outline_sort_restore
        or outline_sort_planned
        or outline_sort_planned_restore
        or outline_sort_custom
        or outline_sort_custom_restore
        or outline_filter
        or outline_filter_restore
        or scene_card_pov
        or unicode_policy
        or search_outline_restore
        or editor_viewport_restore
        or mouse_input_isolation
        or editor_mouse_selection
        or structural_move
        or collapsed_outline_scene_move
        or cross_parent_scene_container_move
        or cross_chapter_scene_move
        or scene_parent_mixed_sibling_move
        or scene_parent_boundary_move
        or cross_parent_outline_move
        or mixed_structural_outline_move
        or book_root_hierarchy
        or section_owned_prose_move
        or outline_insert_shortcuts
        or structural_synopsis_display
        or convert_card_outline_item
        or delete_card_chapter
        or card_outline_depth
        or duplicate_outline_branch
        or external_unicode_review
        or external_unicode_adopt
        or seed_session
        or pane_buffer_workflow
        or prefix_release_create
        or prefix_release_restore
        or pane_close_unsaved
        or challenge_buffer
        or challenge_setup
        or external_in_pane_one
        or shared_buffer_peer_edit
        or scrivener_current_exclude
        or editor_scenes_pane_focus
        or startup_project_open
        or latency_probe
        or project_save_recovery
        or scratch_exit_discard
        or scratch_exit_save
        or manuscript_crash_recovery
        or scratch_view_identity
        or cached_pane_focus
        or removed_outline_panes
        or outline_scope_panes
        or live_counts
        or recent_confirmation
        or dirty_find_navigation
        or desktop_paste
        or empty_scene_associations
    ):
        # Keep this workflow focused on project lifecycle rather than allowing
        # first-run onboarding to consume editing keys.
        onboarding = os.path.join(isolated_home, "config", "writers-ide")
        os.makedirs(onboarding, exist_ok=True)
        with open(os.path.join(onboarding, "tutorial-state.json"), "w", encoding="utf-8") as state_file:
            state_file.write(
                '{"version":1,"welcome_seen":true,"tutorial_dismissed":true,'
                '"tutorial_completed":false,"active_tutorial":null}'
            )
    if startup_chooser_restored:
        onboarding = os.path.join(isolated_home, "config", "writers-ide")
        os.makedirs(onboarding, exist_ok=True)
        with open(os.path.join(onboarding, "tutorial-state.json"), "w", encoding="utf-8") as state_file:
            state_file.write(
                '{"version":1,"welcome_seen":true,"show_startup_chooser":true,'
                '"tutorial_dismissed":false,"tutorial_completed":false,"active_tutorial":null}'
            )
    if recent_projects or startup_chooser or startup_auto_resume or recent_confirmation:
        recent_path = os.environ.get("WIDE_PTY_RECENT_PROJECT")
        if not recent_path:
            raise AssertionError("recent-projects PTY requires a target project path")
        recent_file = os.path.join(isolated_home, "config", "writers-ide", "recent-projects.json")
        os.makedirs(os.path.dirname(recent_file), exist_ok=True)
        with open(recent_file, "w", encoding="utf-8") as recent_store:
            json.dump({"version": 1, "paths": [recent_path]}, recent_store)
    environment = os.environ.copy()
    environment.update(
        {
            "TERM": "xterm-256color",
            "HOME": isolated_home,
            "XDG_CONFIG_HOME": os.path.join(isolated_home, "config"),
            "XDG_DATA_HOME": os.path.join(isolated_home, "data"),
            "TMPDIR": os.path.join(isolated_home, "tmp"),
            "TMUX_TMPDIR": os.path.join(isolated_home, "tmp"),
            "SCREENDIR": os.path.join(isolated_home, "screen"),
        }
    )
    render_trace = os.path.join(isolated_home, "render-latency.json")
    if latency_probe:
        environment["WIDE_RENDER_TRACE"] = render_trace
    os.makedirs(environment["SCREENDIR"], exist_ok=True)
    os.chmod(environment["SCREENDIR"], 0o700)
    debug_enabled = (
        input_diagnostic
        or cached_pane_focus
        or project_save_recovery
        or environment.get("WIDE_PTY_DEBUG") == "1"
    )
    if debug_enabled:
        environment["WIDE_DEBUG_LOG_DIR"] = environment.get(
            "WIDE_PTY_TRACE_DIR", os.path.join(isolated_home, "diagnostics")
        )
    child_pid, master = pty.fork()
    if child_pid == 0:
        application = [binary]
        if debug_enabled:
            application.append("--diagnose-input")
        if project != "-":
            application.append(project)
        if pty_wrapper == "tmux":
            arguments = [
                "tmux", "-L", "wide-prefix-pty", "-f", "/dev/null",
                "new-session", "-s", "wide-prefix-pty", *application,
            ]
        elif pty_wrapper == "screen":
            arguments = ["screen", "-S", "wide-prefix-pty", "-c", "/dev/null", *application]
        else:
            arguments = application
        os.execvpe(arguments[0], arguments, environment)

    cleanup_in_progress = False

    def cleanup_child():
        nonlocal cleanup_in_progress
        if cleanup_in_progress:
            return
        cleanup_in_progress = True
        cleanup_command = (
            ["tmux", "-L", "wide-prefix-pty", "-f", "/dev/null", "kill-server"]
            if pty_wrapper == "tmux"
            else ["screen", "-S", "wide-prefix-pty", "-X", "quit"]
            if pty_wrapper == "screen"
            else None
        )
        if cleanup_command is not None:
            try:
                subprocess.run(
                    cleanup_command,
                    env=environment,
                    stdin=subprocess.DEVNULL,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    timeout=3.0,
                    check=False,
                )
            except (OSError, subprocess.TimeoutExpired):
                pass
        try:
            os.killpg(child_pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        deadline = time.monotonic() + 2.0
        while True:
            try:
                finished_pid, _ = os.waitpid(child_pid, os.WNOHANG)
            except ChildProcessError:
                break
            if finished_pid == child_pid:
                break
            if time.monotonic() >= deadline:
                try:
                    os.killpg(child_pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                try:
                    os.waitpid(child_pid, 0)
                except ChildProcessError:
                    pass
                break
            time.sleep(0.05)
        try:
            os.close(master)
        except OSError:
            pass

    previous_signal_handlers = {
        signum: signal.getsignal(signum)
        for signum in (signal.SIGINT, signal.SIGTERM)
    }

    def interrupt_test(signum, _frame):
        cleanup_child()
        signal.signal(signum, previous_signal_handlers[signum])
        os.kill(os.getpid(), signum)

    signal.signal(signal.SIGINT, interrupt_test)
    signal.signal(signal.SIGTERM, interrupt_test)
    atexit.register(cleanup_child)

    screen_rows, screen_columns = (
        (30, 180) if environment.get("WIDE_PTY_DEBUG") == "1" else (24, 80)
    )
    set_size(master, screen_rows, screen_columns)
    output = bytearray()
    cursor_query_offset = 0
    delayed_cursor_replies = []

    def read_for(seconds):
        nonlocal cursor_query_offset
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            if delayed_cursor_replies and delayed_cursor_replies[0] <= time.monotonic():
                delayed_cursor_replies.pop(0)
                os.write(master, b"\x1b[1;1R")
            ready, _, _ = select.select(
                [master], [], [], max(0, deadline - time.monotonic())
            )
            if not ready:
                break
            try:
                chunk = os.read(master, 65536)
            except OSError:
                break
            if not chunk:
                break
            output.extend(chunk)
            query = output.find(b"\x1b[6n", cursor_query_offset)
            if query >= 0:
                cursor_query_offset = query + 4
                # Some terminal libraries ask the terminal to report its
                # cursor location. A real emulator replies to this request.
                if cursor_timeout_delayed:
                    delayed_cursor_replies.append(time.monotonic() + 2.3)
                elif not cursor_timeout_missing:
                    os.write(master, b"\x1b[1;1R")

    def wait_for(marker, start=0, timeout=5.0):
        deadline = time.monotonic() + timeout
        while (
            marker not in ANSI_CONTROL.sub(b"", output[start:])
            and time.monotonic() < deadline
        ):
            read_for(0.1)
        return marker in ANSI_CONTROL.sub(b"", output[start:])

    def wait_for_fragments(markers, start=0, timeout=5.0):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            visible = ANSI_CONTROL.sub(b"", output[start:])
            if all(marker in visible for marker in markers):
                return True
            read_for(0.1)
        visible = ANSI_CONTROL.sub(b"", output[start:])
        return all(marker in visible for marker in markers)

    def wait_for_normalized_fragments(markers, start=0, timeout=5.0):
        """Match rendered status text despite terminal style and blank-cell runs."""
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            visible = b"".join(ANSI_CONTROL.sub(b"", output[start:]).split())
            if all(b"".join(marker.split()) in visible for marker in markers):
                return True
            read_for(0.1)
        visible = b"".join(ANSI_CONTROL.sub(b"", output[start:]).split())
        return all(b"".join(marker.split()) in visible for marker in markers)

    def wait_for_screen_fragments(markers, start=0, timeout=5.0):
        """Check the reconstructed current screen rather than concatenated redraw bytes."""
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            # Replay from process start so cursor-relative redraws retain the
            # cells that were already on screen when this wait began.
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            visible = "".join("".join(rows).split())
            if all(marker.decode("utf-8").replace(" ", "") in visible for marker in markers):
                return True
            read_for(0.1)
        rows = terminal_snapshot(output, screen_rows, screen_columns)
        visible = "".join("".join(rows).split())
        return all(marker.decode("utf-8").replace(" ", "") in visible for marker in markers)

    def assert_challenge_text(expected, forbidden, context):
        rows = terminal_snapshot(output, screen_rows, screen_columns)
        visible = "".join("".join(rows).split())
        if expected.replace(" ", "") not in visible or any(
            marker.replace(" ", "") in visible for marker in forbidden
        ):
            raise AssertionError(
                f"Kamikaze {context}: rendered isolated draft did not match; "
                f"expected {expected!r}, forbidden {forbidden!r}, screen {rows!r}"
            )

    def wait_for_challenge_text(expected, forbidden, context, timeout=4.0):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            visible = "".join("".join(rows).split())
            if expected.replace(" ", "") in visible and all(
                marker.replace(" ", "") not in visible for marker in forbidden
            ):
                return
            read_for(0.1)
        assert_challenge_text(expected, forbidden, context)

    def wait_for_pane_title(number, title, timeout=5.0):
        """Require the requested view name in the same pane-title row."""
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            heading = pane_heading(number, rows)
            if heading is not None and title in heading:
                return True
            read_for(0.1)
        rows = terminal_snapshot(output, screen_rows, screen_columns)
        heading = pane_heading(number, rows)
        return heading is not None and title in heading

    def wait_for_pane_fragments(number, markers, timeout=5.0):
        """Require content in the numbered pane, even when its narrow title is clipped."""
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            region = current_pane_text(number)
            visible = " ".join(region.split()) if region is not None else ""
            if all(" ".join(marker.split()) in visible for marker in markers):
                return True
            read_for(0.1)
        return False

    def pane_frame_bounds(number, rows):
        heading_row, heading = find_pane_heading(number, rows)
        if heading_row is None or heading is None:
            return None, 0, 0
        heading_start = heading.find(f"Pane {number} ·")
        pane_start = max(heading.rfind(corner, 0, heading_start) for corner in "┌╔")
        ends = [heading.find(corner, heading_start) for corner in "┐╗"]
        pane_end = min((end for end in ends if end >= 0), default=-1)
        if pane_start < 0 or pane_end <= pane_start:
            return None, 0, 0
        return heading_row, pane_start, pane_end

    def pane_is_focused(number, rows):
        heading_row, start, end = pane_frame_bounds(number, rows)
        return (
            heading_row is not None
            and rows[heading_row][start] == "╔"
            and rows[heading_row][end] == "╗"
        )

    def click_pane(number, screen_y=2):
        """Focus a pane by clicking its title area without changing its selection."""
        heading_row, start, end = pane_frame_bounds(
            number, terminal_snapshot(output, screen_rows, screen_columns)
        )
        if heading_row is None or end <= start + 2:
            raise AssertionError(f"Pane {number} has no usable rendered rectangle")
        screen_x = start + (end - start) // 2 + 1  # SGR mouse columns are one-based.
        os.write(master, f"\x1b[<0;{screen_x};{screen_y}M".encode("ascii"))
        read_for(0.2)

    def wait_for_focused_pane(number, markers=(), timeout=5.0):
        """Check monochrome focus framing and content within the same pane."""
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            if pane_is_focused(number, rows):
                heading_row, start, end = pane_frame_bounds(number, rows)
                region = rows[heading_row][start:end + 1] + "\n" + (
                    current_pane_text(number, rows) or ""
                )
                visible = " ".join(region.split())
                if all(" ".join(marker.split()) in visible for marker in markers):
                    return True
            read_for(0.1)
        return False

    def wait_for_focused_title(title, timeout=5.0):
        """Return the stable pane number whose rendered title currently has focus."""
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            for row in rows:
                matches = list(re.finditer(r"Pane\s+(\d+)\s+·\s+", row))
                for index, match in enumerate(matches):
                    end = matches[index + 1].start() if index + 1 < len(matches) else len(row)
                    pane_title = row[match.end() : end].strip(" ─═│║┐╗")
                    number = int(match.group(1))
                    if title not in pane_title:
                        continue
                    if pane_is_focused(number, rows):
                        return number
            read_for(0.1)
        return None

    def wait_for_authoring_pane(number, markers, timeout=5.0):
        deadline = time.monotonic() + timeout
        welcome_dismissed = False
        while time.monotonic() < deadline:
            screen = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "Welcome to Writer's IDE" in screen:
                if not welcome_dismissed:
                    os.write(master, b"\x1b")
                    welcome_dismissed = True
            elif wait_for_focused_pane(
                number, markers, timeout=0.12
            ) and "Welcome to Writer's IDE" not in "\n".join(
                terminal_snapshot(output, screen_rows, screen_columns)
            ):
                return
            read_for(0.1)
        raise AssertionError(
            "the initial manuscript pane did not become ready: "
            + repr(terminal_snapshot(output, screen_rows, screen_columns))
        )

    def current_pane_text(number, rows=None):
        if rows is None:
            rows = terminal_snapshot(output, screen_rows, screen_columns)
        heading_row, pane_start, pane_end = pane_frame_bounds(number, rows)
        if heading_row is None:
            return None
        bottom = next(
            (
                row_index
                for row_index in range(heading_row + 1, len(rows))
                if len(rows[row_index]) > pane_end
                and rows[row_index][pane_start] in "└╚"
                and rows[row_index][pane_end] in "┘╝"
            ),
            None,
        )
        # In stacked pane layouts, the pane below may use T-junctions instead
        # of matching bottom corner glyphs. Bound the text region by that next
        # pane's title rather than including its manuscript buffer.
        next_vertical_title = next(
            (
                row_index
                for row_index in range(heading_row + 1, len(rows))
                if re.search(r"Pane \d+ ·", rows[row_index])
                and pane_start <= re.search(r"Pane \d+ ·", rows[row_index]).start() <= pane_end
            ),
            None,
        )
        bounds = [value for value in (bottom, next_vertical_title) if value is not None]
        bottom = min(bounds) if bounds else len(rows)
        return "\n".join(
            row[pane_start + 1 : pane_end].replace("│", " ").replace("║", " ")
            for row in rows[heading_row + 1 : bottom]
        )

    def find_pane_heading(number, rows):
        marker = f"Pane {number} ·"
        for row_index, row in enumerate(rows):
            if marker in row:
                return row_index, row
        return None, None

    def pane_heading(number, rows):
        return find_pane_heading(number, rows)[1]

    def wait_for_screen_absence(marker, timeout=5.0):
        """Wait until a marker is absent from the reconstructed current screen."""
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            visible = "".join("".join(terminal_snapshot(output, screen_rows, screen_columns)).split())
            if marker.decode("utf-8").replace(" ", "") not in visible:
                return True
            read_for(0.1)
        visible = "".join("".join(terminal_snapshot(output, screen_rows, screen_columns)).split())
        return marker.decode("utf-8").replace(" ", "") not in visible

    def wait_for_workspace_title(title, timeout=5.0):
        def matches_title(rows):
            if len(rows) <= 1:
                return False
            heading = rows[1].lstrip("┌╔ ").strip()
            heading = re.sub(r"^Pane [1-4] · (?:focused · )?", "", heading)
            if title == "Outline" and heading.startswith("Outline · Scene Cards"):
                return False
            return heading.startswith(title)

        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            if matches_title(rows):
                return True
            read_for(0.1)
        rows = terminal_snapshot(output, screen_rows, screen_columns)
        return matches_title(rows)

    def move_outline_selection_until(predicate, direction, attempts=180):
        """Navigate by rendered row labels, not fixture-specific row offsets."""
        key = b"\x1b[A" if direction == "up" else b"\x1b[B"
        for _ in range(attempts):
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            selected = next(
                (row for row in rows if row.strip("│║ ").startswith("▸")),
                "",
            )
            selected_item = next(
                (row for row in rows if "Title:" in row and "Enter edits" in row),
                "",
            )
            if predicate(selected) or predicate(selected_item):
                return True
            os.write(master, key)
            read_for(0.12)
        return False

    def move_outline_selection_until_in_pane(number, predicate, direction, attempts=180):
        """Navigate the selected row in one pane when multiple Outlines are visible."""
        key = b"\x1b[A" if direction == "up" else b"\x1b[B"
        selection_trace = []
        for _ in range(attempts):
            region = current_pane_text(number)
            selected = next(
                (row.strip() for row in (region or "").splitlines() if row.strip().startswith("▸")),
                "",
            )
            selection_trace.append(selected)
            if predicate(selected):
                return True
            os.write(master, key)
            read_for(0.22)
        print(f"Pane {number} selection trace ({direction}): {selection_trace!r}", file=sys.stderr)
        return False

    def move_outline_selection_to_title(title, attempts=40):
        """Select a visible outline node using its current rendered order."""
        for _ in range(attempts):
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            def outline_cell(row):
                # Outline rows can occupy a full-screen pane or any registered
                # split pane. Select the cell by its rendered row markers
                # instead of assuming a legacy left/right double-border layout.
                return next(
                    (
                        cell
                        for cell in re.split("[│║]", row)
                        if cell.strip().startswith(("▸", "▾", "[ ]", "[x]"))
                    ),
                    "",
                )

            selected_index = next(
                (index for index, row in enumerate(rows) if outline_cell(row).strip().startswith("▸")),
                None,
            )
            target_index = next(
                (
                    index
                    for index, row in enumerate(rows)
                    if title in outline_cell(row)
                    and outline_cell(row).strip().startswith(("▸", "▾", "[ ]", "[x]"))
                ),
                None,
            )
            if selected_index is None or target_index is None:
                return False
            if rows[selected_index] == rows[target_index]:
                return True
            key = b"\x1b[A" if selected_index > target_index else b"\x1b[B"
            os.write(master, key)
            # The production loop polls every 200 ms; wait through a complete
            # input/render cycle so this test never queues navigation keys.
            read_for(0.24)
        return False

    def move_outline_selection_to_manuscript_root(attempts=180):
        for _ in range(attempts):
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            selected = next(
                (row for row in rows if row.strip("│║ ").startswith("▸")),
                "",
            )
            if "Manuscript" in selected:
                return True
            os.write(master, b"\x1b[A")
            read_for(0.12)
        return False

    def show_scene_cards_presentation():
        """Select the card presentation from the unified Outline's View menu."""
        menu_start = len(output)
        os.write(master, b"\x1b[21~")  # F10
        read_for(0.2)
        os.write(master, b"\x1b[C" * 5)  # View
        if wait_for_screen_fragments((b"Show Scene Cards",), menu_start, timeout=2.0):
            os.write(master, b"\r")
        elif wait_for_screen_fragments((b"Show Outline Tree",), menu_start, timeout=2.0):
            os.write(master, b"\x1b")  # Already in the card presentation.
        else:
            raise AssertionError("View menu did not identify the active Outline presentation")
        if not wait_for_pane_title(1, "Outline · Scene Cards", timeout=3.0):
            raise AssertionError(
                "the unified Scene Cards presentation did not render; screen: "
                + repr(terminal_snapshot(output, screen_rows, screen_columns))
            )
        if not wait_for_screen_absence("▸ Show Scene Cards".encode("utf-8"), timeout=3.0):
            raise AssertionError("View menu remained open after selecting Scene Cards")
        # Do not queue the next author action against the render that opened
        # the view; wait through its normal input/render interval first.
        read_for(0.22)

    def choose_pane_view(number, title):
        start = open_global_menu_category("View")
        select_visible_menu_item("Switch View…")
        os.write(master, b"\r")
        if not wait_for_screen_fragments((b"Switch View >",), start, timeout=3.0):
            raise AssertionError("Switch View did not open its named view chooser")
        os.write(master, title.encode("utf-8") + b"\r")
        if not wait_for_screen_absence(b"Switch View >", timeout=3.0):
            raise AssertionError("Switch View did not accept the requested view")
        if not wait_for_focused_pane(number, (title,), timeout=3.0):
            raise AssertionError(
                f"pane {number} did not open {title!r}; screen: "
                + repr(terminal_snapshot(output, screen_rows, screen_columns))
            )

    def show_outline_tree_presentation():
        """Open the unified Outline through the visible View menu."""
        if wait_for_workspace_title("Outline", timeout=0.1):
            return
        if wait_for_pane_title(1, "Outline · Scene Cards", timeout=0.1):
            menu_start = open_global_menu_category("View")
            if not wait_for_screen_fragments((b"Show Outline Tree",), menu_start, timeout=3.0):
                raise AssertionError("View menu did not offer Show Outline Tree from Scene Cards")
            select_visible_menu_item("Show Outline Tree")
            os.write(master, b"\r")
            if not wait_for_pane_title(1, "Outline", timeout=3.0):
                raise AssertionError("View > Show Outline Tree did not restore the tree presentation")
            if not wait_for_screen_absence("▸ Show Outline Tree".encode("utf-8"), timeout=3.0):
                raise AssertionError("View menu remained open after selecting Outline Tree")
            return
        menu_start = open_global_menu_category("View")
        if wait_for_screen_fragments((b"Show Outline Tree",), menu_start, timeout=2.0):
            select_visible_menu_item("Show Outline Tree")
            os.write(master, b"\r")
        elif wait_for_screen_fragments((b"Show Scene Cards",), menu_start, timeout=2.0):
            # Editor and other workspaces first offer Scene Cards; switch to
            # that shared outliner, then choose its tree presentation.
            select_visible_menu_item("Show Scene Cards")
            os.write(master, b"\r")
            if not wait_for_pane_title(1, "Outline · Scene Cards", timeout=3.0):
                raise AssertionError("View > Show Scene Cards did not open the outliner")
            if not wait_for_screen_absence("▸ Show Scene Cards".encode("utf-8"), timeout=3.0):
                raise AssertionError("View menu remained open after opening Scene Cards")
            show_outline_tree_presentation()
        else:
            raise AssertionError(
                "View menu did not identify the Outline presentation; screen: "
                + repr(terminal_snapshot(output, 24, 80))
            )
        if not wait_for_workspace_title("Outline", timeout=3.0):
            raise AssertionError(
                "View > Show Outline Tree did not open the manuscript outline; screen: "
                + repr(terminal_snapshot(output, 24, 80))
            )

    menu_categories = (
        "File", "Edit", "Insert", "Format", "Navigate", "View", "Buffer",
        "Review", "Analysis", "Publish", "Tools", "Help", "Outline", "Research",
    )

    def current_menu_category():
        rows = terminal_snapshot(output, screen_rows, screen_columns)
        for row in rows:
            for category in menu_categories:
                if f"{category} · actions" in row:
                    return category
        return None

    def wait_for_menu_category_change(previous, timeout=3.0):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            category = current_menu_category()
            if category is not None and category != previous:
                return category
            read_for(0.05)
        return current_menu_category()

    def focus_menu_category(name):
        """Advance one rendered menu at a time; never queue timed arrow bursts."""
        if name not in menu_categories:
            raise AssertionError(f"unknown menu category {name!r}")
        current = current_menu_category()
        if current is None:
            raise AssertionError(
                "cannot navigate menu categories before a menu is rendered: "
                + repr(terminal_snapshot(output, screen_rows, screen_columns))
            )
        visited = {current}
        for _ in range(len(menu_categories)):
            if current == name:
                return
            os.write(master, b"\x1b[C")
            following = wait_for_menu_category_change(current)
            if following is None or following == current:
                raise AssertionError(
                    f"Right did not move the menu from {current!r}; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if following in visited:
                break
            visited.add(following)
            current = following
        raise AssertionError(
            f"menu category {name!r} was not reached; stopped at {current!r}; screen: "
            + repr(terminal_snapshot(output, screen_rows, screen_columns))
        )

    def select_visible_menu_item(label):
        for _ in range(64):
            if wait_for_screen_fragments((f"▸ {label}".encode("utf-8"),), timeout=0.12):
                return
            os.write(master, b"\x1b[B")
            # This is intentionally a rendered-state wait after one input. The
            # menu app currently polls terminal events at about 200 ms; an
            # untimed burst can enqueue arrows and activate the wrong command.
            read_for(0.22)
        raise AssertionError(
            f"menu did not expose selectable item {label!r}; visible tail: "
            + repr(ANSI_CONTROL.sub(b"", output[-2200:]))
            + "\ncurrent screen: "
            + repr(terminal_snapshot(output, screen_rows, screen_columns))
        )

    def open_outline_menu():
        start = len(output)
        if current_menu_category() is None:
            os.write(master, b"\x1f")  # Ctrl+/; avoid ESC-prefixed function-key ambiguity.
            deadline = time.monotonic() + 3.0
            while current_menu_category() is None and time.monotonic() < deadline:
                read_for(0.05)
        focus_menu_category("Outline")
        return start

    def open_named_menu(name):
        """Open a menu category by its visible label from the current context."""
        start = open_outline_menu()
        focus_menu_category(name)
        return start

    def open_global_menu_category(name):
        """Open a global category without assuming the Outline menu is present."""
        start = len(output)
        if current_menu_category() is None:
            os.write(master, b"\x1f")  # Ctrl+/ standard global menu route.
            deadline = time.monotonic() + 3.0
            while current_menu_category() is None and time.monotonic() < deadline:
                read_for(0.05)
        focus_menu_category(name)
        return start

    def open_help_menu(already_open=False):
        """Find Help from the current menu root instead of assuming its index."""
        if not already_open:
            os.write(master, b"\x1f")  # Ctrl+/ standard menu route.
            read_for(0.2)
        for _ in range(16):
            rows = terminal_snapshot(output, 24, 80)
            if any("▸ Context Help" in row or "▸ Resume Tutorial" in row for row in rows):
                return
            os.write(master, b"\x1b[C")
            read_for(0.1)
        raise AssertionError(
            "Help menu was not reachable from the current root; screen: "
            + repr(terminal_snapshot(output, 24, 80))
        )

    def request_saved_quit():
        """Finish a successful author journey by explicitly committing its changes."""
        os.write(master, b"\x11")
        deadline = time.monotonic() + 5.0
        while time.monotonic() < deadline:
            read_for(0.1)
            screen = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if any(label in screen for label in (
                "Save and Quit (s)", "Save and quit (s)", "Save Project and Quit (s)"
            )):
                os.write(master, b"s")
                return True
            if os.waitid(os.P_PID, child_pid, os.WEXITED | os.WNOHANG | os.WNOWAIT):
                return True
        return False

    try:
        if character_role_label:
            set_size(master, 40, 120)
            screen_rows, screen_columns = 40, 120
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not move_outline_selection_until(lambda row: "Opening" in row, "down"):
                raise AssertionError("Outline could not select the POV test scene")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Edit Metadata",), menu_start, timeout=3.0):
                raise AssertionError("scene metadata chooser did not open")
            for _ in range(9):
                os.write(master, b"\x1b[B")
                read_for(0.15)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Edit Characters", b"John Good"), menu_start, timeout=3.0):
                raise AssertionError("character participation chooser did not open")
            for _ in range(5):
                os.write(master, b"r")  # Unassigned -> Major -> Minor -> Off-camera -> Mentioned -> POV.
                read_for(0.12)
            if not wait_for_screen_fragments((b"[POV] John Good",), menu_start, timeout=2.0):
                raise AssertionError(
                    "POV participation was not shown with its full label; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Saved character participation for 1 scene",), menu_start, timeout=3.0):
                raise AssertionError("POV participation did not save")
            if not request_saved_quit():
                raise AssertionError("POV label workflow did not quit cleanly")
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after POV label workflow")
            print("PTY character role label passed: the participation chooser displays and saves POV explicitly.")
            return

        if grammar_unfocused_outline:
            set_size(master, 50, 180)
            screen_rows, screen_columns = 50, 180
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not move_outline_selection_until(
                lambda row: "Arrival" in row, "down"
            ):
                raise AssertionError("Outline could not select Arrival for the grammar source")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"They is ready.",), timeout=4.0):
                raise AssertionError("Arrival did not open in the manuscript editor")
            os.write(master, b"\x1cV")
            if not wait_for_pane_title(2, "Scratch buffer", timeout=3.0):
                raise AssertionError("side-by-side split did not create pane 2")
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, ("Scratch buffer",), timeout=3.0):
                raise AssertionError("new side-by-side pane did not receive explicit focus")
            choose_pane_view(2, "Outline")
            if not move_outline_selection_until_in_pane(
                2, lambda row: "Later" in row, "down"
            ):
                raise AssertionError("pane 2 could not select Later before Grammar opened")
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(1, ("Editor",), timeout=3.0):
                raise AssertionError("focus did not return to the Arrival editor")

            menu_start = open_global_menu_category("Review")
            select_visible_menu_item("Grammar Check")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Grammar review", b"Suggestion: are"), menu_start, timeout=20.0
            ):
                raise AssertionError(
                    "Grammar Check did not open its result activity; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_focused_pane(3, ("Grammar · Arrival",), timeout=3.0):
                raise AssertionError("Grammar activity did not occupy a registered third pane")
            if not wait_for_pane_fragments(
                2, ("Later", "Scene: Later"), timeout=3.0
            ):
                raise AssertionError("the unfocused Outline did not retain its Later selection")

            os.write(master, b"\x1b")
            if not wait_for_focused_pane(1, ("Editor", "They is ready."), timeout=3.0):
                raise AssertionError("Esc did not close Grammar and return focus to its source editor")
            pane_absent_deadline = time.monotonic() + 3.0
            while time.monotonic() < pane_absent_deadline:
                if pane_heading(3, terminal_snapshot(output, screen_rows, screen_columns)) is None:
                    break
                read_for(0.1)
            if pane_heading(3, terminal_snapshot(output, screen_rows, screen_columns)) is not None:
                raise AssertionError("Esc left the temporary Grammar pane registered")
            if not wait_for_pane_fragments(
                2, ("Later", "Scene: Later"), timeout=3.0
            ):
                raise AssertionError("closing Grammar changed the independent Outline pane")

            menu_start = open_global_menu_category("Review")
            select_visible_menu_item("Grammar Check")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Grammar review", b"Suggestion: are"), menu_start, timeout=20.0
            ):
                raise AssertionError("Grammar could not be reopened after Escape")
            if not wait_for_focused_pane(3, ("Grammar · Arrival",), timeout=3.0):
                raise AssertionError("reopened Grammar did not receive focus")

            os.write(master, b"a")
            if not wait_for_pane_fragments(1, ("They are ready.",), timeout=5.0):
                raise AssertionError("Grammar correction did not update the source editor")
            if not wait_for_pane_title(2, "Outline", timeout=3.0) or not wait_for_pane_fragments(
                2, ("Later", "Scene: Later"), timeout=3.0
            ):
                raise AssertionError("applying Grammar changed the unfocused Outline selection or view")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"[SAVED]",), timeout=4.0):
                raise AssertionError("the grammar-corrected manuscript did not save")
            if not request_saved_quit():
                raise AssertionError("the three-pane Grammar workflow did not quit cleanly")
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Grammar/Outline workflow")
            print("PTY Grammar/Outline isolation passed: Escape retired only Grammar, and applying a correction preserved the independent Outline pane.")
            return

        if keybinding_menu_route:
            set_size(master, 50, 180)
            screen_rows, screen_columns = 50, 180
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            menu_start = open_global_menu_category("Tools")
            select_visible_menu_item("Keybinding Manager")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Keybinding Manager", b"Project", b"global"), menu_start, timeout=3.0
            ):
                raise AssertionError("Tools > Keybinding Manager did not open")
            os.write(master, b"/compile.format")
            read_for(0.3)
            os.write(master, b"\r")  # finish filter entry, preserving the query
            if not wait_for_screen_fragments(
                (
                    "Compile / Export…".encode("utf-8"),
                    b"no direct shortcut",
                    b"Menu route: Publish",
                    b"Alt+P, e",
                ),
                timeout=3.0,
            ):
                raise AssertionError(
                    "Keybinding Manager did not distinguish direct and menu routes; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b")
            if not wait_for_screen_absence(b"Menu route: Publish", timeout=3.0):
                raise AssertionError(
                    "Escape did not close Keybinding Manager; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            route_start = len(output)
            os.write(master, b"\x1bp")  # Alt+P opens Publish; the comma means release before `e`.
            if not wait_for_screen_fragments((b"Compile / Export",), route_start, timeout=3.0):
                raise AssertionError("Alt+P did not open the Publish menu")
            os.write(master, b"e")
            if not wait_for_screen_fragments(("Compile · DOCX".encode("utf-8"),), route_start, timeout=3.0):
                raise AssertionError(
                    "the documented Publish menu mnemonic did not open Compile / Export; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b")  # cancel output selection without changing project data
            if not wait_for_screen_absence("Compile · DOCX".encode("utf-8"), timeout=3.0):
                raise AssertionError("Escape did not cancel the compile destination browser")
            if not request_saved_quit():
                raise AssertionError(
                    "quit workflow did not complete after Keybinding Manager; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Keybinding Manager inspection")
            print("PTY Keybinding Manager passed: direct shortcuts and named menu routes are distinct and visible.")
            return

        if (
            analytics_plot_coverage
            or analytics_recursive_hierarchy
            or analytics_media_inventory
            or analytics_issue_coverage
            or analytics_research_coverage
            or analytics_metadata_completeness
            or analytics_character_events
            or analytics_scene_purpose
            or analytics_scene_purpose_svg
            or analytics_conflict_profile
            or analytics_heading_hierarchy
            or analytics_publication_inclusion
            or analytics_document_readability
            or analytics_selection_readability
        ):
            set_size(master, 70, 180)
            screen_rows, screen_columns = 70, 180
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            if analytics_selection_readability:
                show_outline_tree_presentation()
                if not move_outline_selection_until(lambda row: "Opening" in row, "down"):
                    raise AssertionError("Outline could not select the readability test Scene")
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0) or not wait_for_screen_fragments(
                    (b"The river bends beneath the distant hill.",), timeout=3.0
                ):
                    raise AssertionError(
                        "the selected readability Scene did not open in the Editor; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\x01")  # Ctrl+A selects the current manuscript text.
                if not wait_for_screen_fragments(
                    (b"Selected all text in the current manuscript document",), timeout=2.0
                ):
                    raise AssertionError(
                        "Ctrl+A did not establish the manuscript selection; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
            menu_start = open_global_menu_category("Analysis")
            select_visible_menu_item("Writing Progress")
            os.write(master, b"\r")
            if not wait_for_workspace_title("Analytics", timeout=5.0):
                raise AssertionError("Analysis > Writing Progress did not open Analytics")
            categories = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Overview",
                    "Scene status",
                    "Point of view",
                    "Characters",
                    "Locations",
                    "Plots and subplots",
                    "Structure & budgets",
                    "Custom metadata",
                    "Linguistic Analysis",
                    "Content Composition",
                    "Topics and Themes",
                    "Figures and Objects",
                )
            )
            if analytics_media_inventory or analytics_issue_coverage:
                optional_category = "Figures and Objects" if analytics_media_inventory else "Issues"
                categories = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Overview",
                        "Scene status",
                        "Point of view",
                        "Characters",
                        "Locations",
                        "Plots and subplots",
                        "Structure & budgets",
                        "Custom metadata",
                        "Chronology",
                        "Writing activity",
                        "Linguistic Analysis",
                        optional_category,
                    )
                )
            if analytics_research_coverage:
                categories = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Overview",
                        "Scene status",
                        "Point of view",
                        "Characters",
                        "Locations",
                        "Plots and subplots",
                        "Structure & budgets",
                        "Custom metadata",
                        "Research Coverage",
                        "Chronology",
                        "Writing activity",
                        "Linguistic Analysis",
                        "Figures and Objects",
                    )
                )
            if analytics_metadata_completeness:
                categories = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Overview",
                        "Scene status",
                        "Point of view",
                        "Characters",
                        "Locations",
                        "Plots and subplots",
                        "Structure & budgets",
                        "Custom metadata",
                        "Chronology",
                        "Writing activity",
                        "Linguistic Analysis",
                        "Figures and Objects",
                    )
                )
            if analytics_character_events:
                categories = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Overview",
                        "Scene status",
                        "Point of view",
                        "Characters",
                        "Locations",
                        "Plots and subplots",
                        "Structure & budgets",
                        "Custom metadata",
                        "Chronology",
                        "Writing activity",
                        "Linguistic Analysis",
                        "Figures and Objects",
                    )
                )
            if analytics_scene_purpose or analytics_scene_purpose_svg:
                categories = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Overview",
                        "Scene status",
                        "Point of view",
                        "Characters",
                        "Locations",
                        "Plots and subplots",
                        "Structure & budgets",
                        "Custom metadata",
                        "Chronology",
                        "Writing activity",
                        "Linguistic Analysis",
                        "Figures and Objects",
                    )
                )
            if analytics_conflict_profile:
                categories = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Overview",
                        "Scene status",
                        "Point of view",
                        "Characters",
                        "Conflict Analysis",
                        "Locations",
                        "Plots and subplots",
                        "Structure & budgets",
                        "Custom metadata",
                        "Chronology",
                        "Writing activity",
                        "Linguistic Analysis",
                        "Figures and Objects",
                    )
                )
            if analytics_heading_hierarchy:
                categories = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Overview",
                        "Scene status",
                        "Point of view",
                        "Characters",
                        "Locations",
                        "Plots and subplots",
                        "Structure & budgets",
                        "Structural Analysis",
                        "Custom metadata",
                        "Chronology",
                        "Writing activity",
                        "Linguistic Analysis",
                        "Figures and Objects",
                    )
                )
            if analytics_publication_inclusion:
                categories = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Overview",
                        "Scene status",
                        "Point of view",
                        "Characters",
                        "Locations",
                        "Plots and subplots",
                        "Structure & budgets",
                        "Custom metadata",
                        "Chronology",
                        "Writing activity",
                        "Linguistic Analysis",
                        "Figures and Objects",
                    )
                )
            if analytics_document_readability or analytics_selection_readability:
                categories = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Overview",
                        "Scene status",
                        "Point of view",
                        "Characters",
                        "Locations",
                        "Plots and subplots",
                        "Structure & budgets",
                        "Custom metadata",
                        "Chronology",
                        "Writing activity",
                        "Linguistic Analysis",
                        "Figures and Objects",
                    )
                )
            if analytics_recursive_hierarchy:
                categories = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Overview",
                        "Scene status",
                        "Point of view",
                        "Characters",
                        "Locations",
                        "Plots and subplots",
                        "Structure & budgets",
                    )
                )
            # Analysis opens with its category tree collapsed. Scene totals and
            # detailed rows belong to a selected report, not the Overview
            # placeholder; each workflow below verifies its own actual result.
            if not wait_for_screen_fragments((b"Overview", b"Analysis"), menu_start, timeout=4.0):
                raise AssertionError(
                    "Analysis did not open its category/results browser; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_screen_fragments(categories, menu_start, timeout=4.0):
                raise AssertionError(
                    "Analysis category browser omitted an expected report category; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            if analytics_recursive_hierarchy:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                for _ in range(5):  # Overview through Plots and subplots.
                    os.write(master, b"j")
                    read_for(0.08)
                if not wait_for_screen_fragments(
                    ("Plots and subplots".encode("utf-8"),), menu_start, timeout=3.0
                ):
                    raise AssertionError(
                        "plotline Analysis category was not selectable; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\x1b[C")
                if not wait_for_screen_fragments(
                    ("Outline progression".encode("utf-8"),), menu_start, timeout=3.0
                ):
                    raise AssertionError("plotline progression report did not expand")
                os.write(master, b"j")
                read_for(0.12)
                os.write(master, b"\x1b[B\x1b[B")
                recursive_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Plots and subplots / Outline progression",
                        "Plotline progression · Scene Scene Parent · 1 scene · 3 words",
                        "Plotline in Scene Scene Parent · Main Plot · 1/1 scenes",
                        "  Scene · Child Scene",
                        "Plotline progression · Section Section Act · 1 scene · 1 word",
                        "Plotline in Section Section Act · Subplot · 1/1 scenes",
                    )
                )
                if not wait_for_screen_fragments(recursive_markers, menu_start, timeout=4.0):
                    visible = "".join(
                        "".join(terminal_snapshot(output, screen_rows, screen_columns)).split()
                    )
                    missing = [
                        marker.decode("utf-8")
                        for marker in recursive_markers
                        if marker.decode("utf-8").replace(" ", "") not in visible
                    ]
                    raise AssertionError(
                        f"plot progression omitted recursive Scene/Section markers {missing!r}; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\x1b[D")  # Return to the report categories.
                read_for(0.16)
                os.write(master, b"j")  # Structure & budgets.
                budget_category = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Structure & budgets",
                        "Hierarchical word budget",
                        "Book · 8/100 words",
                        "Scene · Scene Parent · 8/100 words",
                    )
                )
                if not wait_for_screen_fragments(budget_category, menu_start, timeout=4.0):
                    raise AssertionError(
                        "hierarchical budget category omitted Scene-parent totals; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\x1b[C")
                read_for(0.16)
                os.write(master, b"j")  # Select Word budgets.
                budget_rows = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Structure & budgets / Word budgets",
                        "Scene · Scene Parent · 8/100 words",
                        "Section Act · 1/50 words",
                        "Scene · Child Scene · 3/50 words",
                    )
                )
                if not wait_for_screen_fragments(budget_rows, menu_start, timeout=4.0):
                    raise AssertionError(
                        "hierarchical word budget omitted recursive Scene ownership; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not request_saved_quit():
                    raise AssertionError("recursive Analysis workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after recursive Analysis workflow")
                print("PTY Analysis passed: recursive Scene and structural plot progression is visible.")
                return
            if analytics_publication_inclusion:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                os.write(master, b"\x1cM")  # Maximise Analytics with the approved pane prefix.
                read_for(0.2)
                os.write(master, b"j")  # Scene status.
                inclusion_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Prose-document inclusion",
                        "Included prose documents",
                        "Excluded prose documents",
                    )
                )
                if not wait_for_screen_fragments(inclusion_markers, menu_start, timeout=4.0):
                    raise AssertionError(
                        "Scene status omitted prose-document inclusion and drill-down rows; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                target_selected = False
                for _ in range(40):
                    rows = terminal_snapshot(output, screen_rows, screen_columns)
                    if any(
                        row.rsplit("▸", 1)[-1].strip().startswith(
                            "Document source · Prose document · Endnotes"
                        )
                        for row in rows
                        if "▸" in row
                    ):
                        target_selected = True
                        break
                    os.write(master, b"\x1b[6~")
                    read_for(0.1)
                if not target_selected:
                    raise AssertionError(
                        "excluded prose result was not selectable; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0) or not wait_for_screen_fragments(
                    (b"ENDNOTES-COPY-SOURCE",), menu_start, timeout=3.0
                ):
                    raise AssertionError(
                        "prose inclusion result did not open the exact Endnotes buffer; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not request_saved_quit():
                    raise AssertionError("publication inclusion drill-down workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after publication inclusion workflow")
                print("PTY Analysis passed: scene and prose inclusion results drill down to the exact prose buffer.")
                return
            if analytics_media_inventory:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                for _ in range(11):
                    os.write(master, b"j")
                    read_for(0.04)
                media_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Figures and Objects",
                        "Embedded images · 2",
                        "Image alt text · 1/2 images have non-empty alternative text",
                        "Missing image alt text · Scene · Illustrated scene · image 2",
                        "Markdown tables · 1",
                        "Illustrated scene · 2 embedded image",
                        "Illustrated scene · 1 Markdown table",
                        "Equation analysis unavailable",
                    )
                )
                if not wait_for_screen_fragments(media_markers, menu_start, timeout=3.0):
                    raise AssertionError(
                        "Figures and Objects did not show the scene's semantic media inventory; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not request_saved_quit():
                    raise AssertionError("media inventory Analysis workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after media inventory workflow")
                print("PTY Analysis passed: Figure and table inventory is visible and navigable.")
                return
            if analytics_heading_hierarchy:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                for _ in range(7):
                    os.write(master, b"j")
                    read_for(0.08)
                heading_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Manuscript heading hierarchy · 3 headings across 4 prose documents · H1 1 · H2 1 · H3 1",
                        "Potential heading level skip · Scene · Opening · H1 to H3",
                        "Heading · H2 · Reader guide",
                        "No heading markup · Scene · Plain scene",
                        "Heading document · Prose document · Preface",
                    )
                )
                if not wait_for_screen_fragments(heading_markers, menu_start, timeout=3.0):
                    raise AssertionError(
                        "Structural Analysis omitted heading levels, gaps or document results; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                for _ in range(9):
                    os.write(master, b"\x1b[6~")
                    read_for(0.1)
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0) or not wait_for_screen_fragments(
                    (b"Preface prose target.",), menu_start, timeout=3.0
                ):
                    raise AssertionError(
                        "Heading Analysis did not open the exact contributing prose document; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not request_saved_quit():
                    raise AssertionError("heading hierarchy Analysis workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after heading hierarchy workflow")
                print("PTY Analysis passed: heading hierarchy and exact prose-document drill-down work.")
                return
            if analytics_document_readability:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                for _ in range(10):
                    os.write(master, b"j")
                    read_for(0.08)
                if not wait_for_screen_fragments((b"Linguistic Analysis",), menu_start, timeout=3.0):
                    raise AssertionError("Linguistic Analysis category is not visible")
                os.write(master, b"\x1b[C")
                if not wait_for_screen_fragments((b"3 reports",), menu_start, timeout=3.0):
                    raise AssertionError(
                        "expanding Linguistic Analysis did not show its report categories; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                def selected_linguistic_report():
                    for row in terminal_snapshot(output, screen_rows, screen_columns):
                        if "results · Tab tree · ↑/↓ · Enter opens" in row and "Linguistic Analysis" in row:
                            return row.split("┌")[-1].split("┐", 1)[0]
                    return None

                report = selected_linguistic_report()
                for _ in range(4):
                    if report and "Document comparisons" in report:
                        break
                    os.write(master, b"j")
                    deadline = time.monotonic() + 2.0
                    while time.monotonic() < deadline:
                        read_for(0.03)
                        next_report = selected_linguistic_report()
                        if next_report and next_report != report:
                            report = next_report
                            break
                if not report or "Document comparisons" not in report:
                    raise AssertionError(
                        "Linguistic Analysis did not expose Document comparisons as a selectable report; "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                readability_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Linguistic Analysis",
                        "Document readability · Scene · Opening · en-GB",
                        "Document readability · Scene · French note · fr-FR",
                        "Document readability · Scene · Spanish note · es-ES",
                        "Document detail · Scene · Spanish note · Readability · Fernández-Huerta Reading Ease",
                        "Document detail · Scene · French note · Readability · unavailable",
                        "language-appropriate formula is implemented for fr-FR",
                        "Document source · Scene · Opening",
                        "Chapter readability · Chapter One · en-GB · 2 documents",
                        "Chapter readability · Chapter One · fr-FR · 1 documents",
                        "Chapter readability · Chapter One · es-ES · 1 documents",
                        "Chapter source · Scene · Opening",
                    )
                )
                if not wait_for_screen_fragments(readability_markers, menu_start, timeout=3.0):
                    raise AssertionError(
                        "per-document readability omitted language scope or document rows; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                def selected_analysis_result():
                    rows = terminal_snapshot(output, screen_rows, screen_columns)
                    for row in rows:
                        columns = row.split("││")
                        if len(columns) >= 2 and "▸" in columns[1]:
                            result = columns[1].rsplit("│", 1)[0]
                            return result.rsplit("▸", 1)[-1].strip()
                    return None

                os.write(master, b"\t")
                if not wait_for_screen_fragments((b"Analysis results focused",), menu_start, timeout=3.0):
                    raise AssertionError("Tab did not focus the Analysis results pane")
                target_selected = False
                for _ in range(50):
                    selected_result = selected_analysis_result()
                    if selected_result == "Document source · Scene · Opening":
                        target_selected = True
                        break
                    os.write(master, b"\x1b[B")
                    # Wait for this exact selection to change before sending
                    # another navigation key. Otherwise a slow analytics redraw
                    # can leave queued PageDown events that move focus past the
                    # result the author saw selected.
                    deadline = time.monotonic() + 1.0
                    while time.monotonic() < deadline:
                        read_for(0.03)
                        if selected_analysis_result() != selected_result:
                            break
                if not target_selected:
                    raise AssertionError(
                        "Linguistic Analysis did not expose a selectable source document row; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                        + f"; last selected result: {selected_analysis_result()!r}"
                    )
                selected_before_enter = terminal_snapshot(output, screen_rows, screen_columns)
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0) or not wait_for_screen_fragments(
                    (b"Opening document source for analysis.",), menu_start, timeout=3.0
                ):
                    raise AssertionError(
                        "Linguistic Analysis did not open its exact source Scene; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                        + " selected before Enter: "
                        + repr(selected_before_enter)
                    )
                if not request_saved_quit():
                    raise AssertionError("document readability Analysis workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after document readability workflow")
                print("PTY Analysis passed: per-document language scores drill down to the exact Scene.")
                return
            if analytics_selection_readability:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                for _ in range(10):
                    os.write(master, b"j")
                    read_for(0.08)
                selection_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Linguistic Analysis",
                        "Selection readability · Scene · Opening · en-GB",
                        "Selection detail · Scene · Opening · Linguistic method",
                        "Selection detail · Scene · Opening · Readability · Flesch Reading Ease",
                        "Selection scope · captured manuscript text from Scene · Opening",
                    )
                )
                if not wait_for_screen_fragments(selection_markers, menu_start, timeout=3.0):
                    raise AssertionError(
                        "Linguistic Analysis omitted the selected manuscript passage; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not request_saved_quit():
                    raise AssertionError("selected-passage Analysis workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after selected-passage analysis")
                print("PTY Analysis passed: selected manuscript text is measured in Linguistic Analysis.")
                return
            if analytics_issue_coverage:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                for _ in range(8):
                    os.write(master, b"j")
                    read_for(0.04)
                issue_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Issues",
                        "Issue status · open · 1/1 issues (100.0%)",
                        "Issue · Verify source · open · 1 linked scenes",
                        "Scene · Evidence missing",
                    )
                )
                if not wait_for_screen_fragments(issue_markers, menu_start, timeout=3.0):
                    raise AssertionError(
                        "Analysis Issues did not show issue status and linked scene; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                for _ in range(3):
                    os.write(master, b"\x1b[6~")
                    read_for(0.04)
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0) or not wait_for_screen_fragments(
                    (b"This passage needs source verification.",), menu_start, timeout=3.0
                ):
                    raise AssertionError(
                        "selecting an issue's contributing scene did not open the correct manuscript document; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not request_saved_quit():
                    raise AssertionError("issue Analysis workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after issue Analysis workflow")
                print("PTY Analysis passed: issue status and linked-scene results are visible.")
                return
            if analytics_research_coverage:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                for _ in range(8):
                    os.write(master, b"j")
                    read_for(0.04)
                research_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Research Coverage",
                        "Evidence citation coverage · 2/3 scenes cite at least one research source (66.7%)",
                        "Uncited scenes · 1/3 active scenes (33.3%)",
                        "Scene · Third",
                        "Research item · Survey map · 2/3 citing scenes",
                        "Research item · Census · 1/3 citing scenes",
                        "Unused research · Unused source",
                    )
                )
                if not wait_for_screen_fragments(research_markers, menu_start, timeout=3.0):
                    raise AssertionError(
                        "Research Coverage omitted citation, source, or uncited-scene results; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                for _ in range(5):
                    os.write(master, b"\x1b[6~")
                    read_for(0.04)
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0) or not wait_for_screen_fragments(
                    (b"Primary evidence in this scene.",), menu_start, timeout=3.0
                ):
                    raise AssertionError(
                        "Research Coverage scene drill-down did not open its cited manuscript passage; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not request_saved_quit():
                    raise AssertionError("Research Coverage workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after Research Coverage workflow")
                print("PTY Analysis passed: citation coverage, unused/uncited results, and scene drill-down.")
                return
            if analytics_metadata_completeness:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                for _ in range(7):
                    os.write(master, b"j")
                    read_for(0.04)
                metadata_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Custom metadata",
                        "Required metadata completeness",
                        "Required field · Scene · Source reviewed · 1/3 set (33.3%) · 2 missing",
                        "Missing required metadata · Scene · Second scene · Source reviewed",
                        "Missing required metadata · Scene · Third scene · Source reviewed",
                    )
                )
                if not wait_for_screen_fragments(metadata_markers, menu_start, timeout=3.0):
                    raise AssertionError(
                        "Custom metadata did not show required-field completeness and missing scenes; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                for _ in range(3):
                    os.write(master, b"\x1b[6~")
                    read_for(0.04)
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0) or not wait_for_screen_fragments(
                    (b"Opened Second scene from its Analysis result",), menu_start, timeout=3.0
                ):
                    raise AssertionError(
                        "selecting a missing metadata result did not open the correct scene; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not request_saved_quit():
                    raise AssertionError("metadata completeness Analysis workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after metadata completeness workflow")
                print("PTY Analysis passed: required metadata completeness and missing-scene drill-down work.")
                return
            if analytics_character_events:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                for _ in range(3):
                    os.write(master, b"j")
                    read_for(0.04)
                for _ in range(120):
                    rows = terminal_snapshot(output, screen_rows, screen_columns)
                    if any(
                        "▸" in row
                        and row.rsplit("▸", 1)[1].strip().startswith("Scene · The council")
                        for row in rows
                    ):
                        break
                    os.write(master, b"\x1b[6~")
                    read_for(0.04)
                else:
                    raise AssertionError(
                        "parallel character event results did not expose the linked scene; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                event_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Character event lane · Mara",
                        "Event · The signal · witness · before dawn",
                        "No linked manuscript scene",
                        "Event · The council · participant · morning",
                        "Scene · The council",
                    )
                )
                if not wait_for_screen_fragments(event_markers, menu_start, timeout=3.0):
                    raise AssertionError(
                        "parallel character event lane omitted independent or scene-linked events; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0) or not wait_for_screen_fragments(
                    (b"Opened The council from its Analysis result",), menu_start, timeout=3.0
                ):
                    raise AssertionError(
                        "parallel timeline drill-down did not open the associated scene; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not request_saved_quit():
                    raise AssertionError("Character timeline Analysis workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after Character timeline workflow")
                print("PTY Analysis passed: parallel character event lanes and linked-scene drill-down work.")
                return
            if analytics_scene_purpose:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                for _ in range(6):
                    os.write(master, b"j")
                    read_for(0.04)
                purpose_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Scene purpose coverage · 3 active manuscript scenes · 6 scene words · one purpose per scene",
                        "Scene purpose · Setup · 2/3 scenes (66.7%) · 6/6 words (100.0%)",
                        "Unspecified scene purpose · 1/3 scenes (33.3%)",
                        "Scene · Unassigned",
                    )
                )
                if not wait_for_screen_fragments(purpose_markers, menu_start, timeout=3.0):
                    raise AssertionError(
                        "Scene purpose report omitted its denominator, category, or unspecified scenes; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                target_selected = False
                for _ in range(analytics_purpose_target_index):
                    os.write(master, b"\x1b[6~")
                    read_for(0.1)
                    rows = terminal_snapshot(output, screen_rows, screen_columns)
                    if any(
                        "▸" in row
                        and row.rsplit("▸", 1)[1].strip().startswith("Scene · Setup One")
                        for row in rows
                    ):
                        target_selected = True
                        break
                if not target_selected:
                    raise AssertionError(
                        "Scene purpose result did not expose its contributing manuscript scene; screen: "
                        + repr(rows)
                        + " selected lines: "
                        + repr([row for row in rows if "▸" in row])
                    )
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0) or not wait_for_screen_fragments(
                    (b"Purpose analysis first.",), menu_start, timeout=3.0
                ):
                    raise AssertionError(
                        "Scene purpose drill-down did not open the correct manuscript scene; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not request_saved_quit():
                    raise AssertionError("Scene purpose Analysis workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after Scene purpose workflow")
                print("PTY Analysis passed: scene purpose coverage and contributing-scene drill-down work.")
                return
            if analytics_scene_purpose_svg:
                open_global_menu_category("Analysis")
                select_visible_menu_item("Export Report…")
                os.write(master, b"\r")
                for _ in range(11):
                    os.write(master, b"\x1b[B")
                    read_for(0.22)
                if not wait_for_screen_fragments(
                    (b"Export Analysis Report", b"scene purpose distribution chart"),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        "Export Report did not expose the Scene Purpose chart; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Analysis SVG scene purpose exported",), menu_start, timeout=4.0
                ):
                    raise AssertionError("Analysis menu did not export the Scene Purpose chart")
                charts = list(pathlib.Path(project).glob("exports/analysis-scene-purpose-*.svg"))
                if len(charts) != 1:
                    raise AssertionError(f"expected one Scene Purpose SVG chart, got {charts!r}")
                chart = charts[0].read_bytes()
                if not all(
                    marker in chart
                    for marker in (
                        b"Scene purpose distribution",
                        b"Denominator: 3 active manuscript scenes",
                        b"One purpose per scene",
                        b"Setup",
                        b"2/3, 66.7%",
                        b"Unspecified",
                        b"1/3, 33.3%",
                    )
                ):
                    raise AssertionError("Scene Purpose SVG omitted category or denominator data")
                if not request_saved_quit():
                    raise AssertionError("Scene Purpose SVG workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after Scene Purpose export")
                print("PTY Analysis passed: Scene Purpose SVG preserves denominator and unspecified scenes.")
                return
            if analytics_conflict_profile:
                set_size(master, 70, 320)
                screen_rows, screen_columns = 70, 320
                for _ in range(4):
                    os.write(master, b"j")
                    read_for(0.04)
                conflict_markers = tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Conflict Analysis",
                        "Character conflict analysis · 2 defined characters · internal recorded 1/2 · external recorded 1",
                        "/2",
                        "Character conflict · Mara · internal recorded · external recorded",
                        "Internal conflict · Mara · Torn between duty and safety.",
                        "External conflict · Mara · The council insists she reveal the source.",
                        "Scene · The argument",
                        "Characters without recorded conflict text · 1/2",
                    )
                )
                if not wait_for_screen_fragments(conflict_markers, menu_start, timeout=3.0):
                    raise AssertionError(
                        "Conflict Analysis omitted a recorded profile or its denominator; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                # The first scene evidence row follows the report summary,
                # both character rows, and the internal-conflict detail.
                for _ in range(4):
                    os.write(master, b"\x1b[6~")
                    read_for(0.1)
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0) or not wait_for_screen_fragments(
                    (b"Conflict profile evidence in this scene.",), menu_start, timeout=3.0
                ):
                    raise AssertionError(
                        "Conflict Analysis drill-down did not open the contributing scene; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not request_saved_quit():
                    raise AssertionError("Conflict Analysis workflow did not quit cleanly")
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after Conflict Analysis workflow")
                print("PTY Analysis passed: character conflict profiles and contributing-scene drill-down work.")
                return
            # Give the report pane enough width to expose full methodology and
            # unsupported-language diagnostics rather than asserting clipped
            # fragments from the normal compact terminal layout.
            set_size(master, 70, 320)
            screen_rows, screen_columns = 70, 320
            read_for(0.25)

            def analysis_title():
                for row in terminal_snapshot(output, screen_rows, screen_columns):
                    if "results · Tab tree · ↑/↓ · Enter opens" in row:
                        return row.split("┌")[-1].split("┐", 1)[0]
                return None

            def analysis_result_text():
                return "\n".join(
                    row.split("││", 1)[1].rsplit("│", 1)[0]
                    for row in terminal_snapshot(output, screen_rows, screen_columns)
                    if "││" in row
                )

            def analysis_key(key):
                before = analysis_title()
                os.write(master, key)
                deadline = time.monotonic() + 0.4
                while time.monotonic() < deadline:
                    read_for(0.03)
                    after = analysis_title()
                    if after and after != before:
                        return after
                return analysis_title()

            analysis_category_order = (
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
                "Writing activity",
                "Linguistic Analysis",
                "Content Composition",
                "Topics and Themes",
                "Figures and Objects",
            )

            def select_analysis_category(category):
                title = analysis_title()
                if title and " / " in title:
                    analysis_key(b"\x1b[D")
                    title = analysis_title()
                current = title.split(" ·", 1)[0] if title else None
                try:
                    current_index = analysis_category_order.index(current)
                    target_index = analysis_category_order.index(category)
                except ValueError as error:
                    raise AssertionError(
                        f"unknown current/target Analysis category {current!r} → {category!r}; "
                        f"screen: {terminal_snapshot(output, screen_rows, screen_columns)!r}"
                    ) from error
                direction = b"j" if target_index > current_index else b"k"
                for _ in range(64):
                    title = analysis_title()
                    if title and title.startswith(f"{category} ·") and " / " not in title:
                        return
                    if title and " / " in title:
                        analysis_key(b"\x1b[D")
                    else:
                        analysis_key(direction)
                raise AssertionError(
                    f"Analysis category {category!r} was not selected; current title {title!r}; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            def select_analysis_report(category, marker):
                select_analysis_category(category)
                os.write(master, b"\x1b[C")
                if not wait_for_screen_fragments(
                    ("reports · expand the category".encode("utf-8"),),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        f"{category} did not expose its report choices; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                for _ in range(12):
                    if marker in analysis_result_text():
                        return
                    analysis_key(b"j")
                raise AssertionError(
                    f"{category} had no report containing {marker!r}; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            def collapse_analysis_category(category):
                analysis_key(b"\x1b[D")
                title = analysis_title()
                if not title or not title.startswith(f"{category} ·") or " / " in title:
                    raise AssertionError(
                        f"Left did not collapse {category}; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )

            select_analysis_report("Content Composition", "Content composition field · Content type")
            composition_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Content Composition",
                    "Content composition field · Content type · denominator 3 applicable scenes · 7 actual words",
                    "Composition category · Content type · Narrative · 1/3 scenes (33.3%) · 2/7 words (28.6%)",
                    "Composition category · Content type · Reference · 1/3 scenes (33.3%) · 4/7 words (57.1%)",
                    "Composition category · Content type · (not set) · 1/3 scenes (33.3%) · 1/7 words (14.3%)",
                )
            )
            if not wait_for_screen_fragments(composition_markers, menu_start, timeout=4.0):
                raise AssertionError(
                    "author-defined content composition was not navigable or omitted category coverage; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            collapse_analysis_category("Content Composition")
            select_analysis_report("Topics and Themes", "Topics and themes field · Primary Theme")
            topic_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Topics and Themes",
                    "Topics and themes field · Primary Theme · denominator 3 applicable scenes · 7 actual words",
                    "Topic/theme category · Primary Theme · Identity · 1/3 scenes (33.3%) · 2/7 words (28.6%)",
                    "Topic/theme category · Primary Theme · Power · 1/3 scenes (33.3%) · 4/7 words (57.1%)",
                    "Topic/theme category · Primary Theme · (not set) · 1/3 scenes (33.3%) · 1/7 words (14.3%)",
                )
            )
            if not wait_for_screen_fragments(topic_markers, menu_start, timeout=4.0):
                raise AssertionError(
                    "author-defined Topics and Themes report omitted metadata coverage; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            collapse_analysis_category("Topics and Themes")
            # Language-specific readability has its own populated production
            # PTY workflow; this fiction-metadata fixture has no language
            # settings and should not assume that category has report rows.
            select_analysis_report("Scene status", "Status · Final Draft")
            status_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Scene status / Status counts · 7 results",
                    "Not Started",
                    "33.3%",
                    "Scene · First",
                    "Scene · Second",
                    "Scene · Unassigned",
                )
            )
            if not wait_for_screen_fragments(status_markers, menu_start, timeout=3.0):
                raise AssertionError(
                    "selecting Scene status did not show its report rows; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            collapse_analysis_category("Scene status")
            select_analysis_report("Scene status", "Publication inclusion")
            inclusion_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Included scenes · 2/3 scenes (66.7%) · 6/7 words (85.7%)",
                    "Excluded scenes · 1/3 scenes (33.3%) · 1/7 words (14.3%)",
                )
            )
            if not wait_for_screen_fragments(inclusion_markers, menu_start, timeout=3.0):
                raise AssertionError("Publication inclusion report omitted its denominator")
            collapse_analysis_category("Scene status")
            select_analysis_report("Point of view", "POV distribution · denominator 3 manuscript scenes")
            if not wait_for_screen_fragments(
                tuple(
                    marker.encode("utf-8")
                    for marker in (
                        "Point of view / POV distribution · 6 results",
                        "Mara Vale",
                        "66.7%",
                        "Scene · First",
                        "Scene · Second",
                        "Scene · Unassigned",
                    )
                ),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("POV category did not show its report rows")
            collapse_analysis_category("Point of view")
            select_analysis_report("Characters", "Mara Vale · 2/3 scenes (66.7%)")
            character_markers = (
                b"Characters",
                b"Character coverage",
                b"Mara Vale",
                "Mara Vale · 2/3 scenes (66.7%)".encode("utf-8"),
                b"Absent Character",
                b"No-character scenes",
            )
            if not wait_for_screen_fragments(character_markers, menu_start, timeout=4.0):
                raise AssertionError(
                    "Analysis did not render character coverage in the initial viewport; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b[C")  # expand the Characters report branch
            if not wait_for_screen_fragments(
                ("  · Scene participation".encode("utf-8"),), menu_start, timeout=3.0
            ):
                raise AssertionError("Characters did not expose its expandable report subcategories")
            os.write(master, b"j")  # Coverage.
            read_for(0.22)
            os.write(master, b"\x1b[B")  # Scene participation.
            if not wait_for_screen_fragments(
                (
                    "Characters / Scene participation".encode("utf-8"),
                    "Heatmap · First".encode("utf-8"),
                ),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("selecting Scene participation did not filter the result pane")
            os.write(master, b"\x1b[D")  # Collapse and return selection to Characters.
            read_for(0.25)
            if "  · Scene participation" in "\n".join(
                terminal_snapshot(output, screen_rows, screen_columns)
            ):
                raise AssertionError("Left did not collapse the expanded Characters branch")
            os.write(master, b"\x1b[C")  # expand and inspect interaction evidence
            read_for(0.2)
            for _ in range(3):  # Coverage, participation, interactions.
                os.write(master, b"j")
                read_for(0.08)
            interaction_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Characters / Interactions",
                    "Shared scene · First",
                )
            )
            if not wait_for_screen_fragments(
                interaction_markers, menu_start, timeout=3.0
            ):
                raise AssertionError(
                    "character interaction report omitted its contributing scene; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            interaction_rows = terminal_snapshot(output, screen_rows, screen_columns)
            if not any(
                "Interaction ·" in row
                and "Mara Vale" in row
                and "Orin Vale" in row
                and "↔" in row
                for row in interaction_rows
            ):
                raise AssertionError(
                    "character interaction report omitted one of its participants; screen: "
                    + repr(interaction_rows)
                )
            os.write(master, b"\x1b[D")  # collapse before opening the Timeline report
            read_for(0.2)
            os.write(master, b"\x1b[C")
            read_for(0.2)
            for _ in range(4):  # Coverage, participation, interactions, timeline.
                os.write(master, b"j")
                read_for(0.08)
            timeline_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Characters / Timeline",
                    "Appearance · Orin Vale · 2/3 scenes",
                    "First: First",
                    "Last: Unassigned",
                    "Longest gap · Orin Vale · 1 scene",
                    "Between: First → Unassigned",
                    "No presence · Absent Character · 0/3",
                )
            )
            if not wait_for_screen_fragments(timeline_markers, menu_start, timeout=4.0):
                raise AssertionError(
                    "character Timeline did not show first/last appearances and internal absence; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            for _ in range(10):
                os.write(master, b"\x1b[6~")  # Scroll through timeline evidence rows.
                read_for(0.06)
            if not wait_for_screen_fragments(
                ("Scene · First".encode("utf-8"), "Scene · Unassigned".encode("utf-8")),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "character absence boundaries did not expose their manuscript scenes; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b[D")  # Return to the Characters parent before Locations.
            read_for(0.2)
            select_analysis_report("Locations", "Location coverage · denominator 3 scenes")
            location_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Locations",
                    "Location coverage · denominator 3 scenes",
                    "Word denominator · 7 scene words",
                    "Harbor · 2/3 scenes (66.7%)",
                    "Unused Location · 0/3 scenes",
                    "No-location scenes · 1/3",
                    "Scene · First",
                    "Scene · Second",
                    "Unassigned scene · Unassigned",
                )
            )
            if not wait_for_screen_fragments(location_markers, menu_start, timeout=3.0):
                raise AssertionError(
                    "location distribution category did not show coverage and denominators; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            collapse_analysis_category("Locations")
            select_analysis_report("Locations", "Location transitions · manuscript order")
            transition_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Locations / Transitions",
                    "Within-scene · 1/3 changes",
                    "Between scenes · 0/2 changes",
                    "Unassigned endpoints · 2 boundaries",
                    "Within · Harbor → Archive · 1",
                    "Scene · Second",
                )
            )
            if not wait_for_screen_fragments(transition_markers, menu_start, timeout=3.0):
                raise AssertionError(
                    "location transition report omitted changes or unknown endpoints; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b[D")  # Collapse and restore category selection.
            read_for(0.2)
            select_analysis_report("Plots and subplots", "Plotline coverage")
            plot_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Plots and subplots",
                    "Plotline coverage",
                    "Main Plot",
                    "Subplot",
                    "Unassigned",
                    "Scene · First",
                    "Scene · Second",
                    "Unassigned scene · Unassigned",
                    "Associated-word totals",
                )
            )
            if not wait_for_screen_fragments(plot_markers, menu_start, timeout=3.0):
                raise AssertionError("plot coverage category did not show overlapping associations")
            collapse_analysis_category("Plots and subplots")
            select_analysis_report(
                "Plots and subplots", "Plotline progression · Chapter Part One · 2 scenes · 6 words"
            )
            progression_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Plots and subplots / Outline progression",
                    "Plotline progression · Chapter Part One · 2 scenes · 6 words",
                    "Plotline progression · associations overlap",
                    "Plotline in Chapter Part One · Main Plot · 2/2 scenes",
                    "Plotline absent from Chapter Part One · Unstarted Plot · 0/2 scenes",
                    "Plotline progression · Section Part Two · 1 scene · 1 word",
                    "Plotline absent from Section Part Two · Main Plot · 0/1 scenes",
                )
            )
            if not wait_for_screen_fragments(progression_markers, menu_start, timeout=3.0):
                visible = "".join("".join(terminal_snapshot(output, screen_rows, screen_columns)).split())
                missing = [
                    marker.decode("utf-8")
                    for marker in progression_markers
                    if marker.decode("utf-8").replace(" ", "") not in visible
                ]
                raise AssertionError(
                    f"outline progression omitted markers {missing!r}; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b[D")  # Collapse before moving to Structure & budgets.
            read_for(0.2)
            select_analysis_report("Structure & budgets", "Hierarchical word budget")
            budget_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Structure & budgets",
                    "Hierarchical word budget",
                    "Book · 7/100 words",
                    "Part One · 6/50 words",
                    "Scene · First · 2/10 words",
                )
            )
            if not wait_for_screen_fragments(budget_markers, menu_start, timeout=3.0):
                raise AssertionError("structure category did not show hierarchical budgets")
            collapse_analysis_category("Structure & budgets")
            select_analysis_report("Structure & budgets", "Mean · 2.3 words")
            scene_length_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Structure & budgets / Scene lengths",
                    "Mean · 2.3 words",
                    "Median · 2.0 words",
                    "Shortest scene · Unassigned · 1 words",
                    "Longest scene · Second · 4 words",
                    "Empty scenes · 0/3",
                )
            )
            if not wait_for_screen_fragments(scene_length_markers, menu_start, timeout=3.0):
                raise AssertionError(
                    "Scene lengths report omitted objective counts; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b[D")  # Collapse the branch and restore parent selection.
            read_for(0.2)
            select_analysis_report("Custom metadata", "Narrative Function")
            custom_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Custom metadata",
                    "Narrative Function",
                    "Opening",
                    "Evidence status",
                    "Verified",
                    "Scene · First",
                )
            )
            if not wait_for_screen_fragments(custom_markers, menu_start, timeout=3.0):
                raise AssertionError(
                    "custom metadata category did not show its report rows; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            collapse_analysis_category("Custom metadata")
            select_analysis_report("Writing activity", "Coverage PASS · Mara coverage")
            coverage_markers = tuple(
                marker.encode("utf-8")
                for marker in (
                    "Writing activity / Writing progress",
                    "Coverage PASS · Mara coverage",
                    "Scene · First",
                    "Scene · Second",
                )
            )
            if not wait_for_screen_fragments(coverage_markers, menu_start, timeout=3.0):
                raise AssertionError(
                    "saved coverage analysis omitted its matched scenes; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
            )
            open_global_menu_category("Analysis")
            select_visible_menu_item("Export Report…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Export Analysis Report", b"CSV"), menu_start, timeout=3.0):
                raise AssertionError("Export Report did not open its format selector")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Analysis CSV exported",), menu_start, timeout=4.0):
                raise AssertionError("Analysis menu did not export the report as CSV")
            exports = pathlib.Path(project) / "exports"
            reports = list(exports.glob("analysis-report-*.csv"))
            if len(reports) != 1:
                raise AssertionError(f"expected one exported Analysis CSV, found {reports!r}")
            with reports[0].open(encoding="utf-8", newline="") as report_file:
                report_rows = list(csv.DictReader(report_file))
            if not any(
                row["Category"] == "Plots and subplots"
                and "Plotline · Main Plot" in row["Result"]
                for row in report_rows
            ):
                raise AssertionError("exported Analysis CSV omitted the plotline coverage result")
            open_global_menu_category("Analysis")
            select_visible_menu_item("Export Report…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Export Analysis Report", b"TSV"), menu_start, timeout=3.0):
                raise AssertionError("Export Report did not expose the TSV format")
            os.write(master, b"\x1b[B")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Analysis TSV exported",), menu_start, timeout=4.0):
                raise AssertionError("Analysis menu did not export the report as TSV")
            tsv_reports = list(exports.glob("analysis-report-*.tsv"))
            if len(tsv_reports) != 1:
                raise AssertionError(f"expected one exported Analysis TSV, found {tsv_reports!r}")
            with tsv_reports[0].open(encoding="utf-8", newline="") as report_file:
                tsv_rows = list(csv.DictReader(report_file, delimiter="\t"))
            if not any(
                row["Category"] == "Writing activity"
                and "Coverage PASS · Mara coverage" in row["Result"]
                for row in tsv_rows
            ):
                raise AssertionError("exported Analysis TSV omitted the saved coverage result")
            for format_name, extension, row_markers, down_count in (
                ("Markdown", "md", (b"## Writing activity", b"Coverage PASS"), 2),
                ("Plain text", "txt", (b"Writing activity", b"Coverage PASS"), 3),
                ("HTML", "html", (b'<html lang="en-GB">', b"<h2>Writing activity</h2>", b"Coverage PASS"), 4),
                ("SVG", "svg", (b'<svg xmlns="http://www.w3.org/2000/svg"', b"Scene status distribution", b"Denominator: 3 manuscript scenes", b"1/3, 33.3%"), 5),
            ):
                open_global_menu_category("Analysis")
                select_visible_menu_item("Export Report…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Export Analysis Report", format_name.encode()), menu_start, timeout=3.0):
                    raise AssertionError(f"Export Report did not expose {format_name}")
                for _ in range(down_count):
                    os.write(master, b"\x1b[B")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((f"Analysis {format_name} exported".encode(),), menu_start, timeout=4.0):
                    raise AssertionError(f"Analysis menu did not export {format_name}")
                output_files = list(exports.glob(f"analysis-report-*.{extension}"))
                if len(output_files) != 1:
                    raise AssertionError(f"expected one Analysis {format_name} file, got {output_files!r}")
                exported = output_files[0].read_bytes()
                if not all(marker in exported for marker in row_markers):
                    raise AssertionError(f"Analysis {format_name} omitted saved coverage content")
            open_global_menu_category("Analysis")
            select_visible_menu_item("Export Report…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Export Analysis Report", b"SVG", b"plotline coverage chart"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("Export Report did not expose the plotline SVG chart")
            for _ in range(6):
                os.write(master, b"\x1b[B")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Analysis SVG plotline coverage exported",), menu_start, timeout=4.0
            ):
                raise AssertionError("Analysis menu did not export the plotline chart")
            plotline_charts = list(exports.glob("analysis-plotline-coverage-*.svg"))
            if len(plotline_charts) != 1:
                raise AssertionError(
                    f"expected one plotline SVG chart, got {plotline_charts!r}"
                )
            plotline_chart = plotline_charts[0].read_bytes()
            if not all(
                marker in plotline_chart
                for marker in (
                    b"Plotline scene coverage",
                    b"Denominator: 3 manuscript scenes",
                    b"Associations overlap",
                    b"Main Plot",
                    b"2/3, 66.7%",
                    b"Subplot",
                )
            ):
                raise AssertionError("plotline SVG omitted overlap-aware coverage data")
            open_global_menu_category("Analysis")
            select_visible_menu_item("Export Report…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Export Analysis Report", b"SVG", b"character coverage chart"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("Export Report did not expose the character SVG chart")
            for _ in range(7):
                os.write(master, b"\x1b[B")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Analysis SVG character coverage exported",), menu_start, timeout=4.0
            ):
                raise AssertionError("Analysis menu did not export the character chart")
            character_charts = list(exports.glob("analysis-character-coverage-*.svg"))
            if len(character_charts) != 1:
                raise AssertionError(
                    f"expected one character SVG chart, got {character_charts!r}"
                )
            character_chart = character_charts[0].read_bytes()
            if not all(
                marker in character_chart
                for marker in (
                    b"Character scene coverage",
                    b"Denominator: 3 manuscript scenes",
                    b"Associations overlap",
                    b"Mara Vale",
                    b"Orin Vale",
                    b"2/3, 66.7%",
                    b"Absent Character",
                    b"0/3, 0.0%",
                )
            ):
                raise AssertionError("character SVG omitted overlapping or absent-character coverage")
            open_global_menu_category("Analysis")
            select_visible_menu_item("Export Report…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Export Analysis Report", b"SVG", b"location coverage chart"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("Export Report did not expose the location SVG chart")
            for _ in range(8):
                os.write(master, b"\x1b[B")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Analysis SVG location coverage exported",), menu_start, timeout=4.0
            ):
                raise AssertionError("Analysis menu did not export the location chart")
            location_charts = list(exports.glob("analysis-location-coverage-*.svg"))
            if len(location_charts) != 1:
                raise AssertionError(
                    f"expected one location SVG chart, got {location_charts!r}"
                )
            location_chart = location_charts[0].read_bytes()
            if not all(
                marker in location_chart
                for marker in (
                    b"Location scene coverage",
                    b"Denominator: 3 manuscript scenes",
                    b"Location assignments can overlap",
                    b"Harbor",
                    b"2/3, 66.7%",
                    b"Archive",
                    b"No location assigned",
                    b"1/3, 33.3%",
                )
            ):
                raise AssertionError("location SVG omitted assigned or unassigned scene coverage")
            open_global_menu_category("Analysis")
            select_visible_menu_item("Export Report…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Export Analysis Report", b"SVG", b"POV distribution chart"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("Export Report did not expose the POV SVG chart")
            for _ in range(9):
                os.write(master, b"\x1b[B")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Analysis SVG POV distribution exported",), menu_start, timeout=4.0
            ):
                raise AssertionError("Analysis menu did not export the POV chart")
            pov_charts = list(exports.glob("analysis-pov-distribution-*.svg"))
            if len(pov_charts) != 1:
                raise AssertionError(f"expected one POV SVG chart, got {pov_charts!r}")
            pov_chart = pov_charts[0].read_bytes()
            if not all(
                marker in pov_chart
                for marker in (
                    b"Point-of-view scene distribution",
                    b"Denominator: 3 manuscript scenes",
                    b"POV assignments can overlap",
                    b"Mara Vale",
                    b"1/3, 33.3%",
                    b"No recorded POV",
                    b"2/3, 66.7%",
                )
            ):
                raise AssertionError("POV SVG omitted assigned or unassigned scene coverage")
            open_global_menu_category("Analysis")
            select_visible_menu_item("Export Report…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Export Analysis Report", b"actual vs planned words chart"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("Export Report did not expose the word-budget SVG chart")
            for _ in range(10):
                os.write(master, b"\x1b[B")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Analysis SVG word budget exported",), menu_start, timeout=4.0
            ):
                raise AssertionError("Analysis menu did not export the word-budget chart")
            budget_charts = list(exports.glob("analysis-word-budget-*.svg"))
            if len(budget_charts) != 1:
                raise AssertionError(
                    f"expected one word-budget SVG chart, got {budget_charts!r}"
                )
            budget_chart = budget_charts[0].read_bytes()
            if not all(
                marker in budget_chart
                for marker in (
                    b"Actual versus planned manuscript words",
                    b"7 / 100",
                    b"Part One",
                    b"6 / 50",
                    b"Scene",
                    b"2 / 10",
                    b"manual",
                )
            ):
                raise AssertionError(
                    "word-budget SVG omitted the Book, container or scene actual/target values"
                )
            select_analysis_report("Characters", "Heatmap · First")
            os.write(master, b"\t")
            if not wait_for_screen_fragments((b"Analysis results focused",), menu_start, timeout=3.0):
                raise AssertionError("Tab did not focus the Analysis results pane")

            def selected_analysis_result():
                for row in terminal_snapshot(output, screen_rows, screen_columns):
                    columns = row.split("││")
                    if len(columns) >= 2 and "▸" in columns[1]:
                        return columns[1].split("│", 1)[0].rsplit("▸", 1)[-1].strip()
                return None

            heatmap_selected = False
            for _ in range(40):
                selected = selected_analysis_result()
                if selected and selected.startswith("Heatmap · First"):
                    heatmap_selected = True
                    break
                os.write(master, b"\x1b[B")
                deadline = time.monotonic() + 1.0
                while time.monotonic() < deadline:
                    read_for(0.03)
                    if selected_analysis_result() != selected:
                        break
            if not heatmap_selected:
                raise AssertionError(
                    "Analysis result navigation did not select the First-scene heatmap row; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Opened First from its Analysis result", b"one two"),
                menu_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "Enter on a unique scene heatmap result did not open its manuscript document; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not request_saved_quit():
                raise AssertionError(
                    "narrative Analysis application did not reach a clean quit; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after plot coverage analysis")
            print("PTY narrative Analysis passed: the author navigates hierarchical report categories and sees status, POV, character, overlapping plot, word-budget and custom-metadata results.")
            return

        if word_budget_workflow:
            set_size(master, 40, 140)
            screen_rows, screen_columns = 40, 140
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            choose_pane_view(1, "Outline")
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("View > Switch View > Outline did not open the Outliner")
            if not move_outline_selection_to_title("Budget Novel"):
                raise AssertionError(
                    "Book root was not selectable in the Outliner; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            def set_visible_target(title, value, confirmation):
                open_global_menu_category("Outline")
                select_visible_menu_item("Set Planned Words…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((title.encode("utf-8"),), timeout=3.0):
                    raise AssertionError(
                        f"planned-word editor did not open for {title!r}; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\x01" + value.encode("ascii") + b"\r")
                if not wait_for_screen_fragments((confirmation.encode("utf-8"),), timeout=3.0):
                    raise AssertionError(
                        f"planned-word target did not save for {title!r}; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )

            set_visible_target("Book word target", "52000", "Book word target set to 52000")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Part One" in row, "down", attempts=6
            ):
                raise AssertionError(
                    "Section was not selectable after setting the Book target; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            set_visible_target("Part One", "52000", "Planned words for ‘Part One’ set to 52000")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Chapter 1" in row, "down", attempts=6
            ):
                raise AssertionError("first Chapter was not selectable for manual allocation")
            set_visible_target("Chapter 1", "8000", "Planned words for ‘Chapter 1’ set to 8000")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Opening" in row, "down", attempts=12
            ):
                raise AssertionError(
                    "nested Scene was not selectable for a manual word-budget override; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            set_visible_target("Opening", "2000", "Scene word target set to 2000")
            request_saved_quit()
            finished_pid, status = 0, 0
            deadline = time.monotonic() + 5.0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after word-budget editing")
            print("PTY word-budget workflow passed: Book, Section, Chapter and nested Scene targets, manual overrides, recursive residual allocation, save and clean exit.")
            return

        if publication_heading_toc:
            set_size(master, 40, 140)
            screen_rows, screen_columns = 40, 140
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            start = open_global_menu_category("Publish")
            select_visible_menu_item("Publication Headings and Contents…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Publication Profiles", "Edit · review".encode()), start, timeout=3.0):
                raise AssertionError("Publish menu did not open the named profile chooser")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(("Edit Publication Profile · review".encode(), b"Section headings: Show"), timeout=3.0):
                raise AssertionError("the publication heading controls did not open")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Section headings: Hide",), timeout=3.0):
                raise AssertionError("the Section heading profile toggle did not save")
            os.write(master, b"\x1b[B" * 3 + b"\r")
            if not wait_for_screen_fragments((b"Contents page: Include",), timeout=3.0):
                raise AssertionError("TOC inclusion could not be enabled independently")
            os.write(master, b"\x1b[B\r")
            if not wait_for_screen_fragments((b"Imported group headings: Hide",), timeout=3.0):
                raise AssertionError("legacy imported group headings could not be hidden")
            os.write(master, b"\x1b[B\r")
            if not wait_for_screen_fragments((b"Front/back matter titles: Hide",), timeout=3.0):
                raise AssertionError("front/back matter titles could not be hidden")
            os.write(master, b"\x1b\x1b")
            if not wait_for_screen_absence(b"Publication Profiles", timeout=3.0):
                raise AssertionError("the profile controls did not close predictably")

            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Part Two" in row, "down", attempts=20
            ):
                raise AssertionError("Part Two was not selectable for item overrides")
            start = open_named_menu("Outline")
            select_visible_menu_item("Heading and Contents for Selected Item…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(("Publication Profiles · Item".encode(), "Edit · review".encode()), start, timeout=3.0):
                raise AssertionError("selected-item publication settings did not open the profile chooser")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(("Edit Item Publication · review".encode(), b"Heading visibility: Inherit profile"), timeout=3.0):
                raise AssertionError("selected-item heading/TOC controls did not open")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Heading visibility: Show",), timeout=3.0):
                raise AssertionError("the item did not override its inherited hidden heading")
            os.write(master, b"\x1b[B\r")
            if not wait_for_screen_fragments((b"Contents entry: Omit",), timeout=3.0):
                raise AssertionError("the item's TOC entry did not toggle independently")
            os.write(master, b"\x1b\x1b")
            if not wait_for_screen_absence(b"Publication Profiles", timeout=3.0):
                raise AssertionError("selected-item publication controls did not close")
            request_saved_quit()
            finished_pid, status = 0, 0
            deadline = time.monotonic() + 5.0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("publication heading/TOC workflow did not exit cleanly")
            print("PTY publication workflow passed: profile and per-item heading visibility and TOC inclusion were changed independently.")
            return

        if structural_custom_metadata:
            set_size(master, 40, 140)
            screen_rows, screen_columns = 40, 140
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()

            def create_and_set_structural_field(title, field_name, value):
                if not move_outline_selection_until_in_pane(
                    1, lambda row: title in row, "down", attempts=16
                ):
                    raise AssertionError(
                        f"could not select structural item {title!r}; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not wait_for_screen_fragments(
                    (b"Custom metadata: none yet",), timeout=2.0
                ):
                    raise AssertionError(
                        f"{title!r} inspector did not expose its custom metadata control; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\t")
                if not wait_for_screen_fragments((b"Selected Outline Item", b"choose"), timeout=2.0):
                    raise AssertionError("Tab did not focus structural metadata fields")
                os.write(master, b"\x1b[B\r")  # Synopsis -> Custom metadata.
                if not wait_for_screen_fragments(
                    (b"Outline Item Custom Metadata", b"Add Custom Field"), timeout=2.0
                ):
                    raise AssertionError(
                        f"{title!r} custom metadata inspector did not open; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\x1b[B\r")  # Add Custom Field.
                if not wait_for_screen_fragments((b"Choose Custom Metadata Type",), timeout=2.0):
                    raise AssertionError("custom metadata type selector did not open")
                os.write(master, b"\r")  # Text.
                if not wait_for_screen_fragments((b"Custom Metadata Applicability",), timeout=2.0):
                    raise AssertionError("custom metadata applicability selector did not open")
                # The selected structural type is prechecked; accept that scope.
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Name the optional custom metadata field",), timeout=2.0):
                    raise AssertionError(
                        "custom metadata name editor did not open; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, field_name.encode("utf-8") + b"\r")
                if not wait_for_screen_fragments(
                    (b"Added optional text field", field_name.encode("utf-8")), timeout=3.0
                ):
                    raise AssertionError(
                        f"custom field {field_name!r} was not created; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                # Detail focus remains on the metadata control; reopen its selector
                # and edit the newly created value through the author-facing panel.
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Outline Item Custom Metadata", field_name.encode("utf-8")), timeout=2.0
                ):
                    raise AssertionError("new structural field was not available for editing")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Edit " + field_name.encode("utf-8"),), timeout=2.0):
                    raise AssertionError("structural custom field value editor did not open")
                os.write(master, value.encode("utf-8") + b"\r")
                if not wait_for_screen_fragments(
                    (field_name.encode("utf-8"), value.encode("utf-8")), timeout=3.0
                ):
                    raise AssertionError(
                        f"{title!r} inspector did not show the saved custom value; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )

            create_and_set_structural_field("Part One", "Section Theme", "Betrayal")
            # Structural owner fields share the project definition lifecycle:
            # rename, recoverably archive, and restore from the same inspector.
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Outline Item Custom Metadata", b"Section Theme"), timeout=2.0):
                raise AssertionError("structural custom field could not be reopened for management")
            os.write(master, b"\x1b[B\x1b[B\r")  # Manage Custom Field Definitions.
            if not wait_for_screen_fragments((b"Select Outline Custom Field", b"Section Theme"), timeout=2.0):
                raise AssertionError("structural custom field definition selector did not open")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Manage Outline Custom Field", b"Rename field"), timeout=2.0):
                raise AssertionError("structural custom field management actions were not available")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Rename Section Theme",), timeout=2.0):
                raise AssertionError("structural custom field rename editor did not open")
            os.write(master, b"Section Focus\r")
            if not wait_for_screen_fragments((b"Renamed custom field to", b"Section Focus"), timeout=3.0):
                raise AssertionError("structural custom field rename was not applied")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Outline Item Custom Metadata", b"Section Focus"), timeout=2.0):
                raise AssertionError("renamed structural field was not visible in its inspector")
            os.write(master, b"\x1b[B\x1b[B\r")  # Manage Custom Field Definitions.
            if not wait_for_screen_fragments((b"Select Outline Custom Field", b"Section Focus"), timeout=2.0):
                raise AssertionError("renamed structural field could not be selected for removal")
            os.write(master, b"\r")
            os.write(master, b"\x1b[B\r")  # Delete field.
            if not wait_for_screen_fragments((b"Delete Custom Field?",), timeout=2.0):
                raise AssertionError("structural custom field deletion confirmation did not open")
            os.write(master, b"\x1b[B\r")
            if not wait_for_screen_fragments((b"Custom field deleted",), timeout=3.0):
                raise AssertionError("structural custom field was not recoverably removed")
            os.write(master, b"\r\x1b[B\x1b[B\x1b[B\r")
            if not wait_for_screen_fragments((b"Restore Deleted Custom Field", b"Section Focus"), timeout=2.0):
                raise AssertionError("structural inspector could not restore a deleted field")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Restored custom field Section Focus",), timeout=3.0):
                raise AssertionError("structural custom field restoration did not complete")
            os.write(master, b"\t")  # Return to the tree before selecting its Chapter.
            create_and_set_structural_field("Chapter One", "Chapter Focus", "Revelation")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("structural metadata workflow did not exit cleanly")
            print("PTY structural custom metadata passed: create and edit Section and Chapter fields through their inspectors.")
            return

        if structural_metadata_filter:
            set_size(master, 40, 140)
            screen_rows, screen_columns = 40, 140
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            open_global_menu_category("View")
            select_visible_menu_item("Save Scene Query…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Save Scene Query", b"Enter chooses what to match"), timeout=2.0):
                raise AssertionError("the scene-query name editor did not open")
            os.write(master, b"Betrayal Descendants\r")
            if not wait_for_screen_fragments((b"Save Scene Query Filter", b"Custom metadata"), timeout=2.0):
                raise AssertionError("the scene-query condition selector did not open")
            for _ in range(5):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Query by Custom Metadata", b"Section Theme", b"Section"), timeout=2.0
            ):
                raise AssertionError(
                    "metadata query did not display its structural owner scope; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Enter text to find in custom field",), timeout=2.0):
                raise AssertionError("the custom metadata query value editor did not open")
            os.write(master, b"Betrayal\r")
            if not wait_for_screen_fragments((b"Save Scene Query Conditions", b"Save query"), timeout=2.0):
                raise AssertionError("the metadata query could not proceed to saving")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Saved scene query", b"Betrayal Descendants"), timeout=3.0):
                raise AssertionError("the structural metadata query was not saved")

            open_named_menu("Outline")
            select_visible_menu_item("Filter Outline by Saved Query…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Filter Outline", b"Betrayal Descendants"), timeout=2.0):
                raise AssertionError("the saved metadata query was unavailable to the Outliner")
            os.write(master, b"\x1b[B\r")
            if not wait_for_screen_fragments(
                (
                    b"4 matching scenes",
                    b"Part One",
                    b"Chapter One",
                    b"Section clue",
                    b"Chapter clue",
                    b"Nested Section",
                    b"Nested Chapter",
                    b"Nested betrayal clue",
                ),
                timeout=3.0,
            ):
                raise AssertionError(
                    "applying Section metadata did not show descendants through nested Scene ancestry; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            filtered_rows = terminal_snapshot(output, screen_rows, screen_columns)
            if any("Part Two" in row or "Nonmatching" in row for row in filtered_rows):
                raise AssertionError("the metadata filter retained unrelated outline branches: " + repr(filtered_rows))
            if not request_saved_quit():
                raise AssertionError("filtered metadata query did not exit cleanly")
            print("PTY structural metadata filter passed: saved Section-owner query reveals matching descendant Scenes only.")
            return

        if book_root_workflow:
            set_size(master, 40, 140)
            screen_rows, screen_columns = 40, 140
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not move_outline_selection_to_title("Book Root Journey"):
                raise AssertionError("the Book root was not selectable in the Outline")
            open_named_menu("Outline")
            select_visible_menu_item("New Scene")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"New Scene directly in the Book",), timeout=3.0):
                raise AssertionError("New Scene did not identify direct Book placement")
            os.write(master, b"Prologue\r")
            if not wait_for_screen_fragments(
                ("Created “Prologue” directly in the Book outline".encode("utf-8"),),
                timeout=3.0,
            ):
                raise AssertionError("the Book-level Scene was not rendered after insertion")
            inserted_scene_rows = sum(
                row.count("Prologue ✓")
                for row in terminal_snapshot(output, screen_rows, screen_columns)
            )
            if inserted_scene_rows != 1:
                raise AssertionError(
                    "a Book-level Scene must render exactly once; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            if not move_outline_selection_until_in_pane(
                1, lambda row: "Chapter One" in row, "up", attempts=20
            ):
                raise AssertionError("Chapter One could not be selected for Book-root movement")
            open_named_menu("Outline")
            select_visible_menu_item("Move To…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Book root",), timeout=3.0):
                raise AssertionError("Move To did not offer Book root as a destination")
            os.write(master, b"\r")  # Book root is the first valid destination.
            if not wait_for_screen_fragments(("Moved “Chapter One” to Book root".encode("utf-8"),), timeout=3.0):
                raise AssertionError(
                    "Chapter One was not moved to the Book root; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            positions = {title: next((i for i, row in enumerate(rows) if title in row[:65]), None)
                         for title in ("Part One", "Prologue", "Chapter One")}
            if any(value is None for value in positions.values()) or not (
                positions["Part One"] < positions["Prologue"] < positions["Chapter One"]
            ):
                raise AssertionError(f"Move To Book root did not append after existing mixed siblings: {rows!r}")

            if not move_outline_selection_until_in_pane(
                1, lambda row: "Book Root Journey" in row, "up", attempts=20
            ):
                raise AssertionError("the Book root could not regain outline selection")
            if not wait_for_screen_fragments((b"Left collapses Book", b"Right expands it")):
                raise AssertionError("the Book inspector did not explain collapse and expansion")
            os.write(master, b"\x1b[D")
            read_for(0.3)
            collapsed = terminal_snapshot(output, screen_rows, screen_columns)
            if any("Chapter Two" in row or "Part One" in row for row in collapsed):
                raise AssertionError("Left did not collapse the Book root: " + repr(collapsed))
            os.write(master, b"\x1b[C")
            if not wait_for_screen_fragments((b"Chapter Two", b"Part One"), timeout=3.0):
                raise AssertionError("Right did not restore the expanded Book outline")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Part One" in row, "down", attempts=12
            ):
                raise AssertionError("the Section/Part could not be selected for collapse")
            if not wait_for_screen_fragments((b"Left collapses", b"Right expands")):
                raise AssertionError("the Section inspector did not explain collapse and expansion")
            os.write(master, b"\x1b[D")
            read_for(0.3)
            collapsed_section = terminal_snapshot(output, screen_rows, screen_columns)
            if any("Chapter Two" in row for row in collapsed_section):
                raise AssertionError("Left did not collapse the Section/Part")
            os.write(master, b"\x1b[C")
            if not wait_for_screen_fragments((b"Chapter Two",), timeout=3.0):
                raise AssertionError("Right did not expand the Section/Part")

            request_saved_quit()
            finished_pid, status = 0, 0
            deadline = time.monotonic() + 5.0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Book hierarchy workflow")
            print("PTY Book-root workflow passed: visible direct insertion, Move To Book, and Book/Section collapse and expansion.")
            return

        if nested_scene_outline:
            set_size(master, 40, 140)
            screen_rows, screen_columns = 40, 140
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            expected = ("Opening", "Subscene", "Nested Section", "Nested Chapter", "Final Scene")
            if not wait_for_screen_fragments(tuple(item.encode("utf-8") for item in expected), timeout=5.0):
                raise AssertionError(
                    "mixed nested Scene hierarchy was not rendered: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Opening" in row, "up", attempts=8
            ):
                raise AssertionError(
                    "the Book-level Scene could not be selected; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            opening_row = next((row for row in rows if "Opening" in row), "")
            if "▾" not in opening_row:
                raise AssertionError(f"Scene container lacks visible expansion state: {opening_row!r}")
            os.write(master, b"\x1b[D")
            read_for(0.3)
            collapsed = terminal_snapshot(output, screen_rows, screen_columns)
            if any(item in "\n".join(collapsed) for item in expected[1:]):
                raise AssertionError(f"collapsing Scene left descendants visible: {collapsed!r}")
            os.write(master, b"\x1b[C")
            if not wait_for_screen_fragments(tuple(item.encode("utf-8") for item in expected), timeout=3.0):
                raise AssertionError("Scene expansion did not restore mixed descendants")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Subscene" in row, "down", attempts=6
            ):
                raise AssertionError("the nested Scene could not be selected for insertion")
            menu_start = open_global_menu_category("Outline")
            if not wait_for_screen_fragments((b"New Scene",), menu_start, timeout=3.0):
                raise AssertionError("Insert menu did not offer New Scene")
            select_visible_menu_item("New Scene")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"enter a title",), timeout=3.0):
                raise AssertionError("New Scene did not open its title prompt")
            os.write(master, b"Inserted subscene")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Inserted subscene",), timeout=3.0):
                raise AssertionError("new nested Scene was not shown after insertion")
            selected_row = next(
                (row for row in terminal_snapshot(output, screen_rows, screen_columns)
                 if row.strip("│║ ").startswith("▸")),
                "",
            )
            if "Inserted subscene" not in selected_row:
                raise AssertionError(
                    "new Scene was created but the focused Outliner did not select it: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            menu_start = open_outline_menu()
            select_visible_menu_item("New Chapter")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), menu_start, timeout=3.0):
                raise AssertionError("New Chapter did not open its title prompt for the selected Scene")
            os.write(master, b"Scene Child Chapter\r")
            if not wait_for_screen_fragments((b"Scene Child Chapter",), timeout=3.0):
                raise AssertionError("New Chapter was not inserted beneath the selected Scene")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Inserted subscene" in row, "up", attempts=8
            ):
                raise AssertionError(
                    "the Scene parent could not be reselected for Section insertion: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            menu_start = open_outline_menu()
            select_visible_menu_item("New Section")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"New section", b"Enter creates"), menu_start, timeout=3.0):
                raise AssertionError("New Section did not open its title prompt for the selected Scene")
            section_start = len(output)
            os.write(master, b"Scene Child Section\r")
            if not wait_for_screen_fragments((b"Scene Child Section",), timeout=3.0):
                raise AssertionError(
                    "New Section was not inserted beneath the selected Scene: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_screen_fragments((b"Created section",), section_start, timeout=3.0):
                raise AssertionError(
                    "New Section title appeared but creation did not complete: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Final Scene" in row, "down", attempts=12
            ):
                raise AssertionError("the cross-parent Scene was not selectable")
            action_start = open_outline_menu()
            select_visible_menu_item("Move To…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"outline item: Book root",), action_start, timeout=3.0):
                raise AssertionError(
                    "Move To did not open the selected Scene destination chooser: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            destination_start = len(output)
            destination_selected = False
            for _ in range(12):
                if wait_for_screen_fragments(
                    (b"Move scene to outline item: Scene: Opening",),
                    destination_start,
                    timeout=0.15,
                ):
                    destination_selected = True
                    break
                os.write(master, b"\x1b[B")
                read_for(0.12)
            if not destination_selected:
                raise AssertionError("Down did not select the Scene parent destination")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Moved scene to Scene: Opening",), timeout=3.0):
                raise AssertionError("the cross-parent Scene move did not complete")
            section_selected = move_outline_selection_to_title("Nested Section", attempts=12)
            section_selected = section_selected or any(
                "Nested Section" in row and row.strip().startswith("║▸")
                for row in terminal_snapshot(output, screen_rows, screen_columns)
            )
            if not section_selected:
                raise AssertionError(
                    "the structural branch could not be selected for Move To: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            action_start = open_outline_menu()
            select_visible_menu_item("Move To…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Move", b"Book root"), action_start, timeout=3.0):
                raise AssertionError("Move To did not open the structural destination chooser")
            structural_destination_start = len(output)
            selected_scene_parent = False
            for _ in range(12):
                if any(
                    "Move branch into “Scene: Inserted subscene”" in row
                    for row in terminal_snapshot(output, screen_rows, screen_columns)
                ):
                    selected_scene_parent = True
                    break
                os.write(master, b"\x1b[B")
                read_for(0.2)
            if not selected_scene_parent:
                raise AssertionError(
                    "Move To did not offer the selected Scene as a structural parent: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if len(output) == structural_destination_start:
                raise AssertionError("structural destination navigation produced no rendered response")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                ("Moved “Nested Section” to Scene: Inserted subscene".encode("utf-8"),),
                timeout=3.0,
            ):
                raise AssertionError("the structural branch move to a Scene did not complete")
            if not request_saved_quit():
                raise AssertionError("nested Scene Outline workflow did not save and quit")
            print("PTY nested Scene Outline passed: mixed hierarchy, collapse/expand, nested insertion, Scene and structural Move To, save, and quit.")
            return

        if compile_diagnostic_navigation:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not move_outline_selection_to_title("First"):
                raise AssertionError("Outline could not select the first diagnostic fixture scene")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"First fix remains visible.",), timeout=5.0):
                raise AssertionError("selected diagnostic fixture scene did not open in the manuscript editor")

            def run_palette_command(command):
                start = len(output)
                os.write(master, b"\x10")
                if not wait_for_screen_fragments((b"Command Palette",), start, timeout=3.0):
                    raise AssertionError("command palette did not open for compile diagnostic navigation")
                os.write(master, command.encode("utf-8") + b"\r")
                if not wait_for_screen_absence(b"Command Palette", timeout=3.0):
                    raise AssertionError(f"command palette did not dispatch {command!r}")

            run_palette_command("reference-diagnostics")
            if not wait_for_screen_fragments((b"Compile Diagnostics", b"TODO"), timeout=3.0):
                raise AssertionError("Compile Diagnostics did not show the first source finding")
            run_palette_command("compile-next")
            if not wait_for_pane_title(1, "Editor", timeout=3.0) or not wait_for_pane_fragments(
                1, ("First fix remains visible.",), timeout=3.0
            ):
                raise AssertionError("Compile Next did not open the first finding in the editor pane")
            run_palette_command("compile-next")
            if not wait_for_pane_fragments(1, ("Second clue remains visible.",), timeout=3.0):
                raise AssertionError("the second Compile Next repeated the first finding after focus changed")
            run_palette_command("compile-previous")
            if not wait_for_pane_fragments(1, ("First fix remains visible.",), timeout=3.0):
                raise AssertionError("Compile Previous did not return to the preceding finding")

            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after compile diagnostics workflow")
            print("PTY Compile diagnostics passed: next/next/previous target the correct manuscript panes after focus changes.")
            return

        if cached_pane_focus:
            set_size(master, 50, 180)
            screen_rows, screen_columns = 50, 180
            read_for(0.5)

            directory = pathlib.Path(environment["WIDE_DEBUG_LOG_DIR"])

            def events():
                paths = list(directory.glob("debug-*.jsonl*"))
                if not paths:
                    return []
                session = max(path.name.split(".", 1)[0] for path in paths)
                records = []
                for path in sorted(path for path in paths if path.name.split(".", 1)[0] == session):
                    text = gzip.open(path, "rt").read() if path.suffix == ".gz" else path.read_text()
                    records.extend(json.loads(line) for line in text.splitlines(keepends=True) if line.endswith("\n"))
                records.sort(key=lambda event: event["sequence"])
                return records

            def state():
                records = events()
                states = [event["after"] for event in records if event["event"] == "state_transition"]
                return states[-1] if states else None

            def palette(command):
                os.write(master, b"\x10")
                if not wait_for_screen_fragments((b"Command Palette",), timeout=3):
                    raise AssertionError("command palette did not open")
                os.write(master, command.encode() + b"\r")
                deadline = time.monotonic() + 3
                while time.monotonic() < deadline:
                    read_for(0.1)
                    if not any("Command Palette" in row for row in terminal_snapshot(output, screen_rows, screen_columns)):
                        return
                raise AssertionError(f"command palette did not dispatch {command}; state={state()}")

            def focus(number):
                before = max((event["sequence"] for event in events()), default=-1)
                os.write(master, b"\x1c" + str(number).encode())
                deadline = time.monotonic() + 3
                while time.monotonic() < deadline:
                    read_for(0.1)
                    current = state()
                    pane = next((pane for pane in (current or {}).get("panes", []) if pane["number"] == number), None)
                    records = events()
                    completed = next(
                        (
                            event for event in reversed(records)
                            if event["sequence"] > before
                            and event["event"] == "dispatch_completed"
                            and event.get("command") == "window.focus-number"
                        ),
                        None,
                    )
                    if pane and current["focus"]["pane_id"] == pane["pane_id"] and completed:
                        operations = [
                            event["operation"] for event in records
                            if event["event"] == "operation_entry"
                            and completed["correlation_id"] < event["sequence"] < completed["sequence"]
                        ]
                        if operations:
                            raise AssertionError(f"pane focus performed synchronous operations: {operations}")
                        return
                raise AssertionError(f"pane {number} did not receive focus; state={state()}")

            def open_scene(index):
                palette("scene.open")
                if not wait_for_screen_fragments((b"Open Scene in Focused Pane",), timeout=3):
                    raise AssertionError("scene chooser did not open")
                os.write(master, b"\x1b[A" * 5 + b"\x1b[B" * index + b"\r")
                current = state()
                pane = next(pane for pane in current["panes"] if pane["pane_id"] == current["focus"]["pane_id"])
                number = pane["number"] if pane["number"] is not None else pane["layout_id"]
                marker = f"CACHED-DOC-{('ONE', 'TWO', 'THREE')[index]}"
                if not wait_for_pane_fragments(number, (marker,), timeout=3):
                    raise AssertionError(f"scene {index + 1} did not open; state={state()}")

            if modes in (["shared-pane-display-create"], ["shared-pane-display-restore"]):
                if modes == ["shared-pane-display-create"]:
                    palette("view.editor")
                    open_scene(0)
                    palette("window.split-side-by-side")
                    focus(2)
                    open_scene(0)
                    focus(2)
                    before = state()
                    for label in ("Show Source", "Show Formatting Marks"):
                        open_global_menu_category("View")
                        select_visible_menu_item(label)
                        os.write(master, b"\r")
                        read_for(0.3)
                    read_for(0.3)
                    after = state()
                    if before["revision"] != after["revision"] or before["buffer_id"] != after["buffer_id"]:
                        raise AssertionError(f"changing display mode rewrote the shared manuscript; before={before}; after={after}")

                    focus(1)
                    for label, first_is_left in (
                        ("Move Pane Later", False),
                        ("Move Pane Earlier", True),
                        ("Move Pane Later", False),
                    ):
                        before = state()
                        open_global_menu_category("View")
                        select_visible_menu_item(label)
                        os.write(master, b"\r")
                        deadline = time.monotonic() + 3
                        while time.monotonic() < deadline:
                            read_for(0.1)
                            rows = terminal_snapshot(output, screen_rows, screen_columns)
                            row1, heading1 = find_pane_heading(1, rows)
                            row2, heading2 = find_pane_heading(2, rows)
                            if row1 == row2 and heading1 and heading2:
                                if (heading1.index("Pane 1 ·") < heading2.index("Pane 2 ·")) == first_is_left:
                                    break
                        else:
                            raise AssertionError(f"{label} did not move the actual pane geometry")
                        focus(1)
                        after = state()
                        if any(before[key] != after[key] for key in ("focus", "buffer_id", "revision", "cursor")):
                            raise AssertionError(f"{label} changed pane identity or document state; before={before}; after={after}")

                def verify_display_modes():
                    if not wait_for_pane_fragments(1, ("CACHED-DOC-ONE",), timeout=3) or not wait_for_pane_fragments(2, ("**CACHED-DOC-ONE**",), timeout=3):
                        raise AssertionError("shared source and formatted panes were not simultaneously visible")
                    first, second = current_pane_text(1), current_pane_text(2)
                    if "**CACHED-DOC-ONE**" in first or "¶" in first or second.count("¶") != 2:
                        raise AssertionError(f"source/formatting-mark mode leaked across panes; first={first!r}; second={second!r}")
                    rows = terminal_snapshot(output, screen_rows, screen_columns)
                    row1, heading1 = find_pane_heading(1, rows)
                    row2, heading2 = find_pane_heading(2, rows)
                    if row1 != row2 or heading1.index("Pane 1 ·") < heading2.index("Pane 2 ·"):
                        raise AssertionError("the explicitly reordered geometry was not retained")

                identities = set()
                for number in (1, 2, 1, 2):
                    focus(number)
                    verify_display_modes()
                    identities.add(state()["buffer_id"])
                if len(identities) != 1:
                    raise AssertionError("the two presentations did not share one document buffer")
                set_size(master, 30, 30)
                screen_rows, screen_columns = 30, 30
                read_for(0.5)
                for number, hidden_number, marker in (
                    (1, 2, "CACHED-DOC-ONE"),
                    (2, 1, "CACHED-DOC-ONE"),
                    (1, 2, "CACHED-DOC-ONE"),
                    (2, 1, "CACHED-DOC-ONE"),
                ):
                    focus(number)
                    if not wait_for_pane_fragments(number, (marker,), timeout=3):
                        raise AssertionError(f"collapsed Pane {number} was not usable; state={state()}; screen={terminal_snapshot(output, screen_rows, screen_columns)}")
                    if number == 2 and "**CACHED-DOC-ONE**" not in "".join(current_pane_text(number).split()):
                        raise AssertionError("the narrow source pane lost its wrapped literal markup")
                    rows = terminal_snapshot(output, screen_rows, screen_columns)
                    if pane_heading(hidden_number, rows) is not None:
                        raise AssertionError(f"a pane below its minimum width was not temporarily hidden; screen={rows}")
                set_size(master, 50, 180)
                screen_rows, screen_columns = 50, 180
                read_for(0.5)
                verify_display_modes()
                if modes == ["shared-pane-display-create"]:
                    os.write(master, b"\x1b[B\x1b[B\x1b[F")
                    deadline = time.monotonic() + 3
                    while time.monotonic() < deadline:
                        read_for(0.1)
                        if state()["cursor"] == [2, len("Second paragraph.")]:
                            break
                    else:
                        raise AssertionError(f"source-view caret did not reach the intended insertion point; state={state()}")
                    os.write(master, b"\x1b[200~ SHARED-VIEW-EDIT\x1b[201~")
                    for number in (1, 2):
                        if not wait_for_pane_fragments(number, ("SHARED-VIEW-EDIT",), timeout=3):
                            raise AssertionError("source-view editing did not update both shared presentations")
                    verify_display_modes()
                else:
                    for number in (1, 2):
                        if not wait_for_pane_fragments(number, ("SHARED-VIEW-EDIT",), timeout=3):
                            raise AssertionError("the shared source edit did not survive Save/reopen")
                os.write(master, b"\x13")
                if not wait_for_screen_fragments((b"Saved at",), timeout=3):
                    raise AssertionError("shared-display project Save did not complete")
                request_saved_quit()
                deadline = time.monotonic() + 5
                while time.monotonic() < deadline:
                    read_for(0.1)
                    finished, status = os.waitpid(child_pid, os.WNOHANG)
                    if finished:
                        return os.waitstatus_to_exitcode(status)
                raise AssertionError("shared-display journey did not exit normally")

            if modes == ["cached-pane-focus-create"]:
                palette("view.editor")
                open_scene(0)
                palette("window.split-side-by-side")
                focus(2)
                open_scene(1)
                palette("window.split-top-bottom")
                focus(3)
                open_scene(2)
                for number, marker in ((1, "CACHED-DOC-ONE"), (2, "CACHED-DOC-TWO"), (3, "CACHED-DOC-THREE")):
                    if not wait_for_pane_fragments(number, (marker,), timeout=3):
                        raise AssertionError(f"document view {number} was not independently established; state={state()}; screen={terminal_snapshot(output, screen_rows, screen_columns)}")
                os.write(master, b"\x13")
                read_for(0.5)
                request_saved_quit()
                deadline = time.monotonic() + 5
                while time.monotonic() < deadline:
                    read_for(0.1)
                    finished, status = os.waitpid(child_pid, os.WNOHANG)
                    if finished:
                        return os.waitstatus_to_exitcode(status)
                raise AssertionError("cached-pane setup did not exit normally")

            if not wait_for_pane_fragments(2, ("CACHED-DOC-TWO",), timeout=3):
                raise AssertionError("restored inactive document was not visible")
            for number in (1, 2, 3):
                if not wait_for_pane_title(number, f"Document {number}", timeout=2):
                    raise AssertionError(
                        f"restored document {number} has another document's heading; "
                        f"screen={terminal_snapshot(output, screen_rows, screen_columns)}"
                    )
            pathlib.Path(os.environ["WIDE_PTY_EXTERNAL_MANUSCRIPT"]).write_text("EXTERNAL-DOC-TWO")
            focus(2)

            deadline = time.monotonic() + 3
            current = None
            while time.monotonic() < deadline:
                read_for(0.1)
                current = state()
                numbered = next((pane for pane in (current or {}).get("panes", []) if pane["number"] == 2), None)
                if numbered and current["focus"]["pane_id"] == numbered["pane_id"]:
                    break
            else:
                raise AssertionError(
                    f"restored pane 2 did not receive the approved prefix focus; state={current}; "
                    f"screen={terminal_snapshot(output, screen_rows, screen_columns)}"
                )
            expected = os.environ["WIDE_PTY_EXTERNAL_DOCUMENT_ID"]
            if current["buffer_id"] != f"scene:{expected}" or current["revision"] is None:
                raise AssertionError("focus did not retain an already-loaded document-owned buffer")
            if not wait_for_pane_fragments(2, ("CACHED-DOC-TWO",), timeout=2):
                raise AssertionError("focus implicitly reloaded the changed manuscript file")
            cursor = current["cursor"]
            revision = current["revision"]
            os.write(master, b"\x1b[C")
            deadline = time.monotonic() + 3
            while time.monotonic() < deadline:
                read_for(0.1)
                current = state()
                if current and current["cursor"] == [cursor[0], cursor[1] + 1]:
                    break
            else:
                raise AssertionError(f"the restored document buffer was not actually navigable; state={current}")
            if current["revision"] != revision or current["buffer_id"] != f"scene:{expected}":
                raise AssertionError("cursor navigation changed the document or its revision")
            panes = current["panes"]
            focus(3)
            peer = state()
            palette("window.maximize")
            if not wait_for_pane_fragments(3, ("CACHED-DOC-THREE",), timeout=3):
                raise AssertionError("maximizing the peer editor lost its document")
            if "**CACHED-DOC-THREE**" in current_pane_text(3):
                raise AssertionError("maximizing the peer editor changed formatted prose to source text")
            palette("window.maximize")
            if not wait_for_pane_fragments(1, ("CACHED-DOC-ONE",), timeout=3) or not wait_for_pane_fragments(3, ("CACHED-DOC-THREE",), timeout=3):
                raise AssertionError("restoring the workspace lost another document view")
            deadline = time.monotonic() + 3
            while time.monotonic() < deadline:
                read_for(0.1)
                current = state()
                if current and current["panes"] == panes and current["revision"] == peer["revision"] and current["buffer_id"] == peer["buffer_id"]:
                    break
            else:
                raise AssertionError("maximizing/restoring changed pane associations or document state")
            focus(2)
            current = state()
            if current["revision"] != revision or current["buffer_id"] != f"scene:{expected}" or current["cursor"] != [cursor[0], cursor[1] + 1]:
                raise AssertionError("returning from the maximized peer changed the first document's view")
            if environment.get("WIDE_PTY_PANE_IDENTITY_STRESS") == "1":
                retained = current["panes"]
                original_ids = {pane["pane_id"] for pane in retained}
                retired_ids = set()
                for round_number in range(2):
                    palette("window.split-side-by-side")
                    focus(4)
                    current = state()
                    identities = [pane["pane_id"] for pane in current["panes"]]
                    new_id = current["focus"]["pane_id"]
                    if len(identities) != 4 or len(set(identities)) != 4 or new_id in original_ids | retired_ids:
                        raise AssertionError(f"a new layout leaf reused a stable pane identity; state={current}")
                    if not current["buffer_id"].startswith("scratch-buffer:"):
                        raise AssertionError("the new pane acquired another pane's manuscript buffer")
                    retired_ids.add(new_id)
                    marker = f"PANE-ID-ROUND-{round_number}"
                    os.write(master, b"\x1b[200~" + marker.encode() + b"\x1b[201~")
                    if not wait_for_pane_fragments(4, (marker,), timeout=3):
                        raise AssertionError("the independently identified scratch pane was not editable")
                    os.write(master, b"\x1cx")
                    deadline = time.monotonic() + 3
                    while time.monotonic() < deadline:
                        read_for(0.1)
                        current = state()
                        if current and current["panes"] == retained:
                            break
                    else:
                        raise AssertionError(f"closing the new pane changed retained views; state={current}")
                    focus(2)
                    current = state()
                    if current["revision"] != revision or current["buffer_id"] != f"scene:{expected}" or current["cursor"] != [cursor[0], cursor[1] + 1]:
                        raise AssertionError("split/close changed the retained manuscript's independent state")
            os.kill(child_pid, signal.SIGTERM)
            os.waitpid(child_pid, 0)
            return

        if scratch_view_identity:
            def palette(command):
                os.write(master, b"\x10")
                if not wait_for_screen_fragments((b"Command Palette",), timeout=3.0):
                    raise AssertionError("command palette did not open")
                os.write(master, command.encode() + b"\r")
                read_for(0.3)

            open_global_menu_category("Buffer")
            select_visible_menu_item("New Scratch Buffer")
            os.write(master, b"\r")
            read_for(0.3)
            marker = b"INDEPENDENT-SCRATCH-HISTORY"
            os.write(master, b"\x1b[200~" + marker + b"\x1b[201~")
            if not wait_for_screen_fragments((marker,), timeout=3.0):
                raise AssertionError("new scratch editing did not render")
            palette("buffer.new-scratch")
            if not wait_for_screen_fragments((marker,), timeout=3.0):
                raise AssertionError(
                    "opening Scratch again created/replaced a buffer instead of reusing the shared document"
                )
            palette("view.editor")
            if not wait_for_screen_fragments((marker,), timeout=3.0):
                raise AssertionError("Show Editor replaced the current scratch buffer")
            os.write(master, b"\x1a")
            read_for(0.3)
            if marker.decode() in "\n".join(terminal_snapshot(output, screen_rows, screen_columns)):
                raise AssertionError("scratch undo history did not survive Show Editor")
            os.write(master, b"\x19")
            if not wait_for_screen_fragments((marker,), timeout=3.0):
                raise AssertionError("scratch redo history did not survive Show Editor")
            palette("buffer.save")
            if not wait_for_screen_fragments((b"Save Buffer As",), timeout=3.0):
                raise AssertionError("scratch first Save did not request a destination")
            os.write(master, b"\x1bp\x15" + isolated_home.encode() + b"\r")
            read_for(0.3)
            os.write(master, b"\x01scratch-view.txt\r")
            destination = pathlib.Path(isolated_home) / "scratch-view.txt"
            deadline = time.monotonic() + 3
            while time.monotonic() < deadline:
                read_for(0.1)
                if destination.is_file() and destination.read_bytes() == marker:
                    break
            else:
                raise AssertionError("scratch contents were not saved to the chosen file")
            palette("view.editor")
            os.write(master, b"\x1a")
            read_for(0.3)
            palette("buffer.save")
            deadline = time.monotonic() + 3
            while time.monotonic() < deadline:
                read_for(0.1)
                if destination.read_bytes() == b"":
                    break
            else:
                raise AssertionError("named buffer identity/history changed on Show Editor")
            os.write(master, b"\x19")
            read_for(0.3)
            palette("buffer.save")
            deadline = time.monotonic() + 3
            while time.monotonic() < deadline:
                read_for(0.1)
                if destination.read_bytes() == marker:
                    break
            else:
                raise AssertionError("named-buffer redo was not persisted")
            request_saved_quit()
            deadline = time.monotonic() + 5
            while time.monotonic() < deadline:
                read_for(0.1)
                finished, status = os.waitpid(child_pid, os.WNOHANG)
                if finished:
                    return os.waitstatus_to_exitcode(status)
            raise AssertionError("scratch view regression did not exit normally")

        if manuscript_crash_recovery:
            set_size(master, 40, 140)
            screen_rows, screen_columns = 40, 140
            read_for(0.2)
            if modes == ["manuscript-crash"]:
                for command in ("view.editor", "scene.open"):
                    start = len(output)
                    os.write(master, b"\x10")
                    if not wait_for_screen_fragments((b"Command Palette",), start, timeout=5.0):
                        raise AssertionError("command palette did not open")
                    os.write(master, command.encode() + b"\r")
                    read_for(0.3)
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Original passage.",), timeout=5.0):
                    raise AssertionError("scene did not open before the recovery drill")
                pathlib.Path(os.environ["WIDE_PTY_EXTERNAL_MANUSCRIPT"]).write_text(
                    "External passage.", encoding="utf-8"
                )
                os.write(master, b"\x1b[1;5HUNSAVED-RECOVERY ")
                if not wait_for_screen_fragments((b"Autosave failed",), timeout=10.0):
                    raise AssertionError("external manuscript conflict did not fail autosave")
                session = pathlib.Path(project) / ".writers-ide" / "session.json"
                deadline = time.monotonic() + 10
                while time.monotonic() < deadline:
                    read_for(0.1)
                    if session.exists() and b"UNSAVED-RECOVERY" in session.read_bytes():
                        break
                else:
                    raise AssertionError("dirty manuscript did not reach a session checkpoint")
                os.kill(child_pid, signal.SIGKILL)
                os.waitpid(child_pid, 0)
                return

            if not wait_for_screen_fragments((b"Recovered copies:",), timeout=5.0):
                raise AssertionError("reopening did not show recovery guidance")
            open_global_menu_category("Buffer")
            select_visible_menu_item("Switch Buffer…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Buffers >",), timeout=3.0):
                raise AssertionError("Buffer > Switch Buffer did not open")
            os.write(master, b"Recovered manuscript: Arrival\r")
            if not wait_for_screen_fragments((b"UNSAVED-RECOVERY Original passage.",), timeout=5.0):
                raise AssertionError("recovered manuscript copy was not available through Buffer")
            os.kill(child_pid, signal.SIGTERM)
            os.waitpid(child_pid, 0)
            return

        if project_save_recovery or scratch_exit_discard or scratch_exit_save:
            set_size(master, 40, 140)
            screen_rows, screen_columns = 40, 140
            read_for(0.2)

            def save_failure_evidence():
                started = time.monotonic()
                screen = terminal_snapshot(output, screen_rows, screen_columns)
                replay_seconds = time.monotonic() - started
                records = []
                for path in pathlib.Path(environment["WIDE_DEBUG_LOG_DIR"]).glob("debug-*.jsonl*"):
                    text = gzip.open(path, "rt").read() if path.suffix == ".gz" else path.read_text()
                    records.extend(json.loads(line) for line in text.splitlines(keepends=True) if line.endswith("\n"))
                records = [
                    record for record in records
                    if record["event"] in ("state_transition", "command_dispatched", "dispatch_completed", "operation_entry", "operation_completed", "runtime_statistics")
                ]
                return f"bytes={len(output)}, replay_seconds={replay_seconds}, screen={screen}; diagnostics={records[-30:]}"

            def palette(command):
                read_for(0.2)
                start = len(output)
                os.write(master, b"\x10")
                if not wait_for_screen_fragments((b"Command Palette",), start, timeout=3.0):
                    raise AssertionError("the production command palette did not open")
                os.write(master, command.encode() + b"\r")
                deadline = time.monotonic() + 3
                while time.monotonic() < deadline:
                    read_for(0.1)
                    if not any("Command Palette" in row for row in terminal_snapshot(output, screen_rows, screen_columns)):
                        return
                raise AssertionError(f"the production command palette did not dispatch {command}; {save_failure_evidence()}")

            def switch_buffer(title):
                open_global_menu_category("Buffer")
                select_visible_menu_item("Switch Buffer…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Buffers >",), timeout=3.0):
                    raise AssertionError("Buffer > Switch Buffer did not open")
                os.write(master, title.encode() + b"\r")
                read_for(0.2)

            def choose_filename(name, directory=isolated_home):
                os.write(master, b"\x1bp\x15" + directory.encode() + b"\r")
                if not wait_for_screen_fragments((f"Showing {directory}".encode(),), timeout=15.0):
                    raise AssertionError("file browser did not open the requested directory")
                os.write(master, b"\x01" + name.encode())
                if not wait_for_screen_fragments((f"Name: {name}".encode(),), timeout=15.0):
                    raise AssertionError("file browser did not finish receiving the filename")
                os.write(master, b"\r")
                read_for(0.5)

            if scratch_exit_discard or scratch_exit_save:
                palette("buffer.new-scratch")
                os.write(master, b"UNSAVED-SCRATCH-EXIT")
                if not wait_for_screen_fragments((b"UNSAVED-SCRATCH-EXIT",), timeout=3.0):
                    raise AssertionError("scratch text was not visible before Quit")
                os.write(master, b"\x11")
                if not wait_for_screen_fragments((b"Quit Without Saving",), timeout=3.0):
                    raise AssertionError("Quit did not present the project Save/Discard/Cancel choices")
                os.write(master, b"d")
                if not wait_for_screen_fragments((b"Save Scratch", b"Discard Scratch", b"Cancel"), timeout=3.0):
                    raise AssertionError("project discard did not ask how to resolve the modified Scratch buffer")
                if scratch_exit_save:
                    os.write(master, b"s")
                    if not wait_for_screen_fragments((b"Save Buffer As",), timeout=3.0):
                        raise AssertionError("Save Scratch did not open the normal Save Buffer As dialogue")
                    choose_filename("saved-scratch.txt")
                    deadline = time.monotonic() + 6.0
                    status = None
                    while time.monotonic() < deadline:
                        waited, result = os.waitpid(child_pid, os.WNOHANG)
                        if waited == child_pid:
                            status = result
                            break
                        read_for(0.1)
                    if status is None or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                        raise AssertionError(f"saving Scratch did not complete the pending Quit: {status}")
                    if open(os.path.join(isolated_home, "saved-scratch.txt"), encoding="utf-8").read() != "UNSAVED-SCRATCH-EXIT":
                        raise AssertionError("Save Scratch did not persist the exact buffer text outside the project")
                    return
                if not wait_for_screen_fragments((b"UNSAVED-SCRATCH-EXIT",), timeout=2.0):
                    raise AssertionError("Scratch text disappeared before the explicit discard decision")
                os.write(master, b"\x1b")
                if not wait_for_screen_fragments((b"UNSAVED-SCRATCH-EXIT",), timeout=3.0):
                    raise AssertionError("cancelling Scratch resolution did not preserve its exact text")
                os.write(master, b"\x11")
                if not wait_for_screen_fragments((b"Quit Without Saving",), timeout=3.0):
                    raise AssertionError("the second Quit request did not show the project choices")
                os.write(master, b"d")
                if not wait_for_screen_fragments((b"Save Scratch", b"Discard Scratch"), timeout=3.0):
                    raise AssertionError("the second project discard did not request explicit Scratch resolution")
                os.write(master, b"d")
                deadline = time.monotonic() + 6.0
                status = None
                while time.monotonic() < deadline:
                    waited, result = os.waitpid(child_pid, os.WNOHANG)
                    if waited == child_pid:
                        status = result
                        break
                    read_for(0.1)
                if status is None:
                    raise AssertionError("explicit Scratch discard did not permit Quit")
                if not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError(f"application exited abnormally after explicit Scratch discard: {status}")
                return
            elif modes == ["project-save-recovery"]:
                palette("view.editor")
                palette("scene.open")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Original project passage.",), timeout=3.0):
                    raise AssertionError("the project manuscript did not open")
                os.write(master, b"\x1b[1;5HPROJECT-SAVE ")
                palette("buffer.new-scratch")
                os.write(master, b"SCRATCH-RECOVERY")
                if not wait_for_screen_fragments((b"SCRATCH-RECOVERY",), timeout=3.0):
                    raise AssertionError(f"scratch input did not finish before Save Project; {save_failure_evidence()}")
                os.write(master, b"\x13")
                if not wait_for_screen_fragments((b"Saved at",), timeout=3.0):
                    raise AssertionError(f"Save Project from a dirty scratch buffer failed; {save_failure_evidence()}")
                if any("Save Buffer As" in row for row in terminal_snapshot(output, screen_rows, screen_columns)):
                    raise AssertionError("project Save incorrectly requested a scratch filename")
                switch_buffer("Arrival")
                os.write(master, b"\x1b[1;5HDISCARD-ME ")
                manuscript = os.environ["WIDE_PTY_EXTERNAL_MANUSCRIPT"]
                deadline = time.monotonic() + 8.0
                while time.monotonic() < deadline:
                    if "DISCARD-ME" in open(manuscript, encoding="utf-8").read():
                        break
                    read_for(0.1)
                else:
                    raise AssertionError("automatic recovery never persisted the working manuscript")
                palette("chapter Working heading")
                os.write(master, b"\x11")
                if not wait_for_screen_fragments((b"Quit Without Saving",), timeout=3.0):
                    raise AssertionError("working changes did not offer Save/Discard/Cancel")
                os.write(master, b"\x1b")
                if "DISCARD-ME" not in open(manuscript, encoding="utf-8").read():
                    raise AssertionError("Cancel changed the working manuscript")
                os.write(master, b"\x11")
                if not wait_for_screen_fragments((b"Quit Without Saving",), timeout=3.0):
                    raise AssertionError("the second quit request did not offer Discard")
                os.write(master, b"d")
                if not wait_for_screen_fragments((b"Save Scratch", b"Keep Scratch", b"Discard Scratch"), timeout=3.0):
                    raise AssertionError("Discard Project did not offer separate Scratch Save/Keep/Discard choices")
                os.write(master, b"k")
            else:
                switch_buffer("Arrival")
                if not wait_for_screen_fragments((b"PROJECT-SAVE Original project passage.",), timeout=3.0):
                    raise AssertionError("reopening did not restore the explicit project baseline")
                if any("DISCARD-ME" in row for row in terminal_snapshot(output, screen_rows, screen_columns)):
                    raise AssertionError("discarded recovery text returned after reopening")
                switch_buffer("Scratch")
                if not wait_for_screen_fragments((b"SCRATCH-RECOVERY",), timeout=3.0):
                    raise AssertionError("project Discard lost the independent scratch recovery buffer")
                palette("buffer.save")
                if not wait_for_screen_fragments((b"Save Buffer As",), timeout=3.0):
                    raise AssertionError("first scratch Save did not request a destination")
                os.write(master, b"\x1b")
                if not wait_for_screen_absence(b"Save Buffer As", timeout=3.0):
                    raise AssertionError("cancelling first Save did not return to the scratch editor")
                os.write(master, b"X")
                palette("buffer.save")
                if not wait_for_screen_fragments((b"Save Buffer As",), timeout=3.0):
                    raise AssertionError("cancelled first Save assigned a destination")
                choose_filename("unsafe-scratch.txt", project)
                if not wait_for_screen_fragments((b"outside the project",), timeout=3.0):
                    raise AssertionError(
                        "scratch Save did not reject a project-local destination; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if os.path.exists(os.path.join(project, "unsafe-scratch.txt")):
                    raise AssertionError("scratch Save created a project-local file")
                choose_filename("occupied.txt")
                if not wait_for_screen_fragments((b"File exists",), timeout=3.0):
                    raise AssertionError("first scratch Save did not reject an existing file; screen: " + repr(terminal_snapshot(output, screen_rows, screen_columns)))
                if open(os.path.join(isolated_home, "occupied.txt"), encoding="utf-8").read() != "External file.":
                    raise AssertionError("first Save overwrote the existing destination")
                os.write(master, b"\x1b")
                palette("buffer.save")
                choose_filename("uat-scratch.txt")
                destination = os.path.join(isolated_home, "uat-scratch.txt")
                if not wait_for_screen_fragments((b"Buffer saved",), timeout=3.0):
                    raise AssertionError("scratch Save did not create a named buffer")
                if open(destination, encoding="utf-8").read() != "XSCRATCH-RECOVERY":
                    raise AssertionError("first Save lost the scratch contents: " + repr(open(destination, encoding="utf-8").read()))
                os.write(master, b"\x1a")
                palette("buffer.save")
                deadline = time.monotonic() + 3.0
                while time.monotonic() < deadline:
                    if open(destination, encoding="utf-8").read() == "SCRATCH-RECOVERY":
                        break
                    read_for(0.1)
                else:
                    raise AssertionError("first Save lost undo history or subsequent Save lost its destination: " + repr(open(destination, encoding="utf-8").read()))
                request_saved_quit()
            deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the persistence/recovery author journey did not exit cleanly")
            print("PTY project persistence/recovery journey passed.")
            return

        if seed_session:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError("session seed did not open the manuscript editor")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("session seed did not exit cleanly")
            return

        if prefix_startup:
            # Wait only until RawModeGuard has changed the PTY's line
            # discipline, then queue 0x1C before waiting for the application
            # screen. This exercises project-open startup without racing the
            # process's exec-to-main interval, when terminal input still
            # belongs to the parent shell.
            raw_deadline = time.monotonic() + 3.0
            raw_enabled = False
            while time.monotonic() < raw_deadline:
                if not termios.tcgetattr(master)[3] & termios.ISIG:
                    raw_enabled = True
                    break
                read_for(0.01)
            if not raw_enabled:
                raise AssertionError("application did not enter raw mode during startup")
            os.write(master, b"\x1c")
        read_for(1.0)
        if locked_project:
            if not wait_for_fragments(
                (b"could not open the project", b"another WIDE session"),
                timeout=3.0,
            ):
                raise AssertionError(
                    "project writer conflict did not provide plain recovery guidance: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1600:]))
                )
            if b"Storage(Invalid" in output:
                raise AssertionError("project writer conflict leaked Rust debug error syntax")
            finished_pid = 0
            status = 0
            deadline = time.monotonic() + 3.0
            while finished_pid == 0 and time.monotonic() < deadline:
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid == 0:
                    read_for(0.05)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 1:
                raise AssertionError("failed project open did not exit cleanly with a failure status")
            print("PTY project-lock workflow passed: plain-language conflict and recovery route.")
            return
        if prefix_startup:
            if not wait_for_screen_fragments((b"Pane prefix",), timeout=5.0):
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid == child_pid and os.WIFSIGNALED(status):
                    raise AssertionError("startup Ctrl+Backslash terminated the process with a signal")
                raise AssertionError(
                    "startup byte 0x1C was not queued as the window prefix; current screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"Window command cancelled",), timeout=3.0):
                raise AssertionError("startup prefix did not accept Escape cancellation")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after the startup prefix check")
            print("PTY startup-prefix workflow passed: early ASCII 0x1C queued safely, prefix cancelled, and terminal restored.")
            return
        if input_diagnostic:
            if not wait_for_fragments((b"DEBUG ACTIVE",), timeout=3.0):
                raise AssertionError("compatibility alias did not activate the shell diagnostics")
            read_for(1.0)
            os.write(master, b"\x1b")
            read_for(0.3)

            def received(code):
                for path in pathlib.Path(isolated_home).glob("diagnostics/*.jsonl"):
                    for line in path.read_text().splitlines(keepends=True):
                        if line.endswith("\n"):
                            event = json.loads(line)
                            if event.get("event") == "key_received" and event["decoded"]["code"] == code:
                                return True
                return False

            def wait_received(code):
                deadline = time.monotonic() + 3
                while time.monotonic() < deadline:
                    read_for(0.1)
                    if received(code):
                        return
                raise AssertionError(f"diagnostics did not record decoded {code}")

            os.write(master, b"\x1c")
            wait_received("Char('4')")
            os.write(master, b"\t")
            wait_received("Tab")
            os.write(master, b"\x1c1")
            wait_received("Char('1')")
            os.write(master, b"\x11")
            read_for(0.5)
            print("PTY diagnostic alias passed: exact 0x1C, Tab and digit events recorded by the production event loop.")
            return
        if latency_probe:
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError(
                    "latency fixture did not open in the manuscript editor: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_screen_fragments((b"PERFBASELINE",), timeout=3.0):
                raise AssertionError("synthetic performance prose was not rendered")

            os.write(master, b"\x1b[H")
            read_for(0.05)

            def wait_for_output_fragment(start, marker, timeout=1.0):
                deadline = time.monotonic() + timeout
                while time.monotonic() < deadline:
                    if marker in ANSI_CONTROL.sub(b"", output[start:]):
                        return True
                    read_for(min(0.002, max(0, deadline - time.monotonic())))
                return marker in ANSI_CONTROL.sub(b"", output[start:])

            edit_latencies_us = []
            for _ in range(60):
                start = len(output)
                started = time.perf_counter_ns()
                os.write(master, b"X")
                if not wait_for_output_fragment(start, b"XPERFBASELINE"):
                    raise AssertionError(
                        "inserted marker did not reach the PTY within one second"
                    )
                edit_latencies_us.append((time.perf_counter_ns() - started) // 1000)

                start = len(output)
                os.write(master, b"\x7f")
                if not wait_for_output_fragment(start, b"PERFBASELINE"):
                    raise AssertionError(
                        "backspace did not restore the synthetic line within one second"
                    )

            start = len(output)
            os.write(master, b"X")
            if not wait_for_output_fragment(start, b"XPERFBASELINE"):
                raise AssertionError("final dirty marker did not reach the PTY")

            read_for(0.8)
            if not wait_for_screen_fragments((b"Autosaved",), timeout=2.0):
                raise AssertionError("the autosave probe did not complete during the latency run")

            navigation_inputs = 60
            for _ in range(navigation_inputs):
                os.write(master, b"\x1b[C")
                read_for(0.002)

            # Let the production event loop drain the queued arrows before the
            # quit command; otherwise the measurement harness can enqueue Ctrl+Q
            # behind still-pending input and mistake that for a runtime hang.
            read_for(0.5)
            if not request_saved_quit():
                raise AssertionError(
                    "latency fixture did not expose the normal Save and Quit action; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            quit_deadline = time.monotonic() + 10.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.02)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if (
                finished_pid != child_pid
                or not os.WIFEXITED(status)
                or os.WEXITSTATUS(status) != 0
            ):
                raise AssertionError(
                    "latency fixture did not exit cleanly; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            def distribution(values):
                ordered = sorted(values)
                if not ordered:
                    return {"count": 0, "p50_us": None, "p95_us": None, "max_us": None}
                return {
                    "count": len(ordered),
                    "p50_us": statistics.median(ordered),
                    "p95_us": ordered[math.ceil(0.95 * len(ordered)) - 1],
                    "max_us": ordered[-1],
                }

            with open(render_trace, encoding="utf-8") as trace_file:
                render_trace_data = json.load(trace_file)
            render_samples = render_trace_data["samples"]
            persistence_samples = render_trace_data.get("persistence", [])
            navigation_samples = [
                sample["input_to_render_us"]
                for sample in render_samples
                if "code: Right" in sample["event"]
            ]
            if len(navigation_samples) < navigation_inputs:
                raise AssertionError(
                    f"render trace captured only {len(navigation_samples)} Right events"
                )
            print(
                json.dumps(
                    {
                        "project": "synthetic single-scene manuscript",
                        "text_bytes": int(
                            os.environ.get("WIDE_PTY_LATENCY_TEXT_BYTES", "0")
                        ),
                        "editing_input_to_visible_output": distribution(edit_latencies_us),
                        "navigation_event_to_render": distribution(navigation_samples),
                        "navigation_handler": distribution(
                            [
                                sample["handler_us"]
                                for sample in render_samples
                                if "code: Right" in sample["event"]
                            ]
                        ),
                        "navigation_draw": distribution(
                            [
                                sample["draw_us"]
                                for sample in render_samples
                                if "code: Right" in sample["event"]
                            ]
                        ),
                        "persistence": persistence_samples,
                    },
                    sort_keys=True,
                )
            )
            return
        if startup_chooser_restored:
            if not wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=3.0):
                raise AssertionError(
                    "the startup chooser was skipped while explicitly opening a restored project; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b")
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("Esc did not leave the startup chooser and reveal the restored project")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after restored-project tutorial verification")
            print("PTY startup chooser passed with an explicit restored project and persistent opt-out support.")
            return
        if editor_scenes_pane_focus:
            read_for(0.25)
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.2):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=0.25):
                show_outline_tree_presentation()
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0):
                    raise AssertionError("the test manuscript did not open in the editor")

            # This is the exact legacy screen reported in UAT 58. Ctrl+G used
            # to reveal a standalone, unregistered `Scenes` List beside the
            # editor. It must now create ordinary panes with stable numbers.
            os.write(master, b"\x07")  # Ctrl+G: leave editor focus mode.
            if not wait_for_pane_title(1, "Editor", timeout=3.0):
                raise AssertionError("the manuscript editor did not remain visible")
            if not wait_for_pane_title(2, "Outline", timeout=3.0):
                raise AssertionError(
                    "the former Scenes sidebar was not registered as Pane 2 · Outline; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            if any(row.strip() == "Scenes" for row in rows):
                raise AssertionError("an unnumbered legacy Scenes pane is still being rendered")

            # Cycle by the only approved default keyboard binding and require
            # the actual Outline workspace to own focus, not just a changed
            # title or a generic registered pane.
            os.write(master, b"\x1c")
            read_for(0.1)
            os.write(master, b"\t")
            if not wait_for_focused_pane(2, ("Outline",), timeout=3.0):
                raise AssertionError(
                    "Ctrl+Backslash then Tab did not focus the former Scenes pane; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(1, ("Editor",), timeout=3.0):
                raise AssertionError("direct focus did not restore the manuscript editor pane")

            # Click inside the outline's visible row area. Mouse focus must
            # transfer through PaneLayout without changing or removing either
            # pane's content or its identity.
            os.write(master, b"\x1b[<0;5;5M")
            if not wait_for_focused_pane(2, ("Outline",), timeout=3.0):
                raise AssertionError(
                    "clicking the former Scenes pane did not transfer focus; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b[<0;50;5M")
            if not wait_for_focused_pane(1, ("Editor",), timeout=3.0):
                raise AssertionError("clicking the manuscript pane did not restore its focus")

            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after the registered Outline focus workflow")
            print("PTY editor-sidebar workflow passed: the old Scenes List is a numbered Outline pane and both approved keyboard and mouse focus work.")
            return
        if external_in_pane_one:
            set_size(master, 34, 140)
            screen_rows, screen_columns = 34, 140
            read_for(0.25)
            if not wait_for_screen_fragments((b"Editor", b"Original manuscript passage."), timeout=3.0):
                raise AssertionError("the manuscript must open before testing an external buffer in Pane 1")

            os.write(master, b"\x1cV")  # Split side-by-side; pane 1 remains focused.
            if not wait_for_screen_fragments((b"Pane 1", b"Pane 2", b"Scratch buffer"), timeout=3.0):
                raise AssertionError("the second pane did not open before the external-file test")
            open_global_menu_category("File")
            select_visible_menu_item("Open Text File…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Text File", b"Folder contents"), timeout=3.0):
                raise AssertionError("File > Open Text File did not open the file browser")
            os.write(master, b"\t")
            read_for(0.25)
            for _ in range(4):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            browser_screen = terminal_snapshot(output, screen_rows, screen_columns)
            if not any("reference.org" in row and "▸" in row for row in browser_screen):
                raise AssertionError("the synthetic reference file was not available in the browser")
            os.write(master, b"\r\r")
            if not wait_for_screen_fragments((b"Pane 1", b"External", b"Copied from the external"), timeout=4.0):
                raise AssertionError(
                    "opening a reference in focused Pane 1 did not produce a read-only external view; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            left_region = "\n".join(row[: screen_columns // 2] for row in rows)
            right_region = "\n".join(row[screen_columns // 2 :] for row in rows)
            if "Pane 2 · Scratch buffer" not in right_region:
                raise AssertionError(
                    "reusing Pane 1 replaced or lost the independent Pane 2; screen: "
                    + repr(rows)
                )
            if "Copied from the external reference" not in left_region:
                raise AssertionError("Pane 1 did not render the external reference text")

            os.write(master, b"\x1c2")
            if not wait_for_pane_title(2, "Scratch buffer", timeout=3.0):
                raise AssertionError("the independent scratch pane could not receive focus")
            os.write(master, b"\xc2\xa7")
            if not wait_for_pane_fragments(2, ("§",), timeout=3.0):
                raise AssertionError("the independent scratch pane was not editable")
            os.write(master, b"\x1a")
            if not wait_for_screen_absence(b"\xc2\xa7", timeout=3.0):
                raise AssertionError("scratch undo did not remove the isolated test edit")

            # A non-empty scratch buffer must remain document-owned when the
            # focused pane opens an external file. The target is already
            # displayed in pane 1; pane 2 must still switch in place and share
            # the same external buffer rather than stealing focus or splitting.
            os.write(master, b"RETAINED-SCRATCH")
            if not wait_for_pane_fragments(2, ("RETAINED-SCRATCH",), timeout=3.0):
                raise AssertionError("the scratch buffer could not retain unsaved text")
            open_global_menu_category("File")
            select_visible_menu_item("Open Text File…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Text File", b"Folder contents"), timeout=3.0):
                raise AssertionError("the focused scratch pane could not open the text-file browser")
            os.write(master, b"\t")
            read_for(0.25)
            for _ in range(4):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            if not any(
                "reference.org" in row and "▸" in row
                for row in terminal_snapshot(output, screen_rows, screen_columns)
            ):
                raise AssertionError("the existing external buffer was not selectable from pane 2")
            os.write(master, b"\r\r")
            if not wait_for_pane_title(2, "reference.org", timeout=4.0):
                raise AssertionError("opening an already-loaded file did not switch focused pane 2")
            if any("Pane 3" in row for row in terminal_snapshot(output, screen_rows, screen_columns)):
                raise AssertionError("opening the file in pane 2 created an unnecessary pane")

            buffer_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Switch Buffer…")
            os.write(master, b"\rScratch\r")
            if not wait_for_pane_fragments(2, ("RETAINED-SCRATCH",), timeout=3.0):
                raise AssertionError("switching back did not restore the exact unsaved scratch buffer")
            buffer_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Switch Buffer…")
            os.write(master, b"\rreference.org\r")
            if not wait_for_pane_title(2, "reference.org", timeout=3.0):
                raise AssertionError("the shared external buffer could not be reopened in pane 2")

            os.write(master, b"\x1c1")
            if not wait_for_pane_fragments(1, ("Copied from the external reference.",), timeout=3.0):
                raise AssertionError("editing the scratch pane changed the external reference association")
            os.write(master, b"\x01\x03")  # Ctrl+A then Ctrl+C.
            if not wait_for_screen_fragments((b"Copied",), timeout=2.0):
                raise AssertionError("Ctrl+C did not copy selected text from external Pane 1")
            os.write(master, b"x")
            if not wait_for_screen_fragments((b"read-only",), timeout=2.0):
                raise AssertionError("typing into external Pane 1 was not rejected as read-only")
            if open(os.path.join(isolated_home, "reference.org"), encoding="utf-8").read() != "#+TITLE: Reference notes\n\nCopied from the external reference.\n":
                raise AssertionError("opening the external reference modified its source file")

            os.write(master, b"\x11")
            if not wait_for_screen_fragments((b"Keep Work (k)",), timeout=5.0):
                raise AssertionError("quit did not offer recovery for the detached scratch buffer")
            os.write(master, b"k")
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError(
                    "Pane 1 external-reference workflow did not exit cleanly; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            session_path = os.path.join(project, ".writers-ide", "session.json")
            with open(session_path, encoding="utf-8") as session_file:
                if "RETAINED-SCRATCH" not in session_file.read():
                    raise AssertionError("Keep Work did not checkpoint the detached scratch buffer")
            print("PTY Pane 1 reference workflow passed: external text stays read-only and copies through the shared clipboard.")
            return

        if prefix_release_create or prefix_release_restore:
            set_size(master, 50, 180)
            screen_rows, screen_columns = 50, 180
            read_for(0.35)
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.2):
                os.write(master, b"\x1b")

            def expect_focus(number, markers):
                deadline = time.monotonic() + 5.0
                while time.monotonic() < deadline:
                    rows = terminal_snapshot(output, screen_rows, screen_columns)
                    region = current_pane_text(number) or ""
                    if pane_is_focused(number, rows) and all(
                        marker in region for marker in markers
                    ):
                        return
                    read_for(0.1)
                raise AssertionError(
                    f"pane {number} did not receive focus with {markers!r}; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            def expect_associations():
                for number, markers in (
                    (1, ("RELEASE-MANUSCRIPT",)),
                    (2, ("RELEASE-SCRATCH",)),
                    (3, ("Arrival",)),
                ):
                    if not wait_for_pane_fragments(number, markers, timeout=3.0):
                        raise AssertionError(
                            f"pane {number} lost its assigned content {markers!r}; screen: "
                            + repr(terminal_snapshot(output, screen_rows, screen_columns))
                        )

            if prefix_release_create:
                if not wait_for_screen_fragments((b"RELEASE-MANUSCRIPT",), timeout=5.0):
                    raise AssertionError("release fixture manuscript did not open")
                os.write(master, b"\x1cV")
                if not wait_for_pane_title(2, "Scratch buffer", timeout=4.0):
                    raise AssertionError("first split did not create scratch pane")
                os.write(master, b"\x1c\t")
                expect_focus(2, ())
                os.write(master, b"RELEASE-SCRATCH")
                expect_focus(2, ("RELEASE-SCRATCH",))
                rows = terminal_snapshot(output, screen_rows, screen_columns)
                _, start, end = pane_frame_bounds(2, rows)
                initial_width = end - start

                def wait_for_width(predicate):
                    deadline = time.monotonic() + 4.0
                    while time.monotonic() < deadline:
                        rows = terminal_snapshot(output, screen_rows, screen_columns)
                        row, left, right = pane_frame_bounds(2, rows)
                        if row is not None and predicate(right - left) and pane_is_focused(2, rows):
                            return True
                        read_for(0.1)
                    return False

                os.write(master, b"\x1cg")
                if not wait_for_width(lambda width: width > initial_width):
                    raise AssertionError("pane prefix G did not grow the focused pane")
                os.write(master, b"\x1cr")
                if not wait_for_width(lambda width: width == initial_width):
                    raise AssertionError("pane prefix R did not restore the focused pane width")
                expect_focus(2, ("RELEASE-SCRATCH",))
                os.write(master, b"\x1cV")
                if not wait_for_pane_title(3, "Scratch buffer", timeout=4.0):
                    raise AssertionError("second split did not create pane 3")
                os.write(master, b"\x1c3")
                expect_focus(3, ())
                open_global_menu_category("View")
                select_visible_menu_item("Switch View…")
                os.write(master, b"\rOutline\r")
                if not wait_for_pane_fragments(3, ("Arrival",), timeout=4.0):
                    raise AssertionError("pane 3 did not open the Outline")
            else:
                expect_associations()

            # Each key is actual terminal input. Check the focused title in its
            # own pane and preserve all three pane-to-buffer associations.
            for sequence, number, markers in (
                (b"\x1c1", 1, ("RELEASE-MANUSCRIPT",)),
                (b"\x1c\t", 2, ("RELEASE-SCRATCH",)),
                (b"\x1c\t", 3, ("Arrival",)),
                (b"\x1c\x1b[Z", 2, ("RELEASE-SCRATCH",)),
                (b"\x1c3", 3, ("Arrival",)),
            ):
                os.write(master, sequence)
                expect_focus(number, markers)
                expect_associations()

            os.write(master, b"\x1c\x1b[Z")
            expect_focus(2, ("RELEASE-SCRATCH",))
            os.write(master, b"\x1c3")
            expect_focus(3, ("Arrival",))
            os.write(master, b"\x1c2")
            expect_focus(2, ("RELEASE-SCRATCH",))
            marker = "-RESTORED" if prefix_release_restore else "-FOCUS"
            os.write(master, b"\x1b[F" + marker.encode())
            expected = "RELEASE-SCRATCH-FOCUS" + ("-RESTORED" if prefix_release_restore else "")
            expect_focus(2, (expected,))
            if expected in (current_pane_text(1) or ""):
                raise AssertionError("scratch input was routed to the manuscript pane")

            if prefix_release_restore:
                # Close the original pane, then navigate between surviving
                # non-primary identities without changing their buffers.
                os.write(master, b"\x1c1")
                expect_focus(1, ("RELEASE-MANUSCRIPT",))
                os.write(master, b"\x1cX")
                expect_focus(2, ("RELEASE-SCRATCH",))
                os.write(master, b"\x1c\t")
                expect_focus(3, ("Arrival",))
                os.write(master, b"\x1c\x1b[Z")
                expect_focus(2, ("RELEASE-SCRATCH",))

            # Allow the normal session checkpoint to persist the pane layout
            # and scratch draft before exercising process restart.
            read_for(0.75)
            os.write(master, b"\x11")
            if wait_for_screen_fragments((b"Quit Without Saving",), timeout=3.0):
                # Resolve the project decision first; the modified Scratch
                # buffer gets its separate recovery/discard decision next.
                os.write(master, b"d")
                if not wait_for_screen_fragments((b"Keep Scratch", b"Discard Scratch"), timeout=3.0):
                    raise AssertionError("project discard did not open the separate Scratch resolution")
            if wait_for_screen_fragments((b"Keep Scratch", b"Discard Scratch"), timeout=3.0):
                # This journey verifies scratch recovery across a process
                # restart. Retain its draft explicitly; closing a dirty
                # scratch buffer is no longer an implicit discard.
                os.write(master, b"k")
                read_for(0.2)
            deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError(
                    "prefix regression journey did not exit cleanly; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            print("Packaged prefix regression passed: " + modes[0])
            return

        if pane_buffer_workflow:
            set_size(master, 34, 140)
            screen_rows, screen_columns = 34, 140
            read_for(0.25)
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.2):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=0.25):
                show_outline_tree_presentation()
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0):
                    raise AssertionError("the existing manuscript document did not open")
            if not wait_for_screen_fragments((b"Original manuscript passage.",), timeout=3.0):
                raise AssertionError("the original editor buffer was not visible before splitting")

            # Split via the actual window prefix. The empty scratch pane must
            # appear to the right while pane 1 retains keyboard focus.
            split_start = len(output)
            os.write(master, b"\x1c")
            read_for(0.15)
            os.write(master, b"V")
            if not wait_for_screen_fragments(
                (b"Split side-by-side", b"Pane 1", b"Pane 2", b"Scratch buffer"),
                split_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "side-by-side split did not preserve pane 1 focus and create an empty scratch buffer; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            pane_rows = terminal_snapshot(output, screen_rows, screen_columns)
            pane_screen_text = "\n".join(pane_rows)
            if "buffers UNSAVED" in pane_screen_text:
                raise AssertionError(
                    "creating an untouched empty scratch pane must not mark the project unsaved"
                )
            # Inspect pane regions separately: a terminal row contains both
            # panes, so global row text cannot establish which pane owns focus
            # or content.
            left_region = "\n".join(row[: screen_columns // 2] for row in pane_rows)
            right_region = "\n".join(row[screen_columns // 2 :] for row in pane_rows)
            if not pane_is_focused(1, pane_rows) or "╔" not in left_region:
                raise AssertionError("rendered pane 1 region does not show focus")
            if "╔" in right_region or "Original manuscript passage" in right_region:
                raise AssertionError("new scratch pane stole focus or inherited the source buffer")

            # Explicitly focus pane 2, then open an external Org file into that
            # already-focused, empty pane through File > Open Text File. Opening
            # another buffer should not create an unnecessary third pane.
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, ("Scratch buffer",), timeout=3.0):
                raise AssertionError("direct pane focus did not activate the empty scratch buffer")
            file_menu = open_global_menu_category("File")
            select_visible_menu_item("Open Text File…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Text File", b"Folder contents"), file_menu, timeout=3.0):
                raise AssertionError("File > Open Text File did not open the reusable browser")
            os.write(master, b"\t")  # focus the file list
            read_for(0.25)
            for _ in range(4):  # visible home folders precede reference.org
                os.write(master, b"\x1b[B")
                read_for(0.22)
            browser_screen = terminal_snapshot(output, screen_rows, screen_columns)
            if not any("reference.org" in row and "▸" in row for row in browser_screen):
                raise AssertionError("the external reference file was not selectable in the browser")
            os.write(master, b"\r")  # Select filename into the dialogue field.
            read_for(0.15)
            os.write(master, b"\r")  # Confirm opening the read-only text buffer.
            if not wait_for_screen_fragments(
                (b"Pane 2", b"Copied from the external", b"reference."), timeout=4.0
            ):
                raise AssertionError(
                    "external text did not open read-only in the focused pane; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            external_screen = terminal_snapshot(output, screen_rows, screen_columns)
            if any("Pane 3" in row for row in external_screen):
                raise AssertionError("opening a file in the focused pane created an unnecessary third pane")
            left_region = "\n".join(row[: screen_columns // 2] for row in external_screen)
            right_region = "\n".join(row[screen_columns // 2 :] for row in external_screen)
            if "Original manuscript passage" not in left_region:
                raise AssertionError("opening a different buffer replaced the unrelated manuscript pane")
            if "Copied from the external reference" not in right_region:
                raise AssertionError("the focused pane did not display the selected external file")

            # Reproduce Alpha 121's wrong-pane report: invoke Open Text File
            # from Pane 2 while Pane 1 contains the manuscript, then select a
            # different external source. The browser must retain Pane 2 as its
            # target and must not displace or alter Pane 1.
            with open(os.path.join(isolated_home, "zz-second-reference.org"), "w", encoding="utf-8") as reference:
                reference.write(
                    "#+TITLE: Reference notes\n\n"
                    "Copied from the external reference.\n"
                    "Second external source stays in the reference pane.\n"
                )
            file_menu = open_global_menu_category("File")
            select_visible_menu_item("Open Text File…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Text File", b"Folder contents"), file_menu, timeout=3.0):
                raise AssertionError("opening a second reference did not show the external-file browser")
            os.write(master, b"\t")
            read_for(0.25)
            for _ in range(4):  # The four home folders precede zz-second-reference.org.
                os.write(master, b"\x1b[B")
                read_for(0.22)
            browser_screen = terminal_snapshot(output, screen_rows, screen_columns)
            if not any("zz-second-reference.org" in row for row in browser_screen):
                raise AssertionError(
                    "the second external file was not displayed after opening its directory; screen: "
                    + repr(browser_screen)
                )
            os.write(master, b"\r\r")
            if not wait_for_pane_title(2, "zz-second-reference.org", timeout=4.0) or not wait_for_pane_fragments(
                2, ("Second external source stays in the reference pane",), timeout=3.0
            ):
                raise AssertionError(
                    "opening a second source from Pane 2 did not replace that pane; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            second_reference_screen = terminal_snapshot(output, screen_rows, screen_columns)
            left_region = "\n".join(row[: screen_columns // 2] for row in second_reference_screen)
            if "Original manuscript passage" not in left_region or any(
                "Pane 3" in row for row in second_reference_screen
            ):
                raise AssertionError("replacing Pane 2 displaced the manuscript or created an extra pane")

            # Idle Escape in a read-only pane is not a focus shortcut. Focus
            # changes only through an explicit pane command or mouse click.
            os.write(master, b"\x1b")
            read_for(0.2)
            os.write(master, b"\x1b")
            read_for(0.2)
            escaped_reference = terminal_snapshot(output, screen_rows, screen_columns)
            if not pane_is_focused(2, escaped_reference):
                raise AssertionError("idle Escape changed focus away from the external-text pane")
            if "Copied from the external reference" not in (current_pane_text(2) or ""):
                raise AssertionError("idle Escape changed the focused external-text buffer")

            # Copy the source in the read-only pane using WIDE's internal
            # clipboard, then paste into the separate manuscript buffer.
            os.write(master, b"\x01\x03")  # Ctrl+A, Ctrl+C
            if not wait_for_screen_fragments((b"Copied",), timeout=2.0):
                raise AssertionError("copying selected external reference text did not report success")
            os.write(master, b"\x1c\t")  # Prefix, then an independent Tab event.
            if not wait_for_focused_pane(1, ("Original manuscript passage.",), timeout=3.0):
                raise AssertionError("focusing pane 1 changed its original document buffer")
            os.write(master, b"\x1b[F")  # End
            read_for(0.15)
            os.write(master, b"\r")  # Start a new paragraph.
            read_for(0.15)
            os.write(master, b"\x16")  # Paste the internal clipboard.
            if not wait_for_screen_fragments((b"Copied from the external reference",), timeout=3.0):
                raise AssertionError(
                    "the internal clipboard did not paste into the focused manuscript pane; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x13")  # Save.
            if not wait_for_screen_fragments(
                (b"Original manuscript passage.", b"Copied from the external reference", b"Saved"),
                timeout=4.0,
            ):
                raise AssertionError(
                    "cross-pane paste did not edit and save the manuscript buffer; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            saved_screen = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "buffers UNSAVED" in saved_screen:
                raise AssertionError(
                    "Save must clear the project-owned dirty buffer while retaining a clean scratch/external view"
                )

            # Focus cycling must return to the unchanged read-only source.
            os.write(master, b"\x1c\x1b[Z")  # Prefix, then an independent Shift+Tab event.
            if not wait_for_screen_fragments((b"Pane 2", b"Copied from the external", b"reference."), timeout=3.0):
                raise AssertionError("returning to pane 2 lost or modified the external buffer")

            # File > Close External Reference is a discoverable alias for the
            # existing safe buffer-close operation. It should close only the
            # read-only reference, retain the pane and reveal its scratch
            # buffer without changing the manuscript in Pane 1.
            close_reference_menu = open_global_menu_category("File")
            if not wait_for_screen_fragments((b"Close External Reference",), close_reference_menu, timeout=3.0):
                raise AssertionError("File menu did not expose Close External Reference for the focused reference")
            select_visible_menu_item("Close External Reference")
            os.write(master, b"\r")
            if not wait_for_pane_title(2, "Scratch buffer", timeout=3.0):
                raise AssertionError("closing the external reference did not retain Pane 2 and reveal scratch")
            if not wait_for_pane_fragments(1, ("Original manuscript passage",), timeout=3.0):
                raise AssertionError("closing the reference changed the unrelated manuscript in Pane 1")

            # Reassign Pane 2 to the Outline explicitly. Moving focus away and
            # back must not restore a stale external-text view from an older
            # workspace snapshot.
            open_global_menu_category("View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\rOutline\r")
            if not wait_for_pane_fragments(2, ("Arrival", "Outline"), timeout=3.0):
                raise AssertionError(
                    "Pane 2 could not switch from the external buffer to the Outline; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(1, ("Original manuscript passage",), timeout=3.0):
                raise AssertionError("focus transfer from the Outline pane changed Pane 1's manuscript buffer")
            os.write(master, b"\x1c2")
            if not wait_for_pane_fragments(2, ("Arrival", "Outline"), timeout=3.0):
                raise AssertionError("Pane 2 reverted to its stale external buffer after focus changed")

            # Closing Pane 2 must reveal Pane 1. Idle Escape no longer changes
            # views; use the named View command to open the Outline there.
            os.write(master, b"\x1cX")
            if not wait_for_focused_pane(1, ("Original manuscript passage.",), timeout=3.0):
                raise AssertionError("closing the Outline pane did not restore the manuscript pane")
            open_global_menu_category("View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\rOutline\r")
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("View > Show Outline Tree did not open the Outline")

            # Test the named vertical split and two independently selected
            # Outline views.
            vertical_menu = open_global_menu_category("View")
            select_visible_menu_item("Split top-to-bottom")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Split top-to-bottom", b"Pane 1", b"Pane 2", b"Scratch buffer"), vertical_menu, timeout=3.0):
                raise AssertionError("top-to-bottom split did not keep Outline focus and add a scratch buffer")
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, ("Scratch buffer",), timeout=3.0):
                raise AssertionError("pane 2 could not receive focus after the vertical split")
            view_menu = open_global_menu_category("View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\rOutline\r")
            if not wait_for_screen_fragments((b"Pane 2", b"Outline"), view_menu, timeout=4.0):
                raise AssertionError("a full interactive Outline could not be opened in pane 2")

            # Opening an outline item is directed to the focused pane. It must
            # not consult or replace the sibling pane's active buffer/view.
            if not move_outline_selection_until_in_pane(
                2, lambda row: "Later" in row, "down"
            ):
                raise AssertionError("Pane 2 Outline could not select the Later scene")
            os.write(master, b"\r")
            if not wait_for_pane_title(2, "Editor — Later", timeout=4.0) or not wait_for_pane_fragments(
                2, ("Later scene remains its own buffer.",), timeout=1.0
            ):
                raise AssertionError(
                    "Enter in focused Pane 2 Outline did not open the selected manuscript; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_pane_fragments(1, ("Outline", "Arrival"), timeout=3.0):
                raise AssertionError(
                    "opening the focused outline item changed its independent Outline sibling"
                )
            open_global_menu_category("View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\rOutline\r")
            if not wait_for_pane_fragments(2, ("Arrival", "Outline"), timeout=3.0):
                raise AssertionError("Pane 2 could not return to its Outline after opening the item")

            buffer_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Switch Buffer…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Buffers >", b"Arrival"), buffer_menu, timeout=3.0):
                raise AssertionError("Window > Switch Buffer did not list the loaded Arrival document")
            os.write(master, b"Arrival\r")
            if not wait_for_pane_fragments(2, ("Original manuscript passage.",), timeout=4.0):
                raise AssertionError(
                    "switching to a hidden loaded buffer did not display its existing manuscript text"
                )
            buffer_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Switch Buffer…")
            os.write(master, b"\rreference.org\r")
            if not wait_for_pane_fragments(
                2, ("Copied from the external reference.",), timeout=4.0
            ):
                raise AssertionError(
                    "the loaded external reference could not be selected into another pane"
                )
            if not wait_for_screen_absence(b"Buffer \xc2\xb7 actions", timeout=3.0):
                raise AssertionError(
                    "the Buffer menu did not close after selecting the reference buffer; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            read_for(0.24)  # Wait through the pane and menu redraw before opening View.
            window_menu = open_global_menu_category("View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\rOutline\r")
            if not wait_for_pane_fragments(2, ("Arrival", "Outline"), timeout=3.0):
                raise AssertionError("Pane 2 could not return to the Outline after buffer switching")
            selection_deadline = time.monotonic() + 8.0
            second_selection = ""
            while time.monotonic() < selection_deadline:
                selected_rows = [
                    row.strip()
                    for row in terminal_snapshot(output, screen_rows, screen_columns)
                    if row.strip("│║ ").startswith("▸")
                ]
                second_selection = next((row for row in selected_rows if "Later" in row), "")
                if second_selection:
                    break
                os.write(master, b"\x1b[B")
                read_for(0.22)
            if not second_selection:
                raise AssertionError("the Outline in pane 2 could not select a different manuscript item")
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(1, ("Outline",), timeout=3.0):
                raise AssertionError("pane 1 did not receive focus after explicit pane selection")
            current_rows = terminal_snapshot(output, screen_rows, screen_columns)
            pane1_start = next((row.find("Pane 1 · Outline") for row in current_rows if "Pane 1 · Outline" in row), -1)
            first_selection = next(
                (row[:pane1_start + 65].strip() for row in current_rows if pane1_start >= 0 and "Arrival" in row[:pane1_start + 65]),
                "",
            )
            if not second_selection or not first_selection or second_selection == first_selection:
                raise AssertionError(
                    f"duplicate Outline panes did not preserve independent selections: {first_selection!r}, {second_selection!r}; "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            # The read-only external viewer must be a normal buffer in Pane 1
            # too. Opening it here must reuse the selected pane, keep Pane 2's
            # Outline intact, and route selection/copy through Pane 1.
            file_menu = open_global_menu_category("File")
            select_visible_menu_item("Open Text File…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Text File", b"Folder contents"), file_menu, timeout=3.0):
                raise AssertionError("Pane 1 could not open the external-text browser")
            os.write(master, b"\t")
            read_for(0.25)
            for _ in range(4):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            if not any(
                "reference.org" in row and "▸" in row
                for row in terminal_snapshot(output, screen_rows, screen_columns)
            ):
                raise AssertionError("the external source was not selectable from Pane 1")
            os.write(master, b"\r\r")
            if not wait_for_screen_fragments(
                (b"Pane 1", b"External", b"Copied from the external reference"), timeout=4.0
            ):
                raise AssertionError(
                    "external text did not open read-only in focused Pane 1; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if any("Pane 3" in row for row in terminal_snapshot(output, screen_rows, screen_columns)):
                raise AssertionError("opening external text in Pane 1 created an unnecessary pane")
            os.write(master, b"\x01\x03")
            if not wait_for_screen_fragments((b"Copied",), timeout=2.0):
                raise AssertionError("Pane 1 could not select and copy external text")
            os.write(master, b"\x1c2")
            if not wait_for_screen_fragments((b"Pane 2", b"Outline"), timeout=3.0):
                raise AssertionError("opening external text in Pane 1 displaced Pane 2's Outline")

            os.write(master, b"\x1c1")
            if not wait_for_pane_fragments(
                1, ("Copied from the external reference",), timeout=3.0
            ):
                raise AssertionError(
                    "Pane 1 did not retain the external buffer before close; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            # Reproduce the reported three-pane outline case: an unrelated
            # dirty scratch buffer and read-only reference coexist with an
            # Outline. Opening the selected manuscript must target the Outline
            # pane and must not be blocked or redirect content to either peer.
            os.write(master, b"\x1cV")
            if not wait_for_screen_fragments((b"Pane 3", b"Scratch buffer"), timeout=3.0):
                raise AssertionError("splitting the reference pane did not create Pane 3 scratch")
            os.write(master, b"\x1c3UNSAVED-PEER-SCRATCH")
            if not wait_for_pane_fragments(3, ("UNSAVED-PEER-SCRATCH",), timeout=3.0):
                raise AssertionError("Pane 3 did not retain independent dirty scratch text")
            os.write(master, b"\x1c2\r")
            if not wait_for_pane_title(2, "Editor — Later", timeout=4.0) or not wait_for_pane_fragments(
                2, ("Later scene remains its own buffer.",), timeout=1.0
            ):
                raise AssertionError(
                    "Enter in Outline was blocked or opened a different document while peer panes were active; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_pane_fragments(1, ("Copied from the external reference",), timeout=2.0):
                raise AssertionError("opening the Outline item changed the external reference buffer")
            if not wait_for_pane_fragments(3, ("UNSAVED-PEER-SCRATCH",), timeout=2.0):
                raise AssertionError("opening the Outline item lost dirty scratch in Pane 3")
            open_global_menu_category("View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\rOutline\r")
            if not wait_for_pane_title(2, "Outline", timeout=3.0):
                raise AssertionError("Pane 2 could not return to Outline after opening its selected item")

            os.write(master, b"\x1c3")
            close_dirty_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Close Buffer")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Discard Buffer and Close", b"Cancel (Esc)"), close_dirty_menu, timeout=3.0
            ):
                raise AssertionError("dirty scratch close did not request explicit discard")
            os.write(master, b"d")
            if not wait_for_pane_title(3, "Scratch buffer", timeout=3.0):
                raise AssertionError("explicit scratch discard did not leave a clean reusable buffer")
            os.write(master, b"\x1cX")
            if not wait_for_pane_title(2, "Outline", timeout=3.0):
                raise AssertionError("closing test Pane 3 did not leave the independent Outline visible")

            os.write(master, b"\x1c1")
            if not wait_for_pane_fragments(
                1, ("Copied from the external reference",), timeout=3.0
            ):
                raise AssertionError("Pane 1 did not regain focus on its external text buffer")
            view_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Close Buffer")
            os.write(master, b"\r")
            if not wait_for_pane_title(1, "Scratch buffer", timeout=3.0):
                raise AssertionError(
                    "Close Buffer did not replace the external-text view with scratch; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_pane_fragments(2, ("Outline",), timeout=3.0):
                raise AssertionError("closing Pane 1's buffer changed the independent Outline pane")

            os.write(master, b"UNSAVED-CLOSE")
            if not wait_for_pane_fragments(1, ("UNSAVED-CLOSE",), timeout=2.0):
                raise AssertionError("the scratch buffer did not accept test prose")
            view_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Close Buffer")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Discard Buffer and Close", b"Cancel (Esc)"), view_menu, timeout=3.0
            ):
                raise AssertionError("closing a dirty buffer did not request an explicit choice")
            os.write(master, b"\x1b")
            if not wait_for_pane_fragments(1, ("UNSAVED-CLOSE",), timeout=3.0):
                raise AssertionError("cancelling buffer close lost the dirty scratch text")

            view_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Close Buffer")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Discard Buffer and Close", b"Cancel (Esc)"), view_menu, timeout=3.0
            ):
                raise AssertionError("dirty buffer close did not request confirmation before discard")
            os.write(master, b"d")
            discard_deadline = time.monotonic() + 3.0
            while time.monotonic() < discard_deadline:
                region = current_pane_text(1)
                if region is not None and "UNSAVED-CLOSE" not in region:
                    break
                read_for(0.1)
            else:
                raise AssertionError("explicit discard did not close the dirty buffer")

            view_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Close Buffer and Pane")
            os.write(master, b"\r")
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("Close Buffer and Pane did not preserve the other Outline view")
            if any(
                "Scratch buffer" in row
                for row in terminal_snapshot(output, screen_rows, screen_columns)
            ):
                raise AssertionError("Close Buffer and Pane left its pane visible")

            # A dirty scratch document is separate from a project save. The
            # quit warning must name that content, and cancelling must leave
            # its exact text and dirty state available to the author.
            split_menu = open_global_menu_category("View")
            select_visible_menu_item("Split side-by-side")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Split side-by-side", b"Scratch buffer"), split_menu, timeout=3.0):
                raise AssertionError(
                    "a new split did not create the scratch pane for quit coverage; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            # The persistent pane ID may be greater than four after panes
            # have been created and closed. Keep the split's resulting focus
            # when it is already on the new scratch pane; otherwise exercise
            # the approved cycling binding instead of assuming IDs are reused.
            scratch_pane_number = wait_for_focused_title("Scratch buffer", timeout=0.15)
            if scratch_pane_number is None:
                os.write(master, b"\x1c\t")
                scratch_pane_number = wait_for_focused_title("Scratch buffer", timeout=3.0)
            if scratch_pane_number is None:
                raise AssertionError(
                    "Ctrl+Backslash, Tab did not focus the new scratch pane; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"UNSAVED-SCRATCH-ONLY")
            if not wait_for_pane_fragments(scratch_pane_number, ("UNSAVED-SCRATCH-ONLY",), timeout=3.0):
                raise AssertionError("scratch text was not visibly edited")
            save_menu = open_global_menu_category("File")
            select_visible_menu_item("Save Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"[SAVED]", b"buffers UNSAVED"), save_menu, timeout=5.0):
                raise AssertionError("Save Project did not distinguish saved manuscript from dirty scratch")
            os.write(master, b"\x11")
            if not wait_for_screen_fragments(
                (b"UNSAVED-SCRATCH-ONLY", b"unsaved scratch buffer", b"Cancel (Esc)"),
                timeout=3.0,
            ):
                raise AssertionError(
                    "Quit did not identify the unsaved scratch text separately; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b")
            if not wait_for_pane_fragments(scratch_pane_number, ("UNSAVED-SCRATCH-ONLY",), timeout=3.0):
                raise AssertionError("cancelling Quit did not preserve the dirty scratch text")
            close_scratch_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Close Buffer")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Discard Buffer and Close", b"Cancel (Esc)"), close_scratch_menu, timeout=3.0
            ):
                raise AssertionError("dirty scratch close did not retain its explicit discard safeguard")
            os.write(master, b"d")
            if not wait_for_pane_title(scratch_pane_number, "Scratch buffer", timeout=3.0):
                raise AssertionError("explicit scratch discard did not leave a clean buffer")
            os.write(master, b"\x1cX")
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("closing the scratch pane did not restore the Outline")

            # Save explicitly through File > Save Project, then quit without
            # typing or changing panes. A clean project with a pristine
            # scratch buffer and read-only references must not prompt again.
            save_menu = open_global_menu_category("File")
            select_visible_menu_item("Save Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"[SAVED]",), save_menu, timeout=5.0):
                raise AssertionError("File > Save Project did not establish the saved project baseline")
            saved_state = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "[UNSAVED]" in saved_state or "buffers UNSAVED" in saved_state:
                raise AssertionError("Save Project left clean manuscript, scratch or reference state marked dirty")
            os.write(master, b"\x11")
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                current = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
                if "Save and Quit" in current or "Save Project and Quit" in current:
                    raise AssertionError("immediate Quit incorrectly requested another save after explicit Save Project")
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid:
                raise AssertionError("clean Save Project → Quit did not exit without confirmation")
            if not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after explicit Save Project")
            if open(os.path.join(isolated_home, "reference.org"), encoding="utf-8").read() != "#+TITLE: Reference notes\n\nCopied from the external reference.\n":
                raise AssertionError("opening/copying external reference text modified the source file")
            print("PTY pane-buffer workflow passed: independent panes, read-only external source, clipboard, Save Project and immediate clean Quit.")
            return
        if three_pane_reopen:
            set_size(master, 60, 180)
            screen_rows, screen_columns = 60, 180
            read_for(0.35)
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            for pane_number, title, marker in (
                (1, "Outline", "Scene One"),
                (2, "Scene One", "PANE-TWO-EDIT"),
                (3, "Scene Two", "PANE-THREE-EDIT"),
            ):
                os.write(master, b"\x1c" + str(pane_number).encode())
                if not wait_for_screen_fragments(
                    (f"Pane {pane_number}".encode(), title.encode(), marker.encode()), timeout=4.0
                ):
                    raise AssertionError(
                        f"reopened pane {pane_number} did not restore {title} and its content; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after reopened pane verification")
            print("PTY three-pane reopen passed: outline and both manuscript editor documents restored.")
            return

        if three_pane_character_reopen:
            set_size(master, 42, 150)
            screen_rows, screen_columns = 42, 150
            read_for(0.3)
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            for pane_number, title in ((1, "Editor"), (2, "Characters"), (3, "Scene Metadata")):
                os.write(master, b"\x1c" + str(pane_number).encode())
                if not wait_for_focused_pane(pane_number, (title,), timeout=4.0):
                    raise AssertionError(
                        f"reopened pane {pane_number} lost its {title} identity; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
            if not wait_for_pane_fragments(1, ("THREE-PANE-RETURN-POINT",), timeout=2.0):
                raise AssertionError("reopened manuscript pane lost its return-point prose")
            if not wait_for_pane_fragments(2, ("Neris Vale", "Keep the archive safe"), timeout=2.0):
                raise AssertionError(
                    "reopened Characters pane lost the saved dossier; pane: "
                    + repr(current_pane_text(2))
                    + "; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_pane_fragments(3, ("Synopsis", "Scene One"), timeout=2.0):
                raise AssertionError("reopened Scene Metadata pane lost its linked scene")
            request_saved_quit()
            print("PTY three-pane reopen passed: editor, character dossier and linked scene metadata identities restored.")
            return

        if three_pane_character_metadata:
            set_size(master, 42, 150)
            screen_rows, screen_columns = 42, 150
            read_for(0.3)
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not move_outline_selection_until(lambda row: "Scene One" in row, "down"):
                raise AssertionError("three-pane authoring workflow could not select its manuscript scene")
            os.write(master, b"\r")
            if not wait_for_pane_title(1, "Scene One", timeout=4.0):
                raise AssertionError("the selected scene did not open in the manuscript pane")
            os.write(master, b"\x1b[F\x1b[200~ PRE-SWITCH-DRAFT\x1b[201~")
            if not wait_for_pane_fragments(1, ("PRE-SWITCH-DRAFT",), timeout=3.0):
                raise AssertionError("the manuscript editor did not accept unsaved prose before pane switching")
            # Select DRAFT inside the unsaved passage. The post-switch edit
            # must replace exactly that selection in the original buffer.
            os.write(master, b"\x1b[D" * 5)
            os.write(master, b"\x1b[1;2C" * 5)
            read_for(0.2)
            os.write(master, b"\x1cV")
            if not wait_for_pane_title(2, "Scene One", timeout=3.0):
                raise AssertionError("splitting the manuscript did not create the Characters pane")
            os.write(master, b"\x1c2")
            choose_pane_view(2, "Characters")
            os.write(master, b"\x1cH")
            if not wait_for_pane_title(3, "Scratch buffer", timeout=3.0):
                raise AssertionError("splitting Characters did not create the third independent pane")
            os.write(master, b"\x1c3")
            view_start = open_global_menu_category("View")
            select_visible_menu_item("Open Scene Metadata Pane")
            os.write(master, b"\r")
            if not wait_for_pane_title(3, "Scene Metadata", timeout=4.0):
                raise AssertionError(
                    "View > Open Scene Metadata Pane did not create the editable scene workspace; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            geometry = [
                pane_frame_bounds(number, terminal_snapshot(output, screen_rows, screen_columns))
                for number in (1, 2, 3)
            ]
            if not (
                geometry[0][1] < geometry[1][1]
                and geometry[1][1] == geometry[2][1]
                and geometry[0][0] == geometry[1][0] < geometry[2][0]
            ):
                raise AssertionError(
                    "the requested manuscript-left / Characters-upper-right / "
                    "Scene-Metadata-lower-right layout was not rendered; geometry: "
                    + repr(geometry)
                    + "; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_pane_fragments(3, ("Synopsis", "Purpose", "Characters"), timeout=3.0):
                raise AssertionError("Scene Metadata pane did not render the scene inspector fields")

            # Create and edit the character from the other registered pane.
            # Characters has the approved Alt+C contextual mnemonic; Alt+U
            # belongs to Outline and must not be used to open this menu.
            os.write(master, b"\x1c2\x1bc")
            if not wait_for_screen_fragments((b"Characters", b"New Character"), timeout=3.0):
                raise AssertionError("the Characters pane did not expose its contextual menu")
            select_visible_menu_item("New Character")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Create a character record",), timeout=3.0):
                raise AssertionError("Characters > New Character did not open its name dialogue")
            os.write(master, b"Neris Vale\r")
            if not wait_for_pane_fragments(2, ("Neris Vale",), timeout=3.0):
                raise AssertionError(
                    "new character was not selected in Pane 2; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\t\x1b[B\r")
            if not wait_for_screen_fragments((b"Character role",), timeout=3.0):
                raise AssertionError("the role field did not open its choice dialogue")
            os.write(master, b"\r")
            read_for(0.25)
            os.write(master, b"\x1b[B" * 2 + b"\r")
            if not wait_for_screen_fragments((b"Goals",), timeout=3.0):
                raise AssertionError("the Goals field was not available through the inspector")
            os.write(master, b"Keep the archive safe")
            read_for(0.15)
            os.write(master, b"\x13")
            if not wait_for_pane_fragments(2, ("Keep the archive safe",), timeout=4.0):
                raise AssertionError(
                    "Goals did not save in the focused Characters pane; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            # The Characters inspector uses the same typed custom metadata
            # store and field dialogue as the Outliner. Select its custom
            # metadata row, assign a categorical value, and verify it is
            # immediately visible before leaving the pane.
            os.write(master, b"\x1b[B" * 6 + b"\r")
            if not wait_for_screen_fragments((b"Custom Metadata", b"company:"), timeout=3.0):
                raise AssertionError(
                    "the character profile did not open its custom metadata fields; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            # The standard optional Gender field is the first shared custom
            # metadata entry; move to the project-defined company field.
            os.write(master, b"\x1b[B")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Choose Custom Metadata Value", b"House Vale", b"House Orin"), timeout=3.0
            ):
                raise AssertionError(
                    "the character company field did not open its choice dialogue; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b[B\r")

            # Associate this new cast member through the linked inspector.
            os.write(master, b"\x1c3\t" + b"\x1b[B" * 4 + b"\r")
            if not wait_for_screen_fragments((b"Edit Characters", b"Neris Vale"), timeout=4.0):
                raise AssertionError(
                    "Scene Metadata did not open its character association picker; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b" \r")
            if not wait_for_screen_fragments((b"Saved character participation",), timeout=4.0):
                raise AssertionError("the scene inspector did not save character participation")

            # Return to precisely the editor buffer, add prose, then save and
            # reopen the project to verify all three pane identities.
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(1, ("Editor",), timeout=3.0):
                raise AssertionError("pane focus did not return to the manuscript editor")
            if not wait_for_pane_fragments(1, ("PRE-SWITCH-DRAFT",), timeout=3.0):
                raise AssertionError("switching workspaces lost unsaved manuscript prose")
            os.write(master, b"CHECKPOINT-")
            if not wait_for_pane_fragments(1, ("PRE-SWITCH-CHECKPOINT-",), timeout=3.0):
                raise AssertionError(
                    "the manuscript selection did not return to the original pane for replacement; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b[200~ THREE-PANE-RETURN-POINT\x1b[201~")
            if not wait_for_pane_fragments(1, ("THREE-PANE-RETURN-POINT",), timeout=3.0):
                raise AssertionError("manuscript editor did not accept text after restoring its selection")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"[SAVED]",), timeout=4.0):
                raise AssertionError("Save did not persist the three-pane authoring session")
            request_saved_quit()
            print("PTY three-pane author workflow passed: editable Characters and Scene Metadata, shared scene identity, save and reopen.")
            return

        if three_pane_author_journey:
            # This task checks whether distinct pane identities remain
            # actionable, so give the production UI room for three panes.
            # Narrow-terminal adaptation is covered by the resize workflow.
            set_size(master, 60, 180)
            screen_rows, screen_columns = 60, 180
            read_for(0.35)
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not move_outline_selection_until(lambda row: "Scene One" in row, "down"):
                raise AssertionError("three-pane journey could not select Scene One in the outline")

            # Keep pane 1 as the outliner. New panes intentionally start as
            # author-owned scratch buffers, so open a manuscript document in
            # pane 2 through the normal Navigate command.
            os.write(master, b"\x1cV")
            if not wait_for_pane_title(2, "Scratch buffer", timeout=3.0):
                raise AssertionError("the first split did not create its independent scratch buffer")
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, timeout=3.0):
                raise AssertionError("pane 2 did not receive focus before choosing Scene One")
            open_global_menu_category("Navigate")
            select_visible_menu_item("Open Scene in Focused Pane…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Scene in Focused Pane", b"Scene One"), timeout=3.0):
                raise AssertionError("Navigate did not offer Scene One for pane 2")
            os.write(master, b"\r")
            if not wait_for_pane_title(2, "Scene One", timeout=3.0) or not wait_for_screen_fragments(
                (b"Original Scene One passage.",), timeout=3.0
            ):
                raise AssertionError(
                    "Scene One did not open in pane 2; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if "Original Scene Two passage." in (current_pane_text(2) or ""):
                raise AssertionError("newly opened Scene One pane already shows Scene Two content")

            # Split the editor and choose another document through the
            # ordinary Navigate command. Each pane must own a separate live
            # manuscript buffer, even though the initial split duplicates it.
            os.write(master, b"\x1cV")
            if not wait_for_pane_title(3, "Scratch buffer", timeout=3.0):
                raise AssertionError("splitting the editor did not create pane 3's independent scratch buffer")
            os.write(master, b"\x1c3")
            if not wait_for_focused_pane(3, timeout=3.0):
                raise AssertionError("pane 3 did not receive focus before choosing Scene Two")
            open_global_menu_category("Navigate")
            select_visible_menu_item("Open Scene in Focused Pane…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Open Scene in Focused Pane", b"Scene One", b"Scene Two"), timeout=3.0
            ):
                raise AssertionError("Navigate did not offer independent scene selection in pane 3")
            os.write(master, b"\x1b[B\r")
            if not wait_for_pane_title(3, "Scene Two", timeout=3.0) or not wait_for_screen_fragments(
                (b"Original Scene Two passage.",), timeout=3.0
            ):
                raise AssertionError("Scene Two did not open in pane 3")
            if "Original Scene One passage." in (current_pane_text(3) or ""):
                raise AssertionError("newly opened Scene Two pane already shows Scene One content")

            # A dirty scratch buffer in Pane 2 must not block opening the
            # selected Outline item in focused Pane 1 or contaminate Pane 3.
            os.write(master, b"\x1c2")
            view_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Close Buffer")
            os.write(master, b"\r")
            if not wait_for_pane_title(2, "Scratch buffer", timeout=3.0):
                raise AssertionError("closing Pane 2's clean scene buffer did not expose its scratch buffer")
            os.write(master, b"UNSAVED-OUTLINE-PEER")
            if not wait_for_pane_fragments(2, ("UNSAVED-OUTLINE-PEER",), timeout=2.0):
                raise AssertionError("Pane 2 scratch buffer did not accept unsaved test text")
            os.write(master, b"\x1c1\r")
            if not wait_for_pane_title(1, "Scene One", timeout=3.0) or not wait_for_pane_fragments(
                1, ("Original Scene One passage.",), timeout=3.0
            ):
                raise AssertionError(
                    "Enter from the focused Outline did not open its selected scene beside a dirty scratch buffer; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_pane_fragments(3, ("Original Scene Two passage.",), timeout=3.0):
                raise AssertionError("opening a scene from Pane 1 changed Pane 3's independent document")
            os.write(master, b"\x1c2")
            if not wait_for_pane_fragments(2, ("UNSAVED-OUTLINE-PEER",), timeout=3.0):
                raise AssertionError("Outline navigation lost the unsaved scratch buffer in Pane 2")
            view_menu = open_global_menu_category("Buffer")
            select_visible_menu_item("Close Buffer")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Discard Buffer and Close", b"Cancel (Esc)"), view_menu, timeout=3.0
            ):
                raise AssertionError("closing the dirty peer scratch buffer did not request confirmation")
            os.write(master, b"d")
            open_global_menu_category("Navigate")
            select_visible_menu_item("Open Scene in Focused Pane…")
            os.write(master, b"\r\r")
            if not wait_for_pane_title(2, "Scene One", timeout=3.0):
                raise AssertionError("Pane 2 did not restore Scene One after scratch-buffer cleanup")
            os.write(master, b"\x1c1")
            view_menu = open_global_menu_category("View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\rOutline\r")
            if not wait_for_pane_title(1, "Outline", timeout=3.0):
                raise AssertionError("Pane 1 did not return to Outline after the independent-open check")
            os.write(master, b"\x1c3")
            if not wait_for_pane_title(3, "Scene Two", timeout=3.0):
                raise AssertionError("Pane 3 did not regain focus before the independent edit checks")

            # A view switch belongs to the pane, not to transient focus
            # routing. Reproduce the UAT case by changing Pane 3 to Outline,
            # clicking away, and returning to verify both its view and its
            # independent selected row survive.
            choose_pane_view(3, "Outline")
            if not move_outline_selection_until_in_pane(
                3, lambda row: "Chapter Six" in row, "down"
            ):
                raise AssertionError("Pane 3 could not select Chapter Six in its Outline")
            click_pane(1)
            if not wait_for_pane_title(1, "Outline", timeout=3.0) or not wait_for_pane_title(
                3, "Outline", timeout=3.0
            ):
                raise AssertionError(
                    "focusing Pane 1 changed Pane 3's explicitly selected Outline view; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            click_pane(3)
            if not wait_for_focused_pane(3, ("Outline",), timeout=3.0):
                raise AssertionError("mouse focus did not return to Pane 3's Outline")
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            heading_row, pane_start, pane_end = pane_frame_bounds(3, rows)
            selected_outline_row = ""
            if heading_row is not None:
                selected_outline_row = next(
                    (
                        row[pane_start + 1 : pane_end].strip()
                        for row in rows[heading_row + 1 :]
                        if len(row) > pane_end
                        and row[pane_start] in "│║"
                        and row[pane_start + 1 :].startswith("▸ ")
                    ),
                    "",
                )
            if "Chapter Six" not in selected_outline_row:
                raise AssertionError(
                    "Pane 3 lost its independent Outline selection after a focus round-trip; "
                    f"selected={selected_outline_row!r}; pane={current_pane_text(3)!r}; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            choose_pane_view(3, "Editor")
            if not wait_for_pane_title(3, "Scene Two", timeout=3.0):
                raise AssertionError("explicit Editor switch did not restore Pane 3's Scene Two buffer")

            # Idle Escape is cancellation only; repeating it must not replace
            # any pane's view or restore a stale workspace association.
            escape_start = len(output)
            os.write(master, b"\x1b\x1b")
            if not wait_for_pane_title(2, "Scene One", timeout=3.0) or not wait_for_pane_title(
                3, "Scene Two", timeout=3.0
            ):
                raise AssertionError(
                    "idle Escape changed a pane's displayed buffer; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if b"Returned to Outline" in output[escape_start:]:
                raise AssertionError("idle Escape triggered implicit navigation to Outline")
            if not wait_for_screen_fragments((b"Original Scene One passage.", b"Original Scene Two passage."), escape_start, timeout=3.0):
                raise AssertionError("idle Escape altered the visible manuscript buffers")
            # Queue edits to both already-open documents in one terminal write
            # so the production debounce cannot save the first before the
            # second becomes dirty. This proves autosave handles multiple
            # dirty buffers, rather than one explicit Save plus one later save.
            os.write(master, b"\x1b[F\x1b[200~ PANE-THREE-EDIT\x1b[201~\x1c2\x1b[F\x1b[200~ PANE-TWO-EDIT\x1b[201~")
            if not wait_for_screen_fragments((b"Pane 2", b"Scene One", b"PANE-TWO-EDIT"), timeout=3.0):
                raise AssertionError("queued pane input did not edit both independent scene buffers")
            scene_one_path = os.environ["WIDE_PTY_SCENE_ONE_FILE"]
            scene_two_path = os.environ["WIDE_PTY_SCENE_TWO_FILE"]
            if open(scene_one_path, encoding="utf-8").read() != "Original Scene One passage." or open(
                scene_two_path, encoding="utf-8"
            ).read() != "Original Scene Two passage.":
                raise AssertionError("both documents were not simultaneously dirty before autosave")
            read_for(2.5)
            if open(scene_one_path, encoding="utf-8").read() != "Original Scene One passage. PANE-TWO-EDIT":
                raise AssertionError("production autosave did not persist Pane 2's dirty scene")
            if open(scene_two_path, encoding="utf-8").read() != "Original Scene Two passage. PANE-THREE-EDIT":
                raise AssertionError("production autosave did not persist Pane 3's dirty scene")

            # Copy prose from the separately edited Scene One buffer and
            # paste it into Scene Two, verifying the shared local clipboard
            # through normal Edit menu commands.
            open_global_menu_category("Edit")
            select_visible_menu_item("Select All")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Selected all text in the current manuscript document",), timeout=3.0
            ):
                raise AssertionError(
                    "Edit > Select All did not complete before the next menu command; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_pane_fragments(2, ("PANE-TWO-EDIT",), timeout=3.0):
                raise AssertionError(
                    "Select All did not return to the independently focused Scene One editor; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            open_global_menu_category("Edit")
            select_visible_menu_item("Copy Selection")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Selection copied to the local clipboard",), timeout=3.0):
                raise AssertionError("Scene One could not copy through the Edit menu")
            os.write(master, b"\x1c3")
            if not wait_for_screen_fragments((b"Pane 3", b"Scene Two"), timeout=3.0):
                raise AssertionError("pane 3 did not restore Scene Two after the copy")
            os.write(master, b"\x16\x13")
            if not (
                wait_for_screen_fragments((b"Saved at",), timeout=3.0)
                or wait_for_screen_fragments((b"Project changes are saved",), timeout=1.0)
            ):
                raise AssertionError("cross-pane paste did not save in Scene Two")

            # Return to the original unified outline while the two separate
            # editor documents remain assigned to their own panes.
            os.write(master, b"\x1c1")
            if not wait_for_screen_fragments((b"Focused pane 1", b"Outline"), timeout=3.0):
                raise AssertionError(
                    "pane 1 did not restore the functional Outline; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_screen_fragments((b"Scene One", b"Scene Two", b"Chapter Six"), timeout=3.0):
                raise AssertionError("the unified Outline lost manuscript structure beside two editors")

            # Complete the approved U47-09 restructuring journey through the
            # ordinary Outline command: both existing scenes move into the
            # already-created Chapter Six while their editor panes retain the
            # same document identities.
            for scene_title in ("Scene One", "Scene Two"):
                if not move_outline_selection_to_title(scene_title):
                    raise AssertionError(
                        f"Outline could not select {scene_title} for restructuring; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not wait_for_screen_fragments((f"▸ [ ] {scene_title}".encode(),), timeout=0.3):
                    visible_rows = terminal_snapshot(output, screen_rows, screen_columns)
                    selected_row = next(
                        (row for row in visible_rows if row.split("││")[1].strip().startswith("▸")),
                        "<none>",
                    )
                    target_row = next(
                        (
                            row
                            for row in visible_rows
                            if scene_title in row.split("││")[1]
                            and row.split("││")[1].strip().startswith(("▸", "▾", "[ ]", "[x]"))
                        ),
                        "<none>",
                    )
                    raise AssertionError(
                        f"the outline did not visibly select {scene_title} before opening its menu: "
                        + repr((selected_row, target_row))
                    )
                move_start = open_outline_menu()
                if not wait_for_screen_fragments((f"▸ [ ] {scene_title}".encode(),), timeout=0.3):
                    raise AssertionError(
                        f"opening the Outline menu changed the selected node from {scene_title}: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                select_visible_menu_item("Move To…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Move", b"Chapter One", b"Chapter Six"), move_start, timeout=3.0):
                    raise AssertionError(f"Move To did not offer chapter destinations for {scene_title}")
                os.write(master, b"\x1b[B\r")  # Chapter One → Chapter Six.
                if not wait_for_screen_fragments(
                    (b"Moved scene to Chapter:", b"Chapter Six"), move_start, timeout=3.0
                ):
                    raise AssertionError(
                        f"Outline did not confirm moving {scene_title} to Chapter Six; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not wait_for_pane_title(2, "Scene One", timeout=1.0) or not wait_for_pane_title(
                    3, "Scene Two", timeout=1.0
                ):
                    raise AssertionError(
                        f"moving {scene_title} changed an editor pane's document identity; pane headings: "
                        + repr(
                            [
                                row.strip()
                                for row in terminal_snapshot(output, screen_rows, screen_columns)
                                if "Pane 2 ·" in row or "Pane 3 ·" in row
                            ]
                        )
                    )

            if not wait_for_screen_fragments((b"Chapter Six", b"Scene One", b"Scene Two"), timeout=3.0):
                raise AssertionError("the Outline did not show both scenes under the destination chapter")
            save_start = len(output)
            os.write(master, b"\x13")
            if not (
                wait_for_screen_fragments((b"Saved at",), save_start, timeout=3.0)
                or wait_for_screen_fragments(
                    (b"Project changes are saved",), save_start, timeout=1.0
                )
            ):
                raise AssertionError(
                    "the restructured manuscript was not saved: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            # Open a second view of Scene One in a fourth pane. Editing and
            # undoing through that view must update the same document buffer
            # visible in Pane 2 without moving either pane's identity.
            set_size(master, 60, 240)
            screen_rows, screen_columns = 60, 240
            read_for(0.35)
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, timeout=3.0):
                raise AssertionError(
                    "approved Ctrl+Backslash, 2 did not focus pane 2 after outline restructuring; "
                    + repr(
                        [
                            row.strip()
                            for row in terminal_snapshot(output, screen_rows, screen_columns)
                            if "Pane " in row
                        ]
                    )
                )
            if not wait_for_pane_fragments(
                2, ("Scene One passage.", "PANE-TWO-EDIT"), timeout=3.0
            ):
                raise AssertionError(
                    "Pane 2 did not restore Scene One before opening a peer view; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    + "\npane 2 text: "
                    + repr(current_pane_text(2))
                )
            pane_two = current_pane_text(2) or ""
            if "Original Scene Two passage." in pane_two or "PANE-THREE-EDIT" in pane_two:
                raise AssertionError(
                    "Pane 2 displayed content from Scene Two instead of its Scene One buffer: "
                    + repr(pane_two)
                    + "; pane headings: "
                    + repr(
                        [
                            (index, row.find("Pane "), row.strip())
                            for index, row in enumerate(
                                terminal_snapshot(output, screen_rows, screen_columns)
                            )
                            if "Pane 2 ·" in row or "Pane 3 ·" in row
                        ]
                    )
                    + "; rendered marker rows: "
                    + repr(
                        [
                            (index, row[:240])
                            for index, row in enumerate(
                                terminal_snapshot(output, screen_rows, screen_columns)
                            )
                            if any(marker in row for marker in ("PANE-TWO-EDIT", "PANE-THREE-EDIT", "Original Scene"))
                        ]
                    )
                )
            os.write(master, b"\x1c")
            read_for(0.15)
            os.write(master, b"V")
            if not wait_for_pane_title(4, "Scratch", timeout=3.0):
                raise AssertionError(
                    "the fourth pane did not open as an independent scratch buffer; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1c4")
            open_global_menu_category("Navigate")
            select_visible_menu_item("Open Scene in Focused Pane…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Scene in Focused Pane", b"Scene One"), timeout=3.0):
                raise AssertionError("the peer pane did not offer Scene One for opening")
            os.write(master, b"\r")
            if not wait_for_pane_fragments(4, ("PANE-TWO-EDIT", "Scene One passage."), timeout=3.0):
                raise AssertionError(
                    "Pane 4 did not open the same Scene One document; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1c2")
            if not wait_for_pane_fragments(2, ("Scene One passage.",), timeout=3.0):
                raise AssertionError("Pane 2 did not restore Scene One before the peer edit")
            os.write(master, b"\x1b[F \xc2\xa4")
            if not wait_for_screen_fragments((b"\xc2\xa4",), timeout=3.0):
                raise AssertionError("the shared Scene One buffer did not accept the unsaved edit")
            os.write(master, b"\x1c4")
            if not wait_for_pane_fragments(4, ("PANE-TWO-EDIT", "Scene One passage."), timeout=3.0):
                raise AssertionError("Pane 4 lost its Scene One document identity")
            open_global_menu_category("Navigate")
            select_visible_menu_item("Open Scene in Focused Pane…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Scene in Focused Pane", b"Scene One"), timeout=3.0):
                raise AssertionError("Pane 4 could not select the already-open Scene One again")
            os.write(master, b"\r")
            if not wait_for_pane_fragments(4, ("\u00a4",)):
                raise AssertionError("opening a peer view discarded the shared unsaved manuscript edit")
            os.write(master, b"\x1a")  # Shared document undo history.
            if not wait_for_screen_absence(b"\xc2\xa4", timeout=3.0):
                raise AssertionError("undo from Pane 4 did not revert the shared-buffer edit")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"Saved at",), timeout=3.0):
                raise AssertionError("shared-buffer undo did not persist from Pane 2")
            os.write(master, b"\x1c2")
            if not wait_for_pane_fragments(2, ("Scene One passage.",), timeout=3.0):
                raise AssertionError("Pane 2 lost its Scene One view after shared undo")

            for pane_number, scene_title, marker in (
                (2, "Scene One", "PANE-TWO-EDIT"),
                (3, "Scene Two", "PANE-THREE-EDIT"),
            ):
                os.write(master, b"\x1c" + str(pane_number).encode())
                passage = "Scene One passage." if scene_title == "Scene One" else "Scene Two passage."
                if not wait_for_pane_fragments(pane_number, (passage, marker), timeout=3.0):
                    raise AssertionError(f"pane {pane_number} lost {scene_title}'s identity or edits")

            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after the three-pane workflow")
            print("PTY three-pane author journey passed: independent editors, cross-pane clipboard, scene moves, and saved prose.")
            return

        if split_workspace_switch:
            if not wait_for_workspace_title("Editor", timeout=0.25):
                show_outline_tree_presentation()
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0):
                    raise AssertionError("Enter did not open the selected manuscript document")

            # Split the actual editor, then change only the new pane to the
            # interactive Outline workspace through the normal View menu.
            os.write(master, b"\x1cV")
            if not wait_for_screen_fragments((b"Split side-by-side",), timeout=3.0):
                raise AssertionError("window prefix did not create the second editor pane")
            os.write(master, b"\x1c2")  # Splitting retains focus on pane 1.
            if not wait_for_focused_pane(2, timeout=3.0):
                raise AssertionError("the new pane could not receive explicit focus")
            menu_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)
            if not wait_for_screen_fragments((b"Switch View",), menu_start, timeout=3.0):
                raise AssertionError("View menu did not offer Switch View in a split editor")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Switch View >",), menu_start, timeout=3.0):
                raise AssertionError("Switch View selector did not open in the focused pane")
            os.write(master, b"Outline\r")
            if not wait_for_screen_fragments(
                (b"Pane 1", b"Editor", b"Pane 2", b"Outline", b"Arrival"),
                menu_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "split pane did not show a functional Outline alongside the manuscript; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if not wait_for_pane_title(2, "Outline", timeout=1.0):
                raise AssertionError("Switch View left Pane 2 on its scratch buffer")

            # Scene Cards is also the full functional workspace in a pane:
            # toggle the selected scene's publication inclusion, then return
            # to the interactive Outline through its ordinary View menu.
            cards_menu_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C" * 5)
            if not wait_for_screen_fragments((b"Show Scene Cards",), cards_menu_start, timeout=3.0):
                raise AssertionError("View menu did not offer Scene Cards in the split Outline")
            select_visible_menu_item("Show Scene Cards")
            os.write(master, b"\r")
            if not wait_for_pane_title(2, "Scene Cards", timeout=3.0):
                raise AssertionError("split pane did not render the normal Scene Cards workspace")
            # Scene Cards preserves the chapter selection from Outline. Move
            # from that structural header to the first scene before invoking
            # a scene-only inclusion action.
            selected_arrival = False
            for _ in range(4):
                card_region = current_pane_text(2) or ""
                selected_card = next(
                    (row.strip() for row in card_region.splitlines() if row.strip().startswith("▸")),
                    "",
                )
                if "Arrival" in selected_card:
                    selected_arrival = True
                    break
                direction = b"\x1b[A" if "Later" in selected_card else b"\x1b[B"
                os.write(master, direction)
                read_for(0.25)
            if not selected_arrival:
                raise AssertionError(
                    "Scene Cards did not select the Arrival card; selected row: "
                    + repr(selected_card)
                )
            # Invoke the named author command: a machine's configured keymap
            # may intentionally replace the implicit Space fallback. Confirm
            # the command acts on this pane's selected Arrival card, not just
            # that the two collection labels remain visible.
            open_global_menu_category("Outline")
            select_visible_menu_item("Include / Exclude")
            inclusion_start = len(output)
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                ("Moved “Arrival” to Excluded".encode("utf-8"),), inclusion_start, timeout=3.0
            ):
                raise AssertionError(
                    "Scene Cards inclusion command did not report excluding the selected Arrival card; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            cards_outline_menu = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C" * 5)
            if not wait_for_screen_fragments((b"Show Outline Tree",), cards_outline_menu, timeout=3.0):
                raise AssertionError("View menu did not offer Outline from split Scene Cards")
            select_visible_menu_item("Show Outline Tree")
            os.write(master, b"\r")
            if not wait_for_pane_title(2, "Outline", timeout=3.0):
                raise AssertionError("the split Scene Cards pane did not return to interactive Outline")

            # Switch View lists all registered workspaces. Check another
            # substantive view inside this pane and return using the same UI.
            character_view_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C" * 5)
            if not wait_for_screen_fragments((b"Switch View",), character_view_start, timeout=3.0):
                raise AssertionError("Switch View disappeared in a split Outline")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Switch View >",), character_view_start, timeout=3.0):
                raise AssertionError("Switch View selector did not open in the split pane")
            os.write(master, b"Characters\r")
            if not wait_for_pane_title(2, "Characters", timeout=3.0) or not wait_for_screen_fragments(
                (b"Mira Vale",), character_view_start, timeout=3.0
            ):
                raise AssertionError(
                    "registered Characters workspace was not functional in the split pane; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "\noutput tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1600:]))
                )
            return_outline_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C" * 5)
            select_visible_menu_item("Switch View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Switch View >",), return_outline_start, timeout=3.0):
                raise AssertionError(
                    "Switch View could not be reopened from Characters; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"Outline\r")
            if not wait_for_pane_title(2, "Outline", timeout=3.0) or not wait_for_screen_fragments(
                (b"Arrival",), return_outline_start, timeout=3.0
            ):
                raise AssertionError("Characters pane could not return to the functional Outline")

            # Pane 2 selects Later by identity. Pane 1 then inserts a scene
            # before it; returning to pane 2 must still select Later rather
            # than the item that inherited its old row number.
            if not move_outline_selection_until(lambda row: "Later" in row, "down"):
                raise AssertionError("pane 2 could not select the Later scene before leaving it")
            os.write(master, b"\x1c1")
            if not wait_for_screen_fragments((b"Pane 1", b"Editor", b"Arrival"), timeout=3.0):
                raise AssertionError("pane 1 did not restore its manuscript editor")
            primary_outline_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C" * 5)
            select_visible_menu_item("Switch View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Switch View >",), primary_outline_start, timeout=3.0):
                raise AssertionError(
                    "pane 1 could not open Switch View from the manuscript editor; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "\noutput tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1200:]))
                )
            os.write(master, b"Outline\r")
            if not wait_for_pane_title(1, "Outline", timeout=3.0) or not wait_for_screen_fragments(
                (b"Arrival",), primary_outline_start, timeout=3.0
            ):
                raise AssertionError("pane 1 did not restore Arrival in the interactive outline")
            if not wait_for_screen_absence(b"Switch View >", timeout=3.0) or not wait_for_pane_fragments(
                1, ("Arrival",), timeout=3.0
            ):
                raise AssertionError(
                    "pane 1 did not finish rendering the interactive Outline after Switch View; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            if not move_outline_selection_until_in_pane(
                1, lambda row: "Chapter One" in row, "down", attempts=8
            ):
                raise AssertionError(
                    "pane 1 could not select its chapter before collapsing it; pane: "
                    + repr(current_pane_text(1))
                    + "; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b[D")
            if not wait_for_pane_fragments(1, ("\u25b8 Chapter One",), timeout=3.0):
                raise AssertionError("Left did not collapse the chapter in pane 1")
            collapsed_pane = current_pane_text(1) or ""
            if "Arrival" in collapsed_pane or "Later" in collapsed_pane:
                raise AssertionError("pane 1 still displayed scene rows from its collapsed chapter")
            if not wait_for_pane_fragments(
                2, ("[ ] Later", "Scene: Later"), timeout=3.0
            ):
                raise AssertionError(
                    "collapsing pane 1 changed pane 2's expansion or selected-item details"
                )
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(
                2, ("Outline",), timeout=3.0
            ) or not wait_for_pane_fragments(2, ("[ ] Later", "Scene: Later"), timeout=3.0):
                raise AssertionError("focusing pane 2 lost its independently expanded Later selection")
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(
                1, ("Outline",), timeout=3.0
            ):
                raise AssertionError("pane 1 did not regain explicit keyboard focus")
            os.write(master, b"\x1b[C")
            if not wait_for_pane_fragments(1, ("[ ] Arrival", "[ ] Later"), timeout=3.0):
                raise AssertionError("Right did not restore pane 1's expanded scene rows")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Arrival" in row, "down", attempts=8
            ):
                raise AssertionError(
                    "pane 1 could not expand its chapter and reselect Arrival; pane: "
                    + repr(current_pane_text(1))
                    + "; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            os.write(master, b"\x00")  # Ctrl+Space selects Arrival only in pane 1.
            if not wait_for_pane_fragments(1, ("[x] Arrival", "[ ] Later"), timeout=3.0):
                raise AssertionError("Ctrl+Space did not mark Arrival in pane 1")
            if not wait_for_pane_fragments(2, ("[ ] Arrival", "[ ] Later"), timeout=3.0):
                raise AssertionError("pane 1's bulk selection leaked into pane 2")
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, ("Outline",), timeout=3.0):
                raise AssertionError("pane 2 could not receive focus for its own bulk selection")
            os.write(master, b"\x00")
            if not wait_for_pane_fragments(2, ("[ ] Arrival", "[x] Later"), timeout=3.0):
                raise AssertionError("Ctrl+Space did not independently mark Later in pane 2")
            if not wait_for_pane_fragments(1, ("[x] Arrival", "[ ] Later"), timeout=3.0):
                raise AssertionError("pane 2's selection changed inactive pane 1's marks")
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(1, ("Outline",), timeout=3.0):
                raise AssertionError("pane 1 lost focus after independent bulk selections")
            if not wait_for_pane_fragments(1, ("[x] Arrival", "[ ] Later"), timeout=3.0):
                raise AssertionError("returning to pane 1 lost its own bulk selection")
            if not wait_for_pane_fragments(2, ("[ ] Arrival", "[x] Later"), timeout=3.0):
                raise AssertionError("inactive pane 2 lost its own bulk selection")

            insertion_start = len(output)
            menu_start = open_outline_menu()
            select_visible_menu_item("New Scene")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"enter a title",), menu_start, timeout=3.0):
                raise AssertionError("primary outline could not create a scene before the row shift")
            os.write(master, b"Interlude\r")
            if not wait_for_screen_fragments((b"Interlude",), insertion_start, timeout=3.0):
                raise AssertionError("inserted scene did not appear in the primary outline")
            inserted_outline = current_pane_text(1) or ""
            inserted_positions = tuple(
                inserted_outline.find(title)
                for title in ("Arrival", "Interlude", "Later")
            )
            if not (0 <= inserted_positions[0] < inserted_positions[1] < inserted_positions[2]):
                raise AssertionError(
                    "New Scene should insert after the selected Arrival and before Later; "
                    f"pane text: {inserted_outline!r}"
                )
            # The inactive pane keeps its independent viewport anchored while
            # the row moves below that viewport; its selected identity remains
            # visible in the pane's details and is revealed again on focus.
            if not wait_for_pane_fragments(2, ("Scene: Later",), timeout=3.0):
                raise AssertionError(
                    "inserting a row in the focused Outline changed the unfocused Outline's "
                    "selected item before focus returned; pane: "
                    + repr(current_pane_text(2))
                    + "; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            reorder_start = len(output)
            menu_start = open_outline_menu()
            select_visible_menu_item("Move Item Earlier")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Interlude",), reorder_start, timeout=3.0):
                raise AssertionError("the newly created scene could not be reordered before Later")
            os.write(master, b"\x1c2")
            identity_restore_start = len(output)
            if not wait_for_pane_title(2, "Outline", timeout=3.0) or not wait_for_screen_fragments(
                (b"Later",), identity_restore_start, timeout=3.0
            ):
                raise AssertionError("pane 2 lost its Later selection after the outline rows shifted")
            os.write(master, b"\r")
            if not wait_for_pane_title(2, "Later", timeout=3.0) or not wait_for_screen_fragments(
                (b"Mira found the sealed letter.",), identity_restore_start, timeout=3.0
            ):
                raise AssertionError(
                    "pane 2 restored a row number instead of the selected Later scene; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "\noutput tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1200:]))
                )
            pane_outline_start = len(output)
            open_global_menu_category("View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Switch View >",), pane_outline_start, timeout=3.0):
                raise AssertionError("pane 2 could not return from Later to its outline")
            os.write(master, b"Outline\r")
            if not wait_for_pane_title(2, "Outline", timeout=3.0) or not wait_for_screen_fragments(
                (b"Later",), pane_outline_start, timeout=3.0
            ):
                raise AssertionError("pane 2 did not retain the Later selection after reopening Outline")

            # Pane management remains available from the Outline workspace
            # through the named View menu, not only while editing prose.
            outline_view_menu = len(output)
            open_global_menu_category("View")
            if not wait_for_screen_fragments((b"Split side-by-side",), outline_view_menu, timeout=3.0):
                raise AssertionError("View > Split side-by-side disappeared in the Outline workspace")
            select_visible_menu_item("Split side-by-side")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Pane 3", b"Outline"), outline_view_menu, timeout=3.0):
                raise AssertionError("Outline could not be split from its ordinary View menu")
            os.write(master, b"\x1c3\x1cX")
            if not wait_for_screen_fragments((b"Pane 2", b"Outline"), outline_view_menu, timeout=3.0):
                raise AssertionError("closing the temporary third pane did not restore the Outline pane")

            # Open a different scene from the secondary interactive Outline.
            # Its new document identity must replace that pane's prior editor
            # target, so leaving and returning does not silently reopen the
            # scene that was present when the pane was first split.
            pane_outline_start = len(output)
            os.write(master, b"\x1c2")
            if not wait_for_screen_fragments((b"Focused pane 2", b"Outline", b"Later"), pane_outline_start, timeout=3.0):
                raise AssertionError("secondary pane did not restore its interactive Outline")
            os.write(master, b"\x1b[H")
            read_for(0.25)
            if not move_outline_selection_until_in_pane(
                2, lambda row: "Later" in row, "down"
            ):
                raise AssertionError("the independent Outline could not navigate to the Later scene")
            editor_start = len(output)
            os.write(master, b"\r")
            if not wait_for_pane_title(2, "Later", timeout=3.0) or not wait_for_screen_fragments(
                (b"Mira found the sealed letter.",), editor_start, timeout=3.0
            ):
                raise AssertionError(
                    "opening a second scene from the split Outline did not enter that scene's editor; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b" The second pane retained its newly opened scene. ")
            save_start = len(output)
            open_global_menu_category("File")
            select_visible_menu_item("Save Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Saved at",), save_start, timeout=5.0):
                raise AssertionError(
                    "the scene opened from the split Outline did not save; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )

            os.write(master, b"\x1c1")
            if not wait_for_screen_fragments((b"Focused pane 1", b"Editor", b"Arrival"), timeout=3.0):
                raise AssertionError("focusing pane 1 did not restore its editor workspace")
            os.write(master, b"\x1c2")
            if not wait_for_screen_fragments((b"Focused pane 2", b"Later", b"retained"), timeout=3.0):
                raise AssertionError(
                    "focusing pane 2 did not restore the independently opened and saved scene; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )

            # Return pane 2 to Outline and verify a named structural command
            # remains available after switching back from an editor document.
            pane_outline_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C" * 5)
            if not wait_for_screen_fragments((b"Switch View",), pane_outline_start, timeout=3.0):
                raise AssertionError("View did not offer Switch View from the secondary editor")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Switch View >",), pane_outline_start, timeout=3.0):
                raise AssertionError("Switch View did not open in the secondary pane")
            os.write(master, b"Outline\r")
            if not wait_for_screen_fragments((b"Pane 2", b"Outline", b"Later"), pane_outline_start, timeout=3.0):
                raise AssertionError("secondary pane did not return to the interactive Outline")
            menu_start = open_outline_menu()
            select_visible_menu_item("New Chapter")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), menu_start, timeout=3.0):
                raise AssertionError("Outline > New Chapter was unavailable in a split pane")
            os.write(master, b"Pane Workflow Chapter\r")
            if not wait_for_screen_fragments((b"Pane Workflow Chapter",), menu_start, timeout=3.0):
                raise AssertionError("new chapter was not visible in the focused Outline pane")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after split workspace authoring")
            print("PTY split-workspace workflow passed: editor and interactive Outline retained independent pane contexts and Outline actions.")
            return

        if research_context_menu:
            if not wait_for_screen_fragments((b"Scene Cards", b"Research Context Menu"), timeout=5.0):
                raise AssertionError(
                    "the project did not open into its saved authoring workspace; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            view_start = open_global_menu_category("View")
            if not wait_for_screen_fragments((b"Switch View",), view_start, timeout=2.0):
                raise AssertionError("View menu did not expose Switch View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Switch View >",), view_start, timeout=3.0):
                raise AssertionError("Switch View did not open its workspace selector")
            for character in "Research":
                os.write(master, character.encode("utf-8"))
                read_for(0.04)
            os.write(master, b"\r")
            if not wait_for_workspace_title("Research", timeout=3.0):
                raise AssertionError("Switch View > Research did not open the Research workspace")

            research_start = open_global_menu_category("Research")
            if not wait_for_screen_fragments(
                ("Research · actions".encode(), b"New Research Note", b"Import Reading Document"),
                research_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "the focused Research workspace did not expose its contextual menu; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            select_visible_menu_item("New Research Note")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Create a research note",), research_start, timeout=3.0):
                raise AssertionError("Research > New Research Note did not dispatch its author-facing title prompt")
            os.write(master, b"Harbour Notes\r")
            if not wait_for_screen_fragments((b"Created research note", b"Harbour Notes"), research_start, timeout=3.0):
                raise AssertionError("the Research contextual action did not create the selected note")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after the Research contextual workflow")
            print("PTY contextual Research workflow passed: visible root menu created a persistent research note.")
            return

        if split_research_context:
            show_outline_tree_presentation()
            if not move_outline_selection_until(lambda row: "Scene One" in row, "down"):
                raise AssertionError("Scene One was not selectable before splitting the workspace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"PRIMARY-PANE-ANCHOR",), timeout=3.0):
                raise AssertionError("Scene One did not open in the primary pane")

            start = open_global_menu_category("View")
            select_visible_menu_item("Split side-by-side")
            os.write(master, b"\r")
            if not wait_for_pane_title(2, "Scratch buffer", timeout=3.0):
                raise AssertionError("the secondary editor pane did not open")

            # Split retains focus in the source pane. Explicitly select pane 2
            # before opening a different scene or changing its workspace.
            os.write(master, b"\x1c2")
            if not wait_for_screen_fragments((b"Focused pane 2",), timeout=3.0):
                raise AssertionError("the new pane did not receive focus before opening Scene Two")

            start = open_global_menu_category("Navigate")
            select_visible_menu_item("Open Scene in Focused Pane…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Scene in Focused Pane", b"Scene Two"), start, timeout=3.0):
                raise AssertionError("the secondary pane could not select a distinct scene")
            os.write(master, b"\x1b[B\r")
            if not wait_for_pane_title(2, "Scene Two", timeout=3.0) or not wait_for_screen_fragments(
                (b"SECONDARY-PANE-ANCHOR",), start, timeout=3.0
            ):
                raise AssertionError("Scene Two did not become the secondary pane's document")

            start = open_global_menu_category("View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Switch View >",), start, timeout=3.0):
                raise AssertionError("the secondary pane could not open Switch View")
            os.write(master, b"Research\r")
            if not wait_for_pane_title(2, "Research", timeout=3.0):
                raise AssertionError(
                    "Research did not open in the focused secondary pane; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )

            # Pane cycling belongs to the shared application layer, so it
            # remains available while a non-editor workspace occupies pane 2.
            os.write(master, b"\x1c\t")
            if not wait_for_screen_fragments((b"Focused next window",), timeout=3.0) or not wait_for_pane_title(
                1, "Editor", timeout=3.0
            ):
                raise AssertionError("prefix + Tab could not leave a Research pane")
            os.write(master, b"\x1c\t")
            if not wait_for_screen_fragments((b"Focused next window",), timeout=3.0) or not wait_for_pane_title(
                2, "Research", timeout=3.0
            ):
                raise AssertionError("prefix + Tab could not return to the Research pane")

            start = open_global_menu_category("Research")
            select_visible_menu_item("New Research Note")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Create a research note",), start, timeout=3.0):
                raise AssertionError("the secondary Research context did not expose its note dialogue")
            os.write(master, b"Secondary Pane Research\r")
            if not wait_for_screen_fragments((b"Created research note", b"Secondary Pane Research"), start, timeout=3.0):
                raise AssertionError("the secondary pane's Research menu did not create its note")

            os.write(master, b"\x1c1")
            if not wait_for_screen_fragments((b"Focused pane 1",), timeout=3.0) or not wait_for_pane_title(
                1, "Editor", timeout=3.0
            ) or not wait_for_screen_fragments((b"PRIMARY-PANE-ANCHOR",), timeout=3.0):
                raise AssertionError(
                    "pane 1 lost its independent editor while pane 2 was in Research; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1c2")
            if not wait_for_screen_fragments((b"Focused pane 2",), timeout=3.0) or not wait_for_pane_title(
                2, "Research", timeout=3.0
            ) or not wait_for_screen_fragments((b"Secondary Pane Research",), timeout=3.0):
                raise AssertionError("pane 2 did not restore its independent Research workspace")

            start = open_global_menu_category("View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Switch View >",), start, timeout=3.0):
                raise AssertionError("the secondary pane could not return to its scene editor")
            os.write(master, b"Editor\r")
            if not wait_for_pane_title(2, "Scene Two", timeout=3.0) or not wait_for_screen_fragments(
                (b"SECONDARY-PANE-ANCHOR",), start, timeout=3.0
            ):
                raise AssertionError("the secondary pane did not restore Scene Two after Research")
            os.write(master, b"\x1b[F SECONDARY-EDITOR-EDIT\x13")
            if not wait_for_screen_fragments((b"SECONDARY-EDITOR-EDIT", b"Saved at"), timeout=4.0):
                raise AssertionError("the secondary editor did not accept and save its own document edit")
            os.write(master, b"\x1c1")
            if not wait_for_pane_title(1, "Editor", timeout=3.0) or not wait_for_screen_fragments(
                (b"PRIMARY-PANE-ANCHOR",), timeout=3.0
            ):
                raise AssertionError("returning from pane 2 changed pane 1's independent document")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the mixed-workspace pane workflow did not exit cleanly")
            print("PTY mixed-workspace pane workflow passed: independent editors and contextual Research actions coexist across focus changes.")
            return

        if no_function_authoring:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=0.25):
                if not wait_for_workspace_title("Outline", timeout=5.0):
                    raise AssertionError("neither Outline nor Editor opened for the no-function-key workflow; screen: " + repr(terminal_snapshot(output, 24, 80)))
                os.write(master, b"\r")  # Enter opens the selected manuscript item.
            if not wait_for_workspace_title("Editor", timeout=5.0):
                    raise AssertionError("Enter did not open the selected manuscript in the editor")
            os.write(master, b"\r")
            read_for(0.1)
            os.write(master, b"The author-facing keyboard path works.")
            read_for(0.35)
            os.write(master, b"\x13")  # Ctrl+S saves after all prose input is delivered.
            if not wait_for_screen_fragments((b"author-facing",), timeout=3.0):
                raise AssertionError("editor did not accept the author text; screen: " + repr(terminal_snapshot(output, 24, 80)))
            if not wait_for_screen_fragments((b"SAVED",), timeout=4.0):
                raise AssertionError("Ctrl+S did not report that the manuscript was saved; screen: " + repr(terminal_snapshot(output, 24, 80)))
            find_start = len(output)
            os.write(master, b"\x06")  # Ctrl+F opens Find.
            if not wait_for_screen_fragments((b"Enter: Find",), find_start, timeout=3.0):
                raise AssertionError("Ctrl+F did not open Find")
            os.write(master, b"author-facing")
            os.write(master, b"\r")
            close_find_start = len(output)
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"Find panel closed",), close_find_start, timeout=3.0):
                raise AssertionError("Esc did not close the Find panel")
            read_for(0.25)
            escape_start = len(output)
            os.write(master, b"\x1b\x1b")  # idle Escape must leave the editor view unchanged.
            if not wait_for_workspace_title("Editor", timeout=3.0):
                raise AssertionError("idle Esc unexpectedly changed the editor view")
            if b"Returned to Outline" in output[escape_start:]:
                raise AssertionError("idle Esc performed an implicit Outline navigation")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("View > Show Outline Tree did not switch from the editor")
            menu_start = len(output)
            os.write(master, b"\x1f")  # Ctrl+/ control byte; Crossterm presents Ctrl+7.
            if not wait_for_screen_fragments(("File · actions".encode(), b"New Project"), menu_start, timeout=3.0):
                raise AssertionError("Ctrl+/ did not open the File menu from Outline; screen: " + repr(terminal_snapshot(output, 24, 80)))
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"Menu closed",), menu_start, timeout=3.0):
                raise AssertionError("Esc did not cancel the menu and restore Outline")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("Ctrl+Q did not exit from Outline cleanly; screen: " + repr(terminal_snapshot(output, 24, 80)))
            print("PTY no-function-key author workflow passed: Enter opens, Ctrl+S saves, Ctrl+F finds, Esc closes Find, idle Esc preserves the editor, View opens Outline, Ctrl+Q exits.")
            return
        if dirty_find_navigation:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError("the initial manuscript did not open in the Editor")
            os.write(master, b"Unsaved source edit")
            if not wait_for_screen_fragments((b"Unsaved source edit",), timeout=3.0):
                raise AssertionError("the focused source manuscript did not accept the unsaved edit")
            find_start = len(output)
            os.write(master, b"\x06")
            if not wait_for_screen_fragments((b"Enter: Find",), find_start, timeout=3.0):
                raise AssertionError("Ctrl+F did not open Find while the source was dirty")
            navigation_start = len(output)
            # F4 is the documented terminal-safe alternative to Alt+S for
            # cycling scope. Three steps select the complete manuscript.
            os.write(master, b"target phrase")
            if not wait_for_screen_fragments((b"target phrase",), navigation_start, timeout=3.0):
                raise AssertionError("Find did not accept the query before scope navigation")
            for expected_scope in (
                b"Search in: Open scenes",
                b"Search in: Chapter: Chapter One",
                b"Search in: All scenes",
            ):
                os.write(master, b"\x1b[14~")
                if not wait_for_screen_fragments((expected_scope,), navigation_start, timeout=2.0):
                    raise AssertionError(
                        "F4 did not advance Find scope to " + expected_scope.decode("utf-8")
                        + "; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
            if not wait_for_screen_fragments((b"Search in: All scenes",), timeout=2.0):
                raise AssertionError(
                    "Find scope shortcut did not select the all-manuscript scope: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            if not wait_for_pane_title(1, "Target Scene", timeout=5.0):
                raise AssertionError(
                    "Find did not open the matching scene in the focused pane; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_screen_fragments((b"The target phrase appears here.",), navigation_start, timeout=3.0):
                raise AssertionError("the matching scene body was not displayed after navigation")
            close_find_start = len(output)
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"Find panel closed",), close_find_start, timeout=3.0):
                raise AssertionError("Find did not close after opening the target scene")
            save_start = len(output)
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"[SAVED]", b"SAVED"), save_start, timeout=5.0):
                raise AssertionError(
                    "Save did not persist the dirty source and target workflow; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after dirty Find navigation")
            print("PTY dirty Find navigation passed: a dirty focused manuscript remained cached while the target scene opened, and both documents saved cleanly.")
            return
        if editor_viewport_restore:
            if not wait_for_screen_fragments((b"LINE-40", b"VISIBLE-INSERTION"), timeout=5.0):
                raise AssertionError("the saved cursor line did not return in the restored editor viewport")
            rows = terminal_snapshot(output, 24, 80)
            line39 = next((index for index, row in enumerate(rows) if "LINE-39" in row), None)
            line40 = next((index for index, row in enumerate(rows) if "LINE-40" in row), None)
            if line39 is None or line40 is None or line40 <= line39:
                raise AssertionError(
                    "reopening restored the cursor line without preceding manuscript context; "
                    + repr(rows)
                )
            pane_header = next(
                (index for index, row in enumerate(rows) if "Pane 1 · Editor" in row), None
            )
            if pane_header is None or line40 - pane_header < 3:
                raise AssertionError(
                    "the restored cursor returned at the top edge instead of its prior relative screen position; "
                    + repr(rows)
                )
            expected_cursor_row_path = os.path.join(isolated_home, "expected-viewport-cursor-row.txt")
            expected_cursor_row = int(open(expected_cursor_row_path, encoding="utf-8").read())
            marker_row = next(
                (index for index, row in enumerate(rows) if "QRSTUVWXYZ" in row),
                None,
            )
            if marker_row != expected_cursor_row:
                raise AssertionError(
                    f"the cursor's relative terminal row changed across project reopen: expected {expected_cursor_row}, got {marker_row}; "
                    + repr(rows)
                )
            before_resize = terminal_snapshot(output, 24, 80)
            resize_output_start = len(output)
            set_size(master, 36, 120)
            read_for(0.35)
            enlarged_rows = terminal_snapshot(
                output[resize_output_start:], 36, 120, initial=before_resize
            )
            if not any("LINE-40" in row for row in enlarged_rows) or not any(
                "VISIBLE-INSERTION" in row for row in enlarged_rows
            ):
                raise AssertionError(
                    "the restored cursor line disappeared after terminal enlargement; "
                    + repr({"before": rows, "after": enlarged_rows})
                )
            resize_output_start = len(output)
            set_size(master, 24, 80)
            read_for(0.35)
            restored_rows = terminal_snapshot(
                output[resize_output_start:], 24, 80, initial=enlarged_rows
            )
            if not any("LINE-40" in row for row in restored_rows) or not any(
                "VISIBLE-INSERTION" in row for row in restored_rows
            ):
                raise AssertionError(
                    "the restored cursor context disappeared after returning to 80x24: "
                    + repr(restored_rows)
                )
            print("PTY viewport restore passed: prior context and cursor screen position survive close/reopen and resize.")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("restored viewport test application did not exit cleanly")
            return
        if editor_viewport:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError(
                    "long manuscript did not open in the Editor; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if not wait_for_screen_fragments((b"LINE-00",), timeout=3.0):
                raise AssertionError("first long-document line was not initially visible")
            os.write(master, b"\x1cV")
            if not wait_for_pane_title(2, "Scratch buffer", timeout=4.0):
                raise AssertionError("viewport restoration setup could not create an adjacent pane")
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(1, ("Editor",), timeout=3.0):
                raise AssertionError("viewport restoration setup could not return focus to the manuscript pane")
            for _ in range(40):
                os.write(master, b"\x1b[B")
                read_for(0.025)
            if not wait_for_screen_fragments((b"LINE-40",), timeout=3.0):
                raise AssertionError(
                    "cursor navigation did not scroll the long manuscript; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if any("LINE-00" in row for row in terminal_snapshot(output, 24, 80)):
                raise AssertionError("the viewport remained anchored at the document start")

            # A terminal resize must recalculate wrapping and retain the active
            # cursor line in view at both the larger and original dimensions.
            set_size(master, 36, 120)
            read_for(0.5)
            if not any("LINE-40" in row for row in terminal_snapshot(output, 36, 120)):
                raise AssertionError("the cursor line disappeared after enlarging the terminal")
            set_size(master, 24, 80)
            read_for(0.5)
            if not any("LINE-40" in row for row in terminal_snapshot(output, 24, 80)):
                raise AssertionError("the cursor line disappeared after restoring 80x24")

            for character in "VISIBLE-INSERTION":
                os.write(master, character.encode("utf-8"))
                read_for(0.04)
            if not wait_for_screen_fragments((b"VISIBLE-INSERTION", b"LINE-40"), timeout=7.0):
                raise AssertionError("text insertion at the scrolled cursor was not visible")
            os.write(master, b"\x13")  # Ctrl+S
            if not wait_for_screen_fragments((b"[SAVED]",), timeout=4.0):
                raise AssertionError("the scrolled editor did not save its insertion")
            # Keep generating ordinary key input longer than the autosave
            # debounce window. The on-disk manuscript must be updated before
            # quit, proving continuous typing cannot postpone protection.
            continuous_marker = "CONTINUOUS-TYPING-AUTOSAVE"
            for character in continuous_marker + "0123456789QRSTUVWXYZ":
                os.write(master, character.encode("ascii"))
                read_for(0.075)
            manuscript_files = list((pathlib.Path(project) / "manuscript").glob("*.md"))
            persisted_during_session = any(
                continuous_marker in manuscript.read_text(encoding="utf-8")
                for manuscript in manuscript_files
            )
            if not persisted_during_session:
                raise AssertionError(
                    "continuous typing was not autosaved to the manuscript before exit"
                )
            os.write(master, b"\x13")  # Persist the tail after checking bounded autosave.
            if not wait_for_screen_fragments((b"[SAVED]",), timeout=4.0):
                raise AssertionError("the continuous-typing tail did not save cleanly")
            rows = terminal_snapshot(output, 24, 80)
            cursor_row = next(
                (index for index, row in enumerate(rows) if "QRSTUVWXYZ" in row),
                None,
            )
            if cursor_row is None:
                raise AssertionError("could not locate the saved cursor context for reopen comparison")
            with open(
                os.path.join(isolated_home, "expected-viewport-cursor-row.txt"),
                "w",
                encoding="utf-8",
            ) as expected_row_file:
                expected_row_file.write(str(cursor_row))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after saving the scrolled edit")
            print("PTY editor viewport passed: cursor-following, resize and saved insertion work in a long manuscript.")
            return

        if desktop_paste:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError("desktop-paste fixture did not open in the manuscript editor")
            # This is the bracketed-paste protocol emitted by terminal desktop
            # paste actions (including paste from a host clipboard over SSH).
            paste_text = (
                b"\x1b[200~Pasted **bold** and *italic*.\n\n"
                b"An &amp; entity.\n\n| Name | Value |\n| --- | --- |\n| Ada | 42 |\x1b[201~"
            )
            os.write(master, paste_text)
            if not wait_for_screen_fragments(
                (b"Pasted bold and italic.", b"An &amp; entity.", b"| Name | Value |"),
                timeout=4.0,
            ):
                raise AssertionError(
                    "terminal desktop paste was not rendered in the active manuscript buffer: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            visible = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "**bold**" in visible or "*italic*" in visible:
                raise AssertionError(
                    "Markdown Bold/Italic delimiters leaked after bracketed paste: " + repr(visible)
                )
            assert_sgr_style_before(
                output, "bold", 1, "Bold after bracketed desktop paste with fallback content"
            )
            assert_sgr_style_before(
                output, "italic", 3, "Italic after bracketed desktop paste with fallback content"
            )
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"[SAVED]",), timeout=4.0):
                raise AssertionError("desktop-pasted manuscript text did not save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after desktop paste")
            print(
                "PTY desktop clipboard paste passed: inline formatting rendered with SGR, "
                "unsupported table/entity source preserved, and manuscript saved."
            )
            return
        if rendered_newlines:
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError("newline fixture did not open in the editor")
            for _ in range(6):
                os.write(master, b"\x1b[B")
                read_for(0.08)
            os.write(master, b"X")
            read_for(0.4)
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            anchor = next((i for i, row in enumerate(rows) if "ALPHA bold" in row), None)
            caret = next((i for i, row in enumerate(rows) if "> X" in row), None)
            omega = next((i for i, row in enumerate(rows) if "OMEGA" in row), None)
            if anchor is None or caret != anchor + 6 or omega != anchor + 4:
                raise AssertionError("authored empty rows or caret moved unexpectedly: " + repr(rows))
            for keys in (b"\r", b"Y", b"\x7f", b"\x7f", b"\x1b[D", b"\x1b[3~", b"\x1a", b"\x19", b"\x1a"):
                os.write(master, keys)
                read_for(0.08)
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            anchor = next((i for i, row in enumerate(rows) if "ALPHA bold" in row), None)
            caret = next((i for i, row in enumerate(rows) if "> X" in row), None)
            if anchor is None or caret != anchor + 6:
                raise AssertionError("newline edits or undo/redo displaced the caret: " + repr(rows))
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"[SAVED]",), timeout=12.0):
                raise AssertionError("newline edit did not save: " + repr(terminal_snapshot(output, screen_rows, screen_columns)))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after newline edit")
            return
        if rendered_markdown_default:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError("semantic-rendering fixture did not open in the manuscript editor")
            visible = "\n".join(terminal_snapshot(output, 24, 80))
            expected = "Pasted &amp; Org text with bold and italic formatting."
            if expected not in visible:
                raise AssertionError("new-project editor did not show rendered prose: " + repr(terminal_snapshot(output, 24, 80)))
            if "**bold**" in visible or "*italic*" in visible:
                raise AssertionError("Markdown source delimiters leaked into the default writing view: " + repr(terminal_snapshot(output, 24, 80)))
            assert_sgr_style_before(output, "bold", 1, "rendered Bold in pasted/fallback manuscript")
            assert_sgr_style_before(output, "italic", 3, "rendered Italic in pasted/fallback manuscript")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after semantic-rendering verification")
            print("PTY semantic editor fallback passed: pasted text hides Bold/Italic delimiters and emits terminal SGR styles.")
            return

        if rendered_fallback_format:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError("pasted/fallback formatting fixture did not open in Editor")
            word, command, menu_command, delimiters = (
                ("BOLD", "bold", "Bold Selection", "**BOLD**")
                if rendered_fallback_bold
                else ("ITALIC", "italic", "Italic Selection", "*ITALIC*")
                if rendered_fallback_italic
                else ("UNDERLINE", "underline", "Underline Selection", "[UNDERLINE]{.underline}")
                if rendered_fallback_underline
                else ("STRIKE", "strikethrough", "Strikethrough Selection", "~~STRIKE~~")
            )
            os.write(master, b"\x1b[1;2C" * len(word))  # Select the visible word at the document start.
            read_for(0.2)
            if not rendered_remove_existing_format:
                os.write(master, b"\x10")
                palette_start = len(output)
                if not wait_for_screen_fragments((b"Command Palette",), palette_start, timeout=3.0):
                    raise AssertionError("command palette did not open for the formatting workflow")
                os.write(master, command.encode("ascii") + b"\r")
                if not wait_for_screen_absence(b"Command Palette", timeout=3.0):
                    raise AssertionError(f"{command.title()} command did not leave the command palette")
                read_for(0.3)
                rows = terminal_snapshot(output, 24, 80)
                visible = "\n".join(rows)
                if word not in visible or delimiters in visible:
                    raise AssertionError(f"{command.title()} command did not render selected pasted text: " + repr(rows))

            # The formatting command leaves the formatted range selected.
            # Invoke the contextual Format menu without changing that
            # selection: the same command must remove the semantic style.
            if rendered_remove_existing_format:
                remove_start = len(output)
                # Exercise the documented replacement for Ctrl+I on legacy
                # terminals: Alt+O opens Format, then the item mnemonic runs it.
                os.write(master, b"\x1bo" + command[0].encode("ascii"))
            else:
                remove_start = open_global_menu_category("Format")
                select_visible_menu_item(menu_command)
                os.write(master, b"\r")
            if not wait_for_screen_fragments((b"formatting updated",), remove_start, timeout=3.0):
                raise AssertionError(f"Format menu could not toggle {command.title()} off")
            read_for(0.3)
            rows = terminal_snapshot(output, 24, 80)
            visible = "\n".join(rows)
            if word not in visible or delimiters in visible:
                raise AssertionError(f"second {command.title()} command did not remove the selected formatting: " + repr(rows))
            os.write(master, b"\x1b[C")  # Expose the unformatted terminal rendering.
            read_for(0.2)
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"[SAVED]",), timeout=8.0):
                raise AssertionError("formatted pasted manuscript did not save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after formatting workflow")
            print(f"PTY formatting workflow passed: pasted-source {command.title()} renders with terminal style and saves canonical Markdown.")
            return

        if active_insertion_format:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError("active-format fixture did not open in Editor")
            inserted = (
                ("bold", "ALPHABOLD"),
                ("italic", "COMBOITALIC"),
                ("bold", "CHARLIEITALIC"),
                ("italic", "PLAINAFTERFORMAT"),
            )
            for command, text in inserted:
                os.write(master, b"\x10")
                if not wait_for_screen_fragments((b"Command Palette",), timeout=3.0):
                    raise AssertionError(f"palette did not open for active {command}")
                os.write(master, command.encode("ascii") + b"\r")
                if not wait_for_screen_absence(b"Command Palette", timeout=3.0):
                    raise AssertionError(f"active {command} command did not close the palette")
                for character in text.encode("ascii"):
                    os.write(master, bytes((character,)))
                    read_for(0.12)
            rows = terminal_snapshot(output, 24, 80)
            visible = "\n".join(rows)
            if "ALPHABOLDCOMBOITALICCHARLIEITALICPLAINAFTERFORMATplain" not in visible:
                raise AssertionError("active formatted text was not inserted at the caret: " + repr(rows))
            assert_sgr_style_before(output, "ALPHABOLD", 1, "active Bold insertion")
            assert_sgr_style_before(output, "COMBOITALIC", 1, "combined Bold and Italic insertion")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"[SAVED]",), timeout=8.0):
                raise AssertionError("active formatted text did not save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after active formatting")
            print("PTY active formatting passed: persistent Bold, combined Bold+Italic, then Italic-only typing saved and exited cleanly.")
            return

        if rendered_tabs_off or rendered_tabs_on:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError("tab-rendering fixture did not open in the manuscript editor")
            if rendered_tabs_on:
                os.write(master, b"\x10")
                if not wait_for_screen_fragments((b"Command Palette",), timeout=3.0):
                    raise AssertionError("formatting-mark command palette did not open")
                os.write(master, b"view.formatting-marks\r")
                if not wait_for_screen_fragments(("→".encode(),), timeout=3.0):
                    raise AssertionError("Show Formatting Marks did not expose the tab mark")
            rows = terminal_snapshot(output, 24, 80)
            manuscript_row = next((row for row in rows if "INDENTED-PROSE" in row), None)
            if manuscript_row is None:
                raise AssertionError("literal-tab manuscript line was absent from rendered terminal output: " + repr(rows))
            marker = manuscript_row.find(">")
            text_position = manuscript_row.index("INDENTED-PROSE")
            visual_indent = text_position - marker - 2
            if visual_indent != 4:
                raise AssertionError(f"tab indentation rendered as {visual_indent} columns, expected 4: {manuscript_row!r}")
            arrow_position = manuscript_row.find("→")
            if rendered_tabs_on and arrow_position < 0:
                raise AssertionError("Reveal Codes enabled but the tab mark was not rendered")
            if rendered_tabs_off and arrow_position >= 0:
                raise AssertionError("Reveal Codes disabled but a tab mark leaked into rendered prose")
            if arrow_position >= 0 and manuscript_row.index("INDENTED-PROSE") - arrow_position != 4:
                raise AssertionError("Reveal Codes changed the tab's rendered display columns")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after rendered-tab verification")
            print("PTY rendered tab check passed: literal tabs occupy four stable display columns with formatting marks off/on.")
            return
        if startup_chooser:
            if not wait_for_screen_fragments((b"Welcome to Writer's IDE", b"Resume Last Project", b"New Project", b"Don't show this again"), timeout=5.0):
                raise AssertionError("new-user startup chooser did not present the project actions")
            for _ in range(8):
                os.write(master, b"\x1b[B")
                read_for(0.03)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Startup chooser disabled",), timeout=5.0):
                raise AssertionError("the persistent startup opt-out did not resume the last project")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after startup chooser preference was saved")
            print("PTY startup chooser passed: first-run choices are visible and opting out resumes the last project.")
            return
        if startup_auto_resume:
            read_for(0.4)
            rows = terminal_snapshot(output, 24, 80)
            if any("Welcome to Writer's IDE" in row for row in rows):
                raise AssertionError("the persisted chooser opt-out was not honoured on the next launch")
            if not any("Outline" in row for row in rows):
                raise AssertionError("auto-resume did not open the recent project workspace: " + repr(rows))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after auto-resuming the previous project")
            print("PTY auto-resume passed: a persisted opt-out opens the last project without the chooser.")
            return
        if cursor_timeout_delayed or cursor_timeout_missing:
            if not wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=5.0):
                raise AssertionError(
                    "cursor-timeout fixture did not reach the startup chooser before dismissing it: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments(
                (b"Pane 1", b"Scene Cards \xc2\xb7 0", b"Book: Cursor Report Project"),
                timeout=5.0,
            ):
                raise AssertionError("cursor-timeout fixture did not reach the normal authoring workspace: " + repr(terminal_snapshot(output, 24, 80)))
            query_start = len(output)
            set_size(master, 30, 100)
            read_for(2.6 if cursor_timeout_delayed else 2.2)
            finished_pid, _ = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != 0:
                raise AssertionError("terminal resize caused WIDE to exit while handling cursor-report behavior")
            if b"\x1b[6n" in output[query_start:]:
                raise AssertionError("screen transition issued a cursor-position query that can time out")
            if not any("Scene Cards" in row for row in terminal_snapshot(output, 30, 100)):
                raise AssertionError("authoring workspace did not remain visible after terminal resize")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after cursor-report regression verification")
            print("PTY cursor-report check passed: delayed/missing terminal replies cannot block or terminate screen resize.")
            return

        if outline_mouse_selection:
            if not wait_for_screen_fragments((b"Outline", b"First Chapter", b"Second Chapter"), timeout=5.0):
                show_outline_tree_presentation()
            rows = terminal_snapshot(output, 24, 80)
            target_row = next(
                (index for index, row in enumerate(rows) if "Second Chapter" in row),
                None,
            )
            if target_row is None:
                raise AssertionError("Second Chapter was not visible in the outline: " + repr(rows))
            target_column = rows[target_row].find("Second Chapter")
            os.write(
                master,
                f"\x1b[<0;{target_column + 1};{target_row + 1}M".encode("ascii"),
            )
            if not wait_for_screen_fragments((b"Selected outline item",), timeout=2.0):
                raise AssertionError("outline mouse click did not select a document")
            deadline = time.monotonic() + 2.0
            selected_row = ""
            while time.monotonic() < deadline:
                rows = terminal_snapshot(output, 24, 80)
                selected_row = next(
                    (row for row in rows if "Second Chapter" in row and "▸" in row),
                    "",
                )
                if selected_row:
                    break
                read_for(0.05)
            if not selected_row:
                raise AssertionError(
                    "mouse click did not move outline selection to Second Chapter: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after outline mouse selection")
            print("PTY outline mouse selection passed: clicking a visible hierarchy row selects that item.")
            return

        if editor_mouse_selection:
            if not wait_for_screen_fragments((b"Editor", b"Arrival", b"The green door opened slowly."), timeout=5.0):
                raise AssertionError("the manuscript editor and selection fixture did not become visible")
            rows = terminal_snapshot(output, 24, 80)
            target_row = next(
                (index for index, row in enumerate(rows) if "The green door opened slowly." in row),
                None,
            )
            if target_row is None:
                raise AssertionError("the source sentence was not visible for mouse selection: " + repr(rows))
            source_row = rows[target_row]
            word_start = source_row.index("green")
            word_end = word_start + len("green")
            down = f"\x1b[<0;{word_start + 1};{target_row + 1}M".encode("ascii")
            drag = f"\x1b[<32;{word_end + 1};{target_row + 1}M".encode("ascii")
            release = f"\x1b[<0;{word_end + 1};{target_row + 1}m".encode("ascii")
            os.write(master, down + drag + release)
            os.write(master, b"\x03")  # Ctrl+C copies the mouse selection to WIDE's clipboard.
            if not wait_for_screen_fragments((b"Selection copied to the local clipboard",), timeout=3.0):
                raise AssertionError("mouse drag did not create a manuscript selection for copying")
            os.write(master, b"\x1b[1;5F\r\x16")  # Ctrl+End, newline, Ctrl+V.
            if not wait_for_screen_fragments((b"green",), timeout=3.0):
                raise AssertionError("the text selected with the mouse was not pasted into the manuscript")
            os.write(master, b"\x13")  # Ctrl+S.
            if not wait_for_screen_fragments((b"Saved at",), timeout=3.0):
                raise AssertionError("the mouse-selected passage could not be saved")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after mouse text selection")
            print("PTY manuscript mouse selection passed: a dragged word copied and pasted through WIDE's internal clipboard.")
            return

        if mouse_input_isolation:
            if not wait_for_screen_fragments((b"Editor", b"Arrival", b"Preserve this prose."), timeout=5.0):
                raise AssertionError("the manuscript editor did not open before mouse-input isolation")
            if b"?1000h" not in output or b"?1006h" not in output:
                raise AssertionError("terminal mouse reporting was not enabled in the manuscript editor")
            # Inject complete reports and reports delivered in separate PTY
            # reads. Real terminals may split CSI input across reads, so the
            # parser must not leak the continuation bytes into prose.
            for report in (
                (b"\x1b[<0;", b"12;", b"9M"),  # button press
                (b"\x1b[<0;", b"12;", b"9m"),  # button release
                (b"\x1b[<64;", b"12;", b"9M"),  # wheel event
            ):
                for fragment in report:
                    os.write(master, fragment)
                    read_for(0.04)
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"Saved at",), timeout=3.0):
                raise AssertionError("mouse-report isolation workflow did not save normally")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("mouse-report isolation workflow did not exit cleanly")
            print("PTY mouse-input isolation passed: complete or fragmented SGR reports do not contaminate prose while terminal mouse reporting is active.")
            return
        if backup_archive:
            start = len(output)
            os.write(master, b"\x1b[21~")  # File menu
            select_visible_menu_item("Back Up Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Back Up Project", b"Choose a separate destination",
                 b"Includes all project files and Git history"), start, timeout=3.0
            ):
                raise AssertionError("Back Up Project did not show the destination and privacy warning")
            os.write(master, b"\r")  # The archive filename/action control is focused on entry.
            if not wait_for_screen_fragments(
                (b"Project backup archive created at",), start, timeout=8.0
            ):
                raise AssertionError(
                    "whole-project backup did not report verified success; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after project backup")
            print("PTY whole-project backup passed: File > Back Up Project creates a verified archive.")
            return

        if backup_preferences:
            os.write(master, b"\x1b[21~")  # File menu
            select_visible_menu_item("Automatic Backup Preferences")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Automatic Backup Preferences", b"Periodic project backups: On",
                 b"Backup interval: 15 minutes"), timeout=3.0
            ):
                raise AssertionError(
                    "Automatic Backup Preferences did not display the saved policy; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b[C")  # turn periodic backups off
            os.write(master, b"\x1b[B")  # select interval
            os.write(master, b"\x1b[C")  # 15 -> 30 minutes
            os.write(master, b"\x1b[B" * 3)  # retention, destination, exit backup
            os.write(master, b"\x1b[C")  # turn backup on exit off
            os.write(master, b"\x1b[B")  # project-close backup
            os.write(master, b"\x1b[C")  # turn backup on close off
            os.write(master, b"\x1b[B")  # changed-only backup
            os.write(master, b"\x1b[C")  # turn changed-only off
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Saved editor preferences for this project",), timeout=3.0
            ):
                raise AssertionError("backup preferences did not save through the terminal UI")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("backup preferences workflow did not exit cleanly")
            print("PTY automatic backup preferences passed: File menu exposes periodic, interval, retention, destination, exit, close and changed-only controls; selections persist.")
            return

        if backup_status:
            os.write(master, b"\x1b[21~")  # File menu
            select_visible_menu_item("Backup Status")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Backup Status", b"Last successful backup:", b"Archive status: present",
                 b"Integrity was verified when WIDE created the archive"),
                timeout=4.0,
            ):
                raise AssertionError(
                    "Backup Status did not show its recorded verified archive; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"Current Scene",), timeout=3.0):
                raise AssertionError("Backup Status did not close back to the project")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("backup status workflow did not exit cleanly")
            print("PTY backup status passed: File menu reports the last recorded successful archive, its presence and creation-time verification boundary.")
            return

        if backup_exit:
            os.write(master, b"\x11")  # Ctrl+Q
            if not wait_for_screen_fragments(
                (b"Creating required exit backup", b"Esc cancels exit"),
                timeout=5.0,
            ):
                raise AssertionError(
                    "normal exit did not display its required backup progress state; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            deadline = time.monotonic() + 15.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("normal exit backup workflow did not finish cleanly")
            print("PTY normal-exit backup passed: verified backup progress is shown before the process exits.")
            return

        if backup_close:
            os.write(master, b"\x1b[21~")  # File menu
            select_visible_menu_item("Close Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Creating required project-close backup", b"Esc cancels close"),
                timeout=5.0,
            ):
                raise AssertionError(
                    "project close did not display required backup progress; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not wait_for_screen_fragments(
                (b"Project closed",), timeout=15.0
            ):
                raise AssertionError(
                    "project did not close after verified backup; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x11")  # Quit the temporary start project.
            if not wait_for_screen_fragments(
                (b"Quit Without Saving (d)",), timeout=3.0
            ):
                raise AssertionError("closed-project start screen did not offer a clean quit choice")
            os.write(master, b"d")
            deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after project-close backup")
            print("PTY project-close backup passed: File > Close Project completes a verified archive before returning to the start screen.")
            return

        if backup_close_failure:
            failure_choice = (b"Retry Backup", b"Close Anyway", b"Cancel Close")
            os.write(master, b"\x1b[21~")  # File menu
            select_visible_menu_item("Close Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(failure_choice, timeout=5.0):
                raise AssertionError(
                    "unsafe close backup did not offer Close Anyway and Cancel Close; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments(
                (b"Project close cancelled", b"Current Scene"), timeout=3.0
            ):
                raise AssertionError("Cancel Close did not retain the current project")
            os.write(master, b"\x1b[21~")
            select_visible_menu_item("Close Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(failure_choice, timeout=5.0):
                raise AssertionError("Close Anyway retry did not show the backup failure choice")
            os.write(master, b"x")
            if not wait_for_screen_fragments((b"Project closed",), timeout=4.0):
                raise AssertionError(
                    "explicit Close Anyway did not return to the start screen; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x11")
            if not wait_for_screen_fragments(
                (b"Quit Without Saving (d)",), timeout=3.0
            ):
                raise AssertionError("closed-project start screen did not offer a clean quit choice")
            os.write(master, b"d")
            deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Close Anyway")
            print("PTY failed project-close backup choices passed: Cancel Close retained the project; explicit Close Anyway returned to start without touching the unsafe destination.")
            return

        if backup_exit_failure:
            initial_failure_start = len(output)
            os.write(master, b"\x11")  # Ctrl+Q
            if not wait_for_screen_fragments(
                (b"Retry Backup (r)", b"Exit Anyway (x)", b"Cancel Exit (Esc)"),
                initial_failure_start,
                timeout=5.0,
            ):
                raise AssertionError(
                    "unsafe backup destination did not block normal exit; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            cancel_start = len(output)
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments(
                (b"Exit cancelled; the project remains open after backup failure",),
                cancel_start,
                timeout=3.0,
            ):
                raise AssertionError("Cancel Exit did not keep the project open")
            second_failure_start = len(output)
            os.write(master, b"\x11")
            if not wait_for_screen_fragments(
                (b"Retry Backup (r)", b"Exit Anyway (x)", b"Cancel Exit (Esc)"),
                second_failure_start,
                timeout=5.0,
            ):
                raise AssertionError("second backup failure prompt was not shown")
            retry_start = len(output)
            os.write(master, b"r")
            if not wait_for_screen_fragments(
                (b"Retry Backup (r)", b"Exit Anyway (x)", b"Cancel Exit (Esc)"),
                retry_start,
                timeout=5.0,
            ):
                raise AssertionError("Retry did not report the repeated backup failure")
            os.write(master, b"x")
            deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("explicit Exit Anyway did not finish cleanly")
            print("PTY backup failure choices passed: Cancel retained the open project; Retry repeated the failure; Exit Anyway was explicit.")
            return

        if restore_backup:
            if not wait_for_screen_fragments((b"The camp held through the storm.",), timeout=3.0):
                raise AssertionError(
                    "the original project did not open before backup restoration; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            restore_start = len(output)
            os.write(master, b"\x1b[21~")  # File menu
            select_visible_menu_item("Restore Project Backup")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Restore Project Backup", b"Choose a checksummed WIDE backup archive"),
                restore_start,
                timeout=3.0,
            ):
                raise AssertionError("Restore Project Backup did not open its source chooser")
            os.write(master, b"\t")  # Folder Contents
            read_for(0.15)
            os.write(master, b"\x1b[B" * 20)  # the sole archive follows isolated config directories
            if not wait_for_screen_fragments((b"writer-backup.wide.zip",), restore_start, timeout=2.0):
                raise AssertionError("the isolated backup archive was not listed in Folder Contents")
            os.write(master, b"\r")  # select the archive
            if not wait_for_screen_fragments(
                (b"Choose a new folder name and parent", b"Restored Project"),
                restore_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "archive selection did not open the separate destination step; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")  # existing destination must be refused
            if not wait_for_screen_fragments((b"That destination already exists",), restore_start, timeout=2.0):
                raise AssertionError("restore did not refuse to overwrite the existing destination")
            os.write(master, b"\x01Restored Copy\r")  # select a new destination and restore
            if not wait_for_screen_fragments(
                (b"Backup restored and verified at",),
                restore_start,
                timeout=10.0,
            ):
                raise AssertionError(
                    "File > Restore Project Backup did not verify the restored copy; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after project restoration")
            print("PTY backup restoration passed: verified archive restored to a new project; open project remained unchanged.")
            return

        if revision_snapshot or revision_document or revision_unsaved:
            os.write(master, b"\x1b")  # dismiss first-run help if present
            if not wait_for_screen_fragments((b"The original passage stays.",), timeout=3.0):
                raise AssertionError("the test manuscript did not open in the writing workspace")

            if revision_unsaved:
                os.write(master, b"Draft ")
                if not wait_for_screen_fragments((b"Draft The original passage stays.",), timeout=3.0):
                    raise AssertionError("the unsaved draft was not visible in the editor")

            snapshot_start = len(output)
            os.write(master, b"\x10")  # wait for the palette before sending its query
            if not wait_for_screen_fragments((b"Command Palette",), snapshot_start, timeout=2.0):
                raise AssertionError("the command palette did not open before the snapshot query")
            os.write(master, b"snapshot Before revision test\r")
            if not wait_for_screen_fragments((b"Snapshot created:",), snapshot_start, timeout=4.0):
                raise AssertionError(
                    "the author-facing command palette did not confirm the named snapshot; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )

            if revision_unsaved:
                os.write(master, b"\x13")  # save only after the snapshot
                if not wait_for_screen_fragments((b"[SAVED]",), snapshot_start, timeout=4.0):
                    raise AssertionError("the draft did not save after snapshot creation")
                request_saved_quit()
                quit_deadline = time.monotonic() + 8.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("the unsaved snapshot workflow did not exit cleanly")
                print("PTY unsaved draft snapshot passed.")
                return

            for character in "A later discovery.\n":
                os.write(master, character.encode("utf-8"))
                read_for(0.015)
            os.write(master, b"\x13")  # Ctrl+S
            if not wait_for_screen_fragments((b"[SAVED]",), snapshot_start, timeout=4.0):
                raise AssertionError("the edited manuscript did not report a successful save")

            revisions_start = len(output)
            if revision_snapshot:
                os.write(master, b"\x1b[21~")
                read_for(0.2)
                for _ in range(12):
                    if wait_for_screen_fragments(("Review · actions".encode("utf-8"),), revisions_start, timeout=0.2):
                        break
                    os.write(master, b"\x1b[C")
                    read_for(0.22)
                else:
                    raise AssertionError("Review menu did not open")
                select_visible_menu_item("Show Revision History")
                os.write(master, b"\r")
            else:
                os.write(master, b"\x10Revisions\r")
            if not wait_for_workspace_title("Revisions", timeout=4.0):
                raise AssertionError(
                    "the command palette did not open the revision workspace; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if not wait_for_screen_fragments(
                ("A Discovery  ·  Before revision test".encode("utf-8"),),
                revisions_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "the named snapshot was not discoverable in revision history; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"hunk 1/", b"A later discovery."), revisions_start, timeout=4.0):
                raise AssertionError(
                    "opening the saved revision did not show a readable text diff; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if revision_document:
                os.write(master, b"R")
                if not wait_for_screen_fragments((b"Replace the entire document", b"Before revision test"), timeout=4.0):
                    raise AssertionError("whole-document restore did not show its confirmation")
                os.write(master, b"\x1b")
                if not wait_for_screen_fragments((b"Document restore cancelled",), timeout=4.0):
                    raise AssertionError("cancelling whole-document restore gave no feedback")
                os.write(master, b"R")
                if not wait_for_screen_fragments((b"Replace the entire document",), timeout=4.0):
                    raise AssertionError("whole-document restore confirmation could not be reopened")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Entire document restored",), timeout=4.0):
                    raise AssertionError("whole-document restore gave no success feedback")
                request_saved_quit()
                quit_deadline = time.monotonic() + 8.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("the whole-document restore workflow did not exit cleanly")
                print("PTY whole-document restore passed: named snapshot, preview, cancel, confirm and safety snapshot.")
                return
            os.write(master, b"r")
            if not wait_for_screen_fragments((b"Enter/y confirms",), timeout=4.0):
                raise AssertionError("revision restore did not ask for explicit confirmation")
            os.write(master, b"\x1b")  # cancel without changing current manuscript
            if not wait_for_screen_fragments((b"Revision restore cancelled",), timeout=4.0):
                raise AssertionError("cancelling revision restoration gave no feedback")
            os.write(master, b"r")
            if not wait_for_screen_fragments((b"Enter/y confirms",), timeout=4.0):
                raise AssertionError("revision restore confirmation could not be reopened")
            os.write(master, b"\r")  # confirm hunk restoration
            if not wait_for_screen_fragments((b"Selected revision hunk restored",), timeout=4.0):
                raise AssertionError("restoring the selected revision hunk gave no success feedback")

            request_saved_quit()
            quit_deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the revision workflow did not exit cleanly")
            print("PTY revision workflow passed: named snapshot, saved edit, readable diff and selective restore.")
            return

        if recent_confirmation:
            wait_for_authoring_pane(1, ("Current scene", "Original"))
            set_size(master, 40, 160)
            screen_rows, screen_columns = 40, 160
            read_for(0.3)
            os.write(master, b"\x1b[1;5HX")
            if not wait_for_focused_pane(1, ("XOriginal",), timeout=3.0):
                records = []
                log_dir = environment.get("WIDE_DEBUG_LOG_DIR")
                if log_dir:
                    for path in pathlib.Path(log_dir).glob("debug-*.jsonl"):
                        records.extend(
                            json.loads(line)
                            for line in path.read_text().splitlines(keepends=True)
                            if line.endswith("\n")
                        )
                raise AssertionError(
                    "current manuscript edit did not become visible: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    + "; diagnostics: " + repr(records[-20:])
                )

            def activate_recent_target():
                open_global_menu_category("File")
                select_visible_menu_item("Recent Projects")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Enter open",), timeout=3.0):
                    raise AssertionError("Recent Projects picker did not open")
                target = os.environ["WIDE_PTY_RECENT_PROJECT"]
                for _ in range(5):
                    rows = terminal_snapshot(output, screen_rows, screen_columns)
                    if any("▸" in row and target in row for row in rows):
                        break
                    os.write(master, b"\x1b[B")
                    read_for(0.22)
                else:
                    raise AssertionError("the recent destination was not selectable")
                os.write(master, b"\r")
                confirmation = (
                    b"Save Project and Open Selected"
                    if modes == ["recent-confirmation-save-as"]
                    else b"Save and Open Selected"
                )
                if not wait_for_screen_fragments(
                    (confirmation,), timeout=3.0
                ):
                    raise AssertionError(
                        "selected recent project did not request confirmation: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not wait_for_screen_absence(b"Enter open", timeout=2.0):
                    raise AssertionError("Recent Projects remained above its confirmation")

            activate_recent_target()
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"Open Project cancelled",), timeout=3.0):
                raise AssertionError("the first Escape did not cancel the project change")
            if not wait_for_focused_pane(1, ("XOriginal",), timeout=3.0):
                raise AssertionError("cancelling the project change lost the current manuscript")
            activate_recent_target()
            os.write(
                master,
                b"d" if modes == ["recent-confirmation-discard"] else b"s",
            )
            if modes == ["recent-confirmation-save-as"]:
                if not wait_for_screen_fragments((b"Save Project As",), timeout=3.0):
                    raise AssertionError("temporary Save did not open Save Project As")
                if not wait_for_screen_fragments(
                    (b"Project: Current", b"[UNSAVED]"), timeout=3.0
                ):
                    raise AssertionError("Save As obscured current project identity or save state")
                os.write(master, b"\x1b")
                if not wait_for_screen_fragments(
                    (b"Save Project and Open Selected",), timeout=3.0
                ):
                    raise AssertionError("cancelling Save As lost the pending destination")
                os.write(master, b"d")
            if not wait_for_screen_fragments(
                (b"Target chapter", b"Target scene"), timeout=5.0
            ):
                raise AssertionError(
                    "the first confirmation response did not activate the selected manuscript: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            request_saved_quit()
            deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after recent-project confirmation")
            print("PTY Recent Projects confirmation passed: immediate Cancel, Save/Discard and temporary Save As.")
            return

        if recent_projects:
            menu_start = len(output)
            os.write(master, b"\x1b[21~")  # F10, File menu
            read_for(0.2)
            select_visible_menu_item("Recent Projects")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Recent Projects", b"Enter open"), menu_start, timeout=5.0
            ):
                raise AssertionError("File > Recent Projects did not open its project picker")
            # Startup adds the current project at index zero; the seeded
            # destination is therefore the second visible project.
            os.write(master, b"\x1b[B\r")
            if backup_switch_failure:
                failure_choice = (b"Retry Backup", b"Open Anyway", b"Cancel Open")
                if not wait_for_screen_fragments(failure_choice, timeout=5.0):
                    raise AssertionError(
                        "unsafe project-switch backup did not offer Open Anyway and Cancel Open; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\x1b")
                if not wait_for_screen_fragments(
                    (b"Project switch cancelled",), timeout=3.0
                ):
                    raise AssertionError(
                        "Cancel Open did not report that the current project was retained; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\x1b[21~")
                select_visible_menu_item("Recent Projects")
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Recent Projects", b"Enter open"), timeout=3.0
                ):
                    raise AssertionError("Recent Projects could not be reopened after Cancel Open")
                os.write(master, b"\x1b[B\r")
                if not wait_for_screen_fragments(failure_choice, timeout=5.0):
                    raise AssertionError("Open Anyway retry did not show the backup failure choice")
                os.write(master, b"x")
            else:
                if not wait_for_screen_fragments(
                    (b"Creating required project-switch backup", b"Esc cancels open"),
                    timeout=8.0,
                ):
                    raise AssertionError(
                        "switching projects did not require a verified backup; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
            if not wait_for_screen_fragments((b"Target Project",), timeout=5.0):
                raise AssertionError(
                    "Recent Projects did not open the selected book; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            # The unified Outline opens direct chapter prose when the chapter
            # row is selected. Move to the scene row to continue in its text.
            if not wait_for_screen_fragments(
                (b"The Target Chapter", b"The Target Scene"), timeout=5.0
            ):
                raise AssertionError("the opened project did not show its manuscript outline")
            os.write(master, b"\x1b[B\r")
            if not wait_for_workspace_title("Editor", timeout=5.0) or not wait_for_screen_fragments(
                (b"Text from the selected recent book.",), timeout=5.0
            ):
                raise AssertionError(
                    "the opened recent book did not navigate to its manuscript; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after opening a recent project")
            print("PTY Recent Projects workflow passed: File menu → select recent book → open its outline.")
            return

        if startup_project_open:
            target = os.environ.get("WIDE_PTY_OPEN_TARGET")
            if not target:
                raise AssertionError("temporary project-open PTY requires a populated target project")
            # The application-owned untouched startup project has no author
            # work to save or discard. Named/modified temporary projects are
            # covered separately by the Recent Projects confirmation journey.
            if not wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=5.0):
                raise AssertionError("the temporary project did not reach the startup chooser")
            # Use the ordinary author-facing startup action to reach Open
            # Project; the chooser is modal, so global menu input is correctly
            # unavailable until it has been dismissed.
            os.write(master, b"\x1b[B\x1b[B")  # New Project → Open Project
            read_for(0.25)
            if not wait_for_screen_fragments(("› Open Project".encode(),), timeout=2.0):
                raise AssertionError(
                    "startup chooser did not select Open Project; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Choose a Writer's IDE project",), timeout=5.0):
                raise AssertionError("File > Open Project did not open the project browser")
            os.write(master, b"\x1b[13~")  # F3: enter the target directory path
            if not wait_for_screen_fragments((b"Enter an absolute path",), timeout=3.0):
                raise AssertionError("the project browser did not expose its path entry")
            os.write(master, b"\x15")  # Ctrl+U selects the path field
            os.write(master, target.encode("utf-8"))
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Outline", b"The Opening Chapter", b"The First Scene", b"Selected Outline Item"),
                timeout=8.0,
            ):
                raise AssertionError(
                    "Open Project did not render the populated target outline without confirmation; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if not wait_for_screen_absence(b"Save Project and Open Selected", timeout=1.0):
                raise AssertionError("untouched startup project still requested Save/Discard")
            if wait_for_screen_fragments((b"No outline item selected",), timeout=0.2):
                raise AssertionError("the opened project outline has no selected item")
            if wait_for_screen_fragments((b"Included", b"Excluded"), timeout=0.2):
                raise AssertionError("the superseded Included/Excluded Scene Cards layout is visible")

            # Open the visible scene and confirm that the active document is
            # the selected project's persisted text, not the prior temp work.
            if not move_outline_selection_to_title("The First Scene"):
                raise AssertionError(
                    "the opened outline could not select its populated scene; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")
            if not wait_for_workspace_title("Editor", timeout=5.0) or not wait_for_screen_fragments(
                (b"Persisted opening prose remains available.",), timeout=5.0
            ):
                raise AssertionError(
                    "the opened outline did not navigate to the persisted scene text; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after opening the target manuscript")
            print("PTY startup-project open passed: no redundant confirmation; populated outline and persisted scene.")
            return

        if save_as_populated:
            os.write(master, b"\x1b")  # dismiss first-run help if present
            read_for(0.2)
            menu_start = len(output)
            os.write(master, b"\x1b[21~")  # F10, File menu
            read_for(0.2)
            select_visible_menu_item("Save Project As")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Save Project As", b"Enter Save Project Copy"), menu_start, timeout=5.0
            ):
                raise AssertionError("File > Save Project As did not open its folder browser")
            os.write(master, b"\r")  # The project-name/action control is focused on entry.
            if not wait_for_screen_fragments(
                (b"Create an independent project copy",), timeout=5.0
            ):
                raise AssertionError("Save As did not show its destination confirmation")
            os.write(master, b"\r")  # Enter confirms the independent copy.
            if not wait_for_screen_fragments((b"Saved project at",), timeout=10.0):
                raise AssertionError(
                    "Save As did not report the copied project; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Save As")
            print("PTY Save As workflow passed: File menu → destination browser → independent copy → explicit success.")
            return

        if save_as_new_folder:
            os.write(master, b"\x1b")
            read_for(0.2)
            open_global_menu_category("File")
            select_visible_menu_item("Save Project As")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Save Project As", b"Folder contents"), timeout=5.0):
                raise AssertionError("Save Project As did not open its folder browser")

            # Make the test destination explicit instead of depending on the
            # user's remembered starting folder.
            os.write(master, b"\x1b[13~")  # F3 path entry
            if not wait_for_screen_fragments((b"Enter an absolute path",), timeout=3.0):
                raise AssertionError("the Save As browser did not expose path entry")
            os.write(master, b"\x15" + isolated_home.encode("utf-8") + b"\r")
            if not wait_for_normalized_fragments(
                (b"Selected path:", "isolated-home/A Serious Test".encode()), timeout=3.0
            ):
                raise AssertionError(
                    "the Save As browser did not navigate to the isolated test home: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            # Opening New Folder must be non-destructive. Cancelling leaves
            # the browser and project name unchanged and creates no directory.
            os.write(master, b"\x1bn")  # Alt+N
            if not wait_for_screen_fragments((b"Create Folder", b"Folder name"), timeout=3.0):
                raise AssertionError("Alt+N did not open the separate Create Folder dialogue")
            os.write(master, b"UAT")
            if not wait_for_screen_fragments((b"UAT",), timeout=2.0):
                raise AssertionError("the new folder name was not visibly editable")
            if os.path.exists(os.path.join(isolated_home, "UAT")):
                raise AssertionError("opening/typing in New Folder created a directory before confirmation")
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"no directory was created",), timeout=3.0):
                raise AssertionError("Escape did not cancel New Folder without filesystem changes")
            if os.path.exists(os.path.join(isolated_home, "UAT")):
                raise AssertionError("cancelling New Folder still created a directory")
            if not wait_for_screen_fragments((b"A Serious Test",), timeout=2.0):
                raise AssertionError("cancelling New Folder changed the project-copy name")

            os.write(master, b"\x1bn")
            if not wait_for_screen_fragments((b"Create Folder",), timeout=3.0):
                raise AssertionError("New Folder could not be reopened after cancellation")
            os.write(master, b"../unsafe\r")
            if not wait_for_screen_fragments((b"Enter a valid folder name",), timeout=3.0):
                raise AssertionError("unsafe folder path was not rejected in the dialogue")
            os.write(master, b"\x01config\r")  # Ctrl+A replaces the invalid name.
            if not wait_for_screen_fragments((b"Could not create folder",), timeout=3.0):
                raise AssertionError("an existing directory did not produce a visible collision error")
            if not os.path.isdir(os.path.join(isolated_home, "config")):
                raise AssertionError("folder collision changed the existing configuration directory")
            os.write(master, b"\x01UAT\r")
            if not wait_for_screen_fragments((b"Created folder UAT",), timeout=4.0):
                raise AssertionError(
                    "Enter did not create the explicitly named folder; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if not os.path.isdir(os.path.join(isolated_home, "UAT")):
                raise AssertionError("confirmed New Folder was not created on disk")
            if not wait_for_screen_fragments((b"A Serious Test",), timeout=2.0):
                raise AssertionError("creating a folder overwrote the independent project-copy name")

            os.write(master, b"\x1b[13~")  # F3 path entry into the new directory
            if not wait_for_screen_fragments((b"Enter an absolute path",), timeout=3.0):
                raise AssertionError("the browser could not open its directory path field")
            target_directory = os.path.join(isolated_home, "UAT")
            os.write(master, b"\x15" + target_directory.encode("utf-8") + b"\r")
            if not wait_for_normalized_fragments(
                (b"Selected path:", "isolated-home/UAT/A Serious Test".encode()), timeout=3.0
            ):
                raise AssertionError(
                    "the author could not navigate into the explicitly created folder; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")  # the project-name control is the browser's default focus
            if not wait_for_screen_fragments((b"Create an independent project copy at",), timeout=5.0):
                raise AssertionError(
                    "Save As did not enter its explicit copy confirmation; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            copied_project = os.path.join(isolated_home, "UAT", "A Serious Test", "project.toml")
            deadline = time.monotonic() + 10.0
            while not os.path.isfile(copied_project) and time.monotonic() < deadline:
                read_for(0.1)
            if not os.path.isfile(copied_project):
                raise AssertionError(
                    "Save As did not write the project under the named folder; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            request_saved_quit()
            deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after named-folder Save As")
            print("PTY Save As New Folder passed: prompt, cancel safety, explicit create, independent project title, and copy.")
            return

        if keybinding_manager_shortcut:
            show_outline_tree_presentation()
            open_global_menu_category("Tools")
            select_visible_menu_item("Keybinding Manager")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Keybinding Manager", b"global"), timeout=5.0):
                raise AssertionError(
                    "Tools > Keybinding Manager did not open; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"/")
            if not wait_for_screen_fragments((b"Search commands",), timeout=3.0):
                raise AssertionError("the Keybinding Manager search field was not visible")
            for character in "New Chapter":
                os.write(master, character.encode("ascii"))
                read_for(0.05)
            if not wait_for_screen_fragments((b"Search commands: New Chapter",), timeout=3.0):
                raise AssertionError(
                    "title-case command search was not rendered; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments(("── Manuscript Structure ──".encode("utf-8"),), timeout=3.0):
                raise AssertionError(
                    "search results were not grouped under Manuscript Structure; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Assign Shortcut", b"New Chapter", b"Enter saves"), timeout=3.0
            ):
                raise AssertionError(
                    "Enter did not open the visible shortcut-assignment dialogue; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1bk")  # xterm Alt+K; Ctrl+/ style plus notation is simultaneous.
            if not wait_for_screen_fragments((b"Alt+K",), timeout=3.0):
                raise AssertionError("the assignment dialogue did not capture Alt+K")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"New Chapter  [Alt+K]",), timeout=3.0):
                raise AssertionError(
                    "Enter did not show the assigned Alt+K binding; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b")
            if not wait_for_screen_absence(b"Assign Shortcut", timeout=3.0):
                raise AssertionError("Escape did not return from shortcut assignment")
            os.write(master, b"\x1bk")
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), timeout=3.0):
                raise AssertionError("the captured Alt+K chord did not dispatch New Chapter")
            os.write(master, b"Shortcut Chapter\r")
            if not wait_for_screen_fragments((b"Shortcut Chapter",), timeout=3.0):
                raise AssertionError("Alt+K did not create the requested Chapter")
            request_saved_quit()
            deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after assigned shortcut creation")
            print("PTY keybinding workflow passed: search, assign Alt+K, dispatch, create Chapter, save and quit.")
            return

        if scrivener_current_exclude:
            os.write(master, b"\x1b")
            read_for(0.2)
            open_global_menu_category("File")
            select_visible_menu_item("Import Scrivener into Current Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Import Scrivener", b"Folder contents"), timeout=5.0):
                raise AssertionError("current-project Scrivener browser did not open")
            os.write(master, b"\t\r")
            if not wait_for_screen_fragments((b"Scrivener Import", b"Import Details"), timeout=5.0):
                raise AssertionError("current-project Scrivener preview did not open: " + repr(terminal_snapshot(output, 24, 80)))
            os.write(master, b"\x1b[B\x1b[B\x1b[B")
            deadline = time.monotonic() + 3.0
            while time.monotonic() < deadline:
                rows = terminal_snapshot(output, 24, 80)
                if any("▸" in row and "Excluded Scene" in row for row in rows):
                    break
                read_for(0.1)
            else:
                raise AssertionError("preview did not select the scene to exclude: " + repr(rows))
            os.write(master, b" ")
            if not wait_for_screen_fragments((b"1 excluded",), timeout=3.0):
                raise AssertionError("preview did not acknowledge the exclusion")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Added Scrivener material",), timeout=15.0):
                raise AssertionError("current-project import did not complete: " + repr(terminal_snapshot(output, 24, 80)))
            request_saved_quit()
            finished_pid = 0
            deadline = time.monotonic() + 8.0
            while finished_pid == 0 and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after current-project import")
            return

        if scrivener_import:
            expected_titles = os.environ.get(
                "WIDE_PTY_IMPORT_TITLES", "Part One|Chapter One|Opening Scene"
            ).split("|")
            expected_titles = [title for title in expected_titles if title]
            expected_text = os.environ.get(
                "WIDE_PTY_IMPORT_TEXT", "The patient blacksmith"
            )
            os.write(master, b"\x1b")  # dismiss first-run help if present
            read_for(0.2)
            menu_start = len(output)
            os.write(master, b"\x1b[21~")  # F10, File menu
            read_for(0.2)
            select_visible_menu_item("Import Scrivener as New Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Import Scrivener", b"Folder contents"), menu_start, timeout=5.0
            ):
                raise AssertionError("File > Import Scrivener did not open the file browser")
            os.write(master, b"\t\r")  # select .scriv folder; Enter imports directly into staging
            deadline = time.monotonic() + 120.0
            imported_workspace_ready = False
            imported_in_outline = False
            while time.monotonic() < deadline:
                rows = terminal_snapshot(output, 24, 80)
                visible = "".join("".join(rows).split())
                imported_in_outline = len(rows) > 1 and (
                    rows[1].startswith("┌Outline") or "· Outline" in rows[1]
                )
                if imported_in_outline or ("Included" in visible and "Excluded" in visible):
                    imported_workspace_ready = True
                    break
                read_for(0.1)
            if not imported_workspace_ready:
                raise AssertionError(
                    "import did not open the preserved manuscript workspace; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            # Import may briefly render its structural outline before the
            # normal fiction card workspace settles. Use the visible View
            # menu to ensure this workflow proceeds in the hierarchy.
            show_outline_tree_presentation()
            if expected_titles and not wait_for_screen_fragments(
                tuple(title.encode("utf-8") for title in expected_titles), timeout=3.0
            ):
                raise AssertionError(
                    "the imported hierarchy did not preserve its expected titles; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if not wait_for_screen_fragments((b"Unicode normalised: 1",), timeout=2.0):
                raise AssertionError(
                    "the import's safe Unicode normalisation was not reported; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if expected_titles and not wait_for_screen_fragments(
                (b"[ ]", b"Opening Scene"), timeout=2.0
            ):
                raise AssertionError(
                    "the imported project did not focus its first scene in the outline; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            direct_prose_workflow = os.environ.get("WIDE_PTY_TEST_DIRECT_PROSE") == "1"
            if direct_prose_workflow:
                # Exercise chapter-owned prose while the imported project is
                # still temporary. The reported conflict occurred before the
                # first explicit Save/promotion, so testing only a permanent
                # project would miss the affected lifecycle path.
                # Direct chapter prose is opened from the chapter row; the
                # outliner does not expose the storage-only ChapterBody node.
                if not move_outline_selection_to_manuscript_root():
                    raise AssertionError("could not navigate to the top of the imported outline")
                if not move_outline_selection_until(
                    lambda row: "Chapter One" in row,
                    "down",
                ):
                    raise AssertionError(
                        "outline did not expose the chapter that owns direct prose; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                selected_direct_row = next(
                    (
                        row
                        for row in terminal_snapshot(output, 24, 80)
                        if row.strip("│║ ").startswith("▸")
                    ),
                    "<no selected row>",
                )
                output_before_direct_edit = len(output)
                os.write(master, b"\r")
                direct_prose_markers = [b"continuous manuscript view"]
                source_prose_marker = os.environ.get(
                    "WIDE_PTY_DIRECT_PROSE_MARKER",
                    "Chapter prose survives direct editing",
                )
                if source_prose_marker:
                    direct_prose_markers.append(source_prose_marker.encode("utf-8"))
                if not wait_for_screen_fragments(
                    tuple(direct_prose_markers),
                    output_before_direct_edit,
                    timeout=5.0,
                ):
                    raise AssertionError(
                        f"temporary chapter prose did not open from {selected_direct_row!r}; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                os.write(master, b"Edited ")
                if not wait_for_screen_fragments(
                    (b"Autosaved",), output_before_direct_edit, timeout=8.0
                ):
                    raise AssertionError(
                        "temporary chapter prose did not autosave; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                if b"Autosave could not save" in output[output_before_direct_edit:]:
                    raise AssertionError("temporary chapter prose autosave reported a conflict")
                show_outline_tree_presentation()
                if not wait_for_workspace_title("Outline"):
                    raise AssertionError("View did not return from temporary chapter prose")
                if not move_outline_selection_until(
                    lambda row: "[ ]" in row or "[x]" in row,
                    "down",
                ):
                    raise AssertionError(
                        "outline did not expose a scene after direct-prose editing; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                os.write(master, b"\r")
                scene_open_markers = (
                    (expected_text.encode("utf-8"),) if expected_text else (b"Editor",)
                )
                if not wait_for_screen_fragments(
                    scene_open_markers,
                    output_before_direct_edit,
                    timeout=5.0,
                ):
                    raise AssertionError(
                        "scene row or text changed after temporary prose autosave; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
            else:
                os.write(master, b"\r")  # open the first imported scene
                editor_markers = (
                    (expected_text.encode("utf-8"),) if expected_text else (b"Editor",)
                )
                if not wait_for_screen_fragments(editor_markers, timeout=5.0):
                    raise AssertionError(
                        "imported manuscript did not open in the editor; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
            os.write(master, b"Additional UAT sentence.")
            os.write(master, b"\x13")  # Ctrl+S
            if not wait_for_screen_fragments((b"Save Project As", b"Folder contents"), timeout=5.0):
                raise AssertionError(
                    "first explicit Save did not open the permanent-location browser; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Create an independent project copy",), timeout=3.0):
                raise AssertionError(
                    "Save As did not show its no-overwrite confirmation; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Saved project at",), timeout=10.0):
                raise AssertionError(
                    "edited import was not promoted to a permanent project; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            show_outline_tree_presentation()
            if not wait_for_screen_fragments(
                (b"Outline", b"Selected Outline Item"), timeout=5.0
            ):
                raise AssertionError(
                    "editor did not return to the imported outline; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if direct_prose_workflow:
                # After first Save, revisit both persisted documents and
                # verify the staged autosave survived promotion.
                if not move_outline_selection_to_manuscript_root():
                    raise AssertionError("could not navigate to the top of the saved outline")
                if not move_outline_selection_until(
                    lambda row: "Chapter One" in row,
                    "down",
                ):
                    raise AssertionError("saved outline lost its chapter with direct prose")
                output_before_direct_edit = len(output)
                os.write(master, b"\r")
                saved_prose_marker = os.environ.get(
                    "WIDE_PTY_DIRECT_PROSE_SAVED_MARKER",
                    "Edited Chapter prose survives direct editing",
                )
                if not wait_for_screen_fragments(
                    (saved_prose_marker.encode("utf-8"),),
                    output_before_direct_edit,
                    timeout=5.0,
                ):
                    raise AssertionError(
                        "staged chapter-prose autosave did not survive first Save; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                show_outline_tree_presentation()
                if not wait_for_workspace_title("Outline"):
                    raise AssertionError("View did not return from reopened chapter prose")
                if not move_outline_selection_until(
                    lambda row: "[ ]" in row or "[x]" in row,
                    "down",
                ):
                    raise AssertionError("saved outline lost its scene row")
                os.write(master, b"\r")
                saved_scene_markers = [b"Additional UAT sentence."]
                saved_scene_markers.append(
                    expected_text.encode("utf-8") if expected_text else b"Editor"
                )
                if not wait_for_screen_fragments(
                    tuple(saved_scene_markers),
                    output_before_direct_edit,
                    timeout=5.0,
                ):
                    raise AssertionError(
                        "scene row disappeared or scene text changed after direct-prose autosave; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
            if os.environ.get("WIDE_PTY_SKIP_COMPILE") == "1":
                request_saved_quit()
                quit_deadline = time.monotonic() + 8.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit cleanly after persistence checks")
                print("PTY Scrivener persistence workflow passed: import → direct prose edit/autosave → scene navigation → promotion → reopen; compile deliberately skipped.")
                return
            menu_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            if os.environ.get("WIDE_PTY_COMPILE_PROFILE") == "1":
                for _ in range(10):
                    if wait_for_screen_fragments(
                        (b"Compile with Imported Layout",), menu_start, timeout=0.2
                    ):
                        break
                    os.write(master, b"\x1b[C")
                    read_for(0.05)
                else:
                    raise AssertionError(
                        "Publish menu did not expose imported Scrivener layouts; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                        + "\nvisible output tail: "
                        + repr(ANSI_CONTROL.sub(b"", output[-3000:]))
                    )
                select_visible_menu_item("Compile with Imported Layout")
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Choose Scrivener Layout", b"Default"), menu_start, timeout=5.0
                ):
                    raise AssertionError("imported Scrivener layout chooser was not shown")
                os.write(master, b"\r")  # select the source's default layout
            else:
                selected_publish = False
                for _ in range(10):
                    if wait_for_screen_fragments((b"Compile / Export",), menu_start, timeout=0.2):
                        selected_publish = True
                        break
                    os.write(master, b"\x1b[C")
                    read_for(0.05)
                if not selected_publish:
                    raise AssertionError("Publish menu did not expose Compile / Export")
                select_visible_menu_item("Compile / Export")
                os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Selected path:", b".docx", b"Enter Compile"), timeout=5.0):
                raise AssertionError("imported project did not reach the publication file browser")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Compiled",), timeout=15.0):
                raise AssertionError("imported manuscript did not compile successfully")
            request_saved_quit()
            quit_deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after importing and compiling")
            print("PTY Scrivener workflow passed: menu → source browser → automatic staging import → edit → first Save promotion → compile → exit.")
            return

        if review_menu:
            os.write(master, b"\x1b")  # dismiss the visible first-run welcome
            read_for(0.25)
            if review_thesaurus:
                if wait_for_workspace_title("Outline", timeout=1.0):
                    if not move_outline_selection_until(lambda row: "Arrival" in row, "down"):
                        raise AssertionError("the thesaurus test scene was not selectable")
                    os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=3.0):
                    raise AssertionError("the thesaurus test manuscript did not open")
                if modes == ["review-thesaurus"]:
                    # Select the leading word using ordinary editor input.
                    os.write(master, b"\x1b[1;2C" * 6)
                    read_for(0.2)
                elif modes == ["review-thesaurus-manual"]:
                    os.write(master, b"\x1b[C" * 6)  # whitespace after the word
                    read_for(0.2)
                elif modes == ["review-thesaurus-whitespace-selection"]:
                    os.write(master, b"\x1b[C" * 6 + b"\x1b[1;2C")
                    read_for(0.2)
            menu_start = len(output)
            os.write(master, b"\x1b[21~")  # F10
            read_for(0.2)
            found_review = False
            for _ in range(10):
                if wait_for_screen_fragments((b"Spell Check",), menu_start, timeout=0.15):
                    found_review = True
                    break
                os.write(master, b"\x1b[C")
                read_for(0.1)
            if not found_review:
                raise AssertionError("Review menu did not expose Spell Check")
            # Menu viewports show a subset of a long command group at once.
            # Walk the selectable entries just as a keyboard user would; do
            # not require every command to fit in the initial viewport.
            select_visible_menu_item("Thesaurus" if review_thesaurus else "Spell Check")
            os.write(master, b"\r")
            if review_thesaurus:
                if modes == ["review-thesaurus-manual"]:
                    if not wait_for_screen_fragments((b"Look up synonyms",), menu_start, timeout=5.0):
                        raise AssertionError("whitespace lookup did not prompt for a word: " + repr(terminal_snapshot(output, 24, 80)))
                    os.write(master, b"colour\r")
                if not wait_for_screen_fragments((b"Thesaurus", b"colour", b"hue", b"pigment"), menu_start, timeout=5.0):
                    raise AssertionError(
                        "selected-text lookup did not show offline results alongside the manuscript; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                if modes == ["review-thesaurus-manual"]:
                    request_saved_quit()
                    quit_deadline = time.monotonic() + 5.0
                    finished_pid = 0
                    while finished_pid == 0 and time.monotonic() < quit_deadline:
                        read_for(0.1)
                        finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                    if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                        raise AssertionError("application did not exit after manual thesaurus lookup")
                    return
                os.write(master, b"r")  # explicitly replace with the first thesaurus suggestion
                if not wait_for_screen_fragments((b"Replaced selected text with", b"hue"), menu_start, timeout=3.0):
                    raise AssertionError("thesaurus replacement did not update the manuscript selection")
                os.write(master, b"\x13")
                if not wait_for_screen_fragments((b"Saved at",), timeout=3.0):
                    raise AssertionError("thesaurus replacement was not saved")
                request_saved_quit()
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit cleanly after offline thesaurus test")
                print("PTY Review workflow passed: offline thesaurus opened from its menu and showed local results.")
                return
            if not wait_for_screen_fragments((b"Spell Check", b"Arrival", b"No spelling errors remaining", b"0 finding(s)"), menu_start, timeout=5.0):
                raise AssertionError("Review > Spell Check did not show current-document results")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Review menu test")
            print("PTY Review workflow passed: spellcheck and grammar actions are visible and keyboard-selectable.")
            return

        if review_spellcheck_current:
            startup_deadline = time.monotonic() + 40.0
            while time.monotonic() < startup_deadline:
                screen = "\n".join(terminal_snapshot(output, 24, 80))
                if "Welcome to Writer's IDE" in screen:
                    os.write(master, b"\x1b")
                    break
                if wait_for_workspace_title("Outline", timeout=0.1) or wait_for_workspace_title("Editor", timeout=0.1):
                    break
                read_for(0.1)
            if wait_for_workspace_title("Outline", timeout=3.0):
                if not move_outline_selection_until(lambda row: "Arrival" in row, "down"):
                    raise AssertionError("the Arrival scene was not selectable")
                os.write(master, b"\r")
            elif not wait_for_workspace_title("Editor", timeout=3.0):
                raise AssertionError("project did not open in an authoring workspace; screen: " + repr(terminal_snapshot(output, 24, 80)))
            if not wait_for_workspace_title("Editor", timeout=3.0):
                raise AssertionError("the Arrival document did not open")
            menu_start = open_global_menu_category("Review")
            select_visible_menu_item("Spell Check")
            read_for(0.25)
            os.write(master, b"\r")
            if review_spellcheck_dictionary_recheck:
                expected = (
                    b"Spell Check",
                    b"Arrival",
                    b"en-GB",
                    b"No spelling errors remaining",
                    b"0 finding(s)",
                )
            else:
                expected_location = (
                    b"column 1"
                    if review_spellcheck_suggestions or review_spellcheck_dictionary_add or review_spellcheck_no_suggestions or review_spellcheck_scope or review_spellcheck_origin_close
                    else b"column 1"
                )
                expected = (
                    b"Spell Check",
                    b"Arrival",
                    b"en-GB",
                    b"Baad",
                    b"remaining",
                    b"dictionary",
                    expected_location,
                )
            if not wait_for_screen_fragments(expected, menu_start, timeout=40.0):
                raise AssertionError(
                    "Spell Check did not show results for the open document; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if review_spellcheck_suggestions and not wait_for_screen_fragments(
                (
                    b"Suggested corrections",
                    b"bad",
                    b"bead",
                    b"Ignore once",
                    b"Add to dictionary",
                    b"Next/Prev",
                ),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "ranked spelling suggestions were not shown with the selected finding; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if review_spellcheck_suggestions:
                screen = "\n".join(terminal_snapshot(output, 24, 80))
                if "No manuscript open" in screen:
                    raise AssertionError(
                        "Spell Check reported no manuscript despite its source document; screen: "
                        + repr(screen.splitlines())
                    )
            # F6 is not a pane-navigation or spelling-suggestion default.
            # Enter follows the manuscript to a finding while retaining focus
            # in the review pane. Then exercise the exact 0x1C + Tab bytes
            # through Crossterm and observe the focused pane title change.
            before_f6 = "\n".join(terminal_snapshot(output, 24, 80))
            os.write(master, b"\x1b[17~")
            read_for(0.25)
            after_f6 = "\n".join(terminal_snapshot(output, 24, 80))
            if "Spelling Suggestions" in after_f6:
                raise AssertionError("F6 unexpectedly opened spelling suggestions")
            if before_f6 and "Spell Check" not in after_f6:
                raise AssertionError("F6 unexpectedly changed the active spelling view")
            if modes == ["spellcheck-current"]:
                screen = "\n".join(terminal_snapshot(output, 24, 80))
                if "B Change" not in screen or "B scope" in screen:
                    raise AssertionError(
                        "spelling scope action is not clearly named; screen: "
                        + repr(screen.splitlines())
                    )
                if "Context: Baad word. Baad again." not in screen:
                    raise AssertionError(
                        "the active spelling error lacks its source context; screen: "
                        + repr(screen.splitlines())
                    )
                if "Suggested corrections" not in screen or "bad" not in screen or "bead" not in screen:
                    raise AssertionError(
                        "ranked suggestions were not visible in the active review pane; screen: "
                        + repr(screen.splitlines())
                    )
                if "Baad · line" in screen or "Baad again · line" in screen:
                    raise AssertionError(
                        "the review pane still lists every finding instead of presenting one at a time"
                    )
                os.write(master, b"\r")
                if not wait_for_focused_pane(2, ("Spell Check",), timeout=3.0):
                    raise AssertionError(
                        "Enter did not follow the manuscript to the spelling occurrence while retaining Spell Check focus; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                if not wait_for_screen_fragments((b"> Baad",), timeout=1.0):
                    raise AssertionError(
                        "the manuscript pane did not scroll to and mark the selected spelling occurrence; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                os.write(master, b"\r\r")  # repeated jumps must never edit the source
                read_for(0.25)
                if not wait_for_focused_pane(2, ("Spell Check",), timeout=2.0) or not wait_for_screen_fragments((b"> Baad",), timeout=2.0):
                    raise AssertionError("repeated Enter left the review or changed the source")
            os.write(master, b"\x1c\t")
            if not wait_for_focused_pane(1, ("Editor",), timeout=3.0):
                raise AssertionError(
                    "actual terminal bytes 0x1C 0x09 did not focus the manuscript pane from Spell Check; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, ("Spell Check",), timeout=3.0):
                raise AssertionError(
                    "actual terminal bytes 0x1C 0x32 did not restore Spell Check focus; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if review_spellcheck_origin_close:
                os.write(master, b"\x1c\t")
                if not wait_for_focused_pane(1, ("Editor",), timeout=3.0):
                    raise AssertionError("could not focus the Spell Check origin before closing it")
                os.write(master, b"\x1cx")
                if not wait_for_workspace_title("Outline", timeout=3.0):
                    raise AssertionError(
                        "closing the origin did not retire its temporary Spell Check pane; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                screen = "\n".join(terminal_snapshot(output, 24, 80))
                if "Pane 2 · Spell Check" in screen or "Spell Check · Arrival" in screen or "Baad · line" in screen:
                    raise AssertionError("stale spell-check state remained after its origin pane closed; screen: " + repr(screen.splitlines()))
                request_saved_quit()
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit cleanly after origin-pane closure")
                print("PTY Spell Check lifecycle passed: closing its origin retires the stale activity pane.")
                return
            screen = "\n".join(terminal_snapshot(output, 24, 80))
            if "Wrng" in screen:
                raise AssertionError("Spell Check included a different scene instead of the current document")
            if review_spellcheck_scope:
                os.write(master, b"b")
                if not wait_for_screen_fragments((b"Spelling Scope", b"Current document", b"Selected branch", b"Entire manuscript"), timeout=3.0):
                    raise AssertionError("explicit spelling scope choices were not shown")
                os.write(master, b"\x1b[B\r")
                if not wait_for_screen_fragments((b"Selected branch", b"1 document(s)"), timeout=40.0):
                    raise AssertionError("selected-scene branch scope included unrelated manuscript documents; screen: " + repr(terminal_snapshot(output, 24, 80)))
                os.write(master, b"b")
                if not wait_for_screen_fragments((b"Spelling Scope", b"Entire manuscript"), timeout=3.0):
                    raise AssertionError("scope selector could not be reopened from branch review")
                os.write(master, b"\x1b[B\x1b[B\r")
                if not wait_for_screen_fragments((b"Entire manuscript", b"2 document(s)"), timeout=40.0):
                    raise AssertionError("explicit manuscript scope did not check both source documents; screen: " + repr(terminal_snapshot(output, 24, 80)))
                os.write(master, b"n")
                if not wait_for_screen_fragments((b"Spell Check", b"Aftermath", b"Wrng"), timeout=3.0):
                    raise AssertionError("next spelling document did not select the other source identity")
                os.write(master, b"\r")
                read_for(0.25)
                os.write(master, b"r")
                if not wait_for_screen_fragments((b"Replace", b"Wrng"), timeout=3.0):
                    raise AssertionError("broader-scope correction was not available")
                os.write(master, b"Right\r")
                if not wait_for_screen_fragments((b"Changed 'Wrng' to 'Right'",), timeout=3.0):
                    raise AssertionError("broader-scope correction did not change the selected source")
                os.write(master, b"\x13")  # Save Project while the review remains focused
                if not wait_for_focused_pane(2, ("Spell Check",), timeout=5.0) or not wait_for_screen_fragments((b"[SAVED]",), timeout=5.0):
                    raise AssertionError("Save Project did not retain the focused spelling review; screen: " + repr(terminal_snapshot(output, 24, 80)))
                with open(os.environ["WIDE_TEST_SPELLING_SECOND"], "rb") as manuscript:
                    if manuscript.read() != b"Right word.\n":
                        raise AssertionError("Save Project from review did not persist the selected source before exit")
                os.write(master, b"p")
                if not wait_for_screen_fragments((b"Spell Check", b"Arrival", b"Baad"), timeout=3.0):
                    raise AssertionError("previous document did not return to the original findings")
                os.write(master, b"r")
                if not wait_for_screen_fragments((b"Replace", b"Baad"), timeout=3.0):
                    raise AssertionError("original-document replacement was not available")
                os.write(master, b"Bad\r")
                if not wait_for_screen_fragments((b"Changed 'Baad' to 'Bad'",), timeout=3.0):
                    raise AssertionError("original-document replacement did not apply")
                os.write(master, b"\x13")
                if not wait_for_focused_pane(2, ("Spell Check",), timeout=5.0) or not wait_for_screen_fragments((b"[SAVED]",), timeout=5.0):
                    raise AssertionError("Save Project did not save the second correction from review; screen: " + repr(terminal_snapshot(output, 24, 80)))
                with open(os.environ["WIDE_TEST_SPELLING_FIRST"], "rb") as manuscript:
                    if manuscript.read() != b"Bad word.\n\n":
                        raise AssertionError("Save Project from review did not preserve the original document identity")
            elif review_spellcheck_dictionary_recheck:
                if "Baad · line" in "\n".join(terminal_snapshot(output, 24, 80)):
                    raise AssertionError("project dictionary word remained in spell-check results after reopening")
            elif review_spellcheck_no_suggestions:
                os.write(master, b"s")
                if not wait_for_screen_fragments((b"No spelling suggestions",), timeout=3.0):
                    raise AssertionError("no-suggestion result did not leave the review usable; screen: " + repr(terminal_snapshot(output, 24, 80)))
                os.write(master, b"a")
                if not wait_for_screen_fragments(
                    (b"Ignored all matching occurrences", b"No spelling errors remaining", b"0 finding(s)"),
                    timeout=3.0,
                ):
                    raise AssertionError(
                        "Ignore All did not remove matching occurrences; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
            elif review_spellcheck_dictionary_add:
                # Wait through a complete render/poll cycle after the result
                # row appears.  Spell Check may finish its provider request
                # just before the view has processed a key, and sending `d`
                # earlier can deliver it to the editor behind the view.
                read_for(0.3)
                if not wait_for_screen_fragments(
                    (b"Spell Check", b"Arrival", b"Baad", b"column 1"),
                    timeout=1.0,
                ):
                    raise AssertionError(
                        "Spell Check result pane was not stable before dictionary action; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                os.write(master, b"d")
                if not wait_for_screen_fragments((b"Added", b"manuscript unchanged", b"Spell Check", "en-GB · No spelling errors remaining".encode("utf-8")), timeout=5.0):
                    raise AssertionError("Add to Project Dictionary did not confirm the update; screen: " + repr(terminal_snapshot(output, 24, 80)))
                if "Baad · line" in "\n".join(terminal_snapshot(output, 24, 80)):
                    raise AssertionError("adding a word did not remove its current spelling findings")
            elif review_spellcheck_suggestions:
                os.write(master, b"s")
                if not wait_for_screen_fragments((b"Spelling Suggestions", b"bad", b"bead"), timeout=3.0):
                    raise AssertionError("suggestion selector did not display multiple spelling candidates")
                os.write(master, b"\x1b[B\r")  # choose and apply the second suggestion
                if not wait_for_screen_fragments((b"Changed 'Baad' to 'bead'",), timeout=3.0):
                    raise AssertionError(
                        "selected non-first spelling suggestion was not applied; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
            else:
                os.write(master, b"i")  # ignore only this occurrence in the current review
                if not wait_for_screen_fragments(
                    (b"Error 1/1", b"column 12"),
                    timeout=3.0,
                ):
                    raise AssertionError(
                        "Ignore Once did not remove only the selected spelling result; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                os.write(master, b"r")  # enter an author-chosen correction
                if not wait_for_screen_fragments((b"Replace", b"Baad"), timeout=3.0):
                    raise AssertionError("custom spelling correction dialogue was not shown")
                os.write(master, b"Bad\r")
                if not wait_for_screen_fragments((b"Changed 'Baad' to 'Bad'",), timeout=3.0):
                    raise AssertionError("custom spelling correction was not applied; screen: " + repr(terminal_snapshot(output, 24, 80)))
                os.write(master, b"\x1b")
                if not wait_for_focused_pane(1, ("Editor",), timeout=3.0):
                    raise AssertionError("Escape did not restore the originating manuscript pane")
                rows = terminal_snapshot(output, screen_rows, screen_columns)
                if pane_frame_bounds(2, rows)[0] is not None:
                    raise AssertionError(
                        "Escape left the temporary Spell Check pane open; screen: " + repr(rows)
                    )
            if not (review_spellcheck_dictionary_add or review_spellcheck_dictionary_recheck or review_spellcheck_no_suggestions or review_spellcheck_scope):
                os.write(master, b"\x1c1")
                if not wait_for_focused_pane(1, ("Editor",), timeout=3.0):
                    raise AssertionError("could not return to the source pane after correction")
                os.write(master, b"\x1a")  # undo the correction, not the earlier navigation
                if not wait_for_screen_fragments((b"Edit undone",), timeout=3.0):
                    raise AssertionError("spelling correction did not undo")
                if not wait_for_screen_fragments((b"Baad word.",), timeout=3.0):
                    raise AssertionError("undo did not restore the source text")
                os.write(master, b"\x19")  # redo so that save/reopen also verifies the correction
                if not wait_for_screen_fragments((b"Edit redone",), timeout=3.0):
                    raise AssertionError("spelling correction did not redo")
                expected_redo = b"bead word." if review_spellcheck_suggestions else b"Baad word. Bad again."
                if not wait_for_screen_fragments((expected_redo,), timeout=3.0):
                    raise AssertionError("redo did not restore the corrected text")
                os.write(master, b"\x13")  # save
                if not wait_for_screen_fragments((b"[SAVED]",), timeout=5.0):
                    raise AssertionError("corrected manuscript text was not saved; screen: " + repr(terminal_snapshot(output, 24, 80)))
            quit_requested = request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError(
                    "application did not exit cleanly after current-document Spell Check; "
                    f"save/quit prompt detected={quit_requested}; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            print("PTY Spell Check passed: selected correction was applied, saved and kept within the open document.")
            return

        if review_proofread:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")  # dismiss first-run welcome
            if not wait_for_workspace_title("Outline", timeout=3.0) and not wait_for_workspace_title("Editor", timeout=0.1):
                raise AssertionError("project did not open in a manuscript workspace")
            if wait_for_workspace_title("Outline", timeout=0.1):
                if not move_outline_selection_until(lambda row: "Arrival" in row, "down"):
                    raise AssertionError(
                        "the Opening scene was not selectable in the outline; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                os.write(master, b"\r")  # open the selected scene
            if not wait_for_workspace_title("Editor") or not wait_for_screen_fragments((b"They is ready",), timeout=3.0):
                raise AssertionError("the selected scene did not open with its saved prose")

            menu_start = open_global_menu_category("Review")
            select_visible_menu_item("Grammar Check")
            read_for(0.2)  # let the menu selection redraw before dispatching Enter
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Grammar check started",), menu_start, timeout=2.0):
                raise AssertionError("Review > Grammar Check did not return control with progress feedback")
            if not wait_for_screen_fragments(
                (b"Grammar review", b"Suggestion: are", b"a apply"),
                menu_start,
                timeout=60.0,
            ):
                screen = terminal_snapshot(output, 24, 80)
                with open(os.path.join(isolated_home, "proofread-screen.txt"), "w", encoding="utf-8") as snapshot:
                    snapshot.write("\n".join(screen))
                key_rows = [row for row in screen if any(token in row for token in ("Offline", "Suggestion", "Apply", "Grammar", "They"))]
                raise AssertionError(
                    "Review > Grammar Check did not finish; relevant screen rows: "
                    + repr(key_rows)
                )
            os.write(master, b"a")  # apply the selected suggestion
            if not wait_for_screen_fragments((b"They are ready",), menu_start, timeout=3.0):
                raise AssertionError("the accepted proofreading correction was not visible in the editor")
            os.write(master, b"\x13")  # save corrected prose
            if not wait_for_screen_fragments((b"SAVED",), menu_start, timeout=3.0):
                raise AssertionError("the accepted proofreading correction did not report saved state")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after proofreading correction")
            print("PTY proofreading passed: select a scene, run Review > Grammar Check, apply a suggestion, save and exit.")
            return

        if tutorial_navigation:
            if not wait_for_screen_fragments(
                (b"Welcome to Writer's IDE", b"Guided Tour", b"Quick Start"), timeout=10.0
            ):
                raise AssertionError("first-run welcome did not present the tutorial choices")
            # Resume Last Project, New, Open, Recent, Import, Guided Tour.
            os.write(master, b"\x1b[B" * 5 + b"\r")
            if not wait_for_screen_fragments(
                (b"Tutorial", b"1/6", b"Press Ctrl+/ to open the menu"), timeout=10.0
            ):
                raise AssertionError("Guided Tour did not open its first actionable lesson")

            # F6 is assigned to Characters globally; the focused tutorial must
            # retain the key and keep the same step and task visible.
            os.write(master, b"\x1b[17~")
            read_for(0.2)
            if not wait_for_screen_fragments(
                (b"Tutorial", b"1/6", b"0/9 verified", b"Press Ctrl+/ to open the menu"),
                timeout=3.0,
            ):
                raise AssertionError("F6 took focus away from the active tutorial lesson")

            # Complete the visible route without a function key: Ctrl+/ → Navigate → Outline → scene.
            menu_start = len(output)
            os.write(master, b"\x1f")
            read_for(0.2)
            os.write(master, b"\x1b[C" * 4)
            selected_outline = False
            for _ in range(16):
                if wait_for_screen_fragments(("▸ Outline".encode(),), menu_start, timeout=0.12):
                    selected_outline = True
                    break
                os.write(master, b"\x1b[B")
                read_for(0.05)
            if not selected_outline:
                raise AssertionError("Navigate did not visibly select Outline during the tutorial")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"A Sample Chapter", b"The First Page"), timeout=5.0
            ):
                raise AssertionError("tutorial did not navigate to its sample outline")
            os.write(master, b"\x1b[B\r")
            if not wait_for_screen_fragments((b"Mara opened the old book",), timeout=5.0):
                raise AssertionError("tutorial sample scene did not open from the outline")
            if not wait_for_workspace_title("Editor"):
                raise AssertionError("tutorial scene selection did not open the manuscript editor")
            # Send prose at a human typing cadence. A single PTY write can
            # coalesce many key events and make the application-under-test
            # drop the tail under load, which tests the PTY's burst handling
            # rather than an author's normal editing workflow.
            os.write(master, b"\n")
            read_for(0.05)
            for character in "First tutorial sentence.":
                os.write(master, character.encode("utf-8"))
                read_for(0.015)
            if not wait_for_screen_fragments(
                (b"6/9 verified", b"Save your writing"), timeout=3.0
            ):
                raise AssertionError(
                    "tutorial did not verify the actual sample-scene edit; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if not wait_for_screen_fragments((b"First tutorial sentence.",), timeout=3.0):
                raise AssertionError(
                    "tutorial stopped accepting text after the first character; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x13")  # Ctrl+S
            if not wait_for_screen_fragments(
                (b"7/9 verified", b"Use View to switch to the Outline"), timeout=3.0
            ):
                raise AssertionError("tutorial did not verify the saved sample-scene edit")
            open_global_menu_category("View")
            select_visible_menu_item("Show Scene Cards")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Scene Cards", b"The First Page"), timeout=3.0
            ):
                raise AssertionError("View > Show Scene Cards did not open the unified outliner")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline"):
                raise AssertionError("View did not switch from Scene Cards to the tutorial Outline")
            read_for(0.2)

            # Resume from the visible Help menu and advance only after the
            # required writing, save, explicit view switch, and resume are verified.
            os.write(master, b"\x1b")  # pause the tutorial before opening Help
            read_for(0.3)
            rows = terminal_snapshot(output, 24, 80)
            if any("Tutorial · Find your way around" in row for row in rows):
                raise AssertionError(
                    "Escape did not hide the tutorial panel; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if not any("Resume: Help > Resume Tutorial" in row for row in rows):
                raise AssertionError("paused tutorial footer did not show its Help resume route")
            os.write(master, b"\x1f")
            if not wait_for_screen_fragments(("File · actions".encode(), b"New Project"), timeout=3.0):
                raise AssertionError(
                    "Ctrl+/ did not open the File menu while the tutorial was active; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            open_help_menu(already_open=True)
            select_visible_menu_item("Resume Tutorial")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Navigation lesson complete", b"Enter continues"), timeout=5.0
            ):
                raise AssertionError("Help > Resume Tutorial did not restore the completed lesson")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Tutorial", b"2/6", b"Show Scene Cards from View"), timeout=5.0
            ):
                raise AssertionError("Enter did not advance the tutorial to lesson 2/6")

            # Pause and resume through the same visible command; the exact
            # lesson number and pending action must be restored.
            os.write(master, b"\x1b")
            read_for(0.2)
            open_help_menu()
            select_visible_menu_item("Resume Tutorial")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Tutorial", b"2/6", b"Show Scene Cards from View"), timeout=10.0
            ):
                raise AssertionError(
                    "tutorial resume did not restore lesson 2 and its pending task; current screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b[17;2~")  # Shift+F6 must not switch workspace either
            if not wait_for_screen_fragments((b"Tutorial", b"2/6"), timeout=3.0):
                raise AssertionError("Shift+F6 took focus away from the resumed tutorial")

            os.write(master, b"\x1b")  # pause before the ordinary application quit command
            read_for(0.2)
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after the tutorial pause")
            print("PTY tutorial passed: first-run navigation, editing, saving, Help resume and lesson restoration work.")
            return
        if scene_rename:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")  # skip first-run welcome for this existing project
            if not wait_for_screen_fragments((b"Original scene body",), timeout=10.0):
                raise AssertionError("the selected scene did not open in the manuscript editor")
            if not wait_for_workspace_title("Editor"):
                raise AssertionError("the scene did not open in the manuscript editor")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("View did not restore the originating unified Outline")
            show_scene_cards_presentation()
            os.write(master, b"\r")  # reopen the selected scene from Scene Cards
            if not wait_for_workspace_title("Editor"):
                raise AssertionError("Scene Cards Enter did not reopen the selected scene")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline"):
                raise AssertionError("the View menu did not open the hierarchical Outline")
            open_outline_menu()
            select_visible_menu_item("Rename")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Original Scene Ending", b"Ctrl+A select all", b"Enter saves"), timeout=3.0
            ):
                raise AssertionError(
                    "rename dialogue did not show and focus the current scene title; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            # Move to the beginning of "Ending", select only "Scene", and
            # replace it while retaining both the prefix and suffix.
            os.write(master, b"\x1b[D" * 7)
            os.write(master, b"\x1b[1;2D" * 5)
            os.write(master, b"Beacon\r")
            if not wait_for_screen_fragments((b"Original Beacon Ending",), timeout=3.0):
                raise AssertionError("renamed scene title was not visible in the outline")
            open_outline_menu()
            select_visible_menu_item("Delete")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Remove Scene", b"Original Beacon Ending"), timeout=3.0):
                raise AssertionError("generic Delete did not open safe scene-removal confirmation")
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"Cancelled", b"Original Beacon Ending"), timeout=3.0):
                raise AssertionError("cancelling generic Delete did not preserve the selected scene")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after the scene rename")
            print("PTY scene rename passed: Outline menu opened a prefilled editable title and saved it.")
            return
        if scene_subtree_removal:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"Root passage survives.",), timeout=10.0):
                raise AssertionError("the populated root Scene did not open in the editor")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("the root Scene could not be shown in the Outline")
            if not wait_for_screen_fragments((b"Scene: Root Scene",), timeout=3.0):
                raise AssertionError(
                    "the root Scene was not selected in the Outline; visible tail: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            open_outline_menu()
            select_visible_menu_item("Delete")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Remove Scene", b"Root Scene"), timeout=3.0):
                raise AssertionError("Delete did not open the root Scene removal confirmation")
            os.write(master, b"\r")
            read_for(0.25)
            open_outline_menu()
            select_visible_menu_item("Show Removed Scenes")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Removed Scenes", b"Root Scene", b"Nested Scene"), timeout=3.0
            ):
                raise AssertionError("the removed Scene subtree was not visible for restoration")
            open_outline_menu()
            select_visible_menu_item("Restore Selected Scene")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Restore Scene",), timeout=3.0):
                raise AssertionError("Restore Selected Scene did not open its confirmation")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Root Scene",), timeout=3.0):
                raise AssertionError("restored Scene hierarchy was not visible in the manuscript")
            request_saved_quit()
            deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while not finished_pid and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status):
                raise AssertionError("application did not exit after Scene subtree recovery")
            print("PTY Scene subtree removal passed through visible Outline and Restore commands.")
            return
        if heading_rename:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"Original scene body",), timeout=10.0):
                raise AssertionError("the selected scene did not open in the manuscript editor")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("View did not restore the originating unified Outline")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline"):
                raise AssertionError("the View menu did not open the manuscript Outline")
            os.write(master, b"\x1b[A")  # from Opening to its chapter heading
            read_for(0.2)
            open_outline_menu()
            select_visible_menu_item("Rename")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Old Chapter", b"Ctrl+A select all", b"Enter saves"), timeout=3.0
            ):
                raise AssertionError(
                    "heading rename did not show its prefilled title field; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rename_start = len(output)
            os.write(
                master,
                b"\x01" + "Part One · The Returning Light\r".encode("utf-8"),
            )
            if not wait_for_screen_fragments(
                (b"Part One", b"The Returning Light"), rename_start, timeout=3.0
            ):
                raise AssertionError(
                    "renamed chapter was not visible in the outline; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after the heading rename")
            print("PTY heading rename passed: Outline menu saved a prefilled section or chapter heading.")
            return
        if card_chapter_rename:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not move_outline_selection_until(lambda row: "Old Chapter" in row, "up"):
                raise AssertionError("the chapter heading was not selectable in Outline")
            show_scene_cards_presentation()
            if not wait_for_screen_fragments((b"Old Chapter", b"Opening"), timeout=3.0):
                raise AssertionError("Scene Cards did not retain the selected chapter heading")
            open_outline_menu()
            select_visible_menu_item("Rename")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Old Chapter", b"Rename chapter", b"Enter saves"), timeout=3.0
            ):
                raise AssertionError(
                    "generic Rename was unavailable for the selected Scene Cards chapter: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x01New Chapter Name\r")
            if not wait_for_screen_fragments((b"New Chapter Name",), timeout=3.0):
                raise AssertionError("renamed chapter was not visible in Scene Cards")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after renaming the Scene Cards chapter")
            print("PTY generic Rename passed for a selected chapter heading in Scene Cards.")
            return
        if last_scene_card_pane:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            set_size(master, 50, 180)
            screen_rows, screen_columns = 50, 180
            read_for(0.3)
            if not wait_for_screen_fragments((b"PANE-LINE-00",), timeout=5.0):
                raise AssertionError("opening scene was not visible before pane recovery test")

            start = len(output)
            os.write(master, b"\x1b[21~")  # F10, then View menu
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)
            if not wait_for_screen_fragments((b"Split side-by-side",), start, timeout=2.0):
                raise AssertionError("single-pane View menu did not offer Split side-by-side")
            select_visible_menu_item("Split side-by-side")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Split side-by-side",), start, timeout=3.0):
                raise AssertionError("View menu did not create the second pane")
            os.write(master, b"\x1c2")  # Splitting retains focus on pane 1.
            if not wait_for_focused_pane(2, timeout=3.0):
                raise AssertionError("the new pane could not receive focus for Scene Cards")

            start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)
            if not wait_for_screen_fragments((b"Show Scene Cards",), start, timeout=2.0):
                raise AssertionError("focused pane could not choose Scene Cards")
            select_visible_menu_item("Show Scene Cards")
            os.write(master, b"\r")
            if not wait_for_focused_pane(
                2, ("Scene Cards", "Harbour", "Morning", "Daybreak synopsis"),
                timeout=3.0,
            ) or not wait_for_screen_absence("View · actions".encode("utf-8"), timeout=3.0):
                raise AssertionError(
                    "scene-card view did not appear in the focused pane; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            def assert_card_pane(number, chapter):
                deadline = time.monotonic() + 3.0
                while time.monotonic() < deadline:
                    region = current_pane_text(number) or ""
                    if all(
                        marker in region
                        for marker in ("Included", "Harbour", "Morning", "Daybreak synopsis")
                    ) and any(
                        "▸" in row and chapter in row
                        for row in region.splitlines()
                    ):
                        return
                    read_for(0.1)
                raise AssertionError(
                    f"pane {number} lost its full Cards view or selected chapter {chapter!r}: "
                    + repr(current_pane_text(number))
                )

            choose_pane_view(2, "Outline")
            if not move_outline_selection_until_in_pane(
                2, lambda row: "Chapter Six" in row, "up", attempts=8
            ):
                raise AssertionError("pane 2 could not select Chapter Six")
            if not move_outline_selection_until_in_pane(
                2, lambda row: "Chapter Seven" in row, "down"
            ):
                raise AssertionError(
                    "pane 2 could not select Chapter Seven; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            choose_pane_view(2, "Scene Cards")
            assert_card_pane(2, "Chapter Seven")
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(1, ("Editor",), timeout=3.0):
                raise AssertionError("pane 1 could not receive focus before opening Cards")
            choose_pane_view(1, "Outline")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Chapter Six" in row, "up"
            ):
                raise AssertionError("pane 1 could not select Chapter Six")
            choose_pane_view(1, "Scene Cards")
            assert_card_pane(1, "Chapter Six")
            assert_card_pane(2, "Chapter Seven")
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, ("Scene Cards",), timeout=3.0):
                raise AssertionError("pane 2 lost its Cards association after focus changed")
            assert_card_pane(1, "Chapter Six")
            assert_card_pane(2, "Chapter Seven")
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(1, ("Scene Cards",), timeout=3.0):
                raise AssertionError("pane 1 lost its Cards association after focus changed")
            choose_pane_view(1, "Editor")
            if not wait_for_focused_pane(1, ("PANE-LINE-00",), timeout=3.0):
                raise AssertionError("pane 1 did not retain its manuscript buffer behind Cards")
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, ("Scene Cards",), timeout=3.0):
                raise AssertionError("pane 2 lost Cards when its peer returned to editing")
            assert_card_pane(2, "Chapter Seven")
            set_size(master, 24, 80)
            screen_rows, screen_columns = 24, 80
            read_for(0.3)

            # Keep only the Scene Cards pane, reproducing U47-11. The remaining
            # view must offer a named route back to the interactive outline.
            start = len(output)
            os.write(master, b"\x1c")  # Ctrl+Backslash is the prefix alone.
            if not wait_for_screen_fragments((b"Pane prefix",), start, timeout=2.0):
                raise AssertionError("window-management prefix did not activate before pane 1")
            os.write(master, b"1")  # independent second event, never a literal plus
            if not wait_for_screen_fragments((b"Focused pane 1",), start, timeout=2.0):
                raise AssertionError("Ctrl+Backslash then 1 did not focus pane 1")
            start = len(output)
            os.write(master, b"\x1c")
            if not wait_for_screen_fragments((b"Pane prefix",), start, timeout=2.0):
                raise AssertionError("window-management prefix did not activate before close")
            os.write(master, b"x")
            if not wait_for_screen_fragments((b"Pane closed",), start, timeout=3.0):
                raise AssertionError("could not close pane 1 and leave Scene Cards open")

            start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)
            if not wait_for_screen_fragments((b"Switch View",), start, timeout=2.0):
                raise AssertionError("lone Scene Cards pane did not offer Switch View")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Switch View >",), start, timeout=2.0):
                raise AssertionError(
                    "Switch View did not open the view selector; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"Outline\r")
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError(
                    "lone Scene Cards pane could not return to Outline; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if not wait_for_pane_title(2, "Outline", timeout=2.0):
                raise AssertionError(
                    "Switch View replaced or demoted the surviving Pane 2 instead of keeping it; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            last_close_start = len(output)
            os.write(master, b"\x1c")
            if not wait_for_screen_fragments((b"Pane prefix",), last_close_start, timeout=2.0):
                raise AssertionError("pane prefix did not activate before closing the last pane")
            os.write(master, b"x")
            if not wait_for_screen_fragments(
                (b"Outline restored as the default view",), last_close_start, timeout=3.0
            ):
                raise AssertionError("closing the last pane did not restore the default Outline view")
            if not wait_for_pane_title(2, "Outline", timeout=2.0):
                raise AssertionError("closing the last pane closed the project or lost its Outline")
            outline_menu = open_outline_menu()
            if not wait_for_screen_fragments((b"New Chapter",), outline_menu, timeout=2.0):
                raise AssertionError("recovered Outline was not an interactive manuscript outliner")
            os.write(master, b"\x1b")
            read_for(0.3)
            if any("Outline · actions" in row for row in terminal_snapshot(output, 24, 80)):
                os.write(master, b"\x1b")
                read_for(0.3)
            os.write(master, b"\x11")
            read_for(0.3)
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError(
                    "application did not exit after recovering its only Scene Cards pane; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            print("PTY U47-11 recovery passed: the last Scene Cards pane switches back to the interactive Outline.")
            return

        if pane_close_unsaved:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=5.0):
                raise AssertionError("View menu could not open the manuscript Outline")
            if not move_outline_selection_until(lambda row: "Scene One" in row, "down"):
                raise AssertionError("Scene One was not selectable in the unified Outline")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"FIRST-PROSE-ANCHOR",), timeout=4.0):
                raise AssertionError("Scene One did not open in the manuscript editor")

            start = open_global_menu_category("View")
            select_visible_menu_item("Split side-by-side")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Split side-by-side",), start, timeout=3.0):
                raise AssertionError("View menu did not split the manuscript editor")
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, timeout=3.0):
                raise AssertionError("pane 2 did not receive focus before opening Scene Two")

            start = open_global_menu_category("Navigate")
            select_visible_menu_item("Open Scene in Focused Pane…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Open Scene in Focused Pane", b"Scene One", b"Scene Two"),
                start,
                timeout=3.0,
            ):
                raise AssertionError("Navigate menu did not open the scene chooser")
            os.write(master, b"\x1b[B")
            read_for(0.2)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"SECOND-PROSE-ANCHOR",), start, timeout=3.0):
                raise AssertionError("Scene Two did not open in pane 2")
            os.write(master, b"\x1b[F CLOSE-PANE-UNSAVED")
            read_for(0.1)

            os.write(master, b"\x1cx")
            if not wait_for_screen_fragments(
                (b"Pane closed", b"FIRST-PROSE-ANCHOR"), timeout=3.0
            ):
                raise AssertionError("closing the dirty pane did not return to the surviving view")

            start = open_global_menu_category("Navigate")
            select_visible_menu_item("Open Scene in Focused Pane…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Open Scene in Focused Pane", b"Scene One", b"Scene Two"),
                start,
                timeout=3.0,
            ):
                raise AssertionError("the surviving pane could not reopen the scene chooser")
            os.write(master, b"\x1b[B")
            read_for(0.2)
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"SECOND-PROSE-ANCHOR", b"CLOSE-PANE-UNSAVED"), timeout=3.0
            ):
                raise AssertionError("the dirty scene buffer was not available after pane closure")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"Saved at",), timeout=4.0):
                raise AssertionError("the reopened dirty scene did not save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after saving the reopened scene")
            print("PTY dirty-pane close passed: closing a view retained its unsaved document buffer.")
            return

        if challenge_recovery:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            start = len(output)
            open_global_menu_category("Tools")
            select_visible_menu_item("Review Challenge Drafts…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Review Recovered Writing Drafts", b"kamikaze", b"3 words"),
                start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Tools → Review Challenge Drafts did not show the recovery picker; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"s")
            if not wait_for_screen_fragments(
                (b"Save Challenge Draft as a New Scene", b"Chapter: Chapter One", b"Scene title:"),
                start,
                timeout=3.0,
            ):
                raise AssertionError("recovery picker did not offer the new Scene save dialogue")
            os.write(master, b"\t\x01Recovered Challenge\r")
            if not wait_for_screen_fragments((b"Recovered draft saved as",), start, timeout=3.0):
                raise AssertionError("recovered challenge draft was not saved through the dialogue")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after recovered-draft save")
            print("PTY challenge recovery passed: Tools picker saved the isolated draft as a new Scene.")
            return

        if challenge_buffer or challenge_setup or challenge_kamikaze:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=5.0):
                raise AssertionError("View menu could not open the manuscript Outline")
            if not move_outline_selection_until(lambda row: "Scene One" in row, "down"):
                raise AssertionError("Scene One was not selectable in the unified Outline")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"FIRST-PROSE-ANCHOR",), timeout=4.0):
                raise AssertionError("Scene One did not open in the manuscript editor")

            challenge_start = len(output)
            if challenge_setup:
                challenge_start = open_global_menu_category("Tools")
                select_visible_menu_item("Write or Die…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Word target", b"Session duration", b"Inactivity threshold", b"Grace pauses", b"Draft destination"),
                    challenge_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        "Tools → Write or Die did not open the labelled setup fields; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\t" * 7 + b"\r")
                expected_start = b"Writing Challenge"
            elif challenge_kamikaze:
                os.write(master, b"\x10Write or Die")
                if not wait_for_screen_fragments((b"Write or Die",), challenge_start, timeout=3.0):
                    raise AssertionError("Write or Die was not discoverable in the command palette")
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Word target", b"Session duration", b"Inactivity threshold", b"Grace pauses", b"Draft destination"),
                    challenge_start,
                    timeout=3.0,
                ):
                    raise AssertionError("Write or Die setup fields were not visible; screen: " + repr(terminal_snapshot(output, 24, 80)))
                # Exercise the author-facing setup with short but real
                # monotonic timers: target=100, Kamikaze, 2s idle, one grace
                # pause and exactly one word per penalty tick.
                os.write(
                    master,
                    b"\x01" + b"100" + b"\t\t\x1b[B\t\x01" + b"2"
                    + b"\t\x01" + b"1" + b"\t\x01" + b"1" + b"\t\t\r",
                )
                expected_start = b"Writing Challenge"
            else:
                os.write(master, b"\x10")
                if not wait_for_screen_fragments((b"Search commands",), challenge_start, timeout=3.0):
                    raise AssertionError("command palette did not open for the writing challenge")
                os.write(master, b"challenge-start 10 60 steady\r")
                expected_start = b"Writing Challenge"
            if not wait_for_screen_fragments((expected_start,), challenge_start, timeout=4.0):
                raise AssertionError(
                    "writing challenge did not start; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if challenge_kamikaze:
                os.write(master, b"alpha beta gamma delta")
                wait_for_challenge_text("alpha beta gamma delta", (), "initial draft")

                if not wait_for_fragments((b"grace pause used",), challenge_start, timeout=3.5):
                    raise AssertionError("the first real inactivity interval did not consume its grace pause")
                assert_challenge_text("alpha beta gamma delta", (), "after grace pause")
                wait_for_challenge_text("alpha beta gamma", ("delta",), "after first penalty", timeout=3.5)
                wait_for_challenge_text("alpha beta", ("gamma",), "after repeated inactivity", timeout=3.5)

                os.write(master, b" RESUMED")
                wait_for_challenge_text("alpha beta RESUMED", (), "after typing resumed")
                read_for(0.8)
                assert_challenge_text("alpha beta RESUMED", (), "shortly after typing resumed")
                wait_for_challenge_text("alpha beta", ("RESUMED",), "after re-armed penalty", timeout=3.5)

                os.write(master, b"\x10challenge-finish\r")
                if not wait_for_screen_fragments(
                    (b"YOU HAVE FAILED", b"FIRST-PROSE-ANCHOR"), timeout=4.0
                ):
                    raise AssertionError("finishing Kamikaze did not restore the original manuscript")

                # The author's regression report also described a second
                # challenge in the same process becoming inert. Start a new
                # challenge through Tools and prove that its independent
                # inactivity state is initialised and penalties re-arm.
                second_challenge = open_global_menu_category("Tools")
                select_visible_menu_item("Write or Die…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Word target", b"Inactivity threshold", b"Grace pauses"),
                    second_challenge,
                    timeout=3.0,
                ):
                    raise AssertionError("a second challenge did not open its interactive setup")
                os.write(
                    master,
                    b"\x01" + b"100" + b"\t\t\x1b[B\t\x01" + b"2"
                    + b"\t\x01" + b"1" + b"\t\x01" + b"1" + b"\t\t\r",
                )
                if not wait_for_screen_fragments((b"Writing Challenge",), second_challenge, timeout=4.0):
                    raise AssertionError("the second challenge did not start from the setup dialogue")
                os.write(master, b"omega sigma")
                wait_for_challenge_text("omega sigma", (), "second challenge initial draft")
                if not wait_for_fragments((b"grace pause used",), second_challenge, timeout=3.5):
                    raise AssertionError("the second challenge did not start a fresh grace-pause sequence")
                wait_for_challenge_text("omega sigma", (), "second challenge after grace pause")
                wait_for_challenge_text("omega", ("sigma",), "second challenge first penalty", timeout=3.5)
                os.write(master, b"\x10challenge-finish\r")
                if not wait_for_screen_fragments(
                    (b"YOU HAVE FAILED", b"FIRST-PROSE-ANCHOR"),
                    second_challenge,
                    timeout=4.0,
                ):
                    raise AssertionError("the second challenge did not finish with its draft isolated")
                request_saved_quit()
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit cleanly after Kamikaze")
                print("PTY Kamikaze workflow passed: repeated penalties, resumed writing, and a fresh second challenge in the same process.")
                return
            else:
                os.write(master, b"CHALLENGE-DRAFT-ONLY")
                if not wait_for_screen_fragments(
                    (b"CHALLENGE-DRAFT-ONLY",), challenge_start, timeout=3.0
                ):
                    raise AssertionError("challenge text was not entered in the active challenge buffer")

            os.write(master, b"\x10challenge-finish\r")
            if not wait_for_screen_fragments(
                (b"YOU HAVE FAILED", b"FIRST-PROSE-ANCHOR"),
                challenge_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "finishing the challenge did not restore the manuscript pane; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after finishing the challenge")
            print("PTY challenge-buffer workflow passed: isolated challenge text and manuscript view were preserved.")
            return

        if split_independent_scenes:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=5.0):
                raise AssertionError("View menu could not open the manuscript Outline")
            if not move_outline_selection_until(lambda row: "Scene One" in row, "down"):
                raise AssertionError("Scene One was not selectable in the unified Outline")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"FIRST-PROSE-ANCHOR",), timeout=4.0):
                raise AssertionError("Scene One did not open in the manuscript editor")

            start = open_global_menu_category("View")
            select_visible_menu_item("Split side-by-side")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Split side-by-side",), start, timeout=3.0):
                raise AssertionError("View menu did not split the manuscript editor")
            os.write(master, b"\x1c2")  # Keep the original scene in pane 1.
            if not wait_for_focused_pane(2, timeout=3.0):
                raise AssertionError("pane 2 did not receive focus before choosing its scene")

            start = open_global_menu_category("Navigate")
            select_visible_menu_item("Open Scene in Focused Pane…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Open Scene in Focused Pane", b"Scene One", b"Scene Two"),
                start,
                timeout=3.0,
            ):
                raise AssertionError("Navigate menu did not open the scene chooser")
            os.write(master, b"\x1b[B")
            read_for(0.25)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"SECOND-PROSE-ANCHOR",), start, timeout=3.0):
                raise AssertionError("Scene Two did not open in the focused editor pane")

            os.write(master, b"\x1b[F")
            read_for(0.15)
            os.write(master, b" EDITED-IN-PANE-TWO")
            read_for(0.1)

            # Contextual editor commands must remain enabled in a real
            # manuscript editor hosted by pane 2. A static reference pane may
            # use the same storage structure, but it must not be mistaken for
            # this editable scene buffer.
            start = open_global_menu_category("Edit")
            if not wait_for_screen_fragments((b"Select All",), start, timeout=2.0):
                raise AssertionError("Edit > Select All was missing in pane 2")
            if any(
                "Select All" in row and "unavailable" in row.lower()
                for row in terminal_snapshot(output, 24, 80)
            ):
                raise AssertionError("Edit > Select All was incorrectly unavailable in pane 2")
            select_visible_menu_item("Select All")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Selected all text in the current manuscript document",), timeout=3.0):
                raise AssertionError("Select All did not target pane 2's active manuscript")
            start = open_global_menu_category("Edit")
            select_visible_menu_item("Copy Selection")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Selection copied to the local clipboard",), start, timeout=3.0):
                raise AssertionError("Edit > Copy did not copy pane 2's selected manuscript text")

            os.write(master, b"\x1c")
            if not wait_for_screen_fragments((b"Pane prefix",), timeout=2.0):
                raise AssertionError("window prefix did not activate before focusing pane 1")
            os.write(master, b"1")
            if not wait_for_screen_fragments((b"Focused pane 1", b"FIRST-PROSE-ANCHOR"), timeout=3.0):
                raise AssertionError("pane 1 did not restore its own scene and content")
            os.write(master, b"\x1b[F ")
            os.write(master, b"\x16")
            if not wait_for_screen_fragments((b"SECOND-PROSE-ANCHOR",), timeout=3.0):
                raise AssertionError("clipboard copied in pane 2 could not be pasted into pane 1")
            # Both scene buffers have now been edited in separate panes. Ctrl+S
            # must Save All against document identities, not only the focused
            # pane's buffer.
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"Saved at",), timeout=4.0):
                raise AssertionError("cross-pane paste did not save from pane 1")

            os.write(master, b"\x1c")
            if not wait_for_screen_fragments((b"Pane prefix",), timeout=2.0):
                raise AssertionError("window prefix did not activate before focusing pane 2")
            os.write(master, b"2")
            if not wait_for_screen_fragments(
                (b"Focused pane 2", b"EDITED-IN-PANE-TWO"), timeout=3.0
            ):
                raise AssertionError("pane 2 did not restore its independently edited scene")

            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after independent pane editing")
            print("PTY independent-pane workflow passed: choose, edit, save, switch and reopen two different scenes.")
            return

        if shared_buffer_peer_edit:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=5.0):
                raise AssertionError("View menu could not open the manuscript Outline")
            if not move_outline_selection_until(lambda row: "Scene One" in row, "down"):
                raise AssertionError("Scene One was not selectable in the unified Outline")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"SHARED-ORIGINAL",), timeout=4.0):
                raise AssertionError("the original scene did not open in the manuscript pane")

            start = open_global_menu_category("View")
            select_visible_menu_item("Split side-by-side")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Split side-by-side",), start, timeout=3.0):
                raise AssertionError("View menu did not split the shared-buffer workflow")
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, timeout=3.0):
                raise AssertionError("pane 2 did not receive focus")
            start = open_global_menu_category("Navigate")
            select_visible_menu_item("Open Scene in Focused Pane…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Scene in Focused Pane", b"Scene One"), start, timeout=3.0):
                raise AssertionError("the focused-pane scene chooser omitted the already open scene")
            os.write(master, b"\r")
            if not wait_for_pane_fragments(2, ("SHARED-ORIGINAL",), timeout=3.0):
                raise AssertionError("pane 2 did not open the same manuscript buffer")
            if modes == ["shared-buffer-peer-formatted"]:
                for pane in (1, 2):
                    region = current_pane_text(pane) or ""
                    if "passage" not in region or "**passage**" in region:
                        raise AssertionError(f"pane {pane} did not render shared semantic prose: {region!r}")

            os.write(master, b"\x1b[F PEER-EDIT")
            if not wait_for_pane_fragments(1, ("PEER-EDIT",), timeout=3.0) or not wait_for_pane_fragments(
                2, ("PEER-EDIT",), timeout=3.0
            ):
                raise AssertionError("editing through pane 2 did not synchronise the shared buffer")
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(1, timeout=3.0):
                raise AssertionError("pane 1 did not receive focus for peer cursor editing")
            os.write(master, b"\x1b[F\x7f")
            if not wait_for_pane_fragments(1, ("PEER-EDI",), timeout=3.0) or not wait_for_pane_fragments(
                2, ("PEER-EDI",), timeout=3.0
            ):
                raise AssertionError("pane 1 could not position its caret and delete from shared text")
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, timeout=3.0):
                raise AssertionError("pane 2 did not receive focus for shared-document undo/redo")
            os.write(master, b"\x1b[H\x1a")  # Home, then undo pane 1's deletion.
            if not wait_for_pane_fragments(1, ("PEER-EDIT",), timeout=3.0) or not wait_for_pane_fragments(
                2, ("PEER-EDIT",), timeout=3.0
            ):
                raise AssertionError("pane 2 could not undo a shared-document edit made in pane 1")
            os.write(master, b"\x19")  # Redo the edit while pane 2 remains focused.
            if not wait_for_pane_fragments(1, ("PEER-EDI",), timeout=3.0) or not wait_for_pane_fragments(
                2, ("PEER-EDI",), timeout=3.0
            ):
                raise AssertionError("pane 2 could not redo a shared-document edit made in pane 1")
            os.write(master, b"PEER-HEADER-")
            if not wait_for_pane_fragments(1, ("PEER-HEADER-", "PEER-EDI"), timeout=3.0) or not wait_for_pane_fragments(
                2, ("PEER-HEADER-", "PEER-EDI"), timeout=3.0
            ):
                raise AssertionError("shared undo/redo moved pane 2's independent caret from the document start")

            for number, suffix in ((1, b" P1"), (2, b" P2"), (1, b" P3")):
                os.write(master, b"\x1c" + str(number).encode())
                if not wait_for_focused_pane(number, timeout=3.0):
                    raise AssertionError(f"pane {number} did not receive focus")
                os.write(master, b"\x1b[F" + suffix)
                expected = suffix.decode().strip()
                if not all(wait_for_pane_fragments(pane, (expected,), timeout=3.0) for pane in (1, 2)):
                    raise AssertionError(f"shared text diverged after editing pane {number}: {expected}")

            os.write(master, b"\x1cx")  # Close original pane 1, keeping its shared buffer.
            if not wait_for_focused_pane(2, timeout=3.0):
                raise AssertionError("pane 2 did not survive closure of pane 1")
            os.write(master, b"\x1b[F\r")
            deadline = time.monotonic() + 3.0
            while time.monotonic() < deadline:
                region = current_pane_text(2) or ""
                if any(line.strip() == ">" for line in region.splitlines()):
                    break
                read_for(0.1)
            else:
                raise AssertionError("Enter did not immediately show the new empty line in pane 2: " + repr(region))
            os.write(master, b"FINAL")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"Saved at",), timeout=4.0):
                raise AssertionError("Save did not persist the peer-pane edit")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after shared-buffer peer editing")
            print("PTY shared-buffer workflow passed: peer edit, cross-pane undo/redo, independent caret, synchronization, and Save/reopen.")
            return

        if outline_view:
            os.write(master, b"\x1b")  # dismiss first-run welcome
            read_for(0.25)
            menu_start = len(output)
            os.write(master, b"\x1b[21~")  # F10
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)  # select View
            if not wait_for_screen_fragments((b"Show Scene Cards",), menu_start, timeout=3.0) and not wait_for_screen_fragments((b"Show Outline Tree",), menu_start, timeout=3.0):
                raise AssertionError("View menu did not expose the active outline presentation command")
            first_view_label = "Show Scene Cards" if "Show Scene Cards" in "".join(terminal_snapshot(output, 24, 80)) else "Show Outline Tree"
            os.write(master, b"\r")
            read_for(0.25)
            menu_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)
            expected_view_label = "Show Outline Tree" if first_view_label == "Show Scene Cards" else "Show Scene Cards"
            if not wait_for_screen_fragments((expected_view_label.encode("utf-8"),), menu_start, timeout=3.0):
                raise AssertionError("View menu label did not change after switching outline presentation")
            os.write(master, b"\x1b")  # close the View menu before exiting
            read_for(0.2)
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after switching outline presentations; visible tail: " + repr(ANSI_CONTROL.sub(b"", output[-1200:])))
            print("PTY unified-outline workflow passed: View menu switches between tree and scene-card presentations.")
            return

        if container_own_prose:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()

            def select_outline_title(title, down_count):
                book_marker = b"Title: Container Prose Outline"
                for _ in range(8):
                    if wait_for_screen_fragments((book_marker,), timeout=0.1):
                        break
                    os.write(master, b"\x1b[A")
                    read_for(0.22)
                else:
                    raise AssertionError("could not return Outline selection to the Book root")
                for _ in range(down_count):
                    os.write(master, b"\x1b[B")
                    read_for(0.22)
                deadline = time.monotonic() + 1.0
                found = False
                while time.monotonic() < deadline:
                    visible = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
                    if any(
                        f"{kind}: {title}" in visible
                        for kind in ("Title", "Section", "Chapter")
                    ):
                        found = True
                        break
                    read_for(0.1)
                if not found:
                    raise AssertionError(
                        f"could not select Outline item {title!r}: "
                        f"{terminal_snapshot(output, screen_rows, screen_columns)!r}"
                    )

            rows = terminal_snapshot(output, screen_rows, screen_columns)
            outline_text = "\n".join(rows)
            if "Part One" not in outline_text or "Chapter One" not in outline_text:
                raise AssertionError(f"container rows were not visible: {outline_text!r}")
            if "own prose" not in outline_text:
                raise AssertionError(f"container-owned prose was not discoverable on its owner row: {outline_text!r}")
            if "Part One prose" in outline_text or "Chapter One prose" in outline_text:
                raise AssertionError(f"container-owned prose appeared as duplicate Outline rows: {outline_text!r}")

            # Opening a Section must expose its direct prose without selecting a
            # synthetic second document row.
            select_outline_title("Part One", 1)
            os.write(master, b"\r")
            if not wait_for_pane_fragments(1, ("SECTION-OWN-PROSE",), timeout=4.0):
                raise AssertionError(
                    "opening the Section did not reveal its own prose; "
                    f"pane={current_pane_text(1)!r}; screen={terminal_snapshot(output, screen_rows, screen_columns)!r}"
                )
            os.write(master, b"\x1b")
            if not wait_for_pane_title(1, "Outline", timeout=3.0):
                raise AssertionError("Escape did not return to the originating Outline")

            # The Section is selected on return. Move to its Chapter and open
            # the Chapter-owned prose while preserving the child Scene row.
            select_outline_title("Chapter One", 2)
            os.write(master, b"\r")
            if not wait_for_pane_fragments(1, ("CHAPTER-OWN-PROSE",), timeout=4.0):
                raise AssertionError("opening the Chapter did not reveal its own prose")
            os.write(master, b"\x1b")
            if not wait_for_pane_title(1, "Outline", timeout=3.0):
                raise AssertionError("Escape did not return from Chapter prose to Outline")
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            outline_text = "\n".join(rows)
            if "SCENE-CHILD-PROSE" in outline_text:
                raise AssertionError("the Outline rendered manuscript text as a Scene row")

            # Removing a container's own prose remains explicitly available
            # without exposing that prose as a second logical item.
            select_outline_title("Part One", 1)
            open_outline_menu()
            select_visible_menu_item("Move Own Prose to Removed")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Move this prose document to Removed Prose Documents?",), timeout=3.0):
                raise AssertionError("the selected Section's own-prose removal was not discoverable")
            os.write(master, b"\x1b")
            read_for(0.3)
            os.write(master, b"\x1b")  # dismiss any remaining Outline menu
            read_for(0.3)
            if not request_saved_quit():
                raise AssertionError(
                    "quit confirmation did not appear after cancelling own-prose removal: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("container-owned prose workflow did not exit cleanly")
            print("PTY container prose workflow passed: single Outline rows, open/editable owner buffers, recoverable own-prose action and independent child scene.")
            return

        if switch_view_from_cards:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()

            def select_outline_item(title):
                deadline = time.monotonic() + 5.0
                while time.monotonic() < deadline:
                    rows = terminal_snapshot(output, screen_rows, screen_columns)
                    if any("▸" in row and title in row for row in rows):
                        return
                    os.write(master, b"\x1b[B")
                    read_for(0.12)
                raise AssertionError(
                    f"Outline item {title!r} was not selectable: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            def wait_for_selected_item(title):
                deadline = time.monotonic() + 4.0
                while time.monotonic() < deadline:
                    rows = terminal_snapshot(output, screen_rows, screen_columns)
                    if any("▸" in row and title in row for row in rows):
                        return
                    read_for(0.1)
                raise AssertionError(
                    f"{title!r} did not remain selected after switching views: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            select_outline_item("Arrival")

            menu_start = len(output)
            os.write(master, b"\x1b[21~")  # F10, then View
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)
            select_visible_menu_item("Show Scene Cards")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Scene Cards", b"Arrival"), menu_start, timeout=4.0):
                raise AssertionError("View > Show Scene Cards did not open the alternative outline presentation")
            wait_for_selected_item("Arrival")

            menu_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)
            if not wait_for_screen_fragments((b"Switch View",), menu_start, timeout=2.0):
                raise AssertionError("View menu hid Switch View outside the manuscript editor")
            select_visible_menu_item("Switch View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Switch View >",), menu_start, timeout=3.0):
                raise AssertionError("Switch View did not open its searchable selector from Scene Cards")
            for character in "Outline":
                os.write(master, character.encode("utf-8"))
                read_for(0.04)
            os.write(master, b"\r")
            if not wait_for_workspace_title("Outline", timeout=4.0):
                raise AssertionError("Switch View > Outline did not return to the interactive outline")
            wait_for_selected_item("Arrival")
            os.write(master, b" ")  # Apply the scene action to the restored selection.
            if not wait_for_screen_fragments((b"excluded",), timeout=3.0):
                raise AssertionError("the restored Outline selection did not receive the inclusion command")
            outline_menu = open_outline_menu()
            if not wait_for_screen_fragments((b"New Chapter",), outline_menu, timeout=2.0):
                raise AssertionError("Outline menu actions were unavailable after returning from Scene Cards")
            os.write(master, b"\x1b")
            read_for(0.2)
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after switching full-screen views")
            print("PTY Switch View passed: the selected scene survived Cards → Outline and accepted an item command.")
            return

        if search_outline_restore:
            show_outline_tree_presentation()
            os.write(master, b"/needle\r")  # quick search narrows the result view
            if not wait_for_screen_fragments((b"1 search result",), timeout=5.0):
                raise AssertionError(
                    "quick search did not display its single matching result; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            menu_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            for _ in range(10):
                if wait_for_screen_fragments((b"Show Scene Cards",), menu_start, timeout=0.1):
                    break
                os.write(master, b"\x1b[C")
                read_for(0.2)
            else:
                raise AssertionError(
                    "View menu did not expose Scene Cards from search results; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            select_visible_menu_item("Show Scene Cards")
            os.write(master, b"\r")
            if not wait_for_pane_title(1, "Outline · Scene Cards", timeout=5.0) or not wait_for_screen_fragments(("Scene Cards · 12".encode("utf-8"), b"Scene 05"), timeout=3.0):
                raise AssertionError(
                    "View > Show Scene Cards did not leave the search results; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            menu_start = len(output)
            os.write(master, b"\x1b[21~")
            if not wait_for_screen_fragments((b"Show Outline Tree",), menu_start, timeout=1.0):
                for _ in range(8):
                    os.write(master, b"\x1b[C")
                    read_for(0.15)
                    if wait_for_screen_fragments((b"Show Outline Tree",), menu_start, timeout=0.1):
                        break
                else:
                    raise AssertionError("View menu did not offer the outline tree from Scene Cards")
            select_visible_menu_item("Show Outline Tree")
            os.write(master, b"\r")
            if not wait_for_workspace_title("Outline", timeout=5.0):
                raise AssertionError(
                    "the application did not return to the manuscript outline; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            visible = "".join(rows)
            if "12 scene(s)" not in visible or "Scene 05" not in visible:
                raise AssertionError(f"outline count or selected search result was lost; screen: {rows!r}")
            selected_row = next(
                (row for row in rows if row.strip("│║ ").startswith("▸")),
                "",
            )
            if "Scene 05" not in selected_row:
                raise AssertionError(
                    "the matching scene was not retained as the outline selection; "
                    f"selected row: {selected_row!r}; screen: {rows!r}"
                )
            for _ in range(7):
                os.write(master, b"\x1b[B")
                read_for(0.12)
            if not wait_for_screen_fragments(("▸   [ ] Scene 12".encode("utf-8"),), timeout=2.0):
                raise AssertionError(
                    "the last manuscript item was not reachable after returning from search; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after restoring the outline")
            print("PTY search-to-outline passed: search retained its match, restored all manuscript items and closed cleanly.")
            return

        if outline_enter:
            if not wait_for_screen_fragments(
                (b"Guided Tour", b"Quick Start"), timeout=10.0
            ):
                raise AssertionError("the first-run welcome screen did not become ready")
            os.write(master, b"\x1b")  # dismiss the visible first-run welcome screen
            read_for(0.25)

            menu_start = open_global_menu_category("Navigate")
            select_visible_menu_item("Outline")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Part I", b"Chapter 1", b"Opening"), menu_start, timeout=5.0
            ):
                raise AssertionError(
                    "the hierarchical outline did not render its seeded nodes; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            # The tree includes the selectable Book root. Locate the Section
            # from its rendered identity rather than relying on a stale row
            # offset, then verify Enter opens its ordered manuscript sources.
            os.write(master, b"\x1b[A")
            if not wait_for_screen_fragments(("▸ ▾ Part I".encode("utf-8"),), timeout=2.0):
                raise AssertionError(
                    "Up from the initially selected Chapter did not select Part I; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Direct chapter prose remains unchanged.", b"Opening paragraph remains editable."),
                timeout=5.0,
            ):
                raise AssertionError(
                    "Enter on a section did not render its direct prose and descendant scene; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            # Shift+Down crosses the direct-prose boundary while retaining a
            # source-aware selection. Copy is handled by WIDE's internal
            # clipboard. Extend into the scene, replace the cross-document
            # range, and verify one Undo restores both source documents.
            os.write(master, b"\x1b[1;2B")
            os.write(master, b"\x1b[1;2C\x1b[1;2C")
            read_for(0.15)
            os.write(master, b"\x03")  # Ctrl+C copies the cross-source selection
            if not wait_for_screen_fragments(
                (b"Selection copied to the local clipboard",), timeout=3.0
            ):
                raise AssertionError(
                    "cross-source selection did not copy through the internal clipboard; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"X")  # replace the range across both source buffers
            read_for(0.15)
            os.write(master, b"\x1a")  # one Undo restores both affected buffers
            if not wait_for_screen_fragments(
                (b"Direct chapter prose remains unchanged.", b"Opening paragraph remains editable."),
                timeout=3.0,
            ):
                raise AssertionError(
                    "undo did not restore both source documents after a cross-document replacement; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            # Delete the same kind of cross-document selection through the
            # author-facing Edit menu. A single Undo must restore both source
            # buffers, and a second Undo must not consume an unrelated
            # single-buffer snapshot from the focused scene.
            os.write(master, b"\x1b[1;2B\x1b[1;2C\x1b[1;2C")
            read_for(0.15)
            start = open_global_menu_category("Edit")
            select_visible_menu_item("Delete Selection")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Selection deleted",), start, timeout=3.0):
                raise AssertionError(
                    "Edit > Delete Selection did not delete the continuous manuscript selection"
                )
            os.write(master, b"\x1a")
            if not wait_for_screen_fragments(
                (b"Direct chapter prose remains unchanged.", b"Opening paragraph remains editable."),
                timeout=3.0,
            ):
                raise AssertionError("one Undo did not restore both documents after continuous deletion")
            os.write(master, b"\x1a")
            if not wait_for_screen_fragments(
                (b"Direct chapter prose remains unchanged.", b"Opening paragraph remains editable."),
                timeout=3.0,
            ):
                raise AssertionError(
                    "a subsequent Undo changed content after grouped restoration; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            os.write(master, b"\x1b[B")  # move to the scene and clear any remaining selection
            os.write(master, b"\x1b[D")  # return to the scene's first character
            read_for(0.15)

            # The continuous view follows manuscript order. Moving below the
            # direct-prose source enters the scene's own shared buffer; typing
            # and saving must not flatten or overwrite the chapter prose.
            # Shift+Down already crossed that boundary, so type at its start.
            read_for(0.15)
            for character in "Edited scene: ":
                os.write(master, character.encode("utf-8"))
            os.write(master, b"\x13")  # Ctrl+S saves the focused source document
            if not wait_for_screen_fragments(
                (b"Edited scene: Opening paragraph remains editable.",), timeout=5.0
            ):
                raise AssertionError(
                    "continuous source-boundary editing did not reach the scene; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            os.write(master, b"\x1b")
            # After Enter explicitly opens a selected Outline item, Escape
            # returns to that originating Outline and preserves selection.
            read_for(0.22)
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("Escape did not return to the originating Outline")
            if not wait_for_screen_fragments((b"Part I", b"Chapter 1", b"Opening"), timeout=3.0):
                raise AssertionError("Escape returned to Outline without restoring the manuscript hierarchy")
            os.write(master, b"\x1b")
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("idle Escape changed the active Outline")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Outline navigation")
            print("PTY Outline workflow passed: Enter opens the selected item, Escape returns to the originating Outline, and idle Escape preserves it.")
            return

        if cross_document_clipboard:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not move_outline_selection_until(lambda row: "Source Passage" in row, "down"):
                raise AssertionError("clipboard source document was not selectable in the outline")
            os.write(master, b"\r")
            if not wait_for_workspace_title("Editor") or not wait_for_screen_fragments(
                (b"MANUSCRIPT-CLIPBOARD-PASSAGE",), timeout=3.0
            ):
                raise AssertionError("source manuscript document did not open")
            os.write(master, b"\x01\x03")  # Ctrl+A, Ctrl+C: copy the current document
            if not wait_for_screen_fragments((b"Selection copied to the local clipboard",), timeout=3.0):
                raise AssertionError("copy did not report success or use WIDE's internal clipboard")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("View did not return to the outliner after copying")
            if not move_outline_selection_until(lambda row: "Destination Passage" in row, "down"):
                raise AssertionError("clipboard destination document was not selectable")
            os.write(master, b"\r")
            if not wait_for_workspace_title("Editor") or not wait_for_screen_fragments(
                (b"DESTINATION-START",), timeout=3.0
            ):
                raise AssertionError("destination manuscript document did not open")
            os.write(master, b"\x1b[1;5F\x16")  # Ctrl+End, Ctrl+V
            if not wait_for_screen_fragments(
                (b"DESTINATION-START", b"MANUSCRIPT-CLIPBOARD-PASSAGE"), timeout=3.0
            ):
                raise AssertionError(
                    "the internal clipboard did not insert the selected manuscript text: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            # The project default explicitly normalises only unambiguous
            # whitespace at insertion. Verify the paste remains undoable and
            # redoable through the actual editor shortcuts.
            os.write(master, b"\x1a")  # Ctrl+Z
            read_for(0.2)
            if "MANUSCRIPT-CLIPBOARD-PASSAGE" in "".join(terminal_snapshot(output, 24, 80)):
                raise AssertionError("the internal clipboard paste could not be undone")
            os.write(master, b"\x19")  # Ctrl+Y
            if not wait_for_screen_fragments(
                (b"DESTINATION-START", b"MANUSCRIPT-CLIPBOARD-PASSAGE"), timeout=3.0
            ):
                raise AssertionError("redo did not restore the internal clipboard paste")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"SAVED",), timeout=5.0):
                raise AssertionError("cross-document paste was not saved")

            # Keep the destination manuscript in Pane 1 and open the external
            # source in a real independent Pane 2. Opening another buffer in
            # the only pane does not create a peer to paste into.
            os.write(master, b"\x1cV")  # Prefix + side-by-side split.
            if not wait_for_screen_fragments(
                (b"Pane 1", b"Pane 2", b"Split side-by-side"), timeout=3.0
            ):
                raise AssertionError("the clipboard workflow could not create its second pane")
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, ("Scratch buffer",), timeout=3.0):
                raise AssertionError("the new external-reference pane did not receive focus")
            menu_start = open_global_menu_category("File")
            select_visible_menu_item("Open Text File…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Choose a text file", b"A-reference.txt"), menu_start, timeout=3.0):
                raise AssertionError("Open Text File did not show the external reference in its browser")
            # Start on the directory tree. Tab focuses the contents pane;
            # directories sort before files, so config, screen and tmp precede
            # A-reference.txt in this isolated HOME.
            os.write(master, b"\t" + b"\x1b[B" * 3)
            read_for(0.3)
            rows = terminal_snapshot(output, 24, 80)
            if not any("A-reference.txt" in row and "▸" in row for row in rows):
                raise AssertionError("external reference file was not selected in the focused contents pane: " + repr(rows))
            os.write(master, b"\r")
            read_for(0.2)  # Enter places the selected filename in the dialogue field.
            os.write(master, b"\r")  # A second Enter opens the read-only reference.
            if not wait_for_focused_pane(
                2, ("REFERENCE-LINE-ONE", "REFERENCE-LINE-TWO"), timeout=5.0
            ):
                raise AssertionError(
                    "external reference text did not open in its read-only pane; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "; tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            # The same focused-pane selection operations must remain
            # available through the conventional Edit menu, even though this
            # source is read-only and is not a manuscript document.
            edit_select_all_start = len(output)
            os.write(master, b"\x1b[21~\x1b[C")  # F10, then Edit.
            read_for(0.25)
            select_visible_menu_item("Select All")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Selected all text in the read-only reference",), edit_select_all_start, timeout=3.0
            ):
                raise AssertionError("Edit > Select All did not select the read-only reference")
            os.write(master, b"\x1b[A")  # Move from the end of line two to line one.
            if not wait_for_screen_fragments((b"line 1, column 19",), timeout=2.0):
                raise AssertionError("Up did not move the external reference caret: " + repr(terminal_snapshot(output, 24, 80)))
            os.write(master, b"\x1b[B")
            if not wait_for_screen_fragments((b"line 2, column 19" + " · read-only".encode(),), timeout=2.0):
                raise AssertionError("Down did not advance the external reference caret: " + repr(terminal_snapshot(output, 24, 80)))
            rows = terminal_snapshot(output, 24, 80)
            second_line = next((row for row in rows if "REFERENCE-LINE-TWO" in row), "")
            if not second_line or ">" not in second_line[:second_line.index("REFERENCE-LINE-TWO")]:
                raise AssertionError("Down scrolled the reference instead of moving its visible caret: " + repr(rows))
            os.write(master, b"\x1b[1;5H")  # Return to the beginning for the exact-word selection.
            # The external pane behaves as a read-only editor: place its caret,
            # select exactly one word with Shift+Right, then copy it.
            os.write(master, b"\x1b[1;5H" + b"\x1b[1;2C" * len("REFERENCE"))
            copy_menu_start = len(output)
            os.write(master, b"\x1b[21~\x1b[C")  # F10, then Edit.
            read_for(0.25)
            select_visible_menu_item("Copy Selection")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Copied 9 characters to WIDE's clipboard",), timeout=3.0):
                raise AssertionError(
                    "Edit > Copy Selection did not copy selected external reference text; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "; tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[copy_menu_start:][-1600:]))
                )
            os.write(master, b"X\x7f\x16")  # typing, deletion and paste must not alter the source view.
            if not wait_for_screen_fragments((b"External reference files are read-only", b"REFERENCE-LINE-ONE"), timeout=3.0):
                raise AssertionError(
                    "read-only text pane accepted an edit or stopped rendering its source: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1c\t")  # Prefix + Tab focuses manuscript Pane 1.
            if not wait_for_focused_pane(1, ("DESTINATION-START",), timeout=3.0):
                raise AssertionError(
                    "prefix + Tab did not focus the manuscript pane; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "; tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1600:]))
                )
            os.write(master, b"\x1b[1;5F\x16")  # Ctrl+End, paste the selected word.
            if not wait_for_focused_pane(
                1, ("REFERENCE",), timeout=3.0
            ):
                raise AssertionError(
                    "external text did not paste into the manuscript buffer: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            # Focusing another pane may promote the legacy editor/reference
            # split to the shared numbered pane layout. Wait for that redraw
            # before measuring screen coordinates for mouse input.
            wait_for_screen_fragments((b"Pane 1", b"Pane 2", b"REFERENCE-LINE-TWO"), timeout=2.0)
            rows = terminal_snapshot(output, 24, 80)
            source_row_index = next(
                (index for index, row in enumerate(rows) if "REFERENCE-LINE-TWO" in row),
                None,
            )
            if source_row_index is None:
                raise AssertionError(
                    "the second external line was not visible for mouse selection: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "; tail="
                    + repr(ANSI_CONTROL.sub(b"", output[-1600:]))
                )
            source_row = rows[source_row_index]
            word_start = source_row.index("TWO")
            # terminal_snapshot reconstructs the full screen grid, so this is
            # already the screen column even when the reference occupies a
            # lower or side pane.
            screen_word_start = word_start
            outside_x = 1  # Cross the pane boundary into the manuscript pane.
            os.write(master, f"\x1b[<0;{screen_word_start + 1};{source_row_index + 1}M".encode("ascii"))
            os.write(master, b"\x03")  # An empty click selection must route Copy to this pane.
            if not wait_for_screen_fragments((b"Select text in the read-only reference before copying",), timeout=2.0):
                raise AssertionError(
                    "mouse click did not focus the external reference pane for its local Copy command: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + f"; source_row={source_row!r} row_index={source_row_index} word_x={screen_word_start}"
                )
            os.write(master, f"\x1b[<32;{outside_x + 1};{source_row_index + 1}M".encode("ascii"))
            os.write(master, f"\x1b[<0;{outside_x + 1};{source_row_index + 1}m".encode("ascii"))
            os.write(master, b"\x03")
            if not wait_for_screen_fragments((b"Select text in the read-only reference",), timeout=3.0):
                raise AssertionError(
                    "dragging out of the reference pane selected text across pane boundaries: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "; tail="
                    + repr(ANSI_CONTROL.sub(b"", output[-1000:]))
                )
            os.write(master, f"\x1b[<0;{screen_word_start + 1};{source_row_index + 1}M".encode("ascii"))
            os.write(master, f"\x1b[<32;{screen_word_start + 4};{source_row_index + 1}M".encode("ascii"))
            os.write(master, f"\x1b[<0;{screen_word_start + 4};{source_row_index + 1}m".encode("ascii"))
            os.write(master, b"\x03")
            if not wait_for_screen_fragments((b"Copied 3 characters to WIDE's clipboard",), timeout=3.0):
                raise AssertionError("mouse-selected external text was not copied as an exact substring")
            os.write(master, b"\x1c\t")  # Prefix + Tab focuses manuscript Pane 1.
            if not wait_for_focused_pane(1, ("REFERENCE",), timeout=3.0):
                raise AssertionError(
                    "prefix + Tab did not return to the manuscript pane: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b[1;5F\x16")  # Ctrl+End, paste the selected word.
            if not wait_for_focused_pane(1, ("REFERENCETWO",), timeout=3.0):
                raise AssertionError("mouse-copied external text did not paste into the manuscript")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"SAVED",), timeout=5.0):
                raise AssertionError("external reference paste was not saved")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("clipboard workflow did not exit cleanly after saving")
            print("PTY clipboard workflow passed: copied across documents and from a read-only external file into the manuscript; saved and exited.")
            return

        if insert_edit_actions:
            wait_for_authoring_pane(1, ("Opening paragraph.",))

            date_start = len(output)
            os.write(master, b"\x1b[21~")  # F10; wait for the rendered menu before continuing.
            deadline = time.monotonic() + 3.0
            while current_menu_category() is None and time.monotonic() < deadline:
                read_for(0.05)
            focus_menu_category("Insert")
            select_visible_menu_item("Insert Date and Time")
            os.write(master, b"\r")
            if not wait_for_fragments(
                (b"Inserted", b"UTC"), date_start, timeout=3.0
            ):
                raise AssertionError(
                    "Insert > Insert Date/Time did not run through the menu; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )

            file_start = len(output)
            open_global_menu_category("Insert")
            select_visible_menu_item("Insert File…")
            os.write(master, b"\r")
            if not wait_for_fragments(
                (b"Selectedpath:", b"EnterConfirm"),
                file_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Insert > Insert File did not open the shared browser; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"\t" + b"\x1b[B" * 3 + b"\r\r")
            if not wait_for_fragments(
                (b"Inserted", b"imported.txt"),
                file_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "Insert File did not insert the selected UTF-8 file; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"\x13")  # Ctrl+S
            read_for(0.3)
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after insertion")
            print("PTY editing workflow passed: Insert Date/Time and Insert File work through the menus.")
            return

        if live_counts:
            restored_counts = modes == ["live-counts-restored"]
            set_size(master, 60, 180)
            screen_rows, screen_columns = 60, 180
            read_for(0.3)
            wait_for_authoring_pane(
                3 if restored_counts else 1,
                ("Draft scene",) if restored_counts else ("Source Passage",),
            )

            def assert_live_counts(words):
                deadline = time.monotonic() + 4.0
                while time.monotonic() < deadline:
                    outline = current_pane_text(1) or ""
                    cards = current_pane_text(2) or ""
                    if (
                        re.search(rf"Draft scene[^\n]*\b{words} words\b", outline)
                        and re.search(rf"Draft chapter[^\n]*\b{words + 4} words\b", outline)
                        and re.search(rf"Draft section[^\n]*\b{words + 4} words\b", outline)
                        and re.search(rf"Draft scene.*?\b{words} words\b", cards, re.S)
                    ):
                        return
                    read_for(0.1)
                raise AssertionError(
                    f"live counts did not update to {words}: outline={outline!r}; cards={cards!r}"
                )

            if modes == ["live-counts"]:
                show_outline_tree_presentation()
                if not move_outline_selection_until(
                    lambda row: "Source Passage" in row, "down"
                ):
                    raise AssertionError("count regression source could not be selected")
                os.write(master, b"\r")
                if not wait_for_focused_pane(1, ("Alpha beta.",), timeout=3.0):
                    raise AssertionError("count regression source did not open")
                os.write(master, b"\x01\x03")
                if not wait_for_screen_fragments(
                    (b"Selection copied to the local clipboard",), timeout=3.0
                ):
                    raise AssertionError("source prose was not copied")
                show_outline_tree_presentation()
                os.write(master, b"\x1cV\x1c2")
                if not wait_for_focused_pane(2, timeout=3.0):
                    raise AssertionError("count regression Cards pane did not receive focus")
                choose_pane_view(2, "Scene Cards")
                os.write(master, b"\x1cH\x1c3")
                if not wait_for_focused_pane(3, timeout=3.0):
                    raise AssertionError("count regression manuscript pane did not receive focus")
                choose_pane_view(3, "Outline")
                if not move_outline_selection_until_in_pane(
                    3, lambda row: "Draft scene" in row, "down", attempts=10
                ):
                    raise AssertionError("empty destination scene could not be selected")
                os.write(master, b"\r")
                if not wait_for_focused_pane(3, ("Draft scene",), timeout=3.0):
                    raise AssertionError("empty destination scene did not open")
                assert_live_counts(0)
                open_global_menu_category("Edit")
                select_visible_menu_item("Paste")
                os.write(master, b"\r")
                if not wait_for_focused_pane(3, ("Alpha beta.",), timeout=3.0):
                    raise AssertionError("Edit > Paste did not populate the destination")
                assert_live_counts(4)
                os.write(master, b"\x1a")
                assert_live_counts(0)
                os.write(master, b"\x19")
                assert_live_counts(4)
                expected = "Alpha beta.\n\nGamma delta.\n"
                deadline = time.monotonic() + 8.0
                while time.monotonic() < deadline:
                    saved = [
                        path for path in pathlib.Path(project).joinpath("manuscript").rglob("*.md")
                        if path.read_text(encoding="utf-8") == expected
                    ]
                    if len(saved) == 2:
                        break
                    read_for(0.1)
                else:
                    raise AssertionError("autosave did not persist both exact manuscript texts")
                assert_live_counts(4)
                for pane in (2, 1, 3):
                    os.write(master, b"\x1c" + str(pane).encode())
                    if not wait_for_focused_pane(pane, ("Draft scene",), timeout=3.0):
                        raise AssertionError("save-state regression could not focus its peer pane")
                    if not wait_for_screen_fragments(
                        (b"Project: Live counts", b"[UNSAVED]"), timeout=3.0
                    ) or not wait_for_screen_absence(b"[SAVED]", timeout=1.0):
                        raise AssertionError("autosave falsely presented the project as explicitly saved")
                os.write(master, b"\x13")
                if not wait_for_screen_fragments((b"[SAVED]",), timeout=5.0):
                    raise AssertionError("explicit Save did not complete")
                choose_pane_view(3, "Outline")
                if not wait_for_focused_pane(3, ("Outline", "Draft scene"), timeout=3.0):
                    raise AssertionError("View > Switch View did not restore the destination Outline")
            assert_live_counts(4)
            for number in [1, 2, 3]:
                os.write(master, b"\x1c" + str(number).encode("ascii"))
                if not wait_for_focused_pane(number, timeout=3.0):
                    raise AssertionError(f"count regression pane {number} lost focus")
                assert_live_counts(4)
            request_saved_quit()
            deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while not finished_pid and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status):
                raise AssertionError("live-count regression did not exit cleanly")
            print("PTY live-count workflow passed: menu paste, undo/redo, peer ancestors, autosave, Save and restart.")
            return

        if outline_scope_panes:
            wait_for_authoring_pane(1, ("Arrival",))
            set_size(master, 60, 180)
            screen_rows, screen_columns = 60, 180
            read_for(0.3)
            restored = modes == ["outline-scope-panes-restored"]
            if not restored:
                show_outline_tree_presentation()
                os.write(master, b"\x1cV")
                if not wait_for_screen_fragments((b"Split side-by-side",), timeout=3.0):
                    raise AssertionError("could not split the ordinary Outline")
                os.write(master, b"\x1c2")
                if not wait_for_focused_pane(2, timeout=3.0):
                    raise AssertionError("pane two did not receive focus")
                choose_pane_view(2, "Outline")
                if not move_outline_selection_until_in_pane(
                    2, lambda row: "Part One" in row, "up", attempts=8
                ):
                    raise AssertionError("the section could not be selected in pane two")
                open_outline_menu()
                select_visible_menu_item("Narrow Outline to Selection")
                os.write(master, b"\r")
                if not wait_for_screen_absence(b"Narrow Outline to Selection", timeout=3.0):
                    raise AssertionError("the named narrowing command did not finish")
                if not wait_for_focused_pane(2, ("Needle scene",), timeout=3.0):
                    raise AssertionError("the narrowed Outline did not render its selected branch")
                region = current_pane_text(2) or ""
                if "Needle scene" not in region or "Outside" in region:
                    raise AssertionError(f"pane two did not isolate its branch: {region!r}")
                os.write(master, b"\x1cH")
                if not wait_for_screen_fragments((b"Split top-to-bottom",), timeout=3.0):
                    raise AssertionError("could not split the narrowed pane")
                os.write(master, b"\x1c3")
                if not wait_for_focused_pane(3, timeout=3.0):
                    raise AssertionError("pane three did not receive focus")
                choose_pane_view(3, "Outline")
                os.write(master, b"/Needle\r")
                if not wait_for_focused_pane(3, ("Search", "Needle scene"), timeout=3.0):
                    raise AssertionError("pane three did not show its scene-search result")
            for number, expected in (
                (1, "Outside scene"),
                (2, "Needle scene"),
                (3, "Needle scene"),
                (1, "Outside scene"),
            ):
                os.write(master, b"\x1c" + str(number).encode("ascii"))
                if not wait_for_focused_pane(number, (expected,), timeout=3.0):
                    raise AssertionError(f"pane {number} lost its independent projection")
                for peer, marker, excluded in (
                    (1, "Outside scene", None),
                    (2, "Needle scene", "Outside"),
                    (3, "Needle scene", "Outside scene"),
                ):
                    region = current_pane_text(peer) or ""
                    if marker not in region or (excluded and excluded in region) or "<missing" in region:
                        raise AssertionError(f"pane {peer} changed during focus: {region!r}")
            if restored:
                os.write(master, b"\x1c2")
                if not wait_for_focused_pane(2, ("Needle scene",), timeout=3.0):
                    raise AssertionError("the restored narrowed pane could not receive focus")
                open_outline_menu()
                select_visible_menu_item("Widen Outline")
                os.write(master, b"\r")
                if not wait_for_screen_absence(b"Widen Outline", timeout=3.0):
                    raise AssertionError("the named widen command did not finish")
                if not wait_for_focused_pane(2, ("Outside scene",), timeout=3.0):
                    region = current_pane_text(2) or ""
                    raise AssertionError(
                        f"Widen Outline did not restore this pane's manuscript: {region!r}"
                    )
                os.write(master, b"\x1c3")
                if not wait_for_focused_pane(3, ("Needle scene",), timeout=3.0):
                    raise AssertionError("the restored Search pane could not receive focus")
                os.write(master, b"\r")
                if not wait_for_focused_pane(
                    3, ("Needle scene", "Needle drafting text."), timeout=3.0
                ):
                    raise AssertionError("Search opened a positional catalogue item instead of its result")
            request_saved_quit()
            deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while not finished_pid and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status):
                raise AssertionError("the independent Outline/Search journey did not exit cleanly")
            print("PTY Outline scope workflow passed: independent peers, restart, named widening and result identity.")
            return

        if removed_outline_panes:
            wait_for_authoring_pane(1, ("Arrival",))
            set_size(master, 50, 180)
            screen_rows, screen_columns = 50, 180
            read_for(0.3)
            restored = modes == ["removed-outline-panes-restored"]
            if not restored:
                show_outline_tree_presentation()
                os.write(master, b"\x1cV")
                if not wait_for_screen_fragments((b"Split side-by-side",), timeout=3.0):
                    raise AssertionError("could not split the ordinary Outline")
                os.write(master, b"\x1c2")
                if not wait_for_focused_pane(2, timeout=3.0):
                    raise AssertionError("the second pane could not receive focus")
                choose_pane_view(2, "Outline")
                open_outline_menu()
                select_visible_menu_item("Show Removed Prose Documents")
                os.write(master, b"\r")
                if not wait_for_focused_pane(2, ("Removed", "Discarded preface"), timeout=3.0):
                    raise AssertionError("removed prose did not display its author-facing title")
                os.write(master, b"\x1cH")
                if not wait_for_screen_fragments((b"Split top-to-bottom",), timeout=3.0):
                    raise AssertionError("could not split the second Outline")
                os.write(master, b"\x1c3")
                if not wait_for_focused_pane(3, timeout=3.0):
                    raise AssertionError("the third pane could not receive focus")
                choose_pane_view(3, "Outline")
                open_outline_menu()
                select_visible_menu_item("Show Removed Sections and Chapters")
                os.write(master, b"\r")
                if not wait_for_focused_pane(3, ("Discarded chapter",), timeout=3.0):
                    raise AssertionError("the third pane did not show the removed chapter")
            for number, expected, forbidden in (
                (1, "Arrival", "Discarded"),
                (2, "Discarded preface", "Arrival"),
                (3, "Discarded chapter", "Arrival"),
                (1, "Arrival", "Discarded"),
            ):
                os.write(master, b"\x1c" + str(number).encode("ascii"))
                if not wait_for_focused_pane(number, (expected,), timeout=3.0):
                    raise AssertionError(f"pane {number} lost its Outline filter or named item")
                region = current_pane_text(number) or ""
                if forbidden in region or "<missing" in region:
                    raise AssertionError(f"pane {number} mixed or lost Outline records: {region!r}")
            if restored:
                for number, action, dialog_title, item in (
                    (2, "Restore Selected Prose Document", "Restore Prose Document", "Discarded preface"),
                    (3, "Restore Selected Section or Chapter", "Restore its original hierarchy", "Discarded chapter"),
                ):
                    os.write(master, b"\x1c" + str(number).encode("ascii"))
                    if not wait_for_focused_pane(number, (item,), timeout=3.0):
                        raise AssertionError("the restored pane could not receive contextual input")
                    open_outline_menu()
                    select_visible_menu_item(action)
                    os.write(master, b"\r")
                    if not wait_for_screen_fragments(
                        (dialog_title.encode("utf-8"), item.encode("utf-8")), timeout=3.0
                    ):
                        raise AssertionError(f"pane {number} did not target its own restore dialog")
                    os.write(master, b"\x1b")
                    if not wait_for_screen_absence(dialog_title.encode("utf-8"), timeout=3.0):
                        raise AssertionError("Escape did not cancel restoration")
            request_saved_quit()
            deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while not finished_pid and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status):
                raise AssertionError("application did not exit after the independent Outline journey")
            print("PTY removed Outline workflow passed: three projections, real restart and contextual restore/cancel.")
            return

        if removed_scenes_panes:
            wait_for_authoring_pane(1, ("Arrival",))
            set_size(master, 44, 160)
            screen_rows, screen_columns = 44, 160
            read_for(0.3)
            restored = modes == ["removed-scenes-panes-restored"]
            if not restored:
                show_outline_tree_presentation()
                os.write(master, b"\x1cV")
                if not wait_for_screen_fragments((b"Split side-by-side",), timeout=3.0):
                    raise AssertionError("could not split the manuscript Outline")
                os.write(master, b"\x1c2")
                if not wait_for_focused_pane(2, timeout=3.0):
                    raise AssertionError("the new pane could not receive focus")
                choose_pane_view(2, "Scene Cards")
                start = open_outline_menu()
                select_visible_menu_item("Show Removed Scenes")
                os.write(master, b"\r")
                if not wait_for_focused_pane(
                    2, ("Removed Scenes", "Discarded letter", "Lost map"), timeout=3.0
                ):
                    raise AssertionError("the second pane did not show both removed scenes")
                os.write(master, b"\x1b[B")
            else:
                if not wait_for_focused_pane(1, ("Arrival", "Later"), timeout=3.0):
                    raise AssertionError("session restoration lost the focused manuscript Outline")
                os.write(master, b"\x1c2")
            if not wait_for_focused_pane(
                2, ("Removed Scenes", "▸ Lost map"), timeout=3.0
            ):
                raise AssertionError("removed-scene selection skipped or forgot an excluded scene")
            os.write(master, b"\x1c1")
            if not wait_for_focused_pane(1, ("Arrival", "Later"), timeout=3.0):
                raise AssertionError("the other pane lost its active manuscript rows")
            for number in (1, 2):
                region = current_pane_text(number) or ""
                expected = ("Arrival", "Later") if number == 1 else ("Discarded letter", "Lost map")
                forbidden = ("Discarded letter", "Lost map") if number == 1 else ("Arrival", "Later")
                if not all(text in region for text in expected) or any(
                    text in region for text in forbidden
                ):
                    raise AssertionError(f"pane {number} mixed active and removed scenes: {region!r}")
            if restored:
                os.write(master, b"\x1c2")
                if not wait_for_focused_pane(2, ("Removed Scenes",), timeout=3.0):
                    raise AssertionError("the restored Removed Scenes pane could not receive focus")
                start = open_outline_menu()
                select_visible_menu_item("Return to Outline")
                os.write(master, b"\r")
                if not wait_for_focused_pane(
                    2, ("Scene Cards", "Arrival", "Later"), timeout=3.0
                ):
                    raise AssertionError("Return to Outline did not restore this pane's normal Cards")
            request_saved_quit()
            deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while not finished_pid and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status):
                raise AssertionError("application did not exit cleanly after the removed-pane journey")
            print("PTY removed-pane workflow passed: isolated catalogs, excluded navigation and restored return context.")
            return

        if removed_scenes:
            wait_for_authoring_pane(1, ("Arrival",))
            read_for(0.25)
            show_scene_cards_presentation()
            menu_start = open_outline_menu()
            select_visible_menu_item("Show Removed Scenes")
            os.write(master, b"\r")
            if not wait_for_fragments((b"Noremovedscenes", b"ReturntoOutline"), menu_start, timeout=3.0):
                raise AssertionError(
                    "Removed Scenes did not show its specific empty state; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"\x1b")  # Idle Esc leaves this view unchanged.
            read_for(0.2)
            after_escape = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "No removed scenes" not in after_escape or "Return to Outline" not in after_escape:
                raise AssertionError(
                    "idle Esc changed the Removed Scenes view; visible tail: "
                    + repr(after_escape)
                )
            return_start = open_outline_menu()
            select_visible_menu_item("Return to Outline")
            os.write(master, b"\r")
            if not wait_for_fragments((b"Included", b"Arrival"), return_start, timeout=3.0):
                raise AssertionError(
                    "Outline > Return to Outline did not restore Scene Cards and its prior selection; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after returning from Removed Scenes")
            print("PTY Removed Scenes workflow passed: idle Esc preserves the view and the named Outline action returns to Cards.")
            return

        if special_character:
            os.write(master, b"\x1b")  # dismiss the first-run welcome/tutorial panel
            read_for(0.25)
            picker_start = len(output)
            os.write(master, b"\x1b[21~" + b"\x1b[C" * 2)
            select_visible_menu_item("Special Character…")
            os.write(master, b"\r")
            if not wait_for_fragments(
                (b"Insert Special Character", b"U+XXXX"), picker_start, timeout=3.0
            ):
                raise AssertionError(
                    "Insert > Special Character did not open the searchable picker; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"U+2014\r")
            if not wait_for_screen_fragments(("—The opening paragraph.".encode(),), picker_start, timeout=3.0):
                raise AssertionError(
                    "The U+2014 code point was not visible in the manuscript; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"\x13")  # Ctrl+S
            if not wait_for_screen_fragments((b"[SAVED]",), picker_start, timeout=3.0):
                raise AssertionError("special-character insertion did not report a saved state")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after special-character insertion")
            print("PTY special-character workflow passed: Insert menu, Unicode code point, save, and quit.")
            return

        if named_layouts:
            os.write(master, b"\x1b")  # dismiss the first-run welcome/tutorial panel
            read_for(0.25)

            save_start = len(output)
            os.write(master, b"\x1b[21~")  # F10
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)  # View
            select_visible_menu_item("Save Layout")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"SaveLayout", b"Entersaves", b"Esccancels"),
                save_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "View > Save Layout did not open its named-layout prompt; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"UAT Layout\r")
            if not wait_for_screen_fragments(
                (b"Savedwindowlayout", b"UATLayout"), save_start, timeout=3.0
            ):
                raise AssertionError("named window layout was not saved through View menu")

            load_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)  # View
            select_visible_menu_item("Load Layout")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"LoadLayout", b"UATLayout", b"Enterloads"),
                load_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "View > Load Layout did not show the available layout; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"UAT Layout\r")
            if not wait_for_screen_fragments(
                (b"Loadedwindowlayout", b"UATLayout"), load_start, timeout=3.0
            ):
                raise AssertionError("named window layout was not restored through View menu")

            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after layout workflow")
            print("PTY window-layout workflow passed: View menu saves and reloads a named project layout.")
            return

        if split_navigation:
            # The application now deliberately shows its startup chooser to
            # new users. Select the first, explicit Resume Last Project action
            # instead of dismissing the chooser with Escape (which is no
            # longer a valid way to reach the project).
            if wait_for_screen_fragments(
                (b"Welcome to Writer's IDE", b"Resume Last Project"), timeout=1.0
            ):
                os.write(master, b"\r")
            if not wait_for_screen_fragments((b"PANE-LINE-00",), timeout=5.0):
                raise AssertionError(
                    "the opening document was not visible before splitting; current screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )

            if pty_wrapper is not None:
                cleanup_probe = os.environ.get("WIDE_PTY_TEST_CLEANUP_PROBE")
                if cleanup_probe == "assertion":
                    raise AssertionError("intentional multiplexer cleanup assertion probe")
                if cleanup_probe == "timeout":
                    raise TimeoutError("intentional multiplexer cleanup timeout probe")
                if cleanup_probe == "interrupt":
                    interrupt_marker = os.environ.get("WIDE_PTY_TEST_INTERRUPT_MARKER")
                    if interrupt_marker:
                        with open(interrupt_marker, "w", encoding="utf-8") as marker_file:
                            marker_file.write("ready")
                    os.kill(os.getpid(), signal.SIGTERM)
                interrupt_marker = os.environ.get("WIDE_PTY_TEST_INTERRUPT_MARKER")
                if interrupt_marker:
                    with open(interrupt_marker, "w", encoding="utf-8") as marker_file:
                        marker_file.write("ready")
                    while True:
                        time.sleep(1.0)

                def wrapper_screen():
                    if pty_wrapper != "tmux":
                        return terminal_snapshot(output, screen_rows, screen_columns)
                    result = subprocess.run(
                        ["tmux", "-L", "wide-prefix-pty", "capture-pane", "-p", "-t", "wide-prefix-pty:0.0"],
                        env=environment,
                        capture_output=True,
                        text=True,
                        timeout=5,
                    )
                    if result.returncode != 0:
                        raise AssertionError(f"tmux capture-pane failed: {result.stderr}")
                    return result.stdout.splitlines()

                def wait_for_wrapper_screen_fragments(markers, timeout=3.0):
                    deadline = time.monotonic() + timeout
                    while time.monotonic() < deadline:
                        visible = "".join("".join(wrapper_screen()).split())
                        if all(marker.decode("utf-8").replace(" ", "") in visible for marker in markers):
                            return True
                        read_for(0.1)
                    return False

                # Keep the multiplexer probe focused on the raw prefix path;
                # F10 and Escape may be intercepted by the host layer.
                os.write(master, b"\x1c")
                if not wait_for_wrapper_screen_fragments((b"Pane prefix",)):
                    raise AssertionError(f"{pty_wrapper} did not forward ASCII 0x1C")
                os.write(master, b"v")
                if not wait_for_wrapper_screen_fragments(
                    (b"Split side-by-side",)
                ):
                    raise AssertionError(f"{pty_wrapper} did not forward the separate V command")
                os.write(master, b"\x1c")
                if not wait_for_wrapper_screen_fragments((b"Pane prefix",)):
                    raise AssertionError(f"{pty_wrapper} did not reactivate ASCII 0x1C")
                os.write(master, b"\x31")
                if not wait_for_wrapper_screen_fragments(
                    (b"Focused pane 1",)
                ):
                    raise AssertionError(
                        f"{pty_wrapper} did not execute the separate ASCII 0x31 pane selection; "
                        f"screen={wrapper_screen()}"
                    )
                request_saved_quit()
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError(f"WIDE did not exit cleanly under {pty_wrapper}")
                print(
                    f"PTY prefix workflow passed through {pty_wrapper}: separate 0x1C + V split, then 0x1C + 0x31 focused pane 1."
                )
                return

            split_start = len(output)
            os.write(master, b"\x1b[21~")  # F10
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)  # View
            if not wait_for_screen_fragments(
                (b"Pane Commands", b"Ctrl+\\"), split_start, timeout=2.0
            ):
                raise AssertionError(
                    "View menu did not show the window command and canonical Ctrl+Backslash label"
                )
            select_visible_menu_item("Split side-by-side")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Split side-by-side",), split_start, timeout=3.0):
                raise AssertionError(
                    "Window split did not open a second pane; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "\nraw visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1200:]))
                )

            # Splitting retains focus on the original pane. Explicitly focus
            # pane 2 before scrolling its independent viewport.
            os.write(master, b"\x1c2")
            if not wait_for_focused_pane(2, timeout=3.0):
                raise AssertionError("pane 2 could not receive focus after the split")
            navigate_start = open_global_menu_category("Navigate")
            select_visible_menu_item("Open Scene in Focused Pane…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Scene in Focused Pane",), navigate_start, timeout=3.0):
                raise AssertionError("Navigate did not offer scene selection in pane 2")
            os.write(master, b"\r")  # Open the selected Harbour scene in pane 2.
            if not wait_for_pane_fragments(2, ("PANE-LINE-00",), timeout=3.0):
                raise AssertionError("pane 2 did not open the selected manuscript before scrolling")
            os.write(master, b"\x1b[6~" * 3)  # Page Down in the focused second view
            read_for(0.3)
            rows = terminal_snapshot(output, 24, 80)
            screen = "\n".join(rows)
            if "PANE-LINE-00" not in screen or "PANE-LINE-30" not in screen:
                raise AssertionError(
                    "scrolling the second window did not preserve independent viewports; screen: "
                    + repr(rows)
                )

            focus_start = len(output)
            def send_window_prefix():
                start = len(output)
                os.write(master, b"\x1c")  # ASCII FS: Ctrl+Backslash (Crossterm decodes Ctrl+4)
                if not wait_for_screen_fragments((b"Pane prefix",), start, timeout=3.0):
                    finished, status = os.waitpid(child_pid, os.WNOHANG)
                    if finished == child_pid and os.WIFSIGNALED(status):
                        raise AssertionError(
                            "Ctrl+Backslash raised a signal instead of reaching Crossterm"
                        )
                    raise AssertionError(
                        "ASCII 0x1C did not activate the window-management prefix; current screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                        + "\nrecent output: "
                        + repr(ANSI_CONTROL.sub(b"", output[-1600:]))
                    )
                finished, status = os.waitpid(child_pid, os.WNOHANG)
                if finished == child_pid and os.WIFSIGNALED(status):
                    raise AssertionError(
                        "raw terminal mode did not suppress SIGQUIT for Ctrl+Backslash"
                    )
                return start

            send_window_prefix()  # prefix-only input is observably active before the next key
            os.write(master, b"\x1b[D")  # Arrows are manuscript/navigation keys, not prefix commands.
            if not wait_for_screen_fragments((b"Window command not recognised", b"received Left"), focus_start, timeout=3.0):
                raise AssertionError("a rejected directional prefix sequence was not safely consumed")
            rows = terminal_snapshot(output, 24, 80)
            if not pane_is_focused(2, rows) or "PANE-LINE-30" not in "\n".join(rows):
                raise AssertionError("invalid prefix input changed pane focus or content: " + repr(rows))
            focus_start = send_window_prefix()
            os.write(master, b"\t")
            if not wait_for_screen_fragments((b"Focused next window",), focus_start, timeout=3.0):
                raise AssertionError("Ctrl+Backslash, Tab did not focus the next pane after invalid input")
            os.write(master, b"\x1b[6~")  # Page Down in the first/editor window
            read_for(0.3)
            rows = terminal_snapshot(output, 24, 80)
            screen = "\n".join(rows)
            if "PANE-LINE-10" not in screen or "PANE-LINE-30" not in screen:
                raise AssertionError(
                    "scrolling the first window changed the second window or did not move independently; screen: "
                    + repr(rows)
                )

            # Exercise the approved physical key sequence (prefix, release,
            # then M) against two independently scrolled manuscript views.
            # Maximising must hide the peer temporarily, then restore the same
            # pane identities and viewport positions without changing content.
            before_maximize = terminal_snapshot(output, 24, 80)
            def marker_row(rows, marker):
                return next(
                    (index for index, row in enumerate(rows) if marker in row),
                    None,
                )

            pane_one_row = marker_row(before_maximize, "PANE-LINE-10")
            pane_two_row = marker_row(before_maximize, "PANE-LINE-30")
            if pane_one_row is None or pane_two_row is None:
                raise AssertionError("both independently scrolled panes must be visible before maximising")
            maximize_start = len(output)
            os.write(master, b"\x1c")
            if not wait_for_screen_fragments((b"Pane prefix",), maximize_start, timeout=3.0):
                raise AssertionError("Ctrl+Backslash did not activate the prefix before maximising")
            os.write(master, b"m")
            if not wait_for_screen_fragments((b"maximized",), maximize_start, timeout=3.0):
                raise AssertionError("Ctrl+Backslash then M did not maximise the focused pane")
            maximized_rows = terminal_snapshot(output, 24, 80)
            if "PANE-LINE-10" not in "\n".join(maximized_rows):
                raise AssertionError("maximising hid or replaced the focused manuscript buffer")
            restore_start = len(output)
            os.write(master, b"\x1c")
            if not wait_for_screen_fragments((b"Pane prefix",), restore_start, timeout=3.0):
                raise AssertionError("Ctrl+Backslash did not reactivate before restoring the layout")
            os.write(master, b"m")
            if not wait_for_screen_fragments((b"layout restored",), restore_start, timeout=3.0):
                raise AssertionError("Ctrl+Backslash then M did not restore the prior pane layout")
            restored_rows = terminal_snapshot(output, 24, 80)
            if marker_row(restored_rows, "PANE-LINE-10") != pane_one_row:
                raise AssertionError(
                    "restoring maximised layout changed pane 1's rendered scroll position: "
                    f"before={pane_one_row}, after={marker_row(restored_rows, 'PANE-LINE-10')}; "
                    f"before_screen={before_maximize!r}; after_screen={restored_rows!r}"
                )
            if marker_row(restored_rows, "PANE-LINE-30") != pane_two_row:
                raise AssertionError("restoring maximised layout changed pane 2's scroll position")
            if not all(marker in "\n".join(restored_rows) for marker in ("PANE-LINE-10", "PANE-LINE-30")):
                raise AssertionError("restoring maximised layout lost a manuscript pane's visible content")

            focus_start = send_window_prefix()
            os.write(master, b"\t")
            if not wait_for_screen_fragments((b"Focused next window",), focus_start, timeout=3.0):
                raise AssertionError("Ctrl+Backslash, Tab did not focus the next pane")
            focus_start = send_window_prefix()
            os.write(master, b"\x1b[Z")  # terminal Shift+Tab / BackTab
            if not wait_for_screen_fragments((b"Focused previous window",), focus_start, timeout=3.0):
                raise AssertionError("Ctrl+Backslash, Shift+Tab did not focus the previous pane")

            operation_start = send_window_prefix()
            os.write(master, b"h")
            if not wait_for_screen_fragments((b"Split top-to-bottom",), operation_start, timeout=3.0):
                raise AssertionError("Ctrl+Backslash, H did not create a horizontal split")
            focus_start = send_window_prefix()
            os.write(master, b"3")
            if not wait_for_screen_fragments((b"Focused pane 3",), focus_start, timeout=3.0):
                raise AssertionError("new pane 3 did not receive direct focus")
            focus_start = send_window_prefix()
            os.write(master, b"\x1b[C")
            if not wait_for_screen_fragments((b"Window command not recognised", b"received Right"), focus_start, timeout=3.0):
                raise AssertionError("Right Arrow was accepted as an unauthorised pane command")

            layout_start = send_window_prefix()
            os.write(master, b"p")
            if not wait_for_screen_fragments((b"No saved workspace layouts",), layout_start, timeout=3.0):
                raise AssertionError("Ctrl+Backslash, P did not open the author-facing layout selector")
            if b"window-layout-load" in output[layout_start:]:
                raise AssertionError("workspace layout selection exposed internal command syntax")

            # These are separate physical terminal writes, not a textual
            # shortcut expression: ASCII 0x1C arms the prefix, then ASCII
            # 0x31 selects pane 1. No plus key is sent or consumed.
            focus_start = send_window_prefix()
            os.write(master, b"\x31")
            if not wait_for_screen_fragments(
                (b"Focused pane 1",), focus_start, timeout=3.0
            ):
                raise AssertionError("raw bytes 0x1C then 0x31 did not focus pane 1")

            for number in (b"2", b"3"):
                focus_start = send_window_prefix()
                os.write(master, number)
                if not wait_for_screen_fragments(
                    (b"Focused pane " + number,), focus_start, timeout=3.0
                ):
                    raise AssertionError(f"prefix followed by {number!r} did not focus its numbered pane")
            if not wait_for_screen_fragments((b"Pane 1", b"Pane 2"), focus_start, timeout=1.0):
                raise AssertionError("visible pane headers did not show stable pane numbers")

            cancel_start = len(output)
            cancel_start = send_window_prefix()
            read_for(0.15)  # allow Screen to forward the prefix before the independent Escape key
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"Window command cancelled",), cancel_start, timeout=3.0):
                raise AssertionError(
                    "Esc did not cancel the pending window prefix; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )

            invalid_start = len(output)
            invalid_start = send_window_prefix()
            os.write(master, b"z")
            if not wait_for_screen_fragments((b"not recognised",), invalid_start, timeout=3.0):
                raise AssertionError("an unsupported prefix sequence was not safely consumed")

            plus_start = len(output)
            plus_start = send_window_prefix()
            os.write(master, b"+")  # Plus is a separate invalid key, never prefix syntax.
            if not wait_for_screen_fragments((b"not recognised",), plus_start, timeout=3.0):
                raise AssertionError("a literal plus was incorrectly required by the prefix sequence")

            operation_start = len(output)
            operation_start = send_window_prefix()
            os.write(master, b"m")
            if not wait_for_screen_fragments((b"maximized",), operation_start, timeout=3.0):
                raise AssertionError("prefix followed by M did not maximise the focused pane")
            send_window_prefix()
            os.write(master, b"m")
            if not wait_for_screen_fragments((b"layout restored",), operation_start, timeout=3.0):
                raise AssertionError("prefix followed by M did not restore the pane layout")
            focus_start = len(output)
            os.write(master, b"\x1b[21~")  # F10: menu fallback
            read_for(0.2)
            os.write(master, b"\x1b[C" * 5)  # View
            select_visible_menu_item("Pane Commands…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Pane prefix",), focus_start, timeout=3.0):
                raise AssertionError("View > Pane Commands did not activate the pane prefix")
            os.write(master, b"\t")
            if not wait_for_screen_fragments((b"Focused next window",), focus_start, timeout=3.0):
                raise AssertionError("View > Pane Commands > Tab did not transfer pane focus")

            operation_start = len(output)
            operation_start = send_window_prefix()
            os.write(master, b"x")
            if not wait_for_screen_fragments((b"Pane closed",), operation_start, timeout=3.0):
                raise AssertionError("prefix followed by X did not close the focused pane")
            operation_start = send_window_prefix()
            os.write(master, b"v")
            if not wait_for_screen_fragments((b"Split side-by-side",), operation_start, timeout=3.0):
                raise AssertionError("prefix followed by V did not split the focused pane")

            help_start = send_window_prefix()
            os.write(master, b"?")
            if not wait_for_screen_fragments((b"Window Management", b"Ctrl+"), help_start, timeout=3.0):
                raise AssertionError("prefix followed by ? did not open window-management help")

            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after split-pane navigation")
            restored = termios.tcgetattr(master)
            if not restored[3] & termios.ISIG:
                raise AssertionError("application shutdown did not restore terminal signal handling")
            if restored[6][termios.VQUIT] != b"\x1c":
                raise AssertionError("application shutdown did not restore the terminal VQUIT byte")
            print("PTY window-prefix workflow passed: raw-mode ASCII 0x1C, Tab cycling, numbered focus, rejected arrows, help/cancel, split/close/maximise, mouse focus, independent scrolling, and termios restoration.")
            return

        if same_chapter_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if wait_for_workspace_title("Editor", timeout=0.2):
                os.write(master, b"\x1b[21~")
                read_for(0.2)
                os.write(master, b"\x1b[C" * 4)  # Navigate
                select_visible_menu_item("Outline")
                os.write(master, b"\r")
                if not wait_for_workspace_title("Outline", timeout=3.0):
                    raise AssertionError("Navigate > Outline did not open the manuscript hierarchy")
            else:
                show_outline_tree_presentation()
            if not move_outline_selection_until(lambda row: "Second" in row, "down"):
                raise AssertionError("the scene for the same-chapter move check was not selectable")
            action_start = open_outline_menu()
            select_visible_menu_item("Move To…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Move", b"Opening"), action_start, timeout=3.0):
                raise AssertionError(
                    "Move Scene to Chapter did not show its selected destination; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            read_for(0.25)
            os.write(master, b"\r")  # default destination is the scene's current chapter
            if not wait_for_screen_fragments((b"already in",), action_start, timeout=3.0):
                raise AssertionError(
                    "same-chapter selection did not explain that order was unchanged; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            screen = "\n".join(terminal_snapshot(output, 24, 80))
            if "position beyond sibling count" in screen:
                raise AssertionError("the internal sibling-position error leaked into the author interface")
            if "First" not in screen or "Second" not in screen:
                raise AssertionError("same-chapter move hid an existing scene; screen: " + repr(screen))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after same-chapter selection")
            print("PTY Move Scene to Chapter passed: same-chapter choice is a clear no-op, without losing order.")
            return

        if structural_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not move_outline_selection_until(lambda row: "Part Two" in row, "down"):
                raise AssertionError("destination Section Part Two was not selectable")
            os.write(master, b"\x1b[D")
            read_for(0.2)
            if b"Chapter Destination" in "\n".join(terminal_snapshot(output, 24, 80)).encode():
                raise AssertionError("fixture Chapter Destination should be hidden under collapsed Part Two")
            if not move_outline_selection_until(lambda row: "Chapter One" in row, "up"):
                raise AssertionError(
                    "the chapter branch to move was not selectable; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            start = open_outline_menu()
            select_visible_menu_item("Move To…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Move", b"Book root"), start, timeout=3.0):
                raise AssertionError(
                    "Move To did not show valid structural destinations; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b[B" * 4)  # Include Chapter Destination beneath Part Two.
            read_for(0.3)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Moved", b"Chapter One"), start, timeout=3.0):
                read_for(0.4)
            screen = "\n".join(terminal_snapshot(output, 24, 80))
            if "Chapter One" not in screen or "Arrival" not in screen or "Chapter Destination" not in screen:
                raise AssertionError("moved branch was not revealed beneath its collapsed destination; screen: " + repr(screen))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after structural Move To")
            print("PTY structural Move To passed: chapter branch moved into a nested Chapter through Outline > Move To.")
            return

        if collapsed_outline_scene_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("the manuscript Outline did not open")
            if not move_outline_selection_until(lambda row: "Part Two" in row, "down"):
                raise AssertionError("the destination section was not selectable")
            os.write(master, b"\x1b[D")  # Collapse Part Two and conceal Chapter Two.
            read_for(0.25)
            visible = terminal_snapshot(output, 24, 80)
            if any("Chapter Two" in row for row in visible):
                raise AssertionError("the setup did not collapse the destination branch")
            if not move_outline_selection_until(lambda row: "Moving scene" in row, "up"):
                raise AssertionError("the source scene was not selectable after collapsing Part Two")
            start = len(output)
            os.write(master, b"\x1b[1;2B")  # Approved Shift+Down move operation.
            if not wait_for_screen_fragments((b"Moved Scene", b"Chapter Two"), start, timeout=4.0):
                raise AssertionError(
                    "moving into the collapsed destination did not report completion; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            visible = terminal_snapshot(output, 24, 80)
            destination_row = next((i for i, row in enumerate(visible) if "Part Two" in row), None)
            scene_row = next((i for i, row in enumerate(visible) if "Moving scene" in row), None)
            if destination_row is None or scene_row is None or scene_row <= destination_row:
                raise AssertionError(
                    "the moved scene was not visible beneath the expanded destination Section; screen: "
                    + repr(visible)
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after moving into collapsed branch")
            print("PTY collapsed-branch move passed: Shift+Down expanded the destination and kept the scene visible.")
            return

        if cross_parent_scene_container_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("the manuscript Outline did not open")
            if not move_outline_selection_until(lambda row: "Moving scene" in row, "down"):
                raise AssertionError("the source Chapter scene was not selectable")
            down_start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments((b"Moved Scene later among mixed outline siblings",), down_start, timeout=4.0):
                raise AssertionError("Shift+Down did not first reorder the Scene after its Section sibling")
            down_start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments(
                (b"Moved Scene to position", b"adjacent outline container"),
                down_start,
                timeout=4.0,
            ):
                raise AssertionError("a second Shift+Down did not move the Scene into the adjacent Section")
            visible = terminal_snapshot(output, 24, 80)
            section_row = next((i for i, row in enumerate(visible) if "Nested Section" in row), None)
            scene_row = next((i for i, row in enumerate(visible) if "Moving scene" in row), None)
            if section_row is None or scene_row is None or scene_row <= section_row:
                raise AssertionError(f"scene was not rendered under the destination Section: {visible!r}")
            up_start = len(output)
            os.write(master, b"\x1b[1;2A")
            if not wait_for_screen_fragments(
                (b"Moved Scene to position", b"adjacent outline container"),
                up_start,
                timeout=4.0,
            ):
                raise AssertionError("Shift+Up did not return the Scene to its Chapter")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after cross-parent scene movement")
            print("PTY scene movement passed: Shift+Down/Up moves between Chapter and Section parents.")
            return

        if cross_chapter_scene_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("the manuscript Outline did not open")
            if not move_outline_selection_until(lambda row: "Moving Scene" in row, "down"):
                raise AssertionError("the source Chapter Scene was not selectable")
            read_for(0.2)  # let the row-selection redraw settle before the modified arrow input

            start = len(output)
            os.write(master, b"\x1b[1;2B")  # Approved Shift+Down movement.
            if not wait_for_screen_fragments(
                (b"Moved Scene to position", b"adjacent outline container"), start, timeout=4.0
            ):
                raise AssertionError(
                    "Shift+Down did not move the Scene into the next valid outline container; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            section_row = next((i for i, row in enumerate(rows) if "Part Two" in row), None)
            chapter_row = next((i for i, row in enumerate(rows) if "Chapter Two" in row), None)
            moving_row = next((i for i, row in enumerate(rows) if "Moving Scene" in row), None)
            destination_row = next((i for i, row in enumerate(rows) if "Destination Scene" in row), None)
            if (
                section_row is None
                or chapter_row is None
                or moving_row is None
                or destination_row is None
                or not section_row < moving_row < chapter_row < destination_row
            ):
                raise AssertionError(
                    "the moved Scene was not visibly selected beneath Part Two before Chapter Two: "
                    + repr(rows)
                )
            selected_row = next((row for row in rows if row.strip("│║ ").startswith("▸")), "")
            if "Moving Scene" not in selected_row:
                raise AssertionError(f"the moved Scene did not remain selected: {rows!r}")

            start = len(output)
            os.write(master, b"\x1b[1;2A")  # Reverse the same cross-parent operation.
            if not wait_for_screen_fragments((b"Moved", b"Moving Scene"), start, timeout=4.0):
                raise AssertionError("Shift+Up did not return the Scene to Chapter One")
            rows = terminal_snapshot(output, 24, 80)
            chapter_row = next((i for i, row in enumerate(rows) if "Chapter One" in row), None)
            moving_row = next((i for i, row in enumerate(rows) if "Moving Scene" in row), None)
            if chapter_row is None or moving_row is None or moving_row <= chapter_row:
                raise AssertionError("the returned Scene was not visible beneath Chapter One: " + repr(rows))

            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after cross-Chapter Scene movement")
            print("PTY cross-parent Scene movement passed: Shift+Down/Up moves between Chapter and Section parents and preserves selection.")
            return

        if scene_parent_mixed_sibling_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("the manuscript Outline did not open")
            if not move_outline_selection_until(lambda row: "Moving Child" in row, "down"):
                raise AssertionError("the Scene child was not selectable")
            read_for(0.2)

            start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments(
                (b"Moved Scene later among mixed outline siblings",), start, timeout=4.0
            ):
                raise AssertionError(
                    "Shift+Down did not reorder children in their Scene parent; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            container_row = next((i for i, row in enumerate(rows) if "Container Scene" in row), None)
            moving_row = next((i for i, row in enumerate(rows) if "Moving Child" in row), None)
            section_row = next((i for i, row in enumerate(rows) if "Child Section" in row), None)
            anchor_row = next((i for i, row in enumerate(rows) if "Following Child" in row), None)
            if not (
                container_row is not None
                and moving_row is not None
                and section_row is not None
                and anchor_row is not None
                and container_row < section_row < moving_row < anchor_row
            ):
                raise AssertionError("mixed children did not reorder inside Container Scene: " + repr(rows))
            selected_row = next((row for row in rows if row.strip("│║ ").startswith("▸")), "")
            if "Moving Child" not in selected_row:
                raise AssertionError(f"selection did not remain with the moved Scene: {rows!r}")

            start = len(output)
            os.write(master, b"\x1b[1;2A")
            if not wait_for_screen_fragments(
                (b"Moved Scene earlier among mixed outline siblings",), start, timeout=4.0
            ):
                raise AssertionError("Shift+Up did not restore the original mixed child order")
            rows = terminal_snapshot(output, 24, 80)
            moving_row = next((i for i, row in enumerate(rows) if "Moving Child" in row), None)
            section_row = next((i for i, row in enumerate(rows) if "Child Section" in row), None)
            if moving_row is None or section_row is None or moving_row >= section_row:
                raise AssertionError("Shift+Up did not restore Moving Child before Child Section")

            start = len(output)
            os.write(master, b"\x1b[1;2A")
            if not wait_for_screen_fragments(
                (b"Moved Scene to position",), start, timeout=4.0
            ):
                raise AssertionError("Shift+Up did not move the first child to Book level")
            rows = terminal_snapshot(output, 24, 80)
            container_row = next((i for i, row in enumerate(rows) if "Container Scene" in row), None)
            moving_row = next((i for i, row in enumerate(rows) if "Moving Child" in row), None)
            if container_row is None or moving_row is None or moving_row <= container_row:
                raise AssertionError("the moved Scene was not visibly at Book level: " + repr(rows))

            start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments(
                (b"Moved Scene to position",), start, timeout=4.0
            ):
                raise AssertionError("Shift+Down did not return the Scene beneath its parent")
            rows = terminal_snapshot(output, 24, 80)
            container_row = next((i for i, row in enumerate(rows) if "Container Scene" in row), None)
            moving_row = next((i for i, row in enumerate(rows) if "Moving Child" in row), None)
            if container_row is None or moving_row is None or moving_row <= container_row:
                raise AssertionError("returned Scene was not visible beneath Container Scene: " + repr(rows))

            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Scene-parent reordering")
            print("PTY Scene-parent movement passed: mixed sibling reorder and cross-parent round trip preserve selection.")
            return

        if scene_parent_boundary_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("the manuscript Outline did not open")
            if not move_outline_selection_until(lambda row: "Moving Scene" in row, "down"):
                raise AssertionError(
                    "the Scene to move was not selectable; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            read_for(0.2)

            start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments(
                (b"Moved Scene to position",), start, timeout=4.0
            ):
                raise AssertionError(
                    "Shift+Down did not move the last child to the adjacent Scene parent; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            second_row = next((i for i, row in enumerate(rows) if "Second Container" in row), None)
            moving_row = next((i for i, row in enumerate(rows) if "Moving Scene" in row), None)
            destination_row = next((i for i, row in enumerate(rows) if "Destination Scene" in row), None)
            if (
                second_row is None
                or moving_row is None
                or destination_row is None
                or not second_row < moving_row < destination_row
            ):
                raise AssertionError("moved Scene was not revealed before the target child: " + repr(rows))

            start = len(output)
            os.write(master, b"\x1b[1;2A")
            if not wait_for_screen_fragments((b"Moved Scene to position",), start, timeout=4.0):
                raise AssertionError("Shift+Up did not return the Scene to the previous parent")
            rows = terminal_snapshot(output, 24, 80)
            first_row = next((i for i, row in enumerate(rows) if "First Container" in row), None)
            moving_row = next((i for i, row in enumerate(rows) if "Moving Scene" in row), None)
            if first_row is None or moving_row is None or moving_row <= first_row:
                raise AssertionError("returned Scene was not revealed beneath First Container: " + repr(rows))

            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Scene-parent boundary movement")
            print("PTY Scene-parent boundary movement passed: Shift+Down/Up transfers a Scene between adjacent nested containers.")
            return

        if uat108_populated_cross_parent_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("the manuscript Outline did not open")
            if not move_outline_selection_until(lambda row: "Chapter Thirteen" in row, "up"):
                raise AssertionError("Chapter Thirteen was not selectable in Part One")

            start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments((b"Outline item moved down",), start, timeout=4.0):
                raise AssertionError(
                    "Shift+Down did not move Chapter Thirteen into populated Part Two; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            order = {
                name: next((index for index, row in enumerate(rows) if name in row), None)
                for name in ("Part Two", "Chapter Thirteen", "Scene Thirteen", "Chapter 14")
            }
            if any(value is None for value in order.values()) or not (
                order["Part Two"] < order["Chapter Thirteen"]
                < order["Scene Thirteen"] < order["Chapter 14"]
            ):
                raise AssertionError(
                    "the moved subtree was not revealed before the existing first Chapter: "
                    + repr(rows)
                )
            selected = next((row for row in rows if row.strip("│║ ").startswith("▸")), "")
            if "Chapter Thirteen" not in selected:
                raise AssertionError(f"moved Chapter was not left selected in Part Two: {rows!r}")

            start = len(output)
            os.write(master, b"\x1b[1;2A")
            if not wait_for_screen_fragments((b"Outline item moved up",), start, timeout=4.0):
                raise AssertionError(
                    "Shift+Up did not return Chapter Thirteen to Part One; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            order = {
                name: next((index for index, row in enumerate(rows) if name in row), None)
                for name in ("Part One", "Chapter Twelve", "Chapter Thirteen", "Part Two")
            }
            if any(value is None for value in order.values()) or not (
                order["Part One"] < order["Chapter Twelve"]
                < order["Chapter Thirteen"] < order["Part Two"]
            ):
                raise AssertionError("reverse cross-parent move rendered the wrong hierarchy: " + repr(rows))
            selected = next((row for row in rows if row.strip("│║ ").startswith("▸")), "")
            if "Chapter Thirteen" not in selected:
                raise AssertionError(f"returned Chapter was not left selected in Part One: {rows!r}")
            if not request_saved_quit():
                raise AssertionError("Save and Quit was unavailable after cross-parent movement")
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after populated cross-parent movement")
            print(
                "PTY UAT 108 cross-parent movement passed: Chapter Thirteen moved between populated Parts, remained selected/revealed, and reversed."
            )
            return

        if cross_parent_outline_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("the manuscript Outline did not open")
            if not move_outline_selection_until(lambda row: "Chapter Thirteen" in row, "up"):
                raise AssertionError(
                    "Chapter Thirteen was not selectable in Part One; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            down_start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments((b"Outline item moved down",), down_start, timeout=4.0):
                raise AssertionError(
                    "Shift+Down did not move Chapter Thirteen into Part Two; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            order = {name: next((i for i, row in enumerate(rows) if name in row), None)
                     for name in ("Part Two", "Chapter Thirteen", "Chapter Fourteen", "Scene Thirteen")}
            if any(value is None for value in order.values()) or not (
                order["Part Two"] < order["Chapter Thirteen"] < order["Scene Thirteen"] < order["Chapter Fourteen"]
            ):
                raise AssertionError(f"Chapter Thirteen was not visible before Chapter Fourteen with its scene: {rows!r}")

            # Reaching the end of a populated Section must cross into the next
            # empty Section; reversing from that empty destination must return
            # the chapter to the preceding Section without losing its subtree.
            down_start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments((b"Moved outline item later among mixed siblings",), down_start, timeout=4.0):
                raise AssertionError("Chapter Thirteen did not move after Chapter Fourteen")
            down_start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments((b"Outline item moved down",), down_start, timeout=4.0):
                raise AssertionError("the final Chapter did not move into the empty Part Three")
            rows = terminal_snapshot(output, 24, 80)
            if not any("Part Three" in row for row in rows) or not any("Chapter Thirteen" in row for row in rows):
                raise AssertionError(f"empty destination Section did not reveal the moved Chapter: {rows!r}")

            up_start = len(output)
            os.write(master, b"\x1b[1;2A")
            if not wait_for_screen_fragments((b"Outline item moved up",), up_start, timeout=4.0):
                raise AssertionError("Chapter Thirteen did not return from empty Part Three to Part Two")
            rows = terminal_snapshot(output, 24, 80)
            order = {name: next((i for i, row in enumerate(rows) if name in row), None)
                     for name in ("Part Two", "Chapter Fourteen", "Chapter Thirteen")}
            if any(value is None for value in order.values()) or not (
                order["Part Two"] < order["Chapter Fourteen"] < order["Chapter Thirteen"]
            ):
                raise AssertionError(f"reverse move did not append the Chapter to Part Two: {rows!r}")

            up_start = len(output)
            os.write(master, b"\x1b[1;2A")
            if not wait_for_screen_fragments((b"Moved outline item earlier among mixed siblings",), up_start, timeout=4.0):
                raise AssertionError("Chapter Thirteen did not reorder before Chapter Fourteen")

            up_start = len(output)
            os.write(master, b"\x1b[1;2A")
            if not wait_for_screen_fragments((b"Outline item moved up",), up_start, timeout=4.0):
                raise AssertionError(
                    "Shift+Up did not move Chapter Thirteen back into Part One; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            order = {name: next((i for i, row in enumerate(rows) if name in row), None)
                     for name in ("Part One", "Chapter Twelve", "Chapter Thirteen", "Part Two")}
            if any(value is None for value in order.values()) or not (
                order["Part One"] < order["Chapter Twelve"] < order["Chapter Thirteen"] < order["Part Two"]
            ):
                raise AssertionError(f"reverse cross-parent movement produced the wrong hierarchy: {rows!r}")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after cross-parent movement")
            print("PTY cross-parent movement passed: Shift+Down/Up moved a populated chapter between Sections.")
            return

        if book_root_hierarchy:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_screen_fragments((b"Book",), timeout=3.0):
                raise AssertionError("selectable Book root was not rendered in the Outline")
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            selected = next((row for row in rows if row.strip("│║ ").startswith("▸")), "")
            if "Book" not in selected:
                raise AssertionError(f"new project did not select its Book root: {rows!r}")

            def create_from_outline(label, title, expected_text):
                start = open_outline_menu()
                select_visible_menu_item(label)
                os.write(master, b"\r")
                if not wait_for_screen_fragments((expected_text.encode("utf-8"),), start, timeout=3.0):
                    raise AssertionError(
                        f"Outline > {label} did not open its title field; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, title.encode("utf-8") + b"\r")
                if not wait_for_screen_fragments((title.encode("utf-8"),), start, timeout=3.0):
                    raise AssertionError(f"{label} did not create and render {title!r}")

            create_from_outline("New Scene", "Book Opening", "New Scene directly in the Book")
            # Left returns from the direct Book child to the root. Keep the
            # Book selected so the next item is created as its sibling.
            os.write(master, b"\x1b[D")
            read_for(0.25)
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            selected = next((row for row in rows if row.strip("│║ ").startswith("▸")), "")
            if "Book" not in selected:
                raise AssertionError(f"Left did not return selection to the Book root: {rows!r}")
            create_from_outline("New Section", "Part One", "New section")
            create_from_outline("New Chapter", "Chapter One", "New chapter")
            create_from_outline("New Scene", "Chapter Opening", "New scene")

            rows = terminal_snapshot(output, screen_rows, screen_columns)
            positions = {
                title: next((index for index, row in enumerate(rows) if title in row), None)
                for title in ("Book Opening", "Part One", "Chapter One", "Chapter Opening")
            }
            if any(value is None for value in positions.values()) or not (
                positions["Book Opening"] < positions["Part One"]
                < positions["Chapter One"] < positions["Chapter Opening"]
            ):
                raise AssertionError(f"mixed Book/Section/Chapter hierarchy rendered incorrectly: {rows!r}")
            if not move_outline_selection_until(lambda row: "Book Opening" in row, "up"):
                raise AssertionError("the direct Book Scene could not be selected for mixed sibling movement")
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            before = {title: next(i for i, row in enumerate(rows) if title in row)
                      for title in ("Book Opening", "Part One")}
            moving_up = before["Book Opening"] > before["Part One"]
            movement_key = b"\x1b[1;2A" if moving_up else b"\x1b[1;2B"
            start = len(output)
            os.write(master, movement_key)
            if not wait_for_screen_fragments((b"Moved",), start, timeout=3.0):
                raise AssertionError(
                    "Shift+Arrow did not reorder the direct Book Scene among mixed siblings; "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            after = {title: next(i for i, row in enumerate(rows) if title in row)
                     for title in ("Book Opening", "Part One")}
            if (after["Book Opening"] < after["Part One"]) == (before["Book Opening"] < before["Part One"]):
                raise AssertionError(f"the direct Book Scene did not cross its Section sibling: {rows!r}")
            start = len(output)
            os.write(master, b"\x1b[1;2A" if not moving_up else b"\x1b[1;2B")
            if not wait_for_screen_fragments((b"Moved Scene",), start, timeout=3.0):
                raise AssertionError("reverse mixed sibling movement did not complete")
            if not move_outline_selection_until(lambda row: "Part One" in row, "down"):
                raise AssertionError("the Book-level Section could not be selected for mixed movement")
            start = len(output)
            os.write(master, b"\x1b[1;2A")
            if not wait_for_screen_fragments((b"Moved outline item earlier among mixed siblings",), start, timeout=3.0):
                raise AssertionError("Shift+Up did not move the Book-level Section before its Scene sibling")
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            section_row = next(i for i, row in enumerate(rows) if "Part One" in row[:65])
            scene_row = next(i for i, row in enumerate(rows) if "Book Opening" in row[:65])
            if section_row >= scene_row:
                raise AssertionError(f"Section did not move before its Scene sibling: {rows!r}")
            start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments((b"Moved outline item later among mixed siblings",), start, timeout=3.0):
                raise AssertionError("Shift+Down did not restore the mixed Book-level order")
            if not request_saved_quit():
                raise AssertionError("Save and Quit was unavailable after Book-root authoring")
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Book-root authoring")
            print("PTY Book-root workflow passed: selectable root, direct Book Scene, nested outline, save and clean exit.")
            return

        if mixed_structural_outline_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("the manuscript Outline did not open")
            if not move_outline_selection_until(lambda row: "Opening Chapter" in row, "down"):
                raise AssertionError(
                    "the Chapter was not selectable before its mixed-type move; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            down_start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments((b"Moved outline item later among mixed siblings",), down_start, timeout=4.0):
                raise AssertionError(
                    "Shift+Down did not move a Chapter after its adjacent Section sibling; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            section_row = next((i for i, row in enumerate(rows) if "Part One" in row), None)
            chapter_row = next((i for i, row in enumerate(rows) if "Opening Chapter" in row), None)
            if section_row is None or chapter_row is None or not section_row < chapter_row:
                raise AssertionError(f"mixed-type move did not reorder the root items: {rows!r}")

            up_start = len(output)
            os.write(master, b"\x1b[1;2A")
            if not wait_for_screen_fragments((b"Moved outline item earlier among mixed siblings",), up_start, timeout=4.0):
                raise AssertionError(
                    "Shift+Up did not reverse the mixed-type sibling order; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            chapter_row = next((i for i, row in enumerate(rows) if "Opening Chapter" in row), None)
            section_row = next((i for i, row in enumerate(rows) if "Part One" in row), None)
            if chapter_row is None or section_row is None or not chapter_row < section_row:
                raise AssertionError(f"reverse mixed-type move did not restore outline order: {rows!r}")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after mixed-type movement")
            print("PTY mixed-type movement passed: Shift+Down/Up reordered a Chapter and Section.")
            return

        if cross_parent_section_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("the manuscript Outline did not open")
            if not move_outline_selection_until(lambda row: "Part One B" in row, "up"):
                raise AssertionError(
                    "the Section beneath Chapter One was not selectable; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            down_start = len(output)
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments((b"Outline item moved down",), down_start, timeout=4.0):
                raise AssertionError(
                    "Shift+Down did not move the Section to Chapter Two; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            order = {name: next((i for i, row in enumerate(rows) if name in row), None)
                     for name in ("Chapter Two", "Part One B", "Nested Chapter")}
            if any(value is None for value in order.values()) or not (
                order["Chapter Two"] < order["Part One B"] < order["Nested Chapter"]
            ):
                raise AssertionError(f"moved Section subtree was not visible in destination order: {rows!r}")

            up_start = len(output)
            os.write(master, b"\x1b[1;2A")
            if not wait_for_screen_fragments((b"Outline item moved up",), up_start, timeout=4.0):
                raise AssertionError(
                    "Shift+Up did not return the Section to Chapter One; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            if not any("Chapter One" in row for row in rows) or not any(
                "Part One B" in row for row in rows
            ):
                raise AssertionError(
                    f"reverse Section move did not leave the moved item visible in its destination: {rows!r}"
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after cross-parent Section movement")
            print("PTY cross-parent Section movement passed: Shift+Down/Up preserved its subtree across Chapter parents.")
            return

        if section_owned_prose_move:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not move_outline_selection_until(lambda row: "Part One" in row, "down"):
                raise AssertionError(
                    "the Section owning the prose was not selectable in Outline; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            start = open_outline_menu()
            select_visible_menu_item("Move To…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Move", b"Part Two"), start, timeout=3.0):
                raise AssertionError(
                    "Move To did not offer the destination Section; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b[B")  # Move Part One beneath Part Two.
            read_for(0.2)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Moved", b"Part Two"), start, timeout=3.0):
                raise AssertionError(
                    "Move To did not confirm the Section destination; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after prose Move To")
            print("PTY Section Move To passed: the owner and its prose were moved together through Outline > Move To.")
            return

        if convert_card_outline_item:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
                read_for(0.3)
            show_scene_cards_presentation()

            os.write(master, b"\x1b[2;3~")
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), timeout=3.0):
                raise AssertionError("Scene Cards did not expose its registered New Chapter shortcut")
            os.write(master, b"Chapter Alpha\r")
            if not wait_for_screen_fragments((b"Chapter Alpha",), timeout=3.0):
                raise AssertionError("Scene Cards did not create the chapter to convert")

            start = open_outline_menu()
            select_visible_menu_item("Change Outline Type…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Change Outline Type", b"Chapter Alpha", b"Section"), start, timeout=3.0
            ):
                raise AssertionError("Scene Cards could not open Change Outline Type for its selected chapter")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Converted", b"Chapter Alpha", b"Section"), start, timeout=3.0
            ):
                raise AssertionError(
                    "converted section was not visible and selected after returning to Outline; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Scene Cards conversion")
            print("PTY Scene Cards conversion passed: selected chapter changed type and remained selected by identity.")
            return

        if delete_card_chapter:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
                read_for(0.3)
            show_scene_cards_presentation()
            creation_start = open_outline_menu()
            select_visible_menu_item("New Chapter")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"New chapter", b"Enter creates"), creation_start, timeout=3.0
            ):
                raise AssertionError(
                    "Scene Cards did not expose New Chapter; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"Chapter To Remove\r")
            if not wait_for_screen_fragments((b"Chapter To Remove",), timeout=3.0):
                raise AssertionError("Scene Cards did not create the chapter to delete")
            start = open_outline_menu()
            select_visible_menu_item("Delete")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Delete Heading", b"Chapter To Remove", b"Esc cancels"), start, timeout=3.0):
                raise AssertionError(
                    "generic Delete from Scene Cards did not open the structural removal dialogue; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b")  # verify cancellation is non-destructive
            if not wait_for_screen_fragments((b"Chapter To Remove",), start, timeout=3.0):
                raise AssertionError("cancelling generic chapter deletion lost the selected outline item")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after cancelling chapter deletion")
            print("PTY generic Delete passed: Scene Cards chapter opened recoverable removal and Esc cancelled safely.")
            return

        if card_outline_depth:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
                read_for(0.3)
            show_scene_cards_presentation()
            os.write(master, b"\x1b[2;3~")
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), timeout=3.0):
                raise AssertionError("Scene Cards did not expose New Chapter for structural keyboard workflow")
            os.write(master, b"Opening\r")
            if not wait_for_screen_fragments((b"Opening",), timeout=3.0):
                raise AssertionError("Scene Cards did not create and select the chapter")
            os.write(master, b"\x1b[1;2C")  # Shift+Right: demote under preceding section.
            if not wait_for_screen_fragments((b"nested under the preceding section",), timeout=3.0):
                raise AssertionError("Shift+Right did not demote the selected chapter")
            os.write(master, b"\x1b[1;2D")  # Shift+Left: promote back to the root.
            if not wait_for_screen_fragments((b"promoted one level",), timeout=3.0):
                raise AssertionError("Shift+Left did not promote the selected chapter")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after outline depth changes")
            print("PTY outline depth passed: Shift+Right demoted and Shift+Left promoted the selected chapter.")
            return

        if convert_outline_item or convert_outline_item_reverse:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            os.write(master, b"\x1b")  # leave the startup/menu focus and target the outline
            read_for(0.2)
            if not move_outline_selection_until(lambda row: "Part One" in row, "down"):
                raise AssertionError("the section to convert was not selectable")
            start = open_outline_menu()
            select_visible_menu_item("Change Outline Type…")
            os.write(master, b"\r")
            expected_target = b"Section" if convert_outline_item_reverse else b"Chapter"
            if not wait_for_screen_fragments(
                (b"Change Outline Type", b"Part One", expected_target), timeout=3.0
            ):
                raise AssertionError("conversion dialogue did not identify the selected item and destination")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"converted to Section" if convert_outline_item_reverse else b"converted to Chapter",), start, timeout=3.0
            ):
                # The status message may be replaced by the following render;
                # the persisted structure is asserted by the Rust caller.
                read_for(0.3)
            screen = "\n".join(terminal_snapshot(output, 24, 80))
            expected_visible = "Section" if convert_outline_item_reverse else "Chapter"
            if "Part One" not in screen or expected_visible not in screen:
                raise AssertionError("converted item was not visible in the outline; screen: " + repr(screen))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after outline conversion")
            direction = "chapter to section" if convert_outline_item_reverse else "section to chapter"
            print(f"PTY outline conversion passed: selected item converted {direction} and persisted.")
            return

        if duplicate_outline_scene:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            source_title = "Nested source" if duplicate_outline_scene_recursive else "The First Page"
            if not move_outline_selection_until(lambda row: source_title in row, "down"):
                raise AssertionError(
                    "the scene to duplicate was not selectable: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            start = open_outline_menu()
            select_visible_menu_item("Duplicate")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Duplicated", b"copy"), start, timeout=3.0):
                raise AssertionError(
                    "Duplicate did not confirm the copied scene: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            screen = "\n".join(terminal_snapshot(output, 24, 80))
            duplicate_title = f"{source_title} (copy)"
            if duplicate_title not in screen:
                raise AssertionError("the new scene was not selected and visible: " + repr(screen))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after scene duplication")
            print("PTY outline Duplicate passed: copied scene is selected and its feedback is visible.")
            return

        if duplicate_outline_prose:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            show_outline_tree_presentation()
            if not move_outline_selection_until(lambda row: "Author's Note" in row, "down"):
                raise AssertionError("front-matter prose document was not selectable in Outline")
            start = open_outline_menu()
            select_visible_menu_item("Duplicate")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Duplicated", b"prose document"), start, timeout=3.0):
                raise AssertionError(
                    "Duplicate did not confirm the copied prose document: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            screen = "\n".join(terminal_snapshot(output, 24, 80))
            if "Author's Note (copy)" not in screen:
                raise AssertionError("the duplicated prose document was not visible: " + repr(screen))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after prose duplication")
            print("PTY outline Duplicate passed: prose document copy is selected and visible.")
            return

        if duplicate_outline_branch:
            show_outline_tree_presentation()
            target_title = (
                "Nested Section"
                if duplicate_outline_branch_scene_parent
                else "Source Section"
                if duplicate_outline_branch_recursive
                else "Part One"
            )
            direction = "down" if duplicate_outline_branch_scene_parent else "up"
            if not move_outline_selection_until(lambda row: target_title in row, direction):
                raise AssertionError(
                    f"the structural branch {target_title!r} was not selectable in Outline; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            start = open_outline_menu()
            select_visible_menu_item("Duplicate")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Duplicated", b"contents"), start, timeout=5.0):
                raise AssertionError(
                    "Duplicate did not confirm the copied structural branch: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            screen = "\n".join(terminal_snapshot(output, 24, 80))
            copied_title = f"{target_title} (copy)"
            if copied_title not in screen:
                raise AssertionError("the copied structural branch was not selected and visible: " + repr(screen))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after structural branch duplication")
            print("PTY outline Duplicate passed: structural branch copy is selected and visible.")
            return

        if unicode_policy:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=0.2):
                if wait_for_workspace_title("Outline", timeout=3.0):
                    if not move_outline_selection_until(lambda row: "Opening" in row, "down"):
                        raise AssertionError("the Opening manuscript document was not selectable")
                    os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=5.0):
                    raise AssertionError("project did not open its manuscript editor: " + repr(terminal_snapshot(output, 24, 80)))
            menu_start = open_global_menu_category("Tools")
            select_visible_menu_item("Unicode Input Policy")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Unicode Input Policy", b"Project default"), timeout=3.0):
                raise AssertionError("Tools > Unicode Input Policy did not open its scope dialogue: " + repr(terminal_snapshot(output, 24, 80)))
            os.write(master, b"\r")  # edit project default
            if not wait_for_screen_fragments((b"Preserve unusual text", b"Review before insertion", b"Normalise only unambiguous whitespace"), timeout=3.0):
                raise AssertionError("project Unicode policy choices were not visible")
            os.write(master, b"\x1b[B\x1b[B\r")  # select Normalise and save
            if not wait_for_screen_fragments((b"Unicode input policy saved", b"project default"), timeout=3.0):
                raise AssertionError("selected Unicode input policy did not save with visible confirmation: " + repr(terminal_snapshot(output, 24, 80)))
            os.write(master, b"\x01\x03\x7f\x16\x13")  # Copy the unusual text, delete it, and paste under the selected policy.
            if not wait_for_screen_fragments((b"X Y", b"SAVED"), timeout=5.0):
                raise AssertionError("project normalisation policy was not applied to actual manuscript typing: " + repr(terminal_snapshot(output, 24, 80)))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("Unicode policy author workflow did not exit cleanly")
            print("PTY Unicode policy passed: Tools dialogue saved project policy and the editor applied it to typed text.")
            return

        if editor_preferences_dialog:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=0.2):
                if wait_for_workspace_title("Outline", timeout=3.0):
                    if not move_outline_selection_until(lambda row: "Opening" in row, "down"):
                        raise AssertionError("the Opening manuscript document was not selectable")
                    os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=5.0):
                    raise AssertionError("project did not open its manuscript editor")
            open_global_menu_category("Tools")
            select_visible_menu_item("Editor Preferences")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Editor Preferences", b"Line endings:", b"Formatting marks (this and new panes):"), timeout=3.0):
                raise AssertionError("author-facing editor preferences dialogue did not open: " + repr(terminal_snapshot(output, 24, 80)))
            for _ in range(3):
                os.write(master, b"\x1b[B")
            os.write(master, b"\x1b[C")
            if not wait_for_screen_fragments((b"Formatting marks (this and new panes): Yes",), timeout=2.0):
                raise AssertionError("arrow navigation did not toggle formatting marks")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Saved editor preferences for this project",), timeout=3.0):
                raise AssertionError("editor preferences were not saved with visible feedback")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("editor preference workflow did not exit cleanly")
            print("PTY editor preferences passed: visible Tools dialogue changes and saves settings with ordinary arrows and Enter.")
            return

        if inspect_unicode:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=0.2):
                if wait_for_workspace_title("Outline", timeout=3.0):
                    if not move_outline_selection_until(lambda row: "Opening" in row, "down"):
                        raise AssertionError("the Opening manuscript document was not selectable")
                    os.write(master, b"\r")
                if not wait_for_workspace_title("Editor", timeout=5.0):
                    raise AssertionError("project did not open its manuscript editor")
            menu_start = open_global_menu_category("Tools")
            select_visible_menu_item("Inspect Unicode")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Inspect Unicode", b"Current document"), timeout=3.0):
                raise AssertionError("Unicode inspection scope chooser did not open")
            if inspect_unicode_all:
                os.write(master, b"\x1b[B\x1b[B")  # Entire manuscript
                read_for(0.15)
            os.write(master, b"\r")
            if inspect_unicode_all:
                if not wait_for_screen_fragments((b"Pane 2", b"Later Scene", b"U+200B"), menu_start, timeout=5.0):
                    raise AssertionError("whole-manuscript inspection lost the finding's source document: " + repr(terminal_snapshot(output, 24, 80)))
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Pane 1", b"Later Scene", b"hidden"), timeout=3.0):
                    raise AssertionError("whole-manuscript finding did not navigate to its source scene: " + repr(terminal_snapshot(output, 24, 80)))
                request_saved_quit()
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit after whole-manuscript Unicode navigation")
                print("PTY Unicode whole-manuscript scope passed: finding retained its source and navigated to the correct scene.")
                return
            if not wait_for_screen_fragments((b"Unicode Inspection", b"U+00A0", b"U+200B"), menu_start, timeout=5.0):
                raise AssertionError("Tools > Inspect Unicode did not show findings: " + repr(terminal_snapshot(output, 24, 80)))
            if activity_escape:
                os.write(master, b"\x1c2")
                if not wait_for_focused_pane(2, ("Unicode Inspection",), timeout=3.0):
                    raise AssertionError("could not focus the temporary Unicode activity pane")
                os.write(master, b"\x1b")
                if not wait_for_focused_pane(1, ("Editor",), timeout=3.0):
                    raise AssertionError(
                        "Escape did not render the originating author pane after activity cleanup: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                if not wait_for_screen_absence(b"Pane 2", timeout=3.0):
                    raise AssertionError("Escape did not return focus from Unicode Inspection to its author pane: " + repr(terminal_snapshot(output, screen_rows, screen_columns)))
                rows = terminal_snapshot(output, screen_rows, screen_columns)
                if not any("Pane 1 · Editor" in row for row in rows):
                    finished_pid, child_status = os.waitpid(child_pid, os.WNOHANG)
                    process_state = (
                        f"exited status={child_status}"
                        if finished_pid == child_pid
                        else "still running"
                    )
                    raise AssertionError(
                        "the surviving author pane was not visible after Escape: "
                        + f"screen={rows!r}; child={process_state}; tail={output[-1200:]!r}"
                    )
                if pane_frame_bounds(2, rows)[0] is not None:
                    raise AssertionError("Escape left the temporary Unicode activity pane open: " + repr(rows))
                request_saved_quit()
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("Unicode activity dismissal did not exit cleanly")
                print("PTY activity lifecycle passed: Escape closes the temporary Unicode pane and returns to its author pane.")
                return
            os.write(master, b"\x1c")
            if not wait_for_screen_fragments((b"Pane prefix", "1–4".encode(), b"Tab/Shift+Tab"), timeout=3.0):
                raise AssertionError("review actions hid the pending pane-prefix controls")
            if "↑↓←→ focus" in "\n".join(terminal_snapshot(output, screen_rows, screen_columns)):
                raise AssertionError("pane-prefix help advertised rejected arrow navigation")
            os.write(master, b"\x1b")
            if not wait_for_screen_absence(b"Pane prefix", timeout=3.0):
                raise AssertionError("Escape did not dismiss pane-prefix help in the review pane")
            os.write(master, b"n")
            if not wait_for_screen_fragments((b"Unicode change preview", b"Current:", b"Proposed:"), timeout=3.0):
                raise AssertionError("selected Unicode occurrence did not open a preview")
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"U+00A0", b"U+200B"), timeout=3.0):
                raise AssertionError("cancelling Unicode preview did not confirm no change: " + repr(terminal_snapshot(output, 24, 80)))
            os.write(master, b"n\r")
            if not wait_for_screen_fragments((b"An odd", b"U+200B", b"[SAVED]"), timeout=5.0):
                raise AssertionError("explicit Unicode normalisation did not save with feedback: " + repr(terminal_snapshot(output, 24, 80)))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after Unicode inspection")
            print("PTY Unicode workflow passed: inspect, preview/cancel, apply and save.")
            return

        if external_unicode_review:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Outline", timeout=5.0):
                raise AssertionError("project did not open its manuscript outline: " + repr(terminal_snapshot(output, 24, 80)) + "\nraw tail: " + repr(output[-3000:]))
            if not move_outline_selection_until(lambda row: "Opening" in row, "down"):
                raise AssertionError(
                    "the externally modified Scene was not selectable for Unicode review; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            menu_start = len(output)
            open_global_menu_category("Tools")
            select_visible_menu_item("Inspect Unicode")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Inspect Unicode", b"Selected branch"), timeout=3.0
            ):
                raise AssertionError(
                    "Unicode scope chooser did not open from the manuscript outline; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Pane 2", b"Opening", b"U+200B"),
                menu_start,
                timeout=6.0,
            ):
                raise AssertionError(
                    "read-only Unicode inspection did not show the externally modified version: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x11")
            if not wait_for_screen_fragments((b"Keep Work (k)",), timeout=5.0):
                raise AssertionError("quit did not offer to keep the external working version")
            os.write(master, b"k")
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError(
                    "application did not exit cleanly after external Unicode review; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            print("PTY external Unicode review passed: the external version was inspected read-only and the editor exited cleanly.")
            return

        if external_unicode_adopt:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError("session did not restore the manuscript editor before external change")
            source_path = os.environ.get("WIDE_PTY_EXTERNAL_MANUSCRIPT")
            external_text = os.environ.get("WIDE_PTY_EXTERNAL_TEXT")
            if not source_path or external_text is None:
                raise AssertionError("external manuscript path and text were not provided")
            with open(source_path, "w", encoding="utf-8") as source_file:
                source_file.write(external_text)
            os.write(master, b"!")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"SAVE FAILED",), timeout=4.0):
                raise AssertionError("saving after an external file change did not show failure feedback")
            open_global_menu_category("Review")
            select_visible_menu_item("Resolve Save Conflict")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Review Versions", b"Use Saved Version"), timeout=4.0):
                raise AssertionError("external save conflict did not offer its recovery choices: " + repr(terminal_snapshot(output, 24, 80)))
            conflict_action = os.environ.get("WIDE_PTY_CONFLICT_ACTION", "use")
            if conflict_action == "keep":
                os.write(master, b"k")
                if not wait_for_screen_fragments((b"Keep My Changes?",), timeout=3.0):
                    raise AssertionError("Keep My Changes did not require its explicit confirmation")
                os.write(master, b"y")
                if not wait_for_screen_fragments((b"Kept your changes",), timeout=5.0):
                    raise AssertionError("Keep My Changes failed to preserve the external copy and retain the editor buffer: " + repr(terminal_snapshot(output, 24, 80)))
            else:
                os.write(master, b"u")
                if not wait_for_screen_fragments((b"normalised 1", b"External revision", b"invisible character"), timeout=4.0):
                    raise AssertionError("Use Saved Version did not apply the configured safe Unicode policy: " + repr(terminal_snapshot(output, 24, 80)))
                if "\u200b" not in open(source_path, encoding="utf-8").read():
                    raise AssertionError("adopting the saved version changed the external source before an explicit save")
                os.write(master, b"\x13")
                if not wait_for_screen_fragments((b"[SAVED]",), timeout=4.0):
                    raise AssertionError("normalised external text was not saved through the normal editor save path")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("external Unicode adoption workflow did not exit cleanly")
            print("PTY external Unicode adoption passed: configured policy applied only after explicit adoption; disk changed only after Save.")
            return

        if delete_sentence:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            if wait_for_workspace_title("Outline", timeout=3.0):
                if not move_outline_selection_until(lambda row: "Opening" in row, "down"):
                    raise AssertionError("the opening scene was not selectable")
                os.write(master, b"\r")
            elif not wait_for_workspace_title("Editor", timeout=3.0):
                raise AssertionError("project did not open in a manuscript workspace")
            if not wait_for_workspace_title("Editor", timeout=3.0):
                raise AssertionError("the opening scene did not open in the editor")
            os.write(master, b"\x1b[B\x1b[B")  # caret on the third physical line
            read_for(0.25)
            action_start = len(output)
            os.write(master, b"\x1b[21~")  # F10
            read_for(0.15)
            os.write(master, b"\x1b[C")  # Edit menu
            select_visible_menu_item("Delete Sentence")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Unpunctuated line deleted as sentence",), action_start, timeout=3.0
            ):
                raise AssertionError("Delete Sentence did not use the safe unpunctuated-line action")
            screen = "\n".join(terminal_snapshot(output, 24, 80))
            for expected in ("First thought", "Second thought", "Fourth thought"):
                if expected not in screen:
                    raise AssertionError(f"Delete Sentence lost neighboring text {expected!r}; screen: {screen!r}")
            if "Third thought" in screen:
                raise AssertionError("Delete Sentence left the selected third line in the editor")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"Saved at",), timeout=3.0):
                raise AssertionError("sentence deletion was not saved")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after sentence deletion")
            print("PTY Delete Sentence passed: one line removed from a four-line unpunctuated passage.")
            return

        if format_menu:
            os.write(master, b"\x1b")  # dismiss first-run onboarding
            read_for(0.25)
            unwrap_start = open_global_menu_category("Format")
            select_visible_menu_item("Unwrap Paragraph")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Paragraph unwrapped", b"An author can format this paragraph."),
                unwrap_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Format > Unwrap Paragraph did not join the imported hard wrap; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            before_rows = terminal_snapshot(output, 24, 80)
            before_row = next(
                (row for row in before_rows if "An author can format this paragraph." in row),
                None,
            )
            if before_row is None:
                raise AssertionError("the paragraph was not visible before indentation: " + repr(before_rows))
            before_x = before_row.index("An author can format this paragraph.")
            format_start = open_global_menu_category("Format")
            select_visible_menu_item("Indent Paragraph")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Paragraph indented",), format_start, timeout=3.0
            ):
                raise AssertionError(
                    "Format > Indent Paragraph did not dispatch; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            after_rows = terminal_snapshot(output, 24, 80)
            after_row = next(
                (row for row in after_rows if "An author can format this paragraph." in row),
                None,
            )
            if after_row is None:
                raise AssertionError("the indented paragraph disappeared from the rendered editor")
            after_x = after_row.index("An author can format this paragraph.")
            if after_x - before_x != 4:
                raise AssertionError(
                    f"Format > Indent Paragraph moved rendered text by {after_x - before_x} columns, "
                    f"expected 4: before={before_row!r}, after={after_row!r}"
                )
            os.write(master, b"\x13")  # Save
            if not wait_for_screen_fragments((b"Saved at",), timeout=3.0):
                raise AssertionError("Format-menu change was not saved")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Format-menu action")
            print("PTY Format menu passed: imported hard wrap was joined, paragraph indent rendered, and content saved.")
            return

        if outline_unfocused_selection:
            set_size(master, 50, 160)
            screen_rows, screen_columns = 50, 160
            wait_for_authoring_pane(1, ("Arrival",))
            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Arrival" in row, "down"
            ):
                raise AssertionError("pane 1 could not select Arrival in the Outline")
            os.write(master, b"\x1cV")
            if not wait_for_pane_title(2, "Scratch buffer", timeout=3.0):
                raise AssertionError("splitting the Outline did not create pane 2")
            os.write(master, b"\x1c2")
            choose_pane_view(2, "Outline")
            if not move_outline_selection_until_in_pane(
                2, lambda row: "Later" in row, "down"
            ):
                raise AssertionError("pane 2 could not select Later before becoming unfocused")

            os.write(master, b"\x1c1")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Arrival" in row, "down"
            ):
                raise AssertionError("pane 1 did not retain the Arrival insertion target")
            menu_start = open_outline_menu()
            select_visible_menu_item("New Scene")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"enter a title",), menu_start, timeout=3.0):
                raise AssertionError("the author-facing New Scene title field did not open")
            os.write(master, b"Interlude\r")
            if not wait_for_pane_fragments(1, ("Interlude",), timeout=3.0):
                raise AssertionError("the new scene was not rendered in pane 1")
            menu_start = open_outline_menu()
            select_visible_menu_item("Move Item Earlier")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Moved", b"Interlude"), menu_start, timeout=3.0):
                raise AssertionError("the new scene could not be moved before Later")
            if not wait_for_pane_fragments(2, ("▸ [ ] Later",), timeout=3.0):
                raise AssertionError(
                    "reordering a scene changed the unfocused Outline selection in pane 2; "
                    "the same selected manuscript identity must remain visible before refocusing"
                )
            save_start = open_global_menu_category("File")
            select_visible_menu_item("Save Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"[SAVED]",), save_start, timeout=4.0):
                raise AssertionError("the independent Outline selections could not be saved")
            request_saved_quit()
            deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while not finished_pid and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status):
                raise AssertionError("the unfocused Outline workflow did not exit cleanly")
            print("PTY unfocused Outline selection passed: structural insertion preserved peer selection and content.")
            return

        if chapter_sibling_insertion:
            set_size(master, 40, 120)
            screen_rows, screen_columns = 40, 120
            wait_for_authoring_pane(1, ("Parent Chapter",))
            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Parent Chapter" in row, "down"
            ):
                raise AssertionError("the existing parent chapter could not be selected")
            menu_start = open_outline_menu()
            select_visible_menu_item("New Chapter")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), menu_start, timeout=3.0):
                raise AssertionError("New Chapter did not open its contextual title prompt")
            os.write(master, b"Nested Chapter")
            if not wait_for_screen_fragments((b"H Nested Chapter",), menu_start, timeout=3.0):
                raise AssertionError("the chapter title field did not receive typed text")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Chapter: Nested Chapter",), menu_start, timeout=3.0):
                raise AssertionError("new sibling Chapter was not rendered")
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            outline_row = lambda row, title: title in row and ("scene(s)" in row or "words" in row)
            parent_row = next((i for i, row in enumerate(rows) if outline_row(row, "Parent Chapter")), None)
            sibling_row = next((i for i, row in enumerate(rows) if outline_row(row, "Nested Chapter")), None)
            if parent_row is None or sibling_row is None or sibling_row <= parent_row:
                raise AssertionError("new Chapter was not inserted after the selected Chapter: " + repr(rows))
            save_start = open_global_menu_category("File")
            select_visible_menu_item("Save Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"[SAVED]",), save_start, timeout=4.0):
                raise AssertionError("the sibling Chapter hierarchy did not save")
            request_saved_quit()
            deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while not finished_pid and time.monotonic() < deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status):
                raise AssertionError("nested chapter author workflow did not exit cleanly")
            print("PTY chapter insertion passed: creating from a selected Chapter inserts a valid sibling and survives save/reopen.")
            return

        if edit_menu:
            os.write(master, b"\x1b")  # dismiss the first-run welcome/tutorial panel
            read_for(0.25)
            edit_start = len(output)
            # xterm-compatible terminals encode Alt+E as ESC followed by `e`.
            # Exercise the approved mnemonic through the production input loop.
            os.write(master, b"\x1be")
            if not wait_for_screen_fragments(
                ("Edit · actions".encode("utf-8"),), edit_start, timeout=3.0
            ):
                raise AssertionError(
                    "Alt+E did not open the Edit menu through the production PTY; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"\x1b")  # close the menu before the existing F10 workflow
            read_for(0.15)
            os.write(master, b"\x1b[21~")  # F10
            read_for(0.15)
            os.write(master, b"\x1b[C")  # Edit menu
            if not wait_for_screen_fragments(
                (b"Undo", b"Select All"),
                edit_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Edit actions were not visible from the writing screen; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"\x1b[B" * 10 + b"\r")  # Edit > Select All
            if not wait_for_screen_fragments(
                (b"Selected all text in the current manuscript document",),
                edit_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Edit > Select All did not dispatch from the writing menu; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C" + b"\x1b[B" * 11 + b"\r")  # Edit > Duplicate Selection or Paragraph
            if not wait_for_screen_fragments((b"Duplicated selection",), edit_start, timeout=3.0):
                raise AssertionError("Edit > Duplicate Selection did not dispatch from writing mode")
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C\r")  # Edit > Undo
            if not wait_for_screen_fragments((b"Edit undone",), edit_start, timeout=3.0):
                raise AssertionError("Edit > Undo did not reverse selection duplication")
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C" + b"\x1b[B" * 12 + b"\r")  # Edit > Select Word
            if not wait_for_screen_fragments(
                (b"Selected word",), edit_start, timeout=3.0
            ):
                raise AssertionError("Edit > Select Word did not dispatch from writing mode")

            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C")  # Edit menu
            if not wait_for_screen_fragments(("Edit · actions".encode("utf-8"),), timeout=3.0):
                raise AssertionError("Edit menu did not reopen before Select Sentence")
            select_visible_menu_item("Select Sentence")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Selected sentence",), edit_start, timeout=5.0
            ):
                raise AssertionError(
                    "Edit > Select Sentence did not dispatch from writing mode; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C" + b"\x1b[B" * 14 + b"\r")  # Edit > Select Paragraph
            if not wait_for_screen_fragments(
                (b"Selected paragraph",), edit_start, timeout=3.0
            ):
                raise AssertionError(
                    "Edit > Select Paragraph did not dispatch from writing mode"
                )
            join_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C" + b"\x1b[B" * 9 + b"\r")  # Edit > Join Adjacent Paragraphs
            if not wait_for_screen_fragments(
                (b"Paragraphsjoined", b"Asecondparagraphwaits."),
                join_start,
                timeout=3.0,
            ):
                raise AssertionError("Edit > Join Adjacent Paragraphs did not merge the current paragraph")
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C\r")  # Edit > Undo
            if not wait_for_screen_fragments(
                (b"Editundone", b"Asecondparagraphwaits."),
                join_start,
                timeout=3.0,
            ):
                raise AssertionError("Edit > Undo did not restore the separate paragraph")
            os.write(master, b"\x1b[21~")
            read_for(0.15)
            os.write(master, b"\x1b[C" + b"\x1b[B" * 9 + b"\r")
            if not wait_for_screen_fragments(
                (b"Paragraphsjoined", b"Asecondparagraphwaits."),
                join_start,
                timeout=3.0,
            ):
                raise AssertionError("Edit > Join Adjacent Paragraphs did not work after Undo")
            os.write(master, b"\x13")  # Ctrl+S
            if not wait_for_screen_fragments((b"[SAVED]",), edit_start, timeout=3.0):
                raise AssertionError("the edited scene did not report a successful save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Edit-menu workflow")
            print("PTY Edit-menu workflow passed: selection, duplication, paragraph joining, Undo, save and reopen dispatch in writing mode.")
            return

        if date_time_insertion:
            insertion_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C" * 2)  # Insert menu.
            select_visible_menu_item("Insert Date and Time")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Inserted date and time", b"The clock struck noon."),
                insertion_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Insert > Date and Time did not both report success and render inserted text; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x13")  # Ctrl+S
            if not wait_for_screen_fragments((b"[SAVED]",), insertion_start, timeout=3.0):
                raise AssertionError("date/time insertion did not save through the editor")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after date/time insertion")
            print("PTY date/time workflow passed: Insert menu action changed the active scene and saved successfully.")
            return

        if date_time_unavailable:
            # A new empty project has no manuscript target. Let the normal
            # delayed-autosave interval elapse and verify startup did not
            # manufacture a dirty editor or an external-change conflict.
            os.write(master, b"\x1b")  # dismiss first-run help, if present
            read_for(0.2)
            read_for(2.2)
            initial_screen = terminal_snapshot(output, 24, 80)
            if any("conflict" in row.lower() or "[save failed]" in row.lower() for row in initial_screen):
                raise AssertionError(
                    "an idle empty project displayed a spurious save conflict; screen: "
                    + repr(initial_screen)
                )
            if any("Editor" in row and "No scene selected" in row for row in initial_screen):
                raise AssertionError(
                    "an empty project opened an unattached editor instead of its outline; screen: "
                    + repr(initial_screen)
                )
            insertion_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C" * 2)  # Insert menu.
            select_visible_menu_item("Insert Date and Time")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Insert Date and Time unavailable", b"Open a manuscript document first"),
                insertion_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "date/time insertion without a document did not explain why it was unavailable; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if b"Inserted date and time" in ANSI_CONTROL.sub(b"", output[insertion_start:]):
                raise AssertionError("WIDE claimed to insert date/time without an active document")
            os.write(master, b"\x1b")  # close menu without changing the project
            read_for(0.2)
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after the unavailable insertion test")
            print("PTY date/time precondition passed: no document means a clear unavailable response and no mutation.")
            return

        if find_replace_focus:
            search_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C")  # Edit menu.
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Find: ", b"Replace with:", b"Find: \xe2\x96\x8f"),
                search_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Find and Replace did not show the focused Find caret; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\t")  # replacement is editable before any search runs
            if not wait_for_screen_fragments((b"Replace with: \xe2\x96\x8f",), search_start, timeout=3.0):
                raise AssertionError("the empty replacement field did not show its insertion caret")
            os.write(master, b"fox")
            if not wait_for_screen_fragments((b"Replace with: fox\xe2\x96\x8f",), search_start, timeout=3.0):
                raise AssertionError("typing before a search did not update the replacement field")
            os.write(master, b"\tcat")  # move to Find, then enter the search term
            if not wait_for_screen_fragments((b"Find: cat\xe2\x96\x8f",), search_start, timeout=3.0):
                raise AssertionError("Tab did not focus Find and place its caret after typed text")
            os.write(master, b"\x1b")  # close without searching or modifying the manuscript
            if not wait_for_screen_fragments((b"The red fox waits.",), search_start, timeout=3.0):
                raise AssertionError("closing Find and Replace did not restore the manuscript")
            read_for(0.2)
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after the Find and Replace focus test")
            print("PTY Find and Replace focus passed: empty fields show a caret, replacement-first entry works, and Esc preserves prose.")
            return

        if find_replace_zero_matches:
            zero_matches_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C")  # Edit menu.
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Find: ", b"Replace with:"), zero_matches_start, timeout=3.0):
                raise AssertionError("Find and Replace did not open for zero-match recovery")
            os.write(master, b"unicorn\tfox\r")
            if not wait_for_screen_fragments(
                (
                    b"Find: unicorn",
                    b"Replace with: fox",
                    b"Search in: Current scene",
                    b"0 match(es)",
                    b"Preview: no replacements found",
                ),
                zero_matches_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "a zero-match preview did not keep both fields available; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1br")  # Replace This is safe and explains the missing match.
            if not wait_for_screen_fragments(
                (b"No match in the current scene", b"Find: unicorn", b"Replace with: fox"),
                zero_matches_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Replace This with no match did not explain the no-op and keep the fields open; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"!")  # Preview leaves focus in the editable replacement field.
            if not wait_for_screen_fragments((b"Replace with: fox!",), zero_matches_start, timeout=3.0):
                raise AssertionError(
                    "replacement field became unusable after a zero-match search; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"The red fox waits.",), zero_matches_start, timeout=3.0):
                raise AssertionError("zero-match recovery changed the manuscript")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after zero-match recovery")
            print("PTY zero-match recovery passed: no-match preview leaves replacement editable and manuscript unchanged.")
            return

        if find_replace_case_whole_word:
            case_word_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C")  # Edit menu.
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Find: ", b"Replace with:"), case_word_start, timeout=3.0):
                raise AssertionError("Find and Replace did not open for case/whole-word verification")
            os.write(master, b"cat")
            if not wait_for_screen_fragments((b"Find: cat",), case_word_start, timeout=2.0):
                raise AssertionError("case/whole-word query was not rendered before replacement entry")
            os.write(master, b"\t")
            if not wait_for_screen_fragments((b"Replace with: ",), case_word_start, timeout=2.0):
                raise AssertionError("Find and Replace did not focus its replacement field")
            os.write(master, b"DOG")
            if not wait_for_screen_fragments((b"Replace with: DOG",), case_word_start, timeout=2.0):
                raise AssertionError("replacement text was not rendered before changing options")
            os.write(master, b"\x1bc")  # Case-insensitive.
            if not wait_for_screen_fragments((b"Case-sensitive matching: [ ]",), case_word_start, timeout=2.0):
                raise AssertionError("Alt+C did not toggle case sensitivity in the dialog")
            os.write(master, b"\x1bw")  # Whole-word mode.
            if not wait_for_screen_fragments((b"whole words on",), case_word_start, timeout=2.0):
                raise AssertionError("Alt+W did not toggle whole-word matching in the dialog")
            os.write(master, b"\r")  # Preview the selected options.
            if not wait_for_screen_fragments(
                (b"Match 1/2", b"Original", b"Cat cat cater.", b"DOG DOG cater."),
                case_word_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "case and whole-word options did not constrain the visible replacement preview; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Applied 2 replacement(s) to 1 scene(s)",), case_word_start, timeout=4.0):
                raise AssertionError("case/whole-word replacement did not apply the two whole-word matches")
            os.write(master, b"\x13")  # Ctrl+S.
            if not wait_for_screen_fragments((b"Saved",), case_word_start, timeout=4.0):
                raise AssertionError("case/whole-word replacement did not save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after case/whole-word replacement")
            print("PTY case/whole-word replacement passed: case-insensitive matching replaced two whole words and preserved the longer partial match.")
            return

        if find_replace_replace_all_undo:
            undo_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C")  # Edit menu.
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Find: ", b"Replace with:"), undo_start, timeout=3.0):
                raise AssertionError("Find and Replace did not open for Replace All undo verification")
            os.write(master, b"cat\tfox\r")
            if not wait_for_screen_fragments(
                (b"Match 1/2", b"The cat waits. The cat sleeps.", b"The fox waits. The fox sleeps."),
                undo_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "Replace All preview did not display both planned replacements; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Applied 2 replacement(s) to 1 scene(s)",), undo_start, timeout=4.0):
                raise AssertionError("Replace All did not apply the two reviewed replacements")
            os.write(master, b"\x1a")  # Ctrl+Z: undo the completed replacement operation.
            if not wait_for_screen_fragments((b"The cat waits. The cat sleeps.",), undo_start, timeout=4.0):
                raise AssertionError(
                    "Undo did not restore the pre-replacement manuscript; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x13")  # Ctrl+S.
            if not wait_for_screen_fragments((b"Saved",), undo_start, timeout=4.0):
                raise AssertionError("the undone replacement did not save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after Replace All undo verification")
            print("PTY Replace All undo passed: bulk replacement closes, Ctrl+Z restores the original prose, and the result persists.")
            return

        if find_replace_session_restore:
            session_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C")  # Edit menu.
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Find: ", b"Replace with:"), session_start, timeout=3.0):
                raise AssertionError("Find and Replace did not open for session persistence")
            os.write(master, b"cat\tfox\x1bc\x1bw\x1b")  # Persist terms, case and whole-word options; close.
            if not wait_for_screen_fragments((b"The cat waits.",), session_start, timeout=3.0):
                raise AssertionError("Find and Replace did not close before reopening")
            os.write(master, b"\x1b[21~")  # Reopen through the Edit menu.
            read_for(0.2)
            os.write(master, b"\x1b[C")
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Find: cat", b"Replace with: fox", b"Case-sensitive matching: [ ]", b"whole words on"),
                session_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "reopened Find and Replace did not restore its terms/options; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"The cat waits.",), session_start, timeout=3.0):
                raise AssertionError("closing the restored Find and Replace panel changed the manuscript")
            os.write(master, b"\x13")  # Ctrl+S.
            if not wait_for_screen_fragments((b"Saved",), session_start, timeout=4.0):
                raise AssertionError("the unchanged manuscript did not save after the persistence check")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after Find and Replace persistence verification")
            print("PTY Find and Replace session persistence passed: terms and case/whole-word options restore after panel close and reopen without changing prose.")
            return

        if find_replace_review:
            review_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C")  # Edit menu.
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Find: ", b"Replace with:"), review_start, timeout=3.0):
                raise AssertionError("Find and Replace did not open for occurrence review")
            os.write(master, b"cat\tfox\r")  # Find, replacement, then preview.
            if not wait_for_screen_fragments(
                (b"Match 1/3", b"current occurrence highlighted"), review_start, timeout=3.0
            ):
                raise AssertionError(
                    "replacement review did not identify and highlight occurrence one: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1bn")  # Alt+N: next occurrence, despite menu mnemonic overlap.
            if not wait_for_screen_fragments((b"Match 2/3", b"second cat"), review_start, timeout=3.0):
                raise AssertionError(
                    "Alt+N did not navigate and scroll to occurrence two: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1bi")  # Alt+I: skip only this occurrence.
            if not wait_for_screen_fragments((b"Match 2/3", b"skipped"), review_start, timeout=3.0):
                raise AssertionError("Alt+I did not visibly mark occurrence two as skipped")
            os.write(master, b"\r")  # Apply included matches only.
            if not wait_for_screen_fragments((b"Applied 2 replacement(s) to 1 scene(s)",), review_start, timeout=3.0):
                raise AssertionError("review did not report the two applied replacements")
            read_for(0.2)
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after the Find and Replace review test")
            print("PTY Find and Replace review passed: Alt+N navigates, Alt+I skips one highlighted match, and only included matches persist.")
            return

        if find_replace_one_shot:
            replace_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C")  # Edit menu.
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Find: ", b"Replace with:"), replace_start, timeout=3.0):
                raise AssertionError("Find and Replace did not open for one-shot replacement")
            os.write(master, b"cat")
            if not wait_for_screen_fragments((b"Find: cat",), replace_start, timeout=2.0):
                raise AssertionError("one-shot search text was not rendered before replacement entry")
            os.write(master, b"\t")
            if not wait_for_screen_fragments((b"Replace with: ",), replace_start, timeout=2.0):
                raise AssertionError("one-shot replacement field did not receive focus")
            os.write(master, b"fox")
            if not wait_for_screen_fragments((b"Replace with: fox",), replace_start, timeout=2.0):
                raise AssertionError("one-shot replacement text was not rendered before activation")
            os.write(master, b"\x1br")  # Alt+R: Replace This.
            if not wait_for_screen_fragments(
                (b"Replaced one match", b"Find and Replace closed", b"The fox waits."),
                replace_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "Replace This did not apply once and close the panel; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"!")  # Editor focus/caret should resume after replacement.
            if not wait_for_screen_fragments((b"The fox! waits.",), replace_start, timeout=3.0):
                raise AssertionError(
                    "typing after Replace This did not reach the restored manuscript caret; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x13")  # Ctrl+S.
            if not wait_for_screen_fragments((b"Saved",), replace_start, timeout=4.0):
                raise AssertionError("one-shot replacement and follow-up typing did not save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after one-shot Find and Replace")
            print("PTY one-shot Find and Replace passed: Replace This applies once, closes the panel, restores manuscript focus/caret, and follow-up typing persists.")
            return

        if find_replace_regex:
            regex_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C")  # Edit menu.
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Find: ", b"Replace with:"), regex_start, timeout=3.0):
                raise AssertionError("Find and Replace did not open for regex replacement")
            os.write(master, b"(cat)\x1bt\x1bt\t[$1]\r")  # Regex mode, capture replacement preview.
            if not wait_for_screen_fragments(
                (b"Match 1/1", b"Original", b"The cat waits.", b"The [cat] waits."),
                regex_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "regex capture replacement preview was not rendered; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")  # Apply the reviewed replacement.
            if not wait_for_screen_fragments((b"Applied 1 replacement",), regex_start, timeout=4.0):
                raise AssertionError("regex capture replacement did not apply from the review")
            os.write(master, b"\x13")  # Ctrl+S.
            if not wait_for_screen_fragments((b"Saved",), regex_start, timeout=4.0):
                raise AssertionError("regex replacement did not save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after regex replacement")
            print("PTY regex replacement passed: the Edit menu workflow toggles Regex mode, applies a capture-group replacement through review, and persists the exact manuscript.")
            return

        if find_replace_invalid_regex:
            invalid_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C")  # Edit menu.
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Find: ", b"Replace with:"), invalid_start, timeout=3.0):
                raise AssertionError("Find and Replace did not open for invalid-regex recovery")
            os.write(master, b"(")
            if not wait_for_screen_fragments((b"Find: (",), invalid_start, timeout=2.0):
                raise AssertionError("invalid-regex query was not rendered before changing mode")
            os.write(master, b"\x1bt")  # Normal → Wildcard.
            if not wait_for_screen_fragments((b"Wildcard",), invalid_start, timeout=2.0):
                raise AssertionError("Find and Replace did not enter Wildcard mode")
            os.write(master, b"\x1bt")  # Wildcard → Regex.
            if not wait_for_screen_fragments((b"Regex",), invalid_start, timeout=2.0):
                raise AssertionError("Find and Replace did not enter Regex mode")
            os.write(master, b"\r")  # Invalid group in Regex mode.
            if not wait_for_screen_fragments(
                (b"Find: (", b"Replace with:", b"Regex"),
                invalid_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "invalid regex closed or stranded the editable fields; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\tfixed")
            if not wait_for_screen_fragments((b"Replace with: fixed",), invalid_start, timeout=3.0):
                raise AssertionError("replacement field became unusable after invalid regex")
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"The cat waits.",), invalid_start, timeout=3.0):
                raise AssertionError("invalid regex changed the manuscript")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after invalid-regex recovery")
            print("PTY invalid-regex recovery passed: malformed regex leaves both fields usable and does not alter manuscript content.")
            return

        if find_replace_wildcard:
            wildcard_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C")  # Edit menu.
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Find: ", b"Replace with:"), wildcard_start, timeout=3.0):
                raise AssertionError("Find and Replace did not open for wildcard replacement")
            os.write(master, b"c?t\x1bt\tfox\r")  # Wildcard mode, then review.
            if not wait_for_screen_fragments(
                (b"Wildcard", b"Match 1/1", b"Original", b"The cat waits.", b"The fox waits."),
                wildcard_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "wildcard review did not show its distinct match and proposal; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")  # Apply the reviewed replacement.
            if not wait_for_screen_fragments((b"Applied 1 replacement",), wildcard_start, timeout=4.0):
                raise AssertionError("wildcard replacement did not apply from the review")
            os.write(master, b"\x13")  # Ctrl+S.
            if not wait_for_screen_fragments((b"Saved",), wildcard_start, timeout=4.0):
                raise AssertionError("wildcard replacement did not save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after wildcard replacement")
            print("PTY wildcard replacement passed: wildcard syntax is distinct from regex, the reviewed proposal applies, and exact text persists.")
            return

        if find_replace_zero_width_regex:
            zero_width_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the menu bar.
            read_for(0.2)
            os.write(master, b"\x1b[C")  # Edit menu.
            select_visible_menu_item("Find and Replace")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Find: ", b"Replace with:"), zero_width_start, timeout=3.0):
                raise AssertionError("Find and Replace did not open for zero-width regex replacement")
            os.write(master, b"\\b\x1bt\x1bt\t|\r")  # Regex word-boundary insertion.
            if not wait_for_screen_fragments(
                (b"Regex", b"Match 1/6", b"Original", b"The cat waits.", b"|The| |cat| |waits|."),
                zero_width_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "zero-width regex review was not rendered safely; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")  # Apply all reviewed zero-width matches.
            if not wait_for_screen_fragments(
                (b"Applied 6 replacement(s) to 1 scene(s)",), zero_width_start, timeout=4.0
            ):
                raise AssertionError(
                    "zero-width regex replacements did not apply from the review; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x13")  # Ctrl+S.
            if not wait_for_screen_fragments((b"Saved",), zero_width_start, timeout=4.0):
                raise AssertionError("zero-width regex replacement did not save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit after zero-width regex replacement")
            print("PTY zero-width regex replacement passed: reviewed word-boundary insertions apply safely and persist without corrupting Unicode text.")
            return

        if bulk_outline_insert:
            show_outline_tree_presentation()
            os.write(master, b"\x1b[B")  # Skip the selectable Book root to Part One.
            menu_start = open_outline_menu()
            select_visible_menu_item("Insert Multiple Items…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                ("Insert Multiple Outline Items".encode("utf-8"), b"Quantity: 5", b"Name pattern: Chapter {n}"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Outline > Insert Multiple Items did not show the author-facing defaults; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Inserted 5 chapter items",), menu_start, timeout=4.0):
                raise AssertionError(
                    "bulk chapter insertion did not report completion; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            scene_start = len(output)
            menu_start = open_outline_menu()
            select_visible_menu_item("Insert Multiple Items…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(("Insert Multiple Outline Items".encode("utf-8"),), menu_start, timeout=3.0):
                raise AssertionError("the bulk insertion dialogue did not reopen for scene insertion")
            os.write(master, b"\x1b[B\x1b[B")  # Chapter → Section → Scene.
            if not wait_for_screen_fragments((b"Item type: Scene",), menu_start, timeout=2.0):
                raise AssertionError("the bulk insertion dialogue did not offer Scene as an item type")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Inserted 5 scenes",), scene_start, timeout=4.0):
                raise AssertionError("bulk scene insertion did not report completion")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after bulk outline insertion")
            print("PTY bulk outline insertion passed: numbered chapters and scenes were created through the production Outline menu.")
            return

        if bulk_hierarchical_outline:
            show_outline_tree_presentation()
            dialog_start = open_outline_menu()
            select_visible_menu_item("Insert Multiple Items…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                ("Insert Multiple Outline Items".encode("utf-8"), b"Scenes per chapter: 0"),
                dialog_start,
                timeout=3.0,
            ):
                raise AssertionError("hierarchical bulk creation controls were not visible")
            # Quantity 5 -> 25, then Tab through pattern and starting number
            # to the nested Scene count. Set 0 -> 3; Enter performs one batch.
            os.write(master, b"\t\x7f25\t\t\t\x7f3\t\r")
            if not wait_for_screen_fragments((b"Inserted 25 chapters and 75 scenes",), dialog_start, timeout=8.0):
                raise AssertionError(
                    "25 chapter / 75 scene generation did not complete atomically; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after hierarchical bulk creation")
            print("PTY hierarchical bulk creation passed: the Outline dialogue created 25 numbered Chapters with three Scenes each in one operation.")
            return

        if outline_subtree_copy_paste:
            choose_pane_view(1, "Outline")
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError("Switch View did not open the Outline")
            if not move_outline_selection_to_title("Part Three"):
                raise AssertionError("the seeded subtree was not selectable in the Outline")
            copy_start = len(output)
            os.write(master, b"\x03")
            if not wait_for_screen_fragments((b"Outline subtree copied",), copy_start, timeout=3.0):
                raise AssertionError("Ctrl+C did not copy the focused Outline subtree")
            os.write(master, b"\x16")
            if not wait_for_screen_fragments((b"Pasted",), copy_start, timeout=5.0):
                raise AssertionError("Ctrl+V did not paste a fresh Outline subtree")
            request_saved_quit()
            quit_deadline = time.monotonic() + 6.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after outline subtree paste")
            print("PTY outline subtree copy/paste passed through Ctrl+C/Ctrl+V with persistence on exit.")
            return

        if bulk_recursive_outline:
            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Container Scene" in row, "down", attempts=8
            ):
                raise AssertionError(
                    "the seeded parent Scene was not selectable in the Outline: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            dialog_start = open_outline_menu()
            select_visible_menu_item("Insert Multiple Items…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                ("Insert Multiple Outline Items".encode("utf-8"), b"Scenes per chapter: 0"),
                dialog_start,
                timeout=3.0,
            ):
                raise AssertionError("recursive bulk insertion dialog did not open")
            os.write(master, b"\t\x7f2\t\t\t\x7f2\t\r")
            if not wait_for_screen_fragments(
                (b"Inserted 2 chapters and 4 scenes",), dialog_start, timeout=8.0
            ):
                raise AssertionError(
                    "bulk child generation beneath the selected Scene did not complete: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 8.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after recursive bulk creation")
            print("PTY recursive bulk creation passed: the Outline dialog created Chapters and Scenes beneath the selected Scene.")
            return

        if outliner_saved_view:
            show_outline_tree_presentation()
            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Filter Outline by Saved Query…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Filter Outline", b"Drafting scenes"), menu_start, timeout=3.0):
                raise AssertionError("the saved query was not available to include in the named view")
            os.write(master, b"\x1b[B\r")
            if not wait_for_screen_fragments((b"1 matching scenes", b"At the Harbour"), menu_start, timeout=3.0):
                raise AssertionError("the saved query did not filter the outline before saving its view")
            if "The Empty Quay" in "\n".join(terminal_snapshot(output, screen_rows, screen_columns)):
                raise AssertionError("the filtered-out scene remained visible before saving the named view")
            menu_start = open_outline_menu()
            select_visible_menu_item("Configure Outliner Columns…")
            os.write(master, b"\r\x1b[B\r")  # Apply Planning.
            if not wait_for_screen_fragments((b"Planning preset",), menu_start, timeout=2.0):
                raise AssertionError("the Planning preset was not available to save")
            menu_start = open_outline_menu()
            select_visible_menu_item("Configure Outliner Columns…")
            os.write(master, b"\r" + b"\x1b[B" * 8 + b"[[\x1b")
            if not wait_for_screen_fragments(("Synopsis · 32 cells".encode("utf-8"),), menu_start, timeout=2.0):
                raise AssertionError("the saved view's custom Synopsis width was not configured")
            menu_start = open_outline_menu()
            select_visible_menu_item("Save Outliner View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Save Outliner View",), menu_start, timeout=2.0):
                raise AssertionError("Save Outliner View did not open its name prompt")
            os.write(master, b"Planning review\r")
            if not wait_for_screen_fragments(("Saved Outliner view “Planning review”".encode("utf-8"),), menu_start, timeout=3.0):
                raise AssertionError("the named Outliner view was not saved")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after saving an Outliner view")
            print("PTY named Outliner view save passed through the production Outline menu.")
            return

        if outliner_saved_view_restore:
            show_outline_tree_presentation()
            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Filter Outline by Saved Query…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Filter Outline", b"Show all outline items"), menu_start, timeout=3.0):
                raise AssertionError("the filter selector did not expose Show all before applying the named view")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Outline filter cleared",), menu_start, timeout=3.0):
                raise AssertionError("the existing filter could not be cleared before testing named filter restore")
            if not wait_for_screen_fragments((b"At the Harbour", b"The Empty Quay"), menu_start, timeout=3.0):
                raise AssertionError("the test could not establish an unfiltered outline before applying the saved view")
            menu_start = open_outline_menu()
            select_visible_menu_item("Apply Saved Outliner View…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Saved Outliner Views", b"Planning review"), menu_start, timeout=3.0):
                raise AssertionError("the saved view was not available after reopening the project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(("Applied Outliner view “Planning review”".encode("utf-8"),), menu_start, timeout=3.0):
                raise AssertionError("the saved Outliner view was not applied")
            screen_rows, screen_columns = 60, 320
            set_size(master, screen_rows, screen_columns)
            if not wait_for_screen_fragments((b"Planned 1200 words", b"Synopsis Mara discovers"), menu_start, timeout=3.0):
                raise AssertionError("applying the saved view did not restore its columns")
            rendered = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "The Empty Quay" in rendered:
                raise AssertionError("the named Outliner view did not restore its saved query filter")
            restored_line = next(
                (line for line in terminal_snapshot(output, 60, 320) if "Planned 850 words" in line and "Synopsis Mara discovers" in line),
                "",
            )
            if not restored_line or "…" not in restored_line:
                raise AssertionError("applying the saved view did not restore its custom column width: " + repr(restored_line))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after applying a saved Outliner view")
            print("PTY named Outliner view persistence passed: a reopened project restored saved columns and widths.")
            return

        if outliner_columns:
            show_outline_tree_presentation()
            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Configure Outliner Columns…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Outliner Columns", b"Apply preset: Compact"), menu_start, timeout=3.0):
                raise AssertionError("Configure Outliner Columns did not open its author-facing selector")
            os.write(master, b"\x1b[B\r")  # Apply Planning.
            if not wait_for_screen_fragments((b"Planning preset",), menu_start, timeout=2.0):
                raise AssertionError("the Planning column preset was not applied")
            menu_start = open_outline_menu()
            select_visible_menu_item("Configure Outliner Columns…")
            os.write(master, b"\r" + b"\x1b[B" * 8 + b"\x1b[D")  # Move Synopsis before Planned words.
            if not wait_for_screen_fragments((b"Synopsis column order changed",), menu_start, timeout=2.0):
                raise AssertionError("left arrow did not reorder the selected visible metadata column")
            os.write(master, b"[[")  # Narrow the selected Synopsis display column twice.
            if not wait_for_screen_fragments((b"Synopsis display width set to 32 cells",), menu_start, timeout=2.0):
                raise AssertionError("the selected Synopsis column did not accept width adjustments")
            if not wait_for_screen_fragments(("Synopsis · 32 cells".encode("utf-8"),), menu_start, timeout=2.0):
                raise AssertionError("the Outliner Columns dialogue did not show the selected width")
            os.write(master, b"\x1b")
            screen_rows, screen_columns = 60, 320
            set_size(master, screen_rows, screen_columns)
            read_for(0.3)
            if not wait_for_screen_fragments((b"Planned 1200 words", b"Synopsis: Mara discovers the missing chart."), menu_start, timeout=3.0):
                raise AssertionError("Planning columns did not show persisted hierarchy metadata in the rendered Outline; screen: " + repr(terminal_snapshot(output, 60, 180)))
            metadata_line = next(
                (line for line in terminal_snapshot(output, 60, 320) if "Planned 850 words" in line and "Synopsis Mara discovers" in line),
                "",
            )
            if not metadata_line or metadata_line.index("Synopsis Mara discovers") > metadata_line.index("Planned 850 words"):
                raise AssertionError("rendered metadata did not follow the configured column order: " + repr(metadata_line) + " screen=" + repr(terminal_snapshot(output, 60, 320)))
            if "…" not in metadata_line:
                raise AssertionError("the configured Synopsis width did not clip its rendered value: " + repr(metadata_line))
            view_start = open_global_menu_category("View")
            select_visible_menu_item("Show Scene Cards")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Scene Cards", b"POV Mara Vale", b"Mara discovers the missing chart."), view_start, timeout=3.0):
                raise AssertionError("Scene Cards did not render the same configured planning metadata as the Outliner; screen: " + repr(terminal_snapshot(output, screen_rows, screen_columns)))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after configuring Outliner columns")
            print("PTY Outliner columns passed: Planning preset rendered hierarchy metadata through the production menu.")
            return

        if outliner_columns_restore:
            show_outline_tree_presentation()
            screen_rows, screen_columns = 60, 320
            set_size(master, screen_rows, screen_columns)
            if not wait_for_screen_fragments((b"Planned 1200 words", b"Synopsis Mara discovers"), timeout=3.0):
                raise AssertionError("Outliner preset or synopsis data did not survive close and reopen; screen: " + repr(terminal_snapshot(output, 60, 180)))
            restored_line = next(
                (line for line in terminal_snapshot(output, 60, 320) if "Planned 850 words" in line and "Synopsis Mara discovers" in line),
                "",
            )
            if not restored_line or "…" not in restored_line:
                raise AssertionError("the custom Synopsis width was not restored after reopening: " + repr(restored_line))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after restoring Outliner columns")
            print("PTY Outliner persistence passed: column preset and synopsis remained visible after reopening the project.")
            return

        if outliner_custom_column or outliner_custom_column_restore:
            show_outline_tree_presentation()
            screen_rows, screen_columns = 45, 180
            set_size(master, screen_rows, screen_columns)
            read_for(0.3)
            if outliner_custom_column:
                menu_start = open_named_menu("Outline")
                select_visible_menu_item("Configure Outliner Columns…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Outliner Columns", b"Story priority (custom field)"),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError("the custom field was not available as a named Outliner column")
                # Four introductory rows precede eleven standard columns.
                os.write(master, b"\x1b[B" * 15)
                if not wait_for_screen_fragments(
                    ("› [ ] Story priority (custom field)".encode("utf-8"),),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError("the selected custom column was not visibly highlighted")
                os.write(master, b" ")
                if not wait_for_screen_fragments(
                    (b"Story priority (custom field) column shown",),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        "the custom field Outliner column could not be enabled; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                os.write(master, b"\x1b")
                if not wait_for_screen_fragments(
                    (b"Story priority 30",), menu_start, timeout=3.0
                ):
                    raise AssertionError("the selected custom metadata value was not rendered in the scene row")
                view_start = open_global_menu_category("View")
                select_visible_menu_item("Show Scene Cards")
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Scene Cards", b"Story priority 30"),
                    view_start,
                    timeout=3.0,
                ):
                    raise AssertionError("Scene Cards did not show the configured custom metadata column")
                # Scene Cards and the Outline tree share a workspace title;
                # explicitly select the tree before exercising tree menus.
                os.write(master, b"\x1b")
                read_for(0.24)
                tree_start = open_global_menu_category("View")
                select_visible_menu_item("Show Outline Tree")
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    ("Pane 1 · Outline".encode("utf-8"),), tree_start, timeout=3.0
                ):
                    raise AssertionError("View > Show Outline Tree did not open the tree")
                read_for(0.24)
                menu_start = open_named_menu("Outline")
                select_visible_menu_item("Save Outliner View…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Save Outliner View",), menu_start, timeout=2.0):
                    raise AssertionError("the named Outliner view dialogue did not open")
                os.write(master, b"Custom Planning\r")
                if not wait_for_screen_fragments(
                    ("Saved Outliner view “Custom Planning”".encode("utf-8"),),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError("the view containing the custom column was not saved")
                menu_start = open_named_menu("Outline")
                select_visible_menu_item("Configure Outliner Columns…")
                os.write(master, b"\r" + b"\x1b[B" * 7 + b" ")
                if not wait_for_screen_fragments(
                    (b"Story priority (custom field) column hidden",),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError("the custom column could not be hidden before applying its saved view")
                os.write(master, b"\x1b")
                menu_start = open_named_menu("Outline")
                select_visible_menu_item("Apply Saved Outliner View…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Saved Outliner Views", b"Custom Planning"), menu_start, timeout=3.0):
                    raise AssertionError("the saved view containing the custom column was unavailable")
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Applied Outliner view", b"Story priority 30"),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError("applying the named view did not restore its custom field column")
            else:
                if not wait_for_screen_fragments(
                    (b"Story priority 30",), timeout=3.0
                ):
                    raise AssertionError("the named custom Outliner column did not restore after reopening")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after custom Outliner column verification")
            print("PTY custom Outliner column passed: named scene metadata was rendered and persisted after reopening.")
            return

        if (
            outline_sort
            or outline_sort_restore
            or outline_sort_planned
            or outline_sort_planned_restore
            or outline_sort_custom
            or outline_sort_custom_restore
        ):
            show_outline_tree_presentation()
            screen_rows, screen_columns = 40, 140
            set_size(master, screen_rows, screen_columns)

            def assert_scene_rows_are_sorted(label):
                rendered = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
                expected = ("Alpha", "Middle", "Zebra")
                if (
                    outline_sort_planned
                    or outline_sort_planned_restore
                    or outline_sort_custom
                    or outline_sort_custom_restore
                ):
                    expected = ("Zebra", "Middle", "Alpha")
                positions = [rendered.find(title) for title in expected]
                if min(positions) < 0 or positions != sorted(positions):
                    raise AssertionError(
                        f"{label} did not apply the pane's scene presentation sort: "
                        + repr(rendered)
                    )

            if outline_sort or outline_sort_planned or outline_sort_custom:
                menu_start = open_named_menu("Outline")
                select_visible_menu_item("Sort Scene Rows…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Sort Scene Rows", b"Manuscript order", b"Scene title"),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError("the scene presentation sort chooser did not open")
                if not wait_for_screen_fragments(
                    ("› › Manuscript order".encode("utf-8"),),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError("the current presentation-sort choice was not visibly highlighted")
                if outline_sort_planned:
                    os.write(master, b"\x1b[B" * 4 + b"\r")  # Planned words
                elif outline_sort_custom:
                    if not wait_for_screen_fragments((b"Custom: Story priority",), menu_start, timeout=3.0):
                        raise AssertionError("the custom scene field was absent from the sort choices")
                    os.write(master, b"\x1b[B" * 7 + b"\r")
                else:
                    os.write(master, b"\x1b[B\r")  # Scene title (A–Z)
                if not wait_for_screen_fragments(
                    (b"Scene rows sorted by", b"saved manuscript order unchanged"),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError("title sort did not report a presentation-only change")
            assert_scene_rows_are_sorted("Outline")

            view_start = open_global_menu_category("View")
            select_visible_menu_item("Show Scene Cards")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Scene Cards", b"Alpha", b"Zebra"), view_start, timeout=3.0):
                raise AssertionError("Scene Cards did not open with the sorted scene hierarchy")
            assert_scene_rows_are_sorted("Scene Cards")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after scene sorting")
            print("PTY scene presentation sort passed: Outline and Scene Cards render the selected order without changing canonical manuscript order.")
            return

        if outline_filter:
            show_outline_tree_presentation()
            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Filter Outline by Saved Query…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Filter Outline", b"Show all outline items"), menu_start, timeout=3.0):
                raise AssertionError("the Outline filter selector did not open")
            os.write(master, b"\x1b[B\r")  # Select the saved Drafting query.
            if not wait_for_screen_fragments((b"1 matching scenes", b"Chapter One", b"Scene A"), menu_start, timeout=3.0):
                raise AssertionError("the saved query did not filter the rendered Outline hierarchy; screen: " + repr(terminal_snapshot(output, screen_rows, screen_columns)))
            rendered = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "Chapter Two" in rendered or "Scene B" in rendered:
                raise AssertionError("nonmatching outline branches remained visible after applying the saved query: " + repr(rendered))
            view_start = open_global_menu_category("View")
            select_visible_menu_item("Show Scene Cards")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Scene Cards", b"Scene A", b"Chapter One"), view_start, timeout=3.0):
                raise AssertionError("Scene Cards did not preserve the filtered hierarchy and matching scene")
            rendered = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "Chapter Two" in rendered or "Scene B" in rendered:
                raise AssertionError("Scene Cards did not share the Outline query projection: " + repr(rendered))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after filtering the Outline")
            print("PTY Outline query filter passed: a saved metadata query retained the matching scene and ancestors only.")
            return

        if project_save_indicator:
            show_outline_tree_presentation()

            menu_start = open_outline_menu()
            select_visible_menu_item("New Chapter")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), menu_start, timeout=3.0):
                raise AssertionError("Outline > New Chapter did not open its author-facing title prompt")
            os.write(master, b"Working Chapter\r")
            if not wait_for_screen_fragments((b"Working Chapter", b"[UNSAVED]"), menu_start, timeout=3.0):
                raise AssertionError("new structural content was not visibly marked as unsaved")
            if not wait_for_screen_absence(b"Enter creates", timeout=3.0):
                raise AssertionError("the chapter title prompt did not close after confirmation; screen: " + repr(terminal_snapshot(output, screen_rows, screen_columns)))
            read_for(0.3)
            if "[SAVED]" in "\n".join(terminal_snapshot(output, screen_rows, screen_columns)):
                raise AssertionError("structural edits were shown as saved before Project Save")

            menu_start = open_outline_menu()
            select_visible_menu_item("New Scene")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"New scene", b"enter a title"), menu_start, timeout=3.0):
                raise AssertionError("Outline > New Scene did not open its author-facing title prompt; screen: " + repr(terminal_snapshot(output, screen_rows, screen_columns)))
            os.write(master, b"Opening\r")
            if not wait_for_screen_fragments((b"Opening",), menu_start, timeout=3.0):
                raise AssertionError("the new scene was not visible in the outline")
            os.write(master, b"\r")
            if not wait_for_workspace_title("Editor", timeout=3.0):
                raise AssertionError("the selected new scene did not open in the manuscript editor")
            os.write(master, b"The author can keep writing after autosave.")
            status_start = len(output)
            if not wait_for_screen_fragments((b"[AUTOSAVED]", b"[UNSAVED]"), status_start, timeout=10.0):
                raise AssertionError("autosave did not preserve the distinction between working text and the explicit project baseline")
            screen = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "[SAVED]" in screen:
                raise AssertionError("the project displayed [SAVED] while structural changes remained outside the explicit Save baseline")

            save_start = open_global_menu_category("File")
            select_visible_menu_item("Save Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"[SAVED]",), save_start, timeout=5.0):
                raise AssertionError("explicit File > Save Project did not mark the project baseline saved")
            screen = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "[UNSAVED]" in screen:
                raise AssertionError("the project remained marked unsaved after successful explicit Save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not quit cleanly after the status workflow")
            print("PTY save-state workflow passed: structural edits, autosaved prose, explicit Save and truthful status rendering.")
            return

        if save_scene_query_dialogue:
            show_outline_tree_presentation()

            def create_query(name, filter_row, chooser_title, value, custom_field_row=0, custom_value="uneasy anticipation", custom_enum_choice=None, additional_filter=None):
                value_bytes = value.encode("utf-8") if isinstance(value, str) else value
                start = open_global_menu_category("View")
                select_visible_menu_item("Save Scene Query…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"enter a name",), start, timeout=3.0):
                    raise AssertionError("the saved query name prompt did not open")
                os.write(master, name.encode("utf-8") + b"\r")
                chooser_start = len(output)
                if not wait_for_screen_fragments((b"Save Scene Query Filter",), chooser_start, timeout=3.0):
                    raise AssertionError("the saved query filter chooser did not open")
                for _ in range(filter_row):
                    os.write(master, b"\x1b[B")
                    read_for(0.22)
                os.write(master, b"\r")
                selection_start = len(output)
                if chooser_title == "Text contains":
                    if not wait_for_screen_fragments((b"Enter text to find in scenes",), selection_start, timeout=3.0):
                        raise AssertionError("the saved query text prompt did not open")
                    os.write(master, value_bytes + b"\r")
                elif chooser_title == "Custom Metadata":
                    if not wait_for_screen_fragments((b"Query by Custom Metadata", value_bytes), selection_start, timeout=3.0):
                        raise AssertionError("the custom metadata field chooser did not open with its field")
                    for _ in range(custom_field_row):
                        os.write(master, b"\x1b[B")
                        read_for(0.22)
                    selected_field = "› ".encode("utf-8") + value_bytes
                    if not wait_for_screen_fragments((selected_field,), selection_start, timeout=3.0):
                        raise AssertionError("the requested custom metadata field was not visibly selected")
                    os.write(master, b"\r")
                    if custom_enum_choice is not None:
                        choice_bytes = custom_enum_choice.encode("utf-8")
                        if not wait_for_screen_fragments((b"Query by Enum Choice", choice_bytes), selection_start, timeout=3.0):
                            raise AssertionError("the enum query choice selector did not open")
                        selected_choice = "› ".encode("utf-8") + choice_bytes
                        if not wait_for_screen_fragments((selected_choice,), selection_start, timeout=3.0):
                            raise AssertionError("the enum query choice was not visibly selected")
                        os.write(master, b"\r")
                    else:
                        if not wait_for_screen_fragments((value_bytes,), selection_start, timeout=3.0):
                            raise AssertionError("the custom metadata value prompt did not open")
                        os.write(master, custom_value.encode("utf-8") + b"\r")
                else:
                    title = ("Query by " + chooser_title).encode("utf-8")
                    if not wait_for_screen_fragments((title, value_bytes), selection_start, timeout=3.0):
                        raise AssertionError(f"the {chooser_title} chooser did not open with its entity")
                    os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Save Scene Query Conditions", b"Save query"), selection_start, timeout=3.0):
                    raise AssertionError("the query condition review did not open")
                if additional_filter is not None:
                    add_filter_start = len(output)
                    os.write(master, b"\x1b[A\r")  # Add another condition.
                    if not wait_for_screen_fragments((b"Save Scene Query Filter",), add_filter_start, timeout=3.0):
                        raise AssertionError("the additional query filter chooser did not open")
                    extra_row, extra_title, extra_value = additional_filter
                    for _ in range(extra_row):
                        os.write(master, b"\x1b[B")
                        read_for(0.22)
                    os.write(master, b"\r")
                    extra_start = len(output)
                    extra_title_bytes = ("Query by " + extra_title).encode("utf-8")
                    extra_value_bytes = extra_value.encode("utf-8") if isinstance(extra_value, str) else extra_value
                    if not wait_for_screen_fragments((extra_title_bytes, extra_value_bytes), extra_start, timeout=3.0):
                        raise AssertionError("the additional query filter did not open with the requested value")
                    os.write(master, b"\r")
                    if not wait_for_screen_fragments((b"Save Scene Query Conditions",), extra_start, timeout=3.0):
                        raise AssertionError("the combined query conditions were not shown")
                os.write(master, b"\r")  # Save query (selected by default).
                if not wait_for_screen_fragments((f"Saved scene query “{name}”".encode("utf-8"),), selection_start, timeout=3.0):
                    raise AssertionError(
                        f"the saved query {name!r} was not created; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )

            def apply_query_from_outline(name, sorted_index):
                show_outline_tree_presentation()
                start = open_outline_menu()
                select_visible_menu_item("Filter Outline by Saved Query…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Filter Outline", b"Show all outline items"), start, timeout=3.0):
                    raise AssertionError("the saved-query filter chooser did not open")
                for _ in range(sorted_index):
                    os.write(master, b"\x1b[B")
                    read_for(0.22)
                expected_choice = (
                    "› Show all outline items · clear filter".encode("utf-8")
                    if sorted_index == 0
                    else f"› [ ] {name}".encode("utf-8")
                )
                if not wait_for_screen_fragments((expected_choice,), start, timeout=3.0):
                    raise AssertionError(f"saved query {name!r} was not visibly selected before confirmation; screen: " + repr(terminal_snapshot(output, screen_rows, screen_columns)))
                os.write(master, b"\r")
                expected_count = 2 if name in ("Mara scenes", "Investigation scenes") else 1
                if not wait_for_screen_fragments((f"Outline filtered by ‘{name}’".encode("utf-8"), f"{expected_count} matching scenes".encode("utf-8"), b"Arrival"), start, timeout=3.0):
                    raise AssertionError(f"saved query {name!r} was not the query applied to the outline; screen: " + repr(terminal_snapshot(output, screen_rows, screen_columns)))
                rendered = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
                if "Finished" in rendered:
                    raise AssertionError(f"saved query {name!r} included the nonmatching scene")
                if name == "Mara scenes" and "Character only" not in rendered:
                    raise AssertionError("the character query omitted its character-only scene")
                if name == "Investigation scenes" and "Plot only" not in rendered:
                    raise AssertionError("the plotline query omitted its plot-only scene")

            view_start = open_global_menu_category("View")
            select_visible_menu_item("Save Scene Query…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Save Scene Query", b"enter a name"), view_start, timeout=3.0):
                raise AssertionError("Save Scene Query did not open its named author-facing prompt")
            os.write(master, b"Drafting scenes\r")
            if not wait_for_screen_fragments((b"Save Scene Query Filter", b"Manuscript status"), view_start, timeout=3.0):
                raise AssertionError("the saved query did not offer author-facing filter types")
            os.write(master, b"\r")  # Manuscript status.
            if not wait_for_screen_fragments((b"Status", b"First Draft"), view_start, timeout=3.0):
                raise AssertionError("the status chooser did not open after naming the query; screen: " + repr(terminal_snapshot(output, screen_rows, screen_columns)))
            for _ in range(20):
                if wait_for_screen_fragments(("▸ First Draft".encode("utf-8"),), view_start, timeout=0.05):
                    break
                os.write(master, b"\x1b[B")
                read_for(0.22)
            else:
                raise AssertionError("the status chooser did not offer First Draft; screen: " + repr(terminal_snapshot(output, screen_rows, screen_columns)))
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Save Scene Query Conditions",), view_start, timeout=3.0):
                raise AssertionError("the first status filter condition was not shown")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(("Saved scene query “Drafting scenes”".encode("utf-8"),), view_start, timeout=3.0):
                raise AssertionError("the status-based scene query was not saved")
            outline_start = open_outline_menu()
            select_visible_menu_item("Filter Outline by Saved Query…")
            os.write(master, b"\r\x1b[B\r")
            if not wait_for_screen_fragments((b"1 matching scenes", b"Arrival"), outline_start, timeout=3.0):
                raise AssertionError("the newly created query did not filter the production Outline")
            rendered = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "Finished" in rendered:
                raise AssertionError("the query included a scene whose status does not match")
            cards_start = open_global_menu_category("View")
            if not wait_for_screen_fragments((b"Show Scene Cards",), cards_start, timeout=2.0):
                raise AssertionError("View did not offer Scene Cards from the filtered Outline")
            select_visible_menu_item("Show Scene Cards")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Scene Cards", b"Arrival"), cards_start, timeout=3.0):
                raise AssertionError("Scene Cards did not retain the active saved-query filter")
            rendered_cards = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "Finished" in rendered_cards:
                raise AssertionError("Scene Cards included a nonmatching scene")

            # Create metadata and text filters from the same menu. Each is
            # selected against distinct persisted scenario data, then executed
            # through the Outline filter chooser.
            create_query("Mara scenes", 1, "Character Association", b"Mara Vale")
            apply_query_from_outline("Mara scenes", 2)
            create_query("Investigation scenes", 2, "Plotline", b"The Investigation")
            apply_query_from_outline("Investigation scenes", 2)
            create_query("Harbour scenes", 3, "Location", b"North Harbour")
            apply_query_from_outline("Harbour scenes", 2)
            create_query("Compass scenes", 4, "Text contains", b"glass compass")
            apply_query_from_outline("Compass scenes", 1)
            create_query("Uneasy scenes", 5, "Custom Metadata", b"Emotional tone", custom_value="uneasy anticipation")
            apply_query_from_outline("Uneasy scenes", 6)
            create_query("Revision scenes", 5, "Custom Metadata", b"Needs revision", custom_field_row=2, custom_value="yes")
            apply_query_from_outline("Revision scenes", 6)
            create_query("Mood scenes", 5, "Custom Metadata", b"Mood", custom_field_row=1, custom_enum_choice="Uneasy anticipation")
            apply_query_from_outline("Mood scenes", 6)
            create_query("Target scenes", 5, "Custom Metadata", b"Target count", custom_field_row=3, custom_value=">40")
            apply_query_from_outline("Target scenes", 8)
            create_query("Planning matches", 1, "Character Association", b"Mara Vale", additional_filter=(2, "Plotline", b"The Investigation"))
            apply_query_from_outline("Planning matches", 7)
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after creating a scene query")
            print("PTY scene-query dialogue passed: status, character, plotline, location, prose text, custom text, exact enum, Boolean, integer and numeric-comparison metadata queries were created and applied by exact saved-query identity.")
            return

        if outline_filter_restore:
            show_outline_tree_presentation()
            if not wait_for_screen_fragments((b"Chapter One", b"Scene A"), timeout=3.0):
                raise AssertionError("the saved Outline query filter did not survive project reopening")
            rendered = "\n".join(terminal_snapshot(output, screen_rows, screen_columns))
            if "Chapter Two" in rendered or "Scene B" in rendered:
                raise AssertionError("reopened Outline filter exposed nonmatching scenes: " + repr(rendered))
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after restoring the Outline filter")
            print("PTY Outline filter persistence passed: saved query projection restored without changing manuscript order.")
            return

        if empty_scene_associations:
            show_outline_tree_presentation()
            if not wait_for_screen_fragments((b"No outline items yet", b"Outline menu"), timeout=3.0):
                raise AssertionError(
                    "a brand-new fiction project did not show first-item guidance: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            chapter_start = open_outline_menu()
            select_visible_menu_item("New Chapter")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), chapter_start, timeout=3.0):
                raise AssertionError("the empty outline did not open the first chapter title prompt")
            os.write(master, b"Chapter One\r")
            if not wait_for_screen_fragments((b"Chapter One", b"0 scene(s)"), chapter_start, timeout=3.0):
                raise AssertionError("the first chapter was not rendered in the empty outline")
            os.write(master, b"\x1b[2~")  # Insert creates a scene in the selected chapter.
            if not wait_for_screen_fragments(
                (b"New scene at the selected outline location", b"enter a title"),
                chapter_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Insert did not open the first scene prompt in the new chapter; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"Arrival\r")
            if not wait_for_screen_fragments((b"Chapter One", b"Arrival"), chapter_start, timeout=3.0):
                raise AssertionError("the first scene was not rendered in the new chapter")
            if not wait_for_screen_fragments((b"Selected Outline Item", b"Scene: Arrival"), timeout=3.0):
                raise AssertionError("the newly created scene was not selected in Outline")

            def create_from_metadata_field(
                index, dialog_title, name, expected_focused_detail, create_row_distance=1
            ):
                menu_start = open_outline_menu()
                select_visible_menu_item("Edit Metadata…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Edit Metadata",), menu_start, timeout=3.0):
                    raise AssertionError("standard scene metadata chooser did not open")
                for _ in range(index):
                    os.write(master, b"\x1b[B")
                    read_for(0.22)
                os.write(master, b"\r")
                if not wait_for_screen_fragments((dialog_title.encode("utf-8"),), menu_start, timeout=3.0):
                    raise AssertionError(
                        f"association chooser {dialog_title!r} did not open; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
                # The selection starts at the empty/explanatory row; advance
                # through any entities created by earlier steps to the final
                # Create new… row.
                os.write(master, b"\x1b[B" * create_row_distance + b"\r")
                if not wait_for_screen_fragments((b"Create and associate",), menu_start, timeout=3.0):
                    raise AssertionError("association dialogue did not offer in-place entity creation")
                os.write(master, name.encode("utf-8") + b"\r")
                if not wait_for_screen_fragments((b"Created and associated", name.encode("utf-8")), menu_start, timeout=3.0):
                    raise AssertionError(f"new entity {name!r} was not associated with the selected scene")
                focused_detail = expected_focused_detail.encode("utf-8")
                if not wait_for_screen_fragments(
                    (b"Selected Outline Item", b"\xe2\x86\x93 choose", focused_detail),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        f"creating {name!r} did not return focus to its originating metadata field; "
                        "screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )

            create_from_metadata_field(5, "Choose POV Character", "Mara Vale", "› POV: Mara Vale")
            create_from_metadata_field(
                6, "Choose Start Location", "North Station", "› Locations: North Station → —"
            )
            create_from_metadata_field(
                7, "Choose End Location", "Old Harbour", "› Locations: North Station → Old Harbour", 2
            )
            create_from_metadata_field(8, "Edit Plotlines", "The Investigation", "› Plots: The Investigation")
            create_from_metadata_field(
                9, "Edit Characters", "Mara's Companion", "› Characters: Mara's Companion (major)"
            )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("empty-project association workflow did not exit cleanly")
            print("PTY empty-project outlining passed: created and immediately associated POV, participant, locations and plotline.")
            return

        if scene_planning_fields:
            show_outline_tree_presentation()
            os.write(master, b"\x1b[B\x1b[B")  # select the scene under the chapter
            if not wait_for_screen_fragments((b"Opening", b"Selected Outline Item", b"Scene: Arrival"), timeout=2.0):
                raise AssertionError(
                    "the scene planning/custom metadata was not visible; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            synopsis_start = len(output)
            os.write(master, b"\t")  # Focus the Selected Outline Item form.
            if not wait_for_screen_fragments((b"Selected Outline Item", b"Enter edits"), synopsis_start, timeout=2.0):
                raise AssertionError("Tab did not focus the selected outline item's fields")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Synopsis", b"Enter new paragraph", b"Ctrl+S saves"), synopsis_start, timeout=2.0):
                raise AssertionError("Enter did not open the multiline synopsis editor")
            # Model a desktop paste over SSH: Crossterm emits Event::Paste for
            # bracketed paste, preserving paragraph boundaries in the modal.
            os.write(
                master,
                b"\x1b[200~Arrival at the northern harbour.\nMara recognizes the signal.\x1b[201~",
            )
            os.write(master, b"\x13")  # Ctrl+S commits the synopsis without flattening paragraphs.
            if not wait_for_screen_fragments((b"Saved synopsis", b"Arrival at the northern harbour.", b"Mara recognizes the signal."), synopsis_start, timeout=3.0):
                raise AssertionError("multiline synopsis was not saved and reflected in the selected-item panel")
            # Goal and Outcome have distinct prompt modes; they must not be
            # mistaken for the old Buffer close confirmations.
            os.write(master, b"\x1b[B\x1b[B\r")  # Goal.
            if not wait_for_screen_fragments((b"Edit goal",), synopsis_start, timeout=2.0):
                raise AssertionError("Goal field did not open its editor")
            os.write(master, b"Mara must decode the signal.\r")
            if not wait_for_screen_fragments((b"Scene goal saved",), synopsis_start, timeout=3.0):
                raise AssertionError("Goal was not saved from its field editor")
            os.write(master, b"\x1b[B\r")  # Outcome.
            if not wait_for_screen_fragments((b"Edit outcome",), synopsis_start, timeout=2.0):
                raise AssertionError("Outcome field did not open its editor")
            os.write(master, b"She finds the missing chart.\r")
            if not wait_for_screen_fragments((b"Scene outcome saved",), synopsis_start, timeout=3.0):
                raise AssertionError("Outcome was not saved from its field editor")
            for _ in range(4):
                os.write(master, b"\x1b[B")  # Move from Synopsis to Custom metadata.
                read_for(0.12)
            if not wait_for_screen_fragments((b"Emotional beat", b"Keep the reunion joyful"), synopsis_start, timeout=2.0):
                raise AssertionError(
                    "the selected-item panel did not scroll to its custom metadata field; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\t")  # Return to the outline tree before menu-based metadata editing.
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Edit Metadata", b"Add Custom Field"), menu_start, timeout=3.0):
                raise AssertionError(
                    "Edit Metadata did not expose custom field creation; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            # Exercise the ordinary metadata list as well as the detail panel:
            # Goal and Outcome must not collide with global buffer commands.
            os.write(master, b"\x1b[B\x1b[B\r")  # Goal.
            if not wait_for_screen_fragments((b"Edit goal",), menu_start, timeout=2.0):
                raise AssertionError("Edit Metadata > Goal did not open its editor")
            os.write(master, b"The reunion must be earned.\r")
            if not wait_for_screen_fragments((b"Scene goal saved",), menu_start, timeout=3.0):
                raise AssertionError("Edit Metadata > Goal did not save")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Edit Metadata",), menu_start, timeout=3.0):
                raise AssertionError("Edit Metadata could not be reopened for Outcome")
            for _ in range(3):
                os.write(master, b"\x1b[B")  # Outcome is the fourth field.
                read_for(0.12)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Edit outcome",), menu_start, timeout=2.0):
                raise AssertionError("Edit Metadata > Outcome did not open its editor")
            os.write(master, b"The reunion changes their plans.\r")
            if not wait_for_screen_fragments((b"Scene outcome saved",), menu_start, timeout=3.0):
                raise AssertionError("Edit Metadata > Outcome did not save")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Edit Metadata",), menu_start, timeout=3.0):
                raise AssertionError("Edit Metadata did not reopen after editing core fields")
            for _ in range(8):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Edit Plotlines", b"Main plot", b"Mara's subplot"), menu_start, timeout=3.0):
                raise AssertionError("scene metadata did not expose the author-facing plotline associations")
            os.write(master, b" ")
            os.write(master, b"\x1b[B ")
            read_for(0.2)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Saved 2 plotline associations",), menu_start, timeout=3.0):
                raise AssertionError("plotline association changes were not saved")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            for _ in range(9):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Edit Characters", b"Mara", b"Mira"), menu_start, timeout=3.0):
                raise AssertionError("scene metadata did not expose character participation editing")
            os.write(master, b" ")
            os.write(master, b"\x1b[Brr")
            read_for(0.2)
            if not wait_for_screen_fragments((b"[Major] Mara", b"[Minor] Mira"), menu_start, timeout=3.0):
                raise AssertionError("scene character roles were not visible while editing")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Saved character participation for 1 scene", b"2 associations"), menu_start, timeout=3.0):
                raise AssertionError("character participation roles were not saved")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            for _ in range(11):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            for _ in range(3):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Rename custom field",), menu_start, timeout=3.0):
                raise AssertionError("custom field actions did not expose safe renaming")
            os.write(master, b"\x7f" * len("Emotional beat"))
            os.write(master, b"Reunion beat\r")
            if not wait_for_screen_fragments((b"Renamed custom field", b"Reunion beat"), menu_start, timeout=3.0):
                raise AssertionError("custom field rename did not complete")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            for _ in range(12):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Choose Custom Metadata Type",), menu_start, timeout=3.0):
                raise AssertionError("custom field type chooser did not open")
            os.write(master, b"\r")  # Text.
            if not wait_for_screen_fragments((b"Name the new optional custom field",), menu_start, timeout=3.0):
                raise AssertionError("custom field name prompt did not open")
            os.write(master, b"Author Mood\r")
            if not wait_for_screen_fragments((b"Added optional text field", b"Author Mood"), menu_start, timeout=3.0):
                raise AssertionError("custom field creation did not complete")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            for _ in range(13):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Choose Custom Metadata Type",), menu_start, timeout=3.0):
                raise AssertionError("custom field type chooser did not reopen")
            for _ in range(6):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")  # Choice.
            os.write(master, b"Narrative Beat\r")
            if not wait_for_screen_fragments((b"Enter the choice values separated by semicolons",), menu_start, timeout=3.0):
                raise AssertionError("choice values prompt did not open")
            os.write(master, b"Setup;Resolution\r")
            if not wait_for_screen_fragments((b"Added optional choice field", b"Narrative Beat"), menu_start, timeout=3.0):
                raise AssertionError("choice metadata field was not created")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            for _ in range(10):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Edit Custom Metadata Value", b"Edit choices"), menu_start, timeout=3.0):
                raise AssertionError("choice field actions did not expose choice editing")
            os.write(master, b"\x1b[B\x1b[B\r")
            if not wait_for_screen_fragments((b"Edit choices for A Choice",), menu_start, timeout=3.0):
                raise AssertionError("choice editing prompt did not open")
            os.write(master, b"\x7f" * len("Setup; Resolution") + b"Resolution;Revision\r")
            if not wait_for_screen_fragments((b"Choice values were not updated",), menu_start, timeout=3.0):
                raise AssertionError(
                    "choice edit rejection was not visible: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x7f" * len("Resolution;Revision") + b"Setup;Resolution;Revision\r")
            if not wait_for_screen_fragments((b"Updated choices for A Choice",), menu_start, timeout=3.0):
                raise AssertionError("choice editing did not save the compatible option list")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            for _ in range(10):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            for _ in range(4):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Field requirement was not changed",), menu_start, timeout=3.0):
                raise AssertionError(
                    "requiring a field without a default was not rejected; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            for _ in range(5):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Set default for A Choice",), menu_start, timeout=3.0):
                raise AssertionError("the custom field default prompt did not open")
            os.write(master, b"Draft\x1b")
            if not wait_for_screen_fragments((b"Default editing cancelled",), menu_start, timeout=3.0):
                raise AssertionError("cancelling the custom default editor was not reported")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            for _ in range(10):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            for _ in range(5):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Set default for A Choice",), menu_start, timeout=3.0):
                raise AssertionError("the custom field default prompt did not reopen")
            os.write(master, b"Resolution\r")
            if not wait_for_screen_fragments((b"Updated default for A Choice",), menu_start, timeout=3.0):
                raise AssertionError("the custom field default was not saved")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            for _ in range(10):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            for _ in range(4):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"A Choice now requires a value",), menu_start, timeout=3.0):
                raise AssertionError("the author-facing required-field action did not save")
            for cancel in (True, False):
                menu_start = open_outline_menu()
                select_visible_menu_item("Edit Metadata…")
                os.write(master, b"\r")
                for _ in range(10):
                    os.write(master, b"\x1b[B")
                    read_for(0.22)
                os.write(master, b"\r")
                os.write(master, b"\x1b[A\r")  # Last action: Delete field.
                if not wait_for_screen_fragments((b"Delete Custom Field?", b"recoverable"), menu_start, timeout=3.0):
                    raise AssertionError("recoverable field deletion did not offer confirmation")
                if cancel:
                    os.write(master, b"\x1b")
                    if not wait_for_screen_fragments((b"Custom metadata unchanged",), menu_start, timeout=3.0):
                        raise AssertionError("cancelling field deletion was not reported")
                else:
                    os.write(master, b"\x1b[B\r")
                    if not wait_for_screen_fragments((b"Custom field deleted",), menu_start, timeout=3.0):
                        raise AssertionError("field deletion did not complete")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r\x1b[A\r")  # Last item: Restore Deleted Custom Field.
            if not wait_for_screen_fragments((b"Restore Deleted Custom Field", b"A Choice"), menu_start, timeout=3.0):
                raise AssertionError("deleted field was not available for restoration")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Restored custom field A Choice",), menu_start, timeout=3.0):
                raise AssertionError("field restoration did not complete")
            os.write(master, b"\x1b[A")  # Select the parent chapter in the same hierarchy.
            if not wait_for_screen_fragments((b"Opening", b"Chapter: Opening"), timeout=3.0):
                raise AssertionError("the chapter synopsis form did not follow the selected parent item")
            os.write(master, b"\t\r")  # Focus the chapter's synopsis field.
            if not wait_for_screen_fragments((b"Synopsis", b"Ctrl+S saves"), timeout=3.0):
                raise AssertionError("chapter synopsis did not open in the multiline editor")
            os.write(master, b"A signal draws the keeper outside.\rThe old promise comes due.")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments(
                (b"Saved synopsis", b"A signal draws the keeper outside.", b"The old promise comes due."),
                timeout=3.0,
            ):
                raise AssertionError("multiline chapter synopsis was not saved in the Outline")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after displaying scene metadata")
            print("PTY scene custom metadata passed: typed planning values appeared in the production outline without exposing identifiers.")
            return

        if scene_card_pov:
            menu_start = open_global_menu_category("View")
            select_visible_menu_item("Follow Scene Card")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"POV: Mara Vale", b"Status: Not Started"), menu_start, timeout=4.0):
                raise AssertionError("scene-card reference did not display author-facing POV and status values: " + repr(terminal_snapshot(output, 24, 80)))
            if os.environ["WIDE_PTY_SCENE_ID"].encode("ascii") in b"".join(output.split()):
                raise AssertionError("scene-card reference exposed an internal scene UUID")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after scene-card inspection")
            print("PTY scene card passed: configured status and character name are visible, with no POV UUID.")
            return

        if scene_status_picker:
            show_outline_tree_presentation()
            os.write(master, b"\x1b[B\x1b[B")  # select the scene under the chapter
            if not wait_for_screen_fragments((b"Opening",), timeout=2.0):
                raise AssertionError("the test scene was not visible in the manuscript outline")
            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Set Status…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Status", b"Not Started", b"First Draft"), menu_start, timeout=3.0):
                raise AssertionError("Set Scene Status did not open the author-facing status chooser")
            os.write(master, b"\x1b[B" * 3 + b"\r")
            if not wait_for_screen_fragments((b"status set to First Draft",), menu_start, timeout=3.0):
                raise AssertionError("the status chooser did not apply the selected manuscript status")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after status selection")
            print("PTY manuscript status passed: selected a valid status through the Edit menu and persisted it.")
            return

        if bulk_scene_status:
            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Opening" in row, "down", attempts=8
            ):
                raise AssertionError("could not select the first scene for bulk status")
            os.write(master, b"\x00")  # Ctrl+Space selects Opening.
            if not wait_for_pane_fragments(1, ("[x] Opening",), timeout=2.0):
                raise AssertionError("Ctrl+Space did not select the first scene")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Arrival" in row, "down", attempts=8
            ):
                raise AssertionError("could not select the second scene for bulk status")
            os.write(master, b"\x00")  # Ctrl+Space selects Arrival.
            if not wait_for_screen_fragments((b"2 selected scene(s)",), timeout=2.0):
                raise AssertionError(
                    "the outliner did not retain both selected scene identities: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Set Status…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Status", b"2 selected scenes", b"Not Started"), menu_start, timeout=3.0):
                raise AssertionError("bulk Set Status did not identify the selected scenes")
            os.write(master, b"\x1b[B" * 3 + b"\r")
            if not wait_for_screen_fragments((b"2 selected scenes status set to First Draft",), menu_start, timeout=3.0):
                raise AssertionError("the selected-scene status change did not complete")
            os.write(master, b" ")  # Space toggles inclusion for the pane selection.
            if not wait_for_screen_fragments((b"Excluded 2 selected scenes", b"Opening", b"Arrival"), timeout=3.0):
                raise AssertionError("bulk Include/Exclude did not act on the selected scenes")
            if not wait_for_screen_fragments((b"Opening \xc3\x97 [excluded]", b"Arrival \xc3\x97 [excluded]"), timeout=3.0):
                raise AssertionError("the outline did not show both scenes as excluded")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after bulk status assignment")
            print("PTY bulk outline status passed: two selected scenes changed through the shared status chooser and persisted on reopen.")
            return

        if bulk_scene_planned_words:
            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Opening" in row, "down", attempts=8
            ):
                raise AssertionError("could not select the first scene for bulk planned words")
            os.write(master, b"\x00")
            if not wait_for_pane_fragments(1, ("[x] Opening",), timeout=2.0):
                raise AssertionError("Ctrl+Space did not select Opening")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Arrival" in row, "down", attempts=8
            ):
                raise AssertionError("could not select the second scene for bulk planned words")
            os.write(master, b"\x00")
            if not wait_for_screen_fragments((b"2 selected scene(s)",), timeout=2.0):
                raise AssertionError("the outliner did not keep both scene selections")
            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Set Planned Words…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Planned words for 2 selected scenes", b"Q _"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "bulk planned-word editor did not identify the selection: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"750\r")
            if not wait_for_screen_fragments(
                (b"Set planned words to 750 for 2 selected scenes",),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("bulk planned-word edit did not complete")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after bulk planned-word edit")
            print("PTY bulk planned-word workflow passed: selected scenes were updated through the Outline menu and saved.")
            return

        if bulk_scene_pov:
            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Opening" in row, "down", attempts=8
            ):
                raise AssertionError("could not select Opening for bulk POV")
            os.write(master, b"\x00")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Arrival" in row, "down", attempts=8
            ):
                raise AssertionError("could not select Arrival for bulk POV")
            os.write(master, b"\x00")
            if not wait_for_screen_fragments((b"2 selected scene(s)",), timeout=2.0):
                raise AssertionError("the outliner did not retain two selected scenes for POV")
            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Set POV Character…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Set POV Character", b"No POV character", b"Mara Vale"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("bulk POV character chooser did not render its choices")
            os.write(master, b"\x1b[B\r")
            if not wait_for_screen_fragments(
                (b"Updated POV for 2 selected scenes",), menu_start, timeout=3.0
            ):
                raise AssertionError("bulk POV assignment did not complete")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after bulk POV assignment")
            print("PTY bulk POV workflow passed: selected scenes shared the chosen character and were saved.")
            return

        if bulk_scene_locations:
            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Opening" in row, "down", attempts=8
            ):
                raise AssertionError("could not select Opening for bulk locations")
            os.write(master, b"\x00")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Arrival" in row, "down", attempts=8
            ):
                raise AssertionError("could not select Arrival for bulk locations")
            os.write(master, b"\x00")
            if not wait_for_screen_fragments((b"2 selected scene(s)",), timeout=2.0):
                raise AssertionError("the outliner did not retain two location targets")
            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Set Start Location…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Set Start Location", b"No start location", b"Harbour"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("start-location chooser did not show the project locations")
            os.write(master, b"\x1b[B\r")
            if not wait_for_screen_fragments(
                (b"Updated start location for 2 selected scenes",), menu_start, timeout=3.0
            ):
                raise AssertionError("bulk start location was not applied")

            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Set End Location…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Set End Location", b"No end location", b"Harbour"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("end-location chooser did not show the project locations")
            os.write(master, b"\x1b[B\r")
            if not wait_for_screen_fragments(
                (b"Updated end location for 2 selected scenes",), menu_start, timeout=3.0
            ):
                raise AssertionError("bulk end location was not applied")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after bulk location assignment")
            print("PTY bulk location workflow passed: start/end locations were assigned from Outline and saved.")
            return

        if inline_plotline_pending:
            set_size(master, 50, 160)
            screen_rows, screen_columns = 50, 160
            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Opening" in row, "down", attempts=8
            ):
                raise AssertionError("could not select Opening for plotline editing")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Edit Metadata", b"Synopsis"), menu_start, timeout=3.0):
                raise AssertionError("standard metadata field chooser did not open")
            os.write(master, b"\x1b[B" * 8 + b"\r")
            if not wait_for_screen_fragments((b"Edit Plotlines", b"Main Plot", b"Subplot"), menu_start, timeout=3.0):
                raise AssertionError("plotline editor did not show existing plotlines")
            os.write(master, b" \x1b[B\x1b[B\r")  # Retain Main Plot and create a new one.
            if not wait_for_screen_fragments((b"Create and associate",), menu_start, timeout=3.0):
                raise AssertionError("nested plotline creation prompt did not open")
            os.write(master, b"New Plot\r")
            if not wait_for_screen_fragments(
                (b"Edit Plotlines", b"[x] Main Plot", b"[ ] Subplot", b"[x] New Plot"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "nested creation lost pending plotline choices; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Saved 2 plotline associations for 1 scene",), menu_start, timeout=3.0
            ):
                raise AssertionError("restored plotline editor did not save pending choices")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after inline plotline editing")
            print("PTY inline plotline workflow passed: nested creation retained existing pending memberships and saved the new association.")
            return

        if inline_character_pending:
            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Opening" in row, "down", attempts=8
            ):
                raise AssertionError("could not select Opening for inline character editing")

            def open_character_editor():
                menu_start = open_named_menu("Outline")
                select_visible_menu_item("Set Character Participation…")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Edit Characters", b"John Good", b"Sue Vale"), menu_start, timeout=3.0):
                    raise AssertionError("scene character editor did not show the project's characters")
                return menu_start

            menu_start = open_character_editor()
            os.write(master, b" ")  # Pending John Good = Major.
            read_for(0.2)
            os.write(master, b"\x1b[B r")  # Pending Sue Vale = Minor.
            read_for(0.2)
            os.write(master, b"\x1b[B\r")  # Create a character without saving pending edits.
            if not wait_for_screen_fragments((b"Create and associate",), menu_start, timeout=3.0):
                raise AssertionError("nested character creation prompt did not open")
            os.write(master, b"Cancel Case Sidekick\r")
            if not wait_for_screen_fragments(
                (b"Edit Characters", b"[Major] John Good", b"[Minor] Sue Vale", b"[Major] Cancel Case Sidekick"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "return from nested creation did not retain pending roles and the newly associated character; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x1b")  # Cancel only the still-pending edits.
            if not wait_for_screen_fragments(
                (b"Pending character edits cancelled", b"Cancel Case Sidekick (major)"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "cancelling pending assignments did not report inline-creation semantics; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )

            menu_start = open_character_editor()
            if not wait_for_screen_fragments(
                (b"[Unassigned] John Good", b"[Unassigned] Sue Vale", b"[Major] Cancel Case Sidekick"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("cancellation did not discard pending roles while retaining the created character")

            # The picker is alphabetically ordered after reopening: the
            # immediately-associated sidekick precedes John and Sue.
            os.write(master, b"\x1b[B ")  # John = Major.
            read_for(0.2)
            os.write(master, b"\x1b[B r")  # Sue = Major, then Minor.
            read_for(0.2)
            os.write(master, b"\x1b[A\x1b[A ")  # Remove the first-row sidekick.
            read_for(0.2)
            os.write(master, b"\x1b[B\x1b[B\x1b[B\r")  # Create new character.
            if not wait_for_screen_fragments((b"Create and associate",), menu_start, timeout=3.0):
                raise AssertionError(
                    "second nested character creation prompt did not open; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"Tess Vale\r")
            if not wait_for_screen_fragments(
                (b"Edit Characters", b"[Major] John Good", b"[Minor] Sue Vale", b"[Unassigned] Cancel Case Sidekick", b"[Major] Tess Vale"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "nested creation lost pending additions, removals or roles; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            # The participation picker must spell out POV consistently with
            # the inspector. Cycle John through every role and back to Major
            # so this presentation check does not alter the saved workflow.
            os.write(master, b"\x1b[A\x1b[A")  # Select John Good.
            read_for(0.2)
            for role_label in (b"[Minor] John Good", b"[Off-camera] John Good", b"[Mentioned] John Good", b"[POV] John Good", b"[Major] John Good"):
                os.write(master, b"r")
                if not wait_for_screen_fragments((role_label,), menu_start, timeout=3.0):
                    raise AssertionError(
                        f"character role did not display {role_label.decode()}; screen: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
            if b"[P] John Good" in terminal_snapshot(output, screen_rows, screen_columns):
                raise AssertionError("POV participation was abbreviated ambiguously as [P]")
            os.write(master, b"\r")  # Save the pending assignments.
            if not wait_for_screen_fragments(
                (b"Saved character participation for 1 scene",), menu_start, timeout=3.0
            ):
                raise AssertionError("the restored character editor did not save the pending assignments")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after inline character editing")
            print("PTY inline character workflow passed: nested creation preserved pending additions, removals and roles; cancel/save semantics persisted.")
            return

        if bulk_scene_characters or bulk_scene_character_create:
            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Opening" in row, "down", attempts=8
            ):
                raise AssertionError("could not select Opening for character participation")
            os.write(master, b"\x00")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Arrival" in row, "down", attempts=8
            ):
                raise AssertionError("could not select Arrival for character participation")
            os.write(master, b"\x00")
            if not wait_for_screen_fragments((b"2 selected scene(s)",), timeout=2.0):
                raise AssertionError("the outliner did not retain both selected scenes")
            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Set Character Participation…")
            os.write(master, b"\r")
            expected_picker = (
                (b"Edit Characters", b"No characters are defined")
                if bulk_scene_character_create
                else (b"Edit Characters", b"[~] Mara Vale", b"mixed roles")
            )
            if not wait_for_screen_fragments(expected_picker, menu_start, timeout=3.0):
                raise AssertionError(
                    "bulk character editor did not render the expected selected-scene state: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if bulk_scene_character_create:
                os.write(master, b"\x1b[B\r")  # Create new character.
                if not wait_for_screen_fragments((b"Create and associate",), menu_start, timeout=2.0):
                    raise AssertionError("Create new character did not open the inline name prompt")
                os.write(master, b"Tess Vale\r")
                if not wait_for_screen_fragments((b"Created and associated", b"2 selected scenes"), menu_start, timeout=3.0):
                    raise AssertionError("the new character was not associated with all selected scenes")
            else:
                os.write(master, b"r\r")  # Normalize mixed state to Major and save.
                if not wait_for_screen_fragments((b"Saved character participation for 2 scenes",), menu_start, timeout=3.0):
                    raise AssertionError("bulk character participation was not saved")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after bulk character assignment")
            print("PTY bulk character workflow passed: mixed participation was normalized across selected scenes and saved.")
            return

        if bulk_scene_synopsis:
            show_outline_tree_presentation()
            for title in ("Opening", "Arrival"):
                if not move_outline_selection_until_in_pane(
                    1, lambda row, title=title: title in row, "down", attempts=8
                ):
                    raise AssertionError(f"could not select {title} for bulk synopsis editing")
                os.write(master, b"\x00")
            if not wait_for_screen_fragments((b"2 selected scene(s)",), timeout=2.0):
                raise AssertionError("the outliner did not retain both synopsis targets")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Edit Metadata", b"Synopsis"), menu_start, timeout=3.0):
                raise AssertionError(
                    "scene metadata editor did not open for the selected scenes: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")  # Synopsis is the first standard field.
            if not wait_for_screen_fragments((b"Synopsis for 2 selected scenes",), menu_start, timeout=2.0):
                raise AssertionError("multiline synopsis editor did not identify the selected scene set")
            os.write(
                master,
                b"\x1b[200~The signal is found.\n\nMara follows it.\x1b[201~",
            )
            os.write(master, b"\x13")
            if not wait_for_screen_fragments(
                (b"Saved synopsis for 2 selected scenes", b"The signal is found.", b"Mara follows it."),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("multiline synopsis was not saved to the selected scenes")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after bulk synopsis editing")
            print("PTY bulk synopsis workflow passed: multiline synopsis applied and saved for the selected scenes.")
            return

        if bulk_scene_planning_text:
            show_outline_tree_presentation()
            for title in ("Opening", "Arrival"):
                if not move_outline_selection_until_in_pane(
                    1, lambda row, title=title: title in row, "down", attempts=8
                ):
                    raise AssertionError(f"could not select {title} for planning text")
                os.write(master, b"\x00")
            if not wait_for_screen_fragments((b"2 selected scene(s)",), timeout=2.0):
                raise AssertionError("the outliner did not retain both planning-text targets")
            for field, index, value in (
                ("Purpose", 1, "Reveal the coded message"),
                ("Goal", 2, "Decode the signal"),
                ("Outcome", 3, "Mara finds the chart"),
            ):
                menu_start = open_outline_menu()
                select_visible_menu_item("Edit Metadata…")
                os.write(master, b"\r" + b"\x1b[B" * index + b"\r")
                if not wait_for_screen_fragments((f"Edit {field.lower()}".encode(),), menu_start, timeout=2.0):
                    raise AssertionError(f"the {field} editor did not open for selected scenes")
                os.write(master, value.encode("utf-8") + b"\r")
                if not wait_for_screen_fragments(
                    (f"Saved {field.lower()} for 2 selected scenes".encode(),),
                    menu_start,
                    timeout=3.0,
                ):
                    raise AssertionError(f"the {field} was not saved across the selected scenes")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r" + b"\x1b[B" * 10 + b"\r")  # First custom field.
            if not wait_for_screen_fragments((b"Edit Custom Metadata Value", b"Research note"), menu_start, timeout=3.0):
                raise AssertionError("custom metadata actions did not open for the selected scene set")
            os.write(master, b"\r")  # Edit value.
            if not wait_for_screen_fragments((b"Custom metadata", b"Enter new paragraph", b"Ctrl+S save"), menu_start, timeout=2.0):
                raise AssertionError("multiline long-text metadata editor did not open")
            os.write(master, b"\x1b[200~A source to verify.\nSecond paragraph.\x1b[201~\x13")
            if not wait_for_screen_fragments((b"Research note saved for 2 selected scenes",), menu_start, timeout=3.0):
                raise AssertionError("typed custom metadata was not applied to the selected scenes")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after bulk planning-text edits")
            print("PTY bulk planning metadata passed: Purpose, Goal, Outcome and a typed custom field were saved from the Outline.")
            return

        if bulk_scene_custom_clear:
            show_outline_tree_presentation()
            for title in ("Opening", "Arrival"):
                if not move_outline_selection_until_in_pane(
                    1, lambda row, title=title: title in row, "down", attempts=8
                ):
                    raise AssertionError(f"could not select {title} for custom metadata clearing")
                os.write(master, b"\x00")
            if not wait_for_screen_fragments((b"2 selected scene(s)",), timeout=2.0):
                raise AssertionError("the outliner did not retain both custom metadata targets")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r" + b"\x1b[B" * 10 + b"\r")
            if not wait_for_screen_fragments((b"Edit Custom Metadata Value", b"Research note"), menu_start, timeout=3.0):
                raise AssertionError("the selected custom field action menu did not open")
            os.write(master, b"\x1b[B" * 2 + b"\r")  # Clear value.
            if not wait_for_screen_fragments((b"Research note value cleared for 2 selected scenes",), menu_start, timeout=3.0):
                raise AssertionError("custom metadata clear did not apply to the selected scenes")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after bulk custom-field clearing")
            print("PTY bulk custom metadata clear passed: selected values were cleared through the Outline and saved.")
            return

        if bulk_scene_plotlines or bulk_scene_plotline_create:
            show_outline_tree_presentation()
            for title in ("Opening", "Arrival"):
                if not move_outline_selection_until_in_pane(
                    1, lambda row, title=title: title in row, "down", attempts=8
                ):
                    raise AssertionError(f"could not select {title} for plotline editing")
                os.write(master, b"\x00")
            if not wait_for_screen_fragments((b"2 selected scene(s)",), timeout=2.0):
                raise AssertionError("the outliner did not retain both plotline targets")
            menu_start = open_outline_menu()
            select_visible_menu_item("Edit Metadata…")
            os.write(master, b"\r" + b"\x1b[B" * 8 + b"\r")
            expected_plotline_state = (
                (b"Edit Plotlines", b"No plotlines are defined")
                if bulk_scene_plotline_create
                else (b"Edit Plotlines", b"[~] Main Plot", b"mixed")
            )
            if not wait_for_screen_fragments(expected_plotline_state, menu_start, timeout=3.0):
                raise AssertionError(
                    "plotline chooser did not display the expected selected-scene membership: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            if bulk_scene_plotline_create:
                os.write(master, b"\x1b[B\r")  # Create new plotline.
                if not wait_for_screen_fragments((b"Create and associate",), menu_start, timeout=2.0):
                    raise AssertionError("Create new plotline did not open the inline name prompt")
                os.write(master, b"Main Plot\r")
                if not wait_for_screen_fragments(
                    (b"Created and associated", b"2 selected scenes"), menu_start, timeout=3.0
                ):
                    raise AssertionError("new plotline was not associated with all selected scenes")
            else:
                os.write(master, b" \r")  # Include the plotline in all selected scenes.
                if not wait_for_screen_fragments(
                    (b"Saved 1 plotline association for 2 scenes",), menu_start, timeout=3.0
                ):
                    raise AssertionError(
                        "the shared plotline membership was not saved: "
                        + repr(terminal_snapshot(output, screen_rows, screen_columns))
                    )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after bulk plotline editing")
            print("PTY bulk plotline workflow passed: selected scenes received shared membership.")
            return

        if manuscript_status_settings:
            show_outline_tree_presentation()
            os.write(master, b"\x1b[B\x1b[B")  # select the scene under the chapter
            if not wait_for_screen_fragments((b"Arrival",), timeout=2.0):
                raise AssertionError("the scene for custom status assignment was not visible")
            menu_start = open_named_menu("Tools")
            select_visible_menu_item("Manuscript Statuses…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Manuscript Status Choices", b"[x] Not Started", b"R rename"),
                menu_start,
                timeout=3.0,
            ):
                raise AssertionError("Tools > Manuscript Statuses did not show project status choices")
            os.write(master, b"r" + b"\x7f" * len("Not Started") + b"Planning")
            if not wait_for_screen_fragments((b"[x] Planning",), menu_start, timeout=2.0):
                raise AssertionError("status label could not be edited in the configuration dialogue")
            os.write(master, b"\r")  # finish label edit
            os.write(master, b" ")  # disable the selected status for future assignments
            os.write(master, b"aThird Draft\r")
            if not wait_for_screen_fragments((b"[x] Third Draft",), menu_start, timeout=2.0):
                raise AssertionError("a project-local manuscript status could not be added")
            os.write(master, b"\r")  # save project-local status choices
            if not wait_for_screen_fragments((b"status choices saved to this project",), menu_start, timeout=3.0):
                raise AssertionError("status configuration did not report a successful project save")
            outline_start = open_outline_menu()
            select_visible_menu_item("Set Status…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(("Status · Arrival".encode(), b"Third Draft"), outline_start, timeout=3.0):
                raise AssertionError(
                    "the scene status chooser did not show the custom project status; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            for _ in range(7):
                os.write(master, b"\x1b[B")
                read_for(0.22)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"status set to Third Draft", b"Third Draft"), outline_start, timeout=3.0):
                raise AssertionError("the author could not assign the custom status from the scene picker")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("the application did not exit cleanly after status configuration")
            print("PTY manuscript status configuration passed: renamed, disabled, added and saved project statuses.")
            return

        if outline_insert_shortcuts:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
                read_for(0.3)
            show_scene_cards_presentation()

            read_for(0.22)
            os.write(master, b"\x1b[2;3~")  # Alt+Insert: New Chapter
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), timeout=5.0):
                raise AssertionError(
                    "Alt+Insert was not dispatched from Scene Cards; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"Chapter Alpha\r")
            if not wait_for_screen_fragments((b"Chapter Alpha",), timeout=3.0):
                raise AssertionError("Alt+Insert did not create Chapter Alpha")

            # xterm modifier 4 is Alt+Shift; plus notation means modifiers
            # are held together, with no literal plus byte in the sequence.
            os.write(master, b"\x1b[2;4~")
            if not wait_for_screen_fragments((b"New section", b"Enter creates"), timeout=3.0):
                raise AssertionError("Alt+Shift+Insert was not dispatched from Scene Cards")
            os.write(master, b"Part One\r")
            if not wait_for_screen_fragments((b"Part One", b"Outline"), timeout=3.0):
                raise AssertionError("Alt+Shift+Insert did not create Part One")

            # Exercise the same bindings in the hierarchical Outline of this
            # initially empty fiction project. Menus are used only to choose
            # the view; all three structural operations use real key input.
            show_outline_tree_presentation()
            os.write(master, b"\x1b[2~")  # Insert: scene.
            if not wait_for_screen_fragments((b"enter a title",), timeout=3.0):
                raise AssertionError("Insert did not open scene creation in Outline")
            os.write(master, b"Opening Scene\r")
            if not wait_for_screen_fragments((b"Opening Scene",), timeout=3.0):
                raise AssertionError("Insert did not create a scene from Outline")
            os.write(master, b"\x1b[2;3~")  # Alt+Insert: chapter.
            if not wait_for_screen_fragments((b"New chapter",), timeout=3.0):
                raise AssertionError("Alt+Insert did not open chapter creation in Outline")
            os.write(master, b"Outline Chapter\r")
            if not wait_for_screen_fragments((b"Outline Chapter",), timeout=3.0):
                raise AssertionError("Alt+Insert did not create a chapter in Outline")
            os.write(master, b"\x1b[2;4~")  # Alt+Shift+Insert: section.
            if not wait_for_screen_fragments((b"New section",), timeout=3.0):
                raise AssertionError("Alt+Shift+Insert did not open section creation in Outline")
            os.write(master, b"Outline Section\r")
            if not wait_for_screen_fragments((b"Outline Section",), timeout=3.0):
                raise AssertionError("Alt+Shift+Insert did not create a section in Outline")

            # A Scene inserted while a Section is selected belongs to that
            # Section. This drives the author's actual keyboard path, not a
            # direct storage helper.
            os.write(master, b"\x1b[2~")  # Insert: scene.
            if not wait_for_screen_fragments((b"enter a title",), timeout=3.0):
                raise AssertionError("Insert did not open scene creation under the selected Section")
            os.write(master, b"Section Scene\r")
            if not wait_for_screen_fragments((b"Section Scene",), timeout=3.0):
                raise AssertionError("scene creation under the selected Section did not render")

            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after outline insertion shortcuts")
            print("PTY outline shortcuts passed: chapter/section creation and a scene nested under the selected section.")
            return

        if structural_synopsis_display:
            show_outline_tree_presentation()
            # The Book root is the initial selection in a new project. Move
            # to the chapter so the inspector displays that item's synopsis.
            os.write(master, b"\x1b[B")
            if not wait_for_screen_fragments(
                (
                    b"Chapter One",
                    b"Synopsis:",
                    b"A lantern appears at the headland.",
                    b"The keeper recognizes its signal.",
                ),
                timeout=4.0,
            ):
                raise AssertionError(
                    "the selected structural synopsis paragraphs were not rendered: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            rows = terminal_snapshot(output, screen_rows, screen_columns)
            first = next((index for index, row in enumerate(rows) if "A lantern appears at the headland." in row), None)
            second = next((index for index, row in enumerate(rows) if "The keeper recognizes its signal." in row), None)
            if first is None or second is None or second <= first + 1:
                raise AssertionError(
                    f"synopsis paragraph boundary was not visible: {rows!r}"
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after inspecting the synopsis")
            print("PTY structural synopsis display passed: both paragraphs and their separation are visible in the selected-item panel.")
            return

        if split_document:
            os.write(master, b"\x1b")  # dismiss the first-run welcome/tutorial panel
            read_for(0.25)
            menu_start = open_global_menu_category("Edit")
            select_visible_menu_item("Split Document at Caret or Selection…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Split Scene", b"selected text becomes", b"Opening (continued)"), menu_start, timeout=3.0):
                raise AssertionError(
                    "Edit > Split Document did not open its caret/selection workflow; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"created", b"Opening (continued)"), menu_start, timeout=5.0):
                raise AssertionError(
                    "confirming the split did not open the new adjacent Scene; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            # Exercise the approved selection-as-title alternative through
            # ordinary editor movement, Shift+Right selection and the menu.
            for _ in range(4):
                os.write(master, b"\x1b[C")
                read_for(0.14)
            for _ in range(7):
                os.write(master, b"\x1b[1;2C")
                read_for(0.14)
            selection_menu_start = open_global_menu_category("Edit")
            select_visible_menu_item("Split Document at Caret or Selection…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Split Scene", b"opening"), selection_menu_start, timeout=3.0):
                raise AssertionError(
                    "selected passage was not offered as the new Scene title; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"created", b"opening"), selection_menu_start, timeout=5.0):
                raise AssertionError(
                    "selected-title split did not create and open its adjacent Scene; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not save and exit after splitting a Scene")
            print("PTY Scene split passed: Edit menu opens the split workflow, a new title creates the adjacent Scene, and Save/Quit succeeds.")
            return

        if merge_scenes:
            show_outline_tree_presentation()
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Opening" in row, "down", attempts=8
            ):
                raise AssertionError("could not select Opening for Scene merge")
            os.write(master, b"\x00")
            if not move_outline_selection_until_in_pane(
                1, lambda row: "Arrival" in row, "down", attempts=8
            ):
                raise AssertionError("could not select Arrival for Scene merge")
            os.write(master, b"\x00")
            if not wait_for_screen_fragments((b"2 selected scene(s)",), timeout=2.0):
                raise AssertionError("Ctrl+Space did not select both Scenes for merge")
            menu_start = open_named_menu("Outline")
            select_visible_menu_item("Merge Selected Scenes…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"synopsis", b"KEEP FIRST"), menu_start, timeout=3.0):
                raise AssertionError("merge did not disclose and request resolution of conflicting synopsis metadata")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Merged 2 adjacent Scenes into the first Scene",), menu_start, timeout=5.0):
                raise AssertionError(
                    "confirmed Scene merge did not complete visibly; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            # One-step structural Undo must restore both source identities,
            # not merely unarchive one source while leaving merged prose.
            os.write(master, b"\x1a")
            if not wait_for_screen_fragments(
                (b"Scene merge undone", b"Opening", b"Arrival"), timeout=4.0
            ):
                raise AssertionError(
                    "Ctrl+Z did not restore the original Scene hierarchy; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            os.write(master, b"\x19")
            if not wait_for_screen_fragments(
                (b"Scene merge redone", b"Opening"), timeout=4.0
            ):
                raise AssertionError(
                    "Ctrl+Y did not redo the Scene merge; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not save and exit after merging Scenes")
            print("PTY Scene merge passed: Outline selection, explicit metadata-conflict confirmation, and Save/Quit completed.")
            return

        if chapter_creation:
            os.write(master, b"\x1b")  # dismiss the first-run welcome/tutorial panel
            read_for(0.3)

            # Open the unified hierarchical Outline from the Navigate menu.
            show_outline_tree_presentation()

            def create_chapter(title):
                menu_start = open_outline_menu()
                select_visible_menu_item("New Chapter")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), menu_start, timeout=3.0):
                    raise AssertionError(
                        "Outline > New Chapter did not open its title prompt; output tail: "
                        + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                    )
                prompt_start = len(output)
                os.write(master, title.encode("utf-8") + b"\r")
                if not wait_for_screen_fragments(
                    (title.encode("utf-8"), b"0 scene(s)"),
                    prompt_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        f"created chapter {title!r} was not rendered with its empty count in Outline; output tail: "
                        + repr(ANSI_CONTROL.sub(b"", output[prompt_start:]))
                    )

            create_chapter("Alpha")
            # Alt+Insert is the approved outline-context New Chapter key.
            shortcut_start = len(output)
            os.write(master, b"\x1b[2;3~")
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), shortcut_start, timeout=3.0):
                raise AssertionError("Alt+Insert did not open the New Chapter prompt")
            os.write(master, b"Beta\r")
            if not wait_for_screen_fragments((b"Alpha", b"Beta"), shortcut_start, timeout=3.0):
                raise AssertionError("Alt+Insert did not create a selected chapter")
            os.write(master, b"\x1b[2;3~")
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), timeout=3.0):
                raise AssertionError("the second Alt+Insert did not open the New Chapter prompt")
            os.write(master, b"Gamma\r")
            if not wait_for_screen_fragments((b"Alpha", b"Beta", b"Gamma"), timeout=3.0):
                raise AssertionError("a second chapter was not inserted after the selected sibling")
            rows = terminal_snapshot(output, 24, 80)
            chapter_rows = {
                name: next((index for index, row in enumerate(rows) if name in row), None)
                for name in ("Alpha", "Beta", "Gamma")
            }
            if not (chapter_rows["Alpha"] < chapter_rows["Beta"] < chapter_rows["Gamma"]):
                raise AssertionError(f"chapters were not inserted after each selected sibling: {chapter_rows!r}; {rows!r}")
            os.write(master, b"\x1b[A")  # Select Beta; insertion keeps selection on Gamma.
            read_for(0.2)
            # Shift+Down reorders the selected structural item through the
            # same operation as Outline > Move Selected Item Later.
            os.write(master, b"\x1b[1;2B")
            if not wait_for_screen_fragments((b"Moved",), shortcut_start, timeout=3.0):
                raise AssertionError(
                    "Shift+Down did not move the selected chapter; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            rows = terminal_snapshot(output, 24, 80)
            chapter_rows = {
                name: next((index for index, row in enumerate(rows) if name in row), None)
                for name in ("Alpha", "Beta", "Gamma")
            }
            if not (chapter_rows["Alpha"] < chapter_rows["Gamma"] < chapter_rows["Beta"]):
                raise AssertionError(f"Shift+Down did not reorder the selected chapter: {chapter_rows!r}; {rows!r}")
            # xterm's modified Insert event: Alt+Shift+Insert (modifier 4).
            section_start = len(output)
            os.write(master, b"\x1b[2;4~")
            if not wait_for_screen_fragments((b"New section", b"Enter creates"), section_start, timeout=3.0):
                raise AssertionError("Alt+Shift+Insert did not open the New Section title field")
            os.write(master, b"Part One\r")
            if not wait_for_screen_fragments((b"Part One",), section_start, timeout=3.0):
                raise AssertionError(
                    "Alt+Shift+Insert did not create a section; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            open_outline_menu()
            select_visible_menu_item("Open Item")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Part One prose", b"direct prose"), timeout=3.0):
                raise AssertionError("Open Item did not open empty section prose for writing")
            os.write(master, b"EMPTY-SECTION-PROSE")
            os.write(master, b"\x13")
            if not wait_for_screen_fragments((b"Saved",), timeout=4.0):
                raise AssertionError("prose written in the empty section did not save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after creating chapters")
            print(
                "PTY outline workflow passed: chapter/section creation, generic Open Item, empty section prose, save and structural movement persist."
            )
            return

        if authoring_audit:
            os.write(master, b"\x1b")  # dismiss first-run onboarding
            read_for(0.25)
            show_outline_tree_presentation()

            def outline_command(label, text=None):
                start = len(output)
                open_outline_menu()
                if not wait_for_screen_fragments((label.encode("utf-8"),), start, timeout=3.0):
                    raise AssertionError(f"Outline menu did not show {label!r}")
                select_visible_menu_item(label)
                os.write(master, b"\r")
                if text is not None:
                    prompt_marker = b"enter a title" if label == "New Scene" else b"Enter creates"
                    if not wait_for_screen_fragments((prompt_marker,), start, timeout=3.0):
                        raise AssertionError(f"{label} did not open a clear title dialogue")
                    os.write(master, text.encode("utf-8") + b"\r")
                    if not wait_for_screen_fragments((text.encode("utf-8"),), start, timeout=3.0):
                        raise AssertionError(f"{label} did not reveal the created item")

            outline_command("New Section", "Part One")
            outline_command("New Chapter", "Chapter One")
            outline_command("New Scene", "Opening")
            if not wait_for_screen_fragments((b"Opening",), timeout=3.0):
                raise AssertionError("unified outline did not display the created scene")
            toggle_start = len(output)
            os.write(master, b" ")
            if not wait_for_screen_fragments((b"[excluded]", b"Opening"), toggle_start, timeout=3.0):
                raise AssertionError("Space did not visibly move the scene to Excluded")
            os.write(master, b" ")
            if not wait_for_screen_fragments((b"Opening",), toggle_start, timeout=3.0):
                raise AssertionError("Space did not visibly restore the scene to Included")
            if not wait_for_screen_absence(b"[excluded]", timeout=3.0):
                raise AssertionError("restored scene still appears excluded in the outline")
            outline_command("New Scene", "Discovery")

            os.write(master, b"\x1b[A")  # select Opening
            edit_start = len(output)
            os.write(master, b"\r")
            if not wait_for_workspace_title("Editor", timeout=3.0):
                raise AssertionError("Enter did not open the selected scene")
            read_for(0.15)
            # Send text like a person rather than one burst: bulk PTY writes
            # can coalesce terminal key events and drop the tail under load.
            for character in "The map revealed a hidden pass.":
                os.write(master, character.encode("utf-8"))
                read_for(0.04)
            if not wait_for_screen_fragments((b"hidden pass",), edit_start, timeout=5.0):
                raise AssertionError("manuscript typing was not visible; screen: " + repr(terminal_snapshot(output, 24, 80)) + "\noutput tail: " + repr(ANSI_CONTROL.sub(b"", output[-1600:])))
            os.write(master, b"\x13")  # Ctrl+S
            if not wait_for_screen_fragments((b"[SAVED]",), edit_start, timeout=3.0):
                raise AssertionError("scene save did not provide visible success feedback")
            show_outline_tree_presentation()
            if not wait_for_workspace_title("Outline") or not wait_for_screen_fragments(
                (b"Opening",), timeout=3.0
            ):
                raise AssertionError("View did not return to the active scene in the outline")

            link_start = open_named_menu("Insert")
            select_visible_menu_item("Create Story Link")
            # The highlighted row can be rendered in the same PTY read that
            # processes the final navigation event. Let the menu state settle
            # before confirming, particularly under the full-suite load.
            read_for(0.22)
            if not wait_for_screen_fragments(
                ("▸ Create Story Link".encode("utf-8"),), link_start, timeout=1.0
            ):
                raise AssertionError("Create Story Link lost menu selection before confirmation")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Create Story Relationship",), link_start, timeout=3.0):
                raise AssertionError(
                    "Create Story Link selection did not open its dialogue; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )

            def enter_story_link_filter(value, next_step):
                # The searchable selectors and four-step relationship form
                # are a modal workflow.  Send one action at a time and wait
                # for the next visible field so slow PTY polling cannot merge
                # several Enter events or leave later text in the wrong
                # selector.
                if not wait_for_screen_fragments(
                    (f"Step {next_step - 1} of 4".encode(),),
                    link_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        f"story relationship form did not reach step {next_step - 1}; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                for character in value:
                    os.write(master, character.encode("utf-8"))
                    read_for(0.04)
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (f"Step {next_step} of 4".encode(),),
                    link_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        f"story relationship form did not advance to step {next_step}; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )

            if not wait_for_screen_fragments((b"Step 1 of 4",), link_start, timeout=3.0):
                raise AssertionError(
                    "Create Story Link did not open its selection dialogue; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            enter_story_link_filter("Opening", 2)
            enter_story_link_filter("Discovery", 3)
            enter_story_link_filter("related", 4)
            os.write(master, b"\r")  # optional label may remain blank
            if not wait_for_screen_fragments((b"Created related relationship", b"Scene", b"Opening", b"Discovery"), link_start, timeout=5.0):
                raise AssertionError("searchable story-link selection did not create a named link; screen: " + repr(terminal_snapshot(output, 24, 80)))
            type_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 > File
            if not wait_for_screen_fragments((b"Book Type",), type_start, timeout=3.0):
                raise AssertionError("File menu did not expose Book Type")
            select_visible_menu_item("Book Type")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Choose the kind of book", b"Fiction", b"Non-fiction"), type_start, timeout=3.0):
                raise AssertionError("Book Type did not open a visible choice dialogue")
            os.write(master, b"\x1b[B\r")  # Fiction -> Non-fiction
            if not wait_for_screen_fragments((b"Book type set to Non-fiction",), type_start, timeout=3.0):
                raise AssertionError(
                    "Book Type did not confirm its selection; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "; output tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1600:]))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after authoring audit")
            print("PTY authoring audit passed: menu-driven structure, scene inclusion feedback, editing/save, identity-based outline return, searchable story links and editable book type.")
            return

        if reference_removal:
            # Navigate > Reference Library and confirm the read-only source-aware
            # removal dialogue. The source file itself must remain untouched.
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            os.write(master, b"\x1b[C" * 4 + b"\x1b[B" * 2 + b"\r")
            if not wait_for_screen_fragments(
                (b"Field", b"Notes", b"ReferenceLibrary"), timeout=3.0
            ):
                raise AssertionError("Reference Library did not open for removal")
            dialog_start = len(output)
            os.write(master, b"\x1b[3~")  # Delete
            if not wait_for_screen_fragments(
                (b"Remove", b"Reference", b"source", b"preserved", b"Esc/N cancels"),
                dialog_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "reference removal did not explain its source-preserving effect; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"\r")  # confirm recoverable project removal
            if not wait_for_screen_fragments(
                (b"Moved 'Field Notes' to Removed References",),
                dialog_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "confirmed reference removal did not report success; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after reference removal")
            print("PTY reference removal passed: explicit confirmation removes only the project-owned reference.")
            return

        if compile_configuration:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
            open_global_menu_category("Tools")
            select_visible_menu_item("Book Metadata…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Title: Publish Project", b"Author:", b"Genre:", b"sub-title", b"Custom metadata"), timeout=3.0):
                raise AssertionError("Tools > Book Metadata did not focus the Book inspector")
            os.write(master, b"\r")  # Edit the standard Book title through the inspector.
            if not wait_for_screen_fragments((b"Edit Book title",), timeout=3.0):
                raise AssertionError("the Book title editor did not open")
            os.write(master, b"\x01The Finished Book\r")
            if not wait_for_screen_fragments((b"Book title saved",), timeout=3.0):
                raise AssertionError("the Book title was not saved through the inspector")
            os.write(master, b"\x1b[B\r")  # Move to Author and edit it.
            if not wait_for_screen_fragments((b"Edit Book author",), timeout=3.0):
                raise AssertionError("the Book author editor did not open")
            os.write(master, b"\x01A. Author\r")
            if not wait_for_screen_fragments((b"Book author saved",), timeout=3.0):
                raise AssertionError("the Book author was not saved through the inspector")
            os.write(master, b"\x1b[B\r")  # Move to Genre and edit it.
            if not wait_for_screen_fragments((b"Edit Book genre",), timeout=3.0):
                raise AssertionError("the Book genre editor did not open")
            os.write(master, b"\x01Thriller\r")
            if not wait_for_screen_fragments((b"Book genre saved",), timeout=3.0):
                raise AssertionError("the Book genre was not saved through the inspector")
            os.write(master, b"\x1b[B\x1b[B\r")  # Planned words, then custom metadata.
            if not wait_for_screen_fragments((b"Outline Item Custom Metadata",), timeout=3.0):
                raise AssertionError("the Book custom-metadata editor did not open")
            os.write(master, b"\x1b[B" * 5 + b"\r")  # publication-year (alphabetical field list).
            if not wait_for_screen_fragments((b"Edit publication-year for selected outline item",), timeout=3.0):
                raise AssertionError("the standard Book publication-year field was not selectable")
            os.write(master, b"2026\r")
            if not wait_for_screen_fragments((b"publication-year: 2026",), timeout=3.0):
                raise AssertionError("the standard Book publication year was not persisted")
            os.write(master, b"\r")  # Return to the Book metadata field list.
            if not wait_for_screen_fragments((b"Outline Item Custom Metadata",), timeout=3.0):
                raise AssertionError("Book metadata did not return to its field list")
            os.write(master, b"\x1b[B" * 9 + b"\r")  # Standard subtitle field.
            if not wait_for_screen_fragments((b"Edit sub-title for selected outline item",), timeout=3.0):
                raise AssertionError("the standard Book subtitle field was not selectable")
            os.write(master, b"The Long Journey\r")
            if not wait_for_screen_fragments((b"sub-title: The Long Journey",), timeout=3.0):
                raise AssertionError("the standard Book subtitle value was not persisted")
            os.write(master, b"\r")  # Reopen Book metadata fields.
            if not wait_for_screen_fragments((b"Outline Item Custom Metadata",), timeout=3.0):
                raise AssertionError("Book metadata did not return to its field list")
            os.write(master, b"\x1b[B" * 10 + b"\r")  # Add Custom Field.
            if not wait_for_screen_fragments((b"Choose Custom Metadata Type",), timeout=3.0):
                raise AssertionError("Book metadata could not start a custom field")
            os.write(master, b"\r")  # Text.
            if not wait_for_screen_fragments((b"Custom Metadata Applicability",), timeout=3.0):
                raise AssertionError("Book custom field applicability was not shown")
            os.write(master, b"\r")  # Keep the Book scope selected.
            if not wait_for_screen_fragments((b"Name the optional custom metadata field",), timeout=3.0):
                raise AssertionError("the Book custom-field name editor did not open")
            os.write(master, b"cover-artist\r")
            if not wait_for_screen_fragments((b"Added optional text field", b"cover-artist"), timeout=3.0):
                raise AssertionError("the author-defined Book field was not created")
            os.write(master, b"\r")  # Open the Book's custom field list.
            if not wait_for_screen_fragments((b"Outline Item Custom Metadata", b"cover-artist"), timeout=3.0):
                raise AssertionError("the new Book field was not available to edit")
            os.write(master, b"\x1b[B\r")  # Select the custom cover-artist field.
            if not wait_for_screen_fragments((b"Edit cover-artist for selected outline item",), timeout=3.0):
                raise AssertionError("the Book field value editor did not open")
            os.write(master, b"Alfred Artist\r")
            if not wait_for_screen_fragments((b"cover-artist: Alfred Artist",), timeout=3.0):
                raise AssertionError("the Book inspector did not show its saved custom metadata value")
            os.write(master, b"\t")  # Return focus to the outline tree.

            open_global_menu_category("Publish")
            select_visible_menu_item("Compile Configuration")
            start = len(output)
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Compile Configurations", b"built-in preset"), start, timeout=4.0
            ):
                raise AssertionError("Compile Configuration did not open its chooser")
            start = len(output)
            os.write(master, b"\r")
            if not wait_for_screen_fragments(
                (b"Choose Compile Preset", b"Markdown"), start, timeout=4.0
            ):
                raise AssertionError("Compile preset chooser did not open")
            start = len(output)
            os.write(master, b"\x1b[B\r")  # Markdown
            if not wait_for_screen_fragments(
                (b"Compile Configurations", b"markdown"), start, timeout=4.0
            ):
                raise AssertionError("Markdown configuration was not created")
            # Configure the named profile through its author-facing menu.
            # Heading visibility and TOC membership are independent: hide
            # Section/Scene headings, retain the Chapter heading, and include
            # all three structural titles in the contents page.
            os.write(master, b"\x1b")  # close Compile Configurations
            open_global_menu_category("Publish")
            select_visible_menu_item("Publication Headings and Contents")
            profile_start = len(output)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Publication Profiles", "Edit · markdown".encode("utf-8")), profile_start, timeout=4.0):
                raise AssertionError("the publication profile chooser did not open from Publish")
            os.write(master, b"\r")
            if not wait_for_screen_fragments(("Edit Publication Profile · markdown".encode("utf-8"), b"Section headings: Show"), profile_start, timeout=4.0):
                raise AssertionError("named publication heading controls did not open")
            os.write(master, b"\r")  # Section headings: Show -> Hide
            if not wait_for_screen_fragments((b"Section headings: Hide",), profile_start, timeout=3.0):
                raise AssertionError("the profile could not hide Section headings")
            os.write(master, b"\x1b[B\x1b[B\r")  # Scene headings: Show -> Hide
            if not wait_for_screen_fragments((b"Scene headings: Hide",), profile_start, timeout=3.0):
                raise AssertionError("the profile could not hide Scene headings")
            os.write(master, b"\x1b[B\r")  # Contents page: Omit -> Include
            if not wait_for_screen_fragments((b"Contents page: Include",), profile_start, timeout=3.0):
                raise AssertionError("the profile could not enable its contents page")
            os.write(master, b"\x1b\x1b")  # profile list, then close it
            show_outline_tree_presentation()
            if not move_outline_selection_to_title("Arrival"):
                raise AssertionError("the compile test could not select the Arrival scene in Outline")
            open_outline_menu()
            select_visible_menu_item("Heading and Contents for Selected Item")
            item_start = len(output)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Publication Profiles",), item_start, timeout=4.0):
                raise AssertionError("selected-item heading/contents controls were not accessible from Outline")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Heading visibility: Inherit profile",), item_start, timeout=4.0):
                raise AssertionError("the selected-item publication settings did not open")
            os.write(master, b"\r")  # Profile hides Scenes; override to Show.
            if not wait_for_screen_fragments((b"Heading visibility: Show",), item_start, timeout=3.0):
                raise AssertionError("the selected scene could not override the hidden profile heading")
            os.write(master, b"\x1b[B\r")  # Include -> Omit in the TOC.
            if not wait_for_screen_fragments((b"Contents entry: Omit",), item_start, timeout=3.0):
                raise AssertionError("the selected scene could not independently omit its TOC entry")
            os.write(master, b"\x1b\x1b")  # profile list, then close it
            open_global_menu_category("Publish")
            select_visible_menu_item("Compile Configuration")
            start = len(output)
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Compile Configurations", "Run · markdown".encode("utf-8")), start, timeout=4.0):
                raise AssertionError("the configured Markdown profile was not available to compile")
            start = len(output)
            os.write(master, b"\x1b[B\r")
            if not wait_for_screen_fragments(
                (b"Compile markdown success",), start, timeout=10.0
            ):
                raise AssertionError(
                    "Named configuration did not report success; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-2400:]))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after compiling")
            print("PTY compile configuration workflow passed.")
            return

        if quick_compile:
            set_size(master, 40, 140)
            screen_rows, screen_columns = 40, 140
            read_for(0.5)
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=0.5):
                os.write(master, b"\x1b")
                if not wait_for_screen_absence(b"Welcome to Writer's IDE", timeout=3.0):
                    raise AssertionError("startup chooser did not close before Quick Compile")
            open_global_menu_category("Tools")
            select_visible_menu_item("Book Metadata…")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Quick Compile", b"Book Metadata"), timeout=3.0):
                raise AssertionError("Book Metadata did not expose Quick Compile format")
            os.write(master, b"\x1b[B" * 4 + b"\r")
            if not wait_for_screen_fragments((b"Edit Quick Compile format",), timeout=3.0):
                raise AssertionError("Quick Compile format field was not editable from Book Metadata")
            os.write(master, b"\x01docx\r")
            if not wait_for_screen_fragments((b"Quick Compile format set to docx",), timeout=3.0):
                raise AssertionError(
                    "Book Metadata did not save the Quick Compile format; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            start = len(output)
            os.write(master, b"\x10")
            if not wait_for_screen_fragments((b"Command Palette",), start, timeout=3.0):
                raise AssertionError(
                    "Quick Compile command palette did not open; screen: "
                    + repr(terminal_snapshot(output, 40, 140))
                )
            os.write(master, b"compile.quick\r")
            expected = (b"Quick Compile left the existing file untouched",) if quick_compile_conflict else (b"Quick Compile created",)
            if not wait_for_normalized_fragments(expected, start, timeout=15.0):
                raise AssertionError(
                    "Quick Compile did not report its expected result; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-2600:]))
                )
            if not request_saved_quit():
                raise AssertionError(
                    "Quick Compile application did not reach a clean quit; screen: "
                    + repr(terminal_snapshot(output, screen_rows, screen_columns))
                )
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after Quick Compile")
            return

        if compile_docx:
            # Publish > Compile / Export must lead to the guided file browser,
            # not leak internal command help into the manuscript panes.
            open_global_menu_category("Publish")
            select_visible_menu_item("Compile / Export")
            os.write(master, b"\r")
            browser_start = len(output)
            if not wait_for_fragments(
                (b"Selectedpath:", b".docx", b"EnterCompile"),
                browser_start,
                timeout=4.0,
            ):
                raise AssertionError(
                    "Publish > Compile / Export did not open the DOCX file browser; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-2400:]))
                )
            set_size(master, 60, 177)
            read_for(0.3)
            set_size(master, 24, 80)
            read_for(0.3)
            compile_start = len(output)
            os.write(master, b"\r")  # The output name/action control is focused on entry.
            if not wait_for_fragments(
                (b"Compiled", b"Publish", b"Project.docx"),
                compile_start,
                timeout=10.0,
            ):
                raise AssertionError(
                    "DOCX compile did not show explicit success feedback; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-2400:]))
                )
            if b"Commands: section TITLE" in ANSI_CONTROL.sub(b"", output):
                raise AssertionError("internal command registry leaked into the publishing workflow")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after compiling DOCX")
            print("PTY publishing workflow passed: menu → DOCX file browser → compiled output and success feedback.")
            return

        if create_fiction or create_fiction_paste or create_nonfiction:
            read_for(0.5)
            menu_start = len(output)
            if wait_for_screen_fragments(
                (b"Start screen", b"New Project"), timeout=0.5
            ):
                os.write(master, b"\r")  # New Project is selected on the start screen
            elif wait_for_screen_fragments((b"No scenes yet",), timeout=0.5):
                os.write(master, b"\x0e")  # Ctrl+N, independent of function-key support.
            else:
                # A supplied empty project opens directly into its normal
                # workspace. Exercise the named File action instead of
                # assuming a special No scenes yet screen exists.
                open_global_menu_category("File")
                select_visible_menu_item("New Project")
                os.write(master, b"\r")
            if not wait_for_screen_fragments((b"New Project", b"Fiction"), menu_start, timeout=3.0):
                raise AssertionError("New Project did not open its title/type dialogue")
            browser_deadline = time.monotonic() + 5.0
            while (
                (b"New Project" not in output or b"Fiction" not in output)
                and time.monotonic() < browser_deadline
            ):
                read_for(0.25)
            if b"New Project" not in output or b"Fiction" not in output:
                raise AssertionError("New Project did not open the compact title/type dialogue")
            if b"Directory tree" in ANSI_CONTROL.sub(b"", output[-1200:]):
                raise AssertionError("New Project unexpectedly displayed a directory browser")
            if create_fiction or create_fiction_paste:
                if not wait_for_screen_fragments((b"My Novel",), menu_start, timeout=2.0):
                    raise AssertionError(
                        "New Project did not display its prefilled title; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                if create_fiction_paste:
                    # Send the actual bracketed-paste protocol used by desktop
                    # terminals, not simulated character keystrokes.
                    os.write(master, b"\x01")  # Ctrl+A selects the prefilled title.
                    os.write(master, b"\x1b[200~Pasted Clipboard Novel\x1b[201~")
                    if not wait_for_screen_fragments((b"Pasted Clipboard Novel",), timeout=3.0):
                        raise AssertionError(
                            "bracketed desktop paste did not populate the New Project title; screen: "
                            + repr(terminal_snapshot(output, 24, 80))
                        )
                else:
                    # Edit the prefilled project title in place: append a suffix,
                    # select only the middle word, and replace it without losing
                    # either surrounding word.
                    os.write(master, b" Draft")
                    if not wait_for_screen_fragments((b"My Novel Draft",), timeout=2.0):
                        raise AssertionError("New Project title field did not append typed text")
                    os.write(master, b"\x1b[1;5D" * 2)  # Ctrl+Left to start of Novel.
                    os.write(master, b"\x1b[1;2C" * 5)  # Select Novel only.
                    os.write(master, b"Story")
                    if not wait_for_screen_fragments((b"My Story Draft",), timeout=3.0):
                        raise AssertionError(
                            "New Project title field could not replace an interior word; screen: "
                            + repr(terminal_snapshot(output, 24, 80))
                        )
            # Select Non-fiction when requested, then create directly into
            # managed temporary storage without a location picker.
            if create_nonfiction:
                os.write(master, b"\t")
                read_for(0.12)
                os.write(master, b"\x1b[C")
                read_for(0.12)
                os.write(master, b"\t")
                read_for(0.12)
                os.write(master, b"\r")
            else:
                os.write(master, b"\t")
                read_for(0.12)
                os.write(master, b"\t")
                read_for(0.12)
                os.write(master, b"\r")
            expected_project_markers = (
                (b"Created", b"Outline")
                if create_nonfiction
                else (b"Created Pasted Clipboard Novel", b"Outline")
                if create_fiction_paste
                else (b"Created My Story Draft", b"Outline")
            )
            if not wait_for_screen_fragments(expected_project_markers, timeout=5.0):
                raise AssertionError(
                    "Enter on Create Project did not open the new fiction project; output tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-2400:]))
                )
            if not wait_for_workspace_title("Outline", timeout=3.0):
                raise AssertionError(
                    "new project creation feedback appeared without opening its outline; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            exited_pid, exited_status = os.waitpid(child_pid, os.WNOHANG)
            if exited_pid == child_pid:
                raise AssertionError(
                    f"application exited after creating the staged project with status {exited_status}; "
                    + repr(ANSI_CONTROL.sub(b"", output[-1200:]))
                )
            read_for(0.3)
            menu_start = open_outline_menu()
            select_visible_menu_item("New Chapter")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"New chapter", b"Enter creates"), menu_start, timeout=3.0):
                raise AssertionError("Outline > New Chapter did not open its title prompt")
            os.write(master, b"Opening Chapter\r")
            if not wait_for_screen_fragments((b"Opening Chapter",), timeout=3.0):
                raise AssertionError("New Chapter was not shown in the outline")
            if not wait_for_screen_absence(b"Enter creates", timeout=3.0):
                raise AssertionError(
                    "New Chapter still had its title prompt open after confirmation; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if not wait_for_screen_absence(b"No outline row selected", timeout=3.0):
                raise AssertionError(
                    "the created chapter was not selected in the outline; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            if create_nonfiction:
                menu_start = open_outline_menu()
                select_visible_menu_item("Write Selected Chapter")
                os.write(master, b"\r")
                if not wait_for_workspace_title("Editor"):
                    raise AssertionError(
                        "selected non-fiction chapter did not open for writing; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                os.write(master, b"A chapter written without compulsory scenes.")
                edit_start = len(output)
                if not wait_for_screen_fragments((b"Autosaved",), edit_start, timeout=10.0):
                    raise AssertionError(
                        "non-fiction chapter prose did not autosave; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                os.write(master, b"\x13")
                if not wait_for(b"Save Project As", edit_start):
                    raise AssertionError("first non-fiction Save did not request a permanent location")
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Create an independent project copy",), timeout=3.0):
                    raise AssertionError(
                        "non-fiction Save As did not ask before creating its destination; screen: "
                        + repr(terminal_snapshot(output, 24, 80))
                    )
                os.write(master, b"\r")
                if not wait_for_screen_fragments((b"Saved project at",), timeout=3.0):
                    raise AssertionError("non-fiction project was not promoted to permanent storage")
                request_saved_quit()
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit cleanly after non-fiction writing")
                print("PTY non-fiction lifecycle passed: created a chapter-only project, wrote, autosaved and promoted it.")
                return
            menu_start = open_outline_menu()
            select_visible_menu_item("New Scene")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"enter a title",), menu_start, timeout=3.0):
                raise AssertionError("Outline > New Scene did not open its title prompt")
            os.write(master, b"Opening\r")
            if not wait_for_screen_fragments((b"Opening",), timeout=3.0):
                raise AssertionError("New Scene was not shown in the outline")
            read_for(0.3)
            os.write(master, b"\r")  # Open the selected scene
            read_for(0.4)
            os.write(master, b"First passage.")
            edit_start = len(output)
            if not wait_for_screen_fragments((b"Autosaved",), edit_start, timeout=5.0) and not wait_for_screen_fragments((b"[UNSAVED]",), edit_start, timeout=0.2):
                raise AssertionError(
                    "typed passage was neither autosaved nor visibly unsaved; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-2200:]))
                )
            if create_fiction_paste:
                copy_start = len(output)
                os.write(master, b"\x01\x03")  # Ctrl+A, then application Copy.
                expected_osc52 = (
                    b"\x1b]52;c;"
                    + base64.b64encode(b"First passage.")
                    + b"\x07"
                )
                copy_deadline = time.monotonic() + 3.0
                while expected_osc52 not in output[copy_start:] and time.monotonic() < copy_deadline:
                    read_for(0.1)
                if expected_osc52 not in output[copy_start:]:
                    raise AssertionError(
                        "application Copy did not emit the selected Unicode-capable OSC 52 payload; "
                        "the internal clipboard can pass while an SSH terminal clipboard bridge fails; "
                        f"screen={terminal_snapshot(output, 24, 80)!r}; "
                        f"raw-tail={output[-500:]!r}"
                    )
            save_request_offset = len(output)
            os.write(master, b"\x13")  # Ctrl+S
            if not wait_for(b"Save Project As", save_request_offset):
                raise AssertionError("first Ctrl+S did not open the permanent-location browser")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Create an independent project copy",), timeout=3.0):
                raise AssertionError(
                    "Save As did not request collision-safe confirmation; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-2200:]))
                )
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Saved project at",), timeout=3.0):
                raise AssertionError(
                    "temporary project did not promote to the chosen location; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "; output tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if (
                finished_pid != child_pid
                or not os.WIFEXITED(status)
                or os.WEXITSTATUS(status) != 0
            ):
                raise AssertionError(
                    "fiction project creation/write flow did not exit cleanly; output tail: "
                    + repr(bytes(output[-2000:]))
                )
            print(
                "PTY fiction workflow passed: choose Fiction, create project, insert scene, write, save and exit."
            )
            return

        if continue_fiction:
            if wait_for_screen_fragments((b"Welcome to Writer's IDE",), timeout=1.0):
                os.write(master, b"\x1b")
            menu_start = len(output)
            os.write(master, b"\x1b[21~")  # F10 opens the named File menu.
            read_for(0.2)
            select_visible_menu_item("Open Project")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Open Project", b"Projects"), menu_start, timeout=5.0):
                raise AssertionError(
                    "Open Project did not show its folder browser; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            # Open the Projects pane and select the project folder. Open Project
            # treats a recognised WIDE directory as one project, not as a folder
            # whose internal files need to be browsed.
            os.write(master, b"\t\x1b[B\x1b[B\r")
            if not wait_for_screen_fragments((b"Opening Chapter", b"Opening"), timeout=10.0):
                raise AssertionError("Open Project did not enter the selected project workspace")
            # Explicitly route through the outliner and open the selected
            # manuscript item. Old terminal output can otherwise make a
            # historical scene preview look like the currently focused editor.
            show_outline_tree_presentation()
            os.write(master, b"\r")
            if not wait_for_workspace_title("Editor", timeout=5.0):
                raise AssertionError("reopened manuscript item did not open in the editor")
            if not wait_for_screen_fragments((b"First passage.",), timeout=5.0):
                raise AssertionError("reopened scene content was not visible for continued writing")
            os.write(master, b"\x1b[1;5F Continued.")  # Ctrl+End, then append at document end
            edit_start = len(output)
            if not wait_for_screen_fragments((b"Autosaved",), edit_start, timeout=15.0):
                raise AssertionError("continued writing was not autosaved after reopening")
            os.write(master, b"\x13")  # Ctrl+S: save the promoted project
            if not wait_for_screen_fragments((b"Saved",), edit_start, timeout=5.0):
                raise AssertionError("continued writing did not report a successful save")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after continuing the project")
            print("PTY reopen passed: reopened the promoted project, continued writing, autosaved and saved.")
            return

        # A fresh isolated profile shows the welcome panel. Use its visible
        # Skip choice so the test follows the discoverable onboarding route.
        os.write(master, b"\x1b")  # use the welcome screen's visible Skip key
        read_for(0.4)
        if not modes:
            assert_sample_prose_visible(output, 24, 80, "initial 80x24 screen")
        if (
            not section_removal_delete
            and not section_removal_rehome
            and not chapter_removal
            and not date_time_unavailable
            and b"Arrival" not in output
        ):
            raise AssertionError(
                "the opening scene was not rendered in the PTY; output tail: "
                + repr(bytes(output[-1600:]))
            )

        if previous_position:
            # F10 opens the last focused menu root, which may vary by project
            # or key history. Find Navigate by its visible command instead of
            # assuming a fixed menu-bar index.
            status_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            for _ in range(10):
                if wait_for_screen_fragments(
                    (b"Return to Previous Position",), status_start, timeout=0.2
                ):
                    break
                os.write(master, b"\x1b[C")
                read_for(0.1)
            selected_return = False
            for _ in range(12):
                if wait_for_screen_fragments(
                    ("▸ Return to Previous Position".encode(),), status_start, timeout=0.1
                ):
                    selected_return = True
                    break
                os.write(master, b"\x1b[B")
                read_for(0.1)
            if not selected_return:
                raise AssertionError("Navigate menu could not focus Return to Previous Position")
            os.write(master, b"\r")
            if not wait_for_fragments(
                (b"No", b"previous", b"manuscript", b"position"),
                status_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "empty Previous Position did not report a nonfatal status; output tail: "
                    + repr(bytes(output[-2000:]))
                )

            # The menu and normal quit path must still be available after the
            # unavailable navigation action.
            menu_start = len(output)
            os.write(master, b"\x1b[21~")
            if not wait_for_screen_fragments(
                (b"actions", b"Main menu"), menu_start, timeout=3.0
            ):
                raise AssertionError(
                    "the menu did not reopen after Previous Position; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x1b")
            read_for(0.3)
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if (
                finished_pid != child_pid
                or not os.WIFEXITED(status)
                or os.WEXITSTATUS(status) != 0
            ):
                raise AssertionError("application did not remain usable and quit cleanly")
            print("PTY navigation regression passed: empty Previous Position is nonfatal; menu and quit remain usable.")
            return

        if previous_position_history:
            def run_palette_command(command):
                palette_start = len(output)
                os.write(master, b"\x10")
                if not wait_for_screen_fragments(
                    (b"Search commands",), palette_start, timeout=3.0
                ):
                    raise AssertionError("command palette did not open for manuscript navigation")
                for character in command:
                    os.write(master, character.encode("utf-8"))
                    read_for(0.02)
                os.write(master, b"\r")

            if not wait_for_screen_fragments((b"Thomas waits beside the station clock.",), timeout=3.0):
                raise AssertionError("the initial station scene did not open")
            run_palette_command("grep lantern-marker")
            if not wait_for_screen_fragments((b"A unique lantern-marker glows above the market.",), timeout=4.0):
                raise AssertionError("search did not navigate to the second scene")
            os.write(master, b"\x1b")  # Close Find while retaining the location history.
            read_for(0.2)
            run_palette_command("return-position")
            if not wait_for_screen_fragments((b"Returned to the previous manuscript position",), timeout=3.0):
                raise AssertionError("Previous Position did not return to the recorded scene; screen: " + repr(terminal_snapshot(output, 24, 80)) + " tail: " + repr(ANSI_CONTROL.sub(b"", output[-1600:])))
            if not wait_for_screen_fragments((b"Thomas waits beside the station clock.",), timeout=2.0):
                raise AssertionError("the previous scene was not restored visibly")

            next_menu_start = len(output)
            os.write(master, b"\x1b[21~")  # Navigate through the normal menu path.
            read_for(0.2)
            for _ in range(10):
                if wait_for_screen_fragments((b"Return to Next Position",), next_menu_start, timeout=0.2):
                    break
                os.write(master, b"\x1b[C")
                read_for(0.1)
            else:
                raise AssertionError("Navigate menu did not expose Return to Next Position")
            select_visible_menu_item("Return to Next Position")
            os.write(master, b"\r")
            if not wait_for_screen_fragments((b"Returned to the next manuscript position",), timeout=3.0):
                raise AssertionError("Next Position did not return to the location left behind")
            if not wait_for_screen_fragments((b"A unique lantern-marker glows above the market.",), timeout=2.0):
                raise AssertionError("Next Position did not restore the second scene")
            run_palette_command("return-position")
            if not wait_for_screen_fragments((b"Returned to the previous manuscript position",), timeout=3.0):
                raise AssertionError("Previous Position did not work after Next Position")
            if not wait_for_screen_fragments((b"Thomas waits beside the station clock.",), timeout=2.0):
                raise AssertionError("Previous Position did not restore the first scene again")

            # The history entry is consumed once. A second attempt at the
            # boundary must remain non-fatal and preserve an in-memory edit.
            os.write(master, b"UNSAVED-PRESERVED")
            read_for(0.22)
            run_palette_command("return-position")
            if not wait_for_screen_fragments((b"No previous manuscript position",), timeout=3.0):
                raise AssertionError(
                    "the history boundary did not report a nonfatal status; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                    + "; tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1600:]))
                )
            if not wait_for_screen_fragments((b"UNSAVED-PRESERVED",), timeout=2.0):
                raise AssertionError("failed boundary navigation discarded unsaved editor text")
            os.write(master, b"\x13")  # Ctrl+S
            if not wait_for_screen_fragments((b"[SAVED]",), timeout=3.0):
                raise AssertionError("the manuscript did not remain saveable after boundary navigation")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after populated-history navigation")
            print("PTY navigation regression passed: Previous Position returns through populated history once; empty boundary preserves edits and remains saveable.")
            return

        if external_conflict:
            manuscript_path = os.environ["WIDE_PTY_EXTERNAL_MANUSCRIPT"]
            replacement = manuscript_path + ".external-tmp"
            with open(replacement, "w", encoding="utf-8") as manuscript:
                manuscript.write("External editor version remains on disk.")
            os.replace(replacement, manuscript_path)
            os.write(master, b"Local unsaved draft.")
            conflict_start = len(output)
            if not wait_for_screen_fragments(
                (b"[SAVE FAILED]", b"Local unsaved draft."),
                conflict_start,
                timeout=8.0,
            ):
                raise AssertionError(
                    "external edit was not reported while preserving the in-memory draft; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"\x11")  # Ctrl+Q; conflict must not trap exit.
            if not wait_for_screen_fragments(
                (b"Quit Without Saving",), conflict_start, timeout=3.0
            ):
                raise AssertionError(
                    "the conflicted editor did not offer an explicit quit-without-saving choice; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            os.write(master, b"d")
            if not wait_for_screen_fragments((b"Discard stopped",), timeout=3.0):
                raise AssertionError("Discard did not explain the external-version conflict")
            if open(manuscript_path, encoding="utf-8").read() != "External editor version remains on disk.":
                raise AssertionError("blocked Discard overwrote the external version")
            os.write(master, b"\x1b")
            if not wait_for_screen_fragments((b"Local unsaved draft.",), timeout=2.0):
                raise AssertionError("cancelling the blocked Discard lost the local draft")
            open_global_menu_category("Review")
            select_visible_menu_item("Resolve Save Conflict")
            os.write(master, b"\ru")
            if not wait_for_screen_fragments((b"External editor version remains on disk.",), timeout=3.0):
                raise AssertionError("explicit Use Saved Version did not adopt the external version")
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if (
                finished_pid != child_pid
                or not os.WIFEXITED(status)
                or os.WEXITSTATUS(status) != 0
            ):
                raise AssertionError("discarding conflicted in-memory edits did not exit cleanly")
            print("PTY conflict workflow passed: Discard blocked safely; explicit conflict resolution preserved the external version.")
            return

        if chapter_removal:
            # Remove the selected populated chapter through the named View
            # command. F10's last-context menu can vary across pane histories;
            # the author-facing destination is the functional Outline view.
            # The default is the explicitly documented retain-and-unplace path.
            outline_start = len(output)
            show_outline_tree_presentation()
            if not wait_for_screen_fragments(
                (b"Opening", b"Arrival"),
                outline_start,
                timeout=5.0,
            ):
                raise AssertionError(
                    "View > Show Outline Tree did not show the populated chapter; screen: "
                    + repr(terminal_snapshot(output, 24, 80))
                )
            # Select by rendered identity because the selectable Book root is
            # now part of the hierarchy and numeric row offsets are unstable.
            if not move_outline_selection_until(
                lambda row: "Opening" in row and "scene(s)" in row,
                "up",
            ):
                raise AssertionError("the populated chapter was not selectable in the Outline")
            dialog_start = len(output)
            os.write(master, b"\x1b[3~")  # Delete selected chapter heading
            dialog_markers = (
                    b"Delete",
                    b"Contains",
                    b"scene(s)",
                    b"prose",
                    b"Removed",
                    b"Move",
                    b"Unplaced",
                    b"another",
                    b"recoverably",
                    b"Compile",
                    b"Esc",
                    b"cancel",
                )
            if not wait_for_screen_fragments(dialog_markers, dialog_start, timeout=3.0):
                visible = ANSI_CONTROL.sub(b"", output[dialog_start:])
                missing = [marker for marker in dialog_markers if marker not in visible]
                raise AssertionError(
                    "populated chapter removal did not show the explicit recoverable choices; missing "
                    + repr(missing)
                    + "; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-2400:]))
                )
            if chapter_removal_target:
                os.write(master, b"\x1b[B")  # move to the selected-chapter option
                if not wait_for_screen_fragments(
                    (b"Destination", b"append", b"selected", b"order"),
                    dialog_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        "chapter destination choice did not preview its target and Compile effect; visible tail: "
                        + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                    )
            elif chapter_removal_delete:
                os.write(master, b"\x1b[B\x1b[B")  # choose recoverable subtree deletion
                if not wait_for_screen_fragments(
                    (b"Deletechapter", b"removed scenes", b"omitted", b"restored"),
                    dialog_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        "subtree deletion did not preview Compile impact and recovery; visible tail: "
                        + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                    )
            if chapter_removal_cancel:
                os.write(master, b"\x1b")  # cancel; all hierarchy and prose must remain
                if not wait_for_screen_fragments(
                    (b"Opening", b"scene(s)"),
                    dialog_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        "cancelling chapter removal did not return to the intact outline; visible tail: "
                        + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                    )
            else:
                os.write(master, b"\r")  # confirm the selected explicit removal action
            read_for(0.4)
            if chapter_removal_undo_redo:
                undo_start = len(output)
                os.write(master, b"\x1b[21~\x1b[C\r")  # F10 > Edit > Undo
                if not wait_for_screen_fragments((b"Removedstructurerestored",), undo_start, timeout=3.0):
                    raise AssertionError(
                        "Edit > Undo did not restore the chapter outside the editor; visible tail: "
                        + repr(ANSI_CONTROL.sub(b"", output[-1600:]))
                    )
                redo_start = len(output)
                os.write(master, b"\x1b[21~\x1b[C\x1b[B\r")  # F10 > Edit > Redo
                if not wait_for_screen_fragments((b"Removedstructureredone",), redo_start, timeout=3.0):
                    raise AssertionError(
                        "Edit > Redo did not return the chapter to Removed Documents; visible tail: "
                        + repr(ANSI_CONTROL.sub(b"", output[-1600:]))
                    )
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after the chapter removal")
            if chapter_removal_target:
                print("PTY chapter removal passed: scene rehoming to a selected chapter was available.")
            elif chapter_removal_delete:
                print("PTY chapter removal passed: recoverable subtree deletion was selected explicitly.")
            elif chapter_removal_cancel:
                print("PTY chapter removal passed: cancellation leaves the populated chapter untouched.")
            else:
                print("PTY chapter removal passed: choices are visible and the default retains scenes as Unplaced.")
            return

        if section_removal_delete or section_removal_rehome:
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            os.write(master, b"\x1b[C" * 4 + b"\x1b[B" + b"\r")
            if not wait_for_screen_fragments(
                (b"Outline", b"PartOne", b"Subsection"), timeout=3.0
            ):
                raise AssertionError(
                    "Navigate > Outline did not show the non-fiction section tree; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-2400:]))
                )
            # Section-owned prose is reached through the single Section row;
            # switching back from its editor must not select a duplicate row.
            if not any("Old Heading" in row and "own prose" in row for row in terminal_snapshot(output, 24, 80)):
                raise AssertionError("the Section did not expose its own prose on its single outline row")
            book_selected = b"Title: Field Guide"
            for _ in range(8):
                if wait_for_screen_fragments((book_selected,), timeout=0.1):
                    break
                os.write(master, b"\x1b[A")
                read_for(0.22)
            else:
                raise AssertionError("could not normalize selection to the Book before removing a Section")
            os.write(master, b"\x1b[B")
            read_for(0.22)
            os.write(master, b"\x1b[B")
            read_for(0.22)
            if not wait_for_screen_fragments((b"Section: Old Heading",), timeout=1.0):
                raise AssertionError("could not select the intended Section for removal")
            dialog_start = len(output)
            os.write(master, b"\x1b[3~")
            if not wait_for_screen_fragments(
                (b"Directheadingprose", b"Promote", b"Compile"),
                dialog_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "non-fiction section removal did not preview direct heading prose; visible tail: "
                    + "\n".join(terminal_snapshot(output, 24, 80))
                )
            if section_removal_rehome:
                if not wait_for_screen_fragments(
                    (b"Prose:keepin", b"PartOne", b"andinCompile"), dialog_start, timeout=3.0
                ):
                    raise AssertionError(
                        "active prose destination was not the visible default; visible tail: "
                        + repr(ANSI_CONTROL.sub(b"", output[-2400:]))
                    )
                os.write(master, b"\r")
                if not wait_for_screen_fragments(
                    (b"Outline", b"PartOne", b"Subsection"),
                    dialog_start,
                    timeout=3.0,
                ):
                    raise AssertionError(
                        "confirming the default did not return to the updated outline; visible tail: "
                        + repr(ANSI_CONTROL.sub(b"", output[-2400:]))
                    )
                request_saved_quit()
                quit_deadline = time.monotonic() + 5.0
                finished_pid = 0
                status = 0
                while finished_pid == 0 and time.monotonic() < quit_deadline:
                    read_for(0.1)
                    finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
                if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                    raise AssertionError("application did not exit cleanly after prose rehoming")
                print("PTY non-fiction removal passed: direct heading prose stays active and compiled by default.")
                return
            os.write(master, b"\x1b[B\x1b[B")  # choose recoverable subtree deletion
            if not wait_for_screen_fragments(
                (b"Deletethewholesubtree", b"omitted", b"restored"),
                dialog_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "non-fiction subtree choice did not preview Compile and recovery; visible tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-1800:]))
                )
            os.write(master, b"\r")
            read_for(0.4)
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after section subtree deletion")
            print("PTY non-fiction removal passed: subtree deletion was explicit, recoverable and cancellable.")
            return

        if removal_dialogs:
            # Open the card presentation through View and use its recoverable
            # removal dialogue with the list Delete key.
            scene_workspace_start = len(output)
            show_scene_cards_presentation()
            if not wait_for_screen_fragments(
                (b"Included", b"Arrival"), scene_workspace_start, timeout=3.0
            ):
                raise AssertionError("Navigate > Scene Cards did not open the card list")
            # Cards may preserve selection on a chapter boundary when the
            # workspace opens. Two idempotent Downs ensure the one-scene
            # fixture ends with the actual scene selected.
            for _ in range(2):
                os.write(master, b"\x1b[B")
                read_for(0.15)
            scene_dialog_start = len(output)
            os.write(master, b"\x1b[3~")  # Delete
            if not wait_for_screen_fragments(
                (b"Remove", b"Scene", b"Arrival", b"Enter/Y confirms", b"Esc/N cancels"),
                scene_dialog_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Scene Cards Delete did not show the recoverable confirmation; output tail: "
                    + repr(bytes(output[-2200:]))
                )
            os.write(master, b"\x1b")  # cancel; the scene must remain untouched
            read_for(0.3)

            # Navigate to Reference Library and verify it has its own
            # read-only-source-aware confirmation.
            reference_workspace_start = len(output)
            os.write(master, b"\x1b[21~")
            read_for(0.2)
            os.write(master, b"\x1b[C" * 4 + b"\x1b[B" * 2 + b"\r")
            if not wait_for_screen_fragments(
                (b"Field", b"Notes", b"ReferenceLibrary"),
                reference_workspace_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Navigate > Reference did not open the imported reference list; visible output tail: "
                    + repr(ANSI_CONTROL.sub(b"", output[-2600:]))
                )
            reference_dialog_start = len(output)
            os.write(master, b"\x1b[3~")
            if not wait_for_screen_fragments(
                (b"Remove", b"Reference", b"Field", b"Notes", b"source", b"preserved", b"Esc/N cancels"),
                reference_dialog_start,
                timeout=3.0,
            ):
                raise AssertionError(
                    "Reference Library Delete did not show the source-preserving confirmation; output tail: "
                    + repr(bytes(output[-2200:]))
                )
            os.write(master, b"\x1b")
            read_for(0.3)
            request_saved_quit()
            quit_deadline = time.monotonic() + 5.0
            finished_pid = 0
            status = 0
            while finished_pid == 0 and time.monotonic() < quit_deadline:
                read_for(0.1)
                finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
            if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError("application did not exit cleanly after cancelling removal dialogues")
            print("PTY removal workflow passed: scene/reference Delete dialogs are visible, cancellable and preserve content.")
            return

        # Exercise the actual F10 route instead of calling AppState handlers
        # directly.
        menu_start = len(output)
        os.write(master, b"\x1b[21~")  # xterm F10
        if not wait_for_screen_fragments(("File · actions".encode(), b"New Project"), menu_start, timeout=3.0):
            raise AssertionError("F10 menu did not remain responsive")
        if not wait_for_screen_fragments((b"Recent Projects", b"Back Up Project"), menu_start, timeout=3.0):
            raise AssertionError(
                "F10 did not render the direct File menu in the PTY; output tail: "
                + repr(bytes(output[-2400:]))
            )
        if b"Commands: section TITLE" in ANSI_CONTROL.sub(b"", output):
            raise AssertionError("internal command registry leaked into the terminal UI")

        os.write(master, b"\x1b")  # close menu
        read_for(0.3)
        if b"Commands: section TITLE" in ANSI_CONTROL.sub(b"", output):
            raise AssertionError("internal command registry appeared after closing the menu")
        assert_sample_prose_visible(output, 24, 80, "screen after closing menu")

        # Exercise both advertised New Project routes through terminal key
        # delivery. The menu mnemonic must win over the Navigate category's
        # N mnemonic, and Ctrl+N must dispatch the same command globally.
        os.write(master, b"\x1b[21~")  # F10 opens File
        read_for(0.2)
        os.write(master, b"n")
        if not wait_for_screen_fragments((b"Title", b"Create"), timeout=3.0):
            raise AssertionError(
                "File > n did not open the New Project dialogue; screen: "
                + repr(terminal_snapshot(output, 24, 80))
            )
        os.write(master, b"\x1b")  # cancel without creating a project
        read_for(0.3)
        assert_sample_prose_visible(output, 24, 80, "screen after cancelling New Project")

        os.write(master, b"\x1b[21~")  # F10 opens File again
        read_for(0.2)
        os.write(master, b"N")  # uppercase mnemonic must resolve identically
        if not wait_for_screen_fragments((b"Title", b"Create"), timeout=3.0):
            raise AssertionError(
                "File > N did not open the New Project dialogue; screen: "
                + repr(terminal_snapshot(output, 24, 80))
            )
        os.write(master, b"\x1b")  # cancel without creating a project
        read_for(0.3)
        assert_sample_prose_visible(output, 24, 80, "screen after cancelling uppercase New Project")

        os.write(master, b"\x1b[21~")  # F10 opens File
        read_for(0.2)
        os.write(master, b"\x0e")  # Ctrl+N while the menu has focus
        if not wait_for_screen_fragments((b"Title", b"Create"), timeout=3.0):
            raise AssertionError("Ctrl+N from the open File menu did not start New Project")
        os.write(master, b"\x1b")  # cancel without creating a project
        read_for(0.3)
        assert_sample_prose_visible(output, 24, 80, "screen after cancelling menu Ctrl+N")

        os.write(master, b"\x0e")  # Ctrl+N
        if not wait_for_screen_fragments((b"Title", b"Create"), timeout=3.0):
            raise AssertionError("Ctrl+N did not open the New Project dialogue")
        os.write(master, b"\x1b")  # cancel without creating a project
        read_for(0.3)
        assert_sample_prose_visible(output, 24, 80, "screen after cancelling Ctrl+N")

        # Exercise an actual manuscript → imported reference → manuscript
        # transition. Both panes contain distinct synthetic prose so stale
        # text leakage is observable in the reconstructed terminal screen.
        os.write(master, b"\x1b[21~")  # F10
        read_for(0.2)
        os.write(master, b"\x1b[C" * 4)  # Navigate
        select_visible_menu_item("Reference")
        os.write(master, b"\r")
        if not wait_for_screen_fragments((b"Reference Library",), timeout=3.0):
            raise AssertionError("Navigate > Reference did not open the Reference Library")
        os.write(master, b"\r")  # open the selected imported reference
        if not wait_for_screen_fragments((b"Reference only stays clear.",), timeout=3.0):
            raise AssertionError(
                "the imported reference prose was not rendered contiguously; screen: "
                + repr(terminal_snapshot(output, 24, 80))
                + "; output tail: "
                + repr(ANSI_CONTROL.sub(b"", output[-1600:]))
            )
        assert_visible_sentence(output, 24, 80, "Reference only stays clear.", "Reference Library")
        if any("Maqrara opened the old bok" in row for row in terminal_snapshot(output, 24, 80)):
            raise AssertionError("manuscript prose leaked into the Reference Library")

        set_size(master, 60, 201)
        read_for(0.4)
        assert_visible_sentence(output, 60, 201, "Reference only stays clear.", "Reference at 201x60")
        set_size(master, 24, 80)
        read_for(0.4)
        assert_visible_sentence(output, 24, 80, "Reference only stays clear.", "Reference at 80x24")

        # Idle/repeated Escape must leave the displayed view and reference
        # buffer unchanged. Returning to the manuscript is an explicit View
        # command, never an implicit history or buffer-close side effect.
        for _ in range(2):
            os.write(master, b"\x1b")
            read_for(0.25)
            assert_visible_sentence(
                output, 24, 80, "Reference only stays clear.", "reference after idle Escape"
            )
            if not wait_for_workspace_title("Reference Library", timeout=1.0):
                raise AssertionError("idle Escape changed the active Reference Library view")

        open_global_menu_category("View")
        select_visible_menu_item("Switch View…")
        os.write(master, b"\r")
        if not wait_for_screen_fragments((b"Switch View",), timeout=3.0):
            raise AssertionError("View > Switch View did not open from the Reference Library")
        os.write(master, b"Manuscript\r")
        if not wait_for_workspace_title("Editor", timeout=3.0):
            raise AssertionError("the explicit View switch did not return to the manuscript editor")
        if not wait_for_screen_fragments((b"The opening paragraph remains readable.",), timeout=3.0):
            raise AssertionError("manuscript prose was not rendered after returning from Reference Library")
        assert_sample_prose_visible(output, 24, 80, "screen after returning from Reference Library")
        if any("Reference only stays clear." in row for row in terminal_snapshot(output, 24, 80)):
            raise AssertionError("reference prose leaked into the manuscript editor")

        set_size(master, 60, 201)
        read_for(0.4)
        assert_sample_prose_visible(output, 60, 201, "resized 201x60 screen")
        set_size(master, 24, 80)
        read_for(0.4)
        assert_sample_prose_visible(output, 24, 80, "resized-back 80x24 screen")
        request_saved_quit()
        quit_deadline = time.monotonic() + 5.0
        finished_pid = 0
        status = 0
        while finished_pid == 0 and time.monotonic() < quit_deadline:
            read_for(0.1)
            finished_pid, status = os.waitpid(child_pid, os.WNOHANG)
        if finished_pid != child_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
            raise AssertionError("the application did not exit cleanly through Ctrl+Q")
        print("PTY smoke passed: scene rendered at 80x24; F10 opened File; resize to 201x60; Ctrl+Q exited cleanly.")
    finally:
        cleanup_child()
        if debug_enabled and sys.exc_info()[0] is not None:
            for path in sorted(pathlib.Path(environment["WIDE_DEBUG_LOG_DIR"]).glob("*.jsonl*"))[-3:]:
                opener = gzip.open if path.suffix == ".gz" else open
                with opener(path, "rt", encoding="utf-8") as stream:
                    tail = "".join(deque(stream, maxlen=40))
                print(
                    f"Production diagnostics ({path.name}):\n"
                    + tail,
                    file=sys.stderr,
                )
        atexit.unregister(cleanup_child)
        for signum, handler in previous_signal_handlers.items():
            signal.signal(signum, handler)


if __name__ == "__main__":
    main()
