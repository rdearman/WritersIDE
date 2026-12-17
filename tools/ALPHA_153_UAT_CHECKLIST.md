# Alpha UAT 153 — Scene merge recovery

## Change since Alpha 152

Scene merge now compensates the surviving Scene's text, structural metadata,
character participation, plotline membership, story-event links and custom
fields if the operation fails after writing. If failure occurs after a source
Scene is archived, WIDE attempts to restore the archived source as well. Any
rollback errors are reported explicitly. This is a data-safety correction to
the existing adjacent-sibling Scene merge workflow; it does not add merge
scope or implement one-step Undo.

## Author retest

Use a disposable synthetic project with two adjacent Scenes containing prose,
different characters/plotlines, and at least one metadata value on the second
Scene.

1. Select both adjacent Scenes in the Outline and invoke **Merge Selected
   Scenes…**.
2. Cancel the first conflict prompt. Verify both Scenes, their text, order and
   metadata remain unchanged.
3. Repeat and explicitly choose **KEEP FIRST** where scalar values conflict.
4. Save, quit and reopen. Verify the first Scene retains its identity and
   position, prose is concatenated in order, compatible associations are
   combined, and distinct metadata is retained according to the prompt.
5. Verify the other selected Scene is archived and available through the
   existing recovery workflow; confirm no unrelated Scene changed.
6. Compile and verify the merged manuscript order and formatting.

## Automated evidence

- `failed_scene_merge_restores_primary_metadata_and_all_associations`
  injects failure after metadata/association writes and after archiving, then
  verifies both original Scenes and the primary Scene's full saved state.
- `merging_adjacent_scenes_requires_conflict_confirmation_and_preserves_content_associations`
  verifies successful merge and reopen.
- Production PTY:
  `production_pty_merges_selected_adjacent_scenes_and_persists_the_result`.
- `story-storage`: 196/196; `story-app`: 97/97 (T3, four threads).
- Warnings-denied affected-crate Clippy, formatting and diff checks pass.
- Full T4 was not run. Automated verification is not human acceptance.

## Known limitations

- Merge remains limited to adjacent sibling Scenes.
- One-step structural Undo remains incomplete; archived Scenes and pre-merge
  snapshots are the existing recovery route.
- Alpha 152 findings still require human retesting; see the preceding
  checklist in this package for the wider authoring workflow and outstanding
  acceptance gates.
