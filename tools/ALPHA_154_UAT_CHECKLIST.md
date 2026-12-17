# Alpha UAT 154 — Scene merge Undo and Redo

## Change since Alpha 153

Ctrl+Z now reverses the most recent successful Scene merge as one operation:
it restores all source Scene identities, their original manuscript text and
metadata, and the original adjacent order. Ctrl+Y reapplies that merge. Before
Undo, WIDE checks that the merged Scene's text, metadata, associations,
custom fields and inclusion state still match the merge result. If they have
changed, Undo is refused rather than overwriting the newer state. Existing
archive and pre-merge snapshots remain the recovery path after restarting the
application.

The production three-pane Character/Scene Metadata regression fixture was
also corrected to use Characters' approved Alt+C mnemonic and select its
project-defined custom field after the standard Gender field. It remains
regression coverage; Alpha 153 already contains the application behavior.

## Author retest

Use a disposable project with at least three adjacent Scenes. Give the first
two separate prose, synopses, planned targets and character/plot associations.

1. In Outline, select the first two adjacent Scenes and choose **Merge Selected
   Scenes…**. Resolve any metadata conflict explicitly.
2. Confirm the first Scene keeps its identity, the prose is joined in order,
   metadata and associations follow the selected merge rules, and the second
   Scene is archived.
3. Press **Ctrl+Z**. Verify both original Scene rows return in their original
   order with the exact original identities, prose, metadata and associations.
4. Press **Ctrl+Y**. Verify the merge is reapplied once, without duplicated
   prose, and the source Scene is archived again.
5. Save, quit and reopen. Verify the merged result and original recovery record
   remain correct.
6. In another disposable pair, merge, edit the merged prose or metadata, then
   attempt Undo. Verify WIDE refuses the operation and keeps the newer edit and
   archived source available for recovery.

## Automated evidence

- `scene_merge_undo_and_redo_restore_source_identity_content_and_metadata`
  verifies identity, order, prose, metadata, character associations and custom
  fields through application-level Undo and Redo.
- `scene_merge_undo_refuses_to_overwrite_post_merge_edits` verifies that a
  newer manuscript revision blocks Undo without restoring a partial hierarchy.
- Production PTY
  `production_pty_merges_selected_adjacent_scenes_and_persists_the_result`
  performs the merge, Ctrl+Z, Ctrl+Y, then Save/Quit/reopen and verifies the
  persisted merged result.
- `story-app`: 99/99 tests passed; focused terminal structural undo command
  test passed; production merge PTY passed. Affected-crate strict Clippy,
  formatting, Python syntax and diff checks passed.
- Full T4 was not run. Human acceptance remains pending.

## Known limitations

- Merge is still limited to adjacent sibling Scenes under the same parent.
- The single merge Undo/Redo checkpoint is session-local. After restart, use
  Removed Scenes, snapshots and existing recovery workflows.
- Changes to the merged Scene's text or metadata cause Undo to refuse safely;
  restore or resolve those changes before retrying.
- Alpha 153 remains an unchanged fallback package. Earlier Alpha 152 human
  acceptance findings remain open and are tracked in `KNOWN-LIMITATIONS.md`.
