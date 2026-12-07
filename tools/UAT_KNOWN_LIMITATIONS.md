# Current Alpha UAT limitations

This file is copied into each package and should be updated before packaging.
It describes the development source available on 7 December 2026; it is not a
claim that every item is present or verified in every later bundle.

## Verification status

- Alpha 97 is an exploratory snapshot. Its packaging build, generated sample
  integrity, startup/sample-open/clean-exit smoke, pane regression smoke and
  checksums are verified by the packaging procedure.
- Full T4 was run twice on source revision `e1d460676f1d9ae42b206bf1bb802e5c9f9fe4c3`.
  The second run completed with 126 production PTYs passing, 4 failing and 1
  ignored. Terminal unit tests completed with 685 passing, 0 failing and 4
  ignored; the other completed workspace targets reported no failure.
- Failed PTY tests in that full run:
  `insert_date_time_and_file_work_through_the_real_insert_menu`,
  `outline_scope_and_scene_search_are_independent_through_a_real_pty_restart`,
  `production_pty_secondary_research_workspace_keeps_independent_editor_contexts`,
  `scene_rename_from_the_context_menu_is_editable_and_persistent_in_a_real_pty`.
- Each of those four tests passed when rerun individually on the same
  committed revision. The failures were not reproduced as application defects;
  likely PTY timing/input synchronization remains unproven. Do not treat this
  as a passing T4 result or as proof the application is defect-free.
- No full T4 run is part of Alpha 97 packaging. The incomplete/intermittent
  failure classification and follow-up commands are recorded in the local
  ignored `test-reports/alpha97-t4-e1d4606-20261206.txt` development record.
- Alpha 100 is an exploratory package from `7e1ba2d75822e7c99db2e1df045ba737cb1f02a3`.
  Its release build, generated sample integrity, checksums, launch/sample-open/
  clean-exit, pane create/restore and diagnostic-sidebar package smokes passed.
  The author-facing saved scene-query journey passed a focused production PTY
  on the exact source revision (1/1, 22.35 s). Full T4 was not run. See its
  immutable manifest and verification record for package evidence.

## Outstanding author verification

- Alpha 96's human outlining UAT failed. Targeted corrections for advertised
  chapter/section insertion, returning from an opened item, desktop paste,
  multiline synopsis, Goal/Outcome, in-place entity creation/association,
  custom-only metadata and empty-outline guidance have focused automated
  evidence, but still require author retest.
- Full sustained outlining acceptance, including novel-scale hierarchy,
  planning metadata, filtering/sorting and bulk editing, is not established.
- Named Outliner views restore columns/widths, presentation sort and saved
  filters. Saved scene-query creation currently offers a named status filter;
  the full advanced query expression remains an internal/advanced capability.
- Pane, persistence, import and publication human acceptance gates remain
  open. Automated checks do not constitute human acceptance.
