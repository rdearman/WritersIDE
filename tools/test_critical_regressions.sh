#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT"

# These are production-terminal workflows, not direct handler calls. Keep the
# list small enough for package/CI use while protecting the release-critical
# seams that have repeatedly regressed in human UAT.
tests=(
  production_pty_requires_an_explicit_choice_when_exit_backup_fails
  production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override
  production_pty_conflict_and_scratch_discard_quit_clears_recovery_without_overwriting
  save_all_preserves_an_external_conflict_and_saves_other_dirty_panes_in_the_production_pty
  production_pty_independent_pane_buffers_external_reference_and_focus_workflow
  production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist
  production_pty_character_authoring_workflow_is_discoverable_and_persistent
  character_custom_category_grouping_is_discoverable_and_collapsible_through_pty
  character_reference_follows_scene_and_shows_directional_relationships_through_pty
  production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard
  bulk_hierarchical_outline_generation_creates_twenty_five_chapters_and_seventy_five_scenes
  populated_subtree_conversion_round_trips_through_the_production_pty
  active_insertion_formatting_combines_toggles_off_and_persists_in_a_real_pty
  spell_check_from_review_can_correct_and_reopen_the_open_document
  write_or_die_kamikaze_applies_repeated_real_inactivity_penalties_in_the_production_pty
  find_enter_advances_through_matches_in_the_production_pty
  find_replace_replace_all_can_be_undone_and_the_original_persists
  production_pty_sustained_typing_autosaves_and_reopens_exact_manuscript_text
  scrivener_import_to_edit_reopen_and_compile_works_through_the_production_pty
  production_pty_publication_heading_and_toc_controls_compile_as_configured
)

printf 'Critical production regression gate: %d exact PTY workflows\n' "${#tests[@]}"
for test_name in "${tests[@]}"; do
  printf '\n==> %s\n' "$test_name"
  cargo test --locked -p writers-ide-terminal --test pty_smoke "$test_name" -- \
    --exact --test-threads=1
done

printf '\nCritical production regression gate passed (%d workflows).\n' "${#tests[@]}"
