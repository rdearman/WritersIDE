#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT"

# These are production-terminal workflows, not direct handler calls. Keep the
# list small enough for package/CI use while protecting the release-critical
# seams that have repeatedly regressed in human UAT.
tests=(
  production_pty_requires_an_explicit_choice_when_exit_backup_fails
  production_pty_can_explicitly_exit_while_backup_worker_is_stalled
  production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override
  production_pty_can_exit_explicitly_while_project_close_preflight_is_delayed
  production_pty_can_cancel_close_while_start_screen_creation_is_slow
  production_pty_conflict_and_scratch_discard_quit_clears_recovery_without_overwriting
  production_pty_discard_restores_saved_baseline_after_autosave_without_backup_trap
  save_all_preserves_an_external_conflict_and_saves_other_dirty_panes_in_the_production_pty
  production_pty_independent_pane_buffers_external_reference_and_focus_workflow
  production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist
  production_pty_character_authoring_workflow_is_discoverable_and_persistent
  character_custom_category_grouping_is_discoverable_and_collapsible_through_pty
  character_reference_follows_scene_and_shows_directional_relationships_through_pty
  production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard
  bulk_hierarchical_outline_generation_creates_twenty_five_chapters_and_seventy_five_scenes
  outline_ctrl_c_ctrl_v_copies_a_structural_subtree_through_the_production_pty
  outline_ctrl_c_ctrl_v_copies_multiple_selected_scenes_through_the_production_pty
  outline_shift_down_moves_selected_scenes_as_one_group_through_the_production_pty
  outline_single_scene_movement_undo_redo_uses_the_production_pty
  structural_undo_and_redo_work_from_outline_in_a_real_pty
  review_menu_exposes_spellcheck_and_grammar_actions_in_a_real_pty
  production_pty_splits_a_scene_through_the_edit_menu_and_persists_both_documents
  nonprimary_outline_insert_shortcuts_mutate_and_reopen_the_tree
  outline_move_earlier_later_crosses_sections_and_persists_through_the_pty
  selected_outline_containers_toggle_all_descendant_content_through_the_production_pty
  selected_scenes_receive_one_transactional_status_through_the_production_pty
  selected_scenes_receive_a_shared_planned_word_target_through_the_production_pty
  populated_subtree_conversion_round_trips_through_the_production_pty
  active_insertion_formatting_combines_toggles_off_and_persists_in_a_real_pty
  spell_check_from_review_can_correct_and_reopen_the_open_document
  escape_dismisses_spellcheck_activity_and_returns_to_its_author_pane_through_production_pty
  write_or_die_kamikaze_applies_repeated_real_inactivity_penalties_in_the_production_pty
  find_enter_advances_through_matches_in_the_production_pty
  find_replace_replace_all_can_be_undone_and_the_original_persists
  production_pty_sustained_typing_autosaves_and_reopens_exact_manuscript_text
  scrivener_import_to_edit_reopen_and_compile_works_through_the_production_pty
  production_pty_publication_heading_and_toc_controls_compile_as_configured
  production_pty_story_clock_edits_calendar_chronology_and_reopens
  production_pty_exports_the_complete_book_as_markdown_from_the_file_menu
)

printf 'Critical production regression gate: %d exact PTY workflows\n' "${#tests[@]}"
# Compile the PTY integration binary once, then run each named production
# journey from that immutable executable. Reinvoking `cargo test` for every
# case can trigger repeated package rebuilds and adds avoidable load between
# timing-sensitive terminal workflows.
test_binary=$(cargo test --locked -p writers-ide-terminal --test pty_smoke \
  --no-run --message-format=json | python3 -c '
import json, sys
for line in sys.stdin:
    try:
        item = json.loads(line)
    except json.JSONDecodeError:
        continue
    target = item.get("target", {})
    if item.get("reason") == "compiler-artifact" and target.get("name") == "pty_smoke" and "test" in target.get("kind", []):
        executable = item.get("executable")
        if executable:
            print(executable)
')
if [[ -z "$test_binary" || ! -x "$test_binary" ]]; then
  echo 'Could not locate the compiled production PTY test binary.' >&2
  exit 1
fi

for test_name in "${tests[@]}"; do
  printf '\n==> %s\n' "$test_name"
  "$test_binary" "$test_name" --exact --test-threads=1
done

printf '\nCritical production regression gate passed (%d workflows).\n' "${#tests[@]}"
