# Alpha UAT 178 — Pane-owned revision review

Source checklist for the isolated Alpha 178 package. The bundle manifest
identifies the exact packaged revision and verification evidence. Human
acceptance remains open; the full T4 suite was not run.

## Focused retest

- Open a project with a named snapshot and later manuscript edits. Put the
  Revisions view in one pane, open its diff, then focus another pane. Confirm
  the Revisions pane continues to show its own snapshot, scene, selected hunk,
  highlight, and scroll position.
- Return focus to Revisions. Confirm the same diff and selected hunk remain.
  Move between hunks, close and reopen the diff, and compare with the snapshot
  list selection.
- Repeat with two panes both showing different revision snapshots. Confirm
  each pane displays the snapshot associated with its own state when focused
  and unfocused.
- Use the focused Revision commands to restore one hunk and, separately, a
  complete document. Save, quit, reopen, and verify exact prose plus the
  pre-restore recovery snapshot.
- Open Spell Check from Pane 2 in a side-by-side layout, then from Pane 3 in a
  top-to-bottom layout. Confirm the activity gets its own pane, follows and
  highlights the originating manuscript, retains review focus, and Escape
  returns to that exact author pane without closing unrelated panes.

## Verification limits

- Added a production PTY sequence for Spell Check origin in side-by-side Pane
  2 and nested top-to-bottom Pane 3. This verifies Linux PTY behavior, not
  Windows Terminal over SSH or human acceptance.
- Active and inactive Revision panes use a shared pane-owned diff projection.
  The inactive TestBackend regression and production named snapshot
  compare/selective-restore PTY are the focused checks for that rendering
  change.
- Existing UAT 167 retests remain applicable, especially
  167-03/05/06/07/38/39/41/43/44/45. The full UAT history remains in the
  generated checklist and package known-limitations record.
