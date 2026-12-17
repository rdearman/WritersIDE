# Alpha UAT 150 — Scene merge

**Purpose:** Human acceptance of retained Beta 1 requirement #120 B31 and the
approved structural-operation requirements in #89. This is an exploratory
Alpha package, not a Beta release candidate.

## Before testing

- Use a copy of a project. Do not test on the only copy of a manuscript.
- Note that Alpha 149 remains available as the fallback.
- This package contains targeted verification only. Full T4 regression and
  human acceptance are not claimed.

## Merge two adjacent Scenes

1. Open a project with at least two adjacent Scenes under the same parent.
2. In Outline, select two adjacent Scenes using Ctrl+Space.
3. Open the Outline menu and choose **Merge Selected Scenes…**. Verify the
   same command is available from Search All Commands / the command palette.
4. If their metadata differs, verify the dialog identifies the conflicts and
   requires explicit **KEEP FIRST** confirmation. Escape must leave both
   documents unchanged.
5. Confirm the merge. Verify the first Scene keeps its identity and title;
   prose appears in manuscript order, separated by a paragraph break; the
   other source Scene is archived and recoverable rather than deleted.
6. Verify character, plotline, event and custom entity-reference associations
   from both Scenes remain represented. If POV assignments conflict, verify
   the first POV remains POV and later participants are retained as Major.
7. Verify non-conflicting metadata present only on the later Scene (for
   example purpose, goal, outcome or a custom field) is carried into the
   surviving Scene. Verify the planned word targets are combined.
8. Save, quit and reopen. Confirm the order, content, surviving identity,
   metadata and archived source record persist.

## Scene split regression

1. From Edit, split a Scene at the caret and verify the editable
   `<source title> (continued)` default.
2. Select a passage and split again; verify the selected passage becomes the
   editable new Scene title and is removed from prose.
3. Verify ordering, stable identity, proportional word targets, inherited
   metadata and Save/Quit/reopen behavior.

## Known limits and acceptance status

- Merge currently accepts adjacent sibling Scenes under one parent. It rejects
  non-adjacent or mixed-parent selections to preserve manuscript order.
- One-step structural undo for split/merge is not implemented yet.
- Failure-injection coverage for database/filesystem errors during merge
  rollback is outstanding.
- Automated tests passed for the merge and split changes, but this package has
  not passed full T4 and has not received human acceptance.
- The terminal binary suite ran once with 773 passed, 16 failures and 4 ignored.
  Three stale menu/registry expectation failures were updated and their
  focused tests now pass; 13 unrelated-to-merge failures remain unclassified.
  See `docs/DEVELOPMENT_HANDOVER.md` for their names and exact command. Do not
  treat them as fixed or as proven test-harness issues.

## Automated evidence in the packaged revision

- `cargo test --offline --locked -p story-app`
- `cargo test --offline --locked -p story-storage`
- `cargo test --offline --locked -p writers-ide-terminal production_pty_merges_selected_adjacent_scenes_and_persists_the_result -- --nocapture`
- Strict affected-crate Clippy and `cargo fmt --all -- --check`
