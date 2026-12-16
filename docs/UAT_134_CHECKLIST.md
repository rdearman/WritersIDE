# Alpha UAT 134 — focused retest

**Package:** `test-builds/alpha-uat-134-7a6c9aa`  
**Source:** `7a6c9aa3f2b1521a18bc4cb54ada5bd1c5bc705e`  
**Launcher:** `test-builds/current-test/run.sh`

This companion checklist focuses on the corrections included in Alpha 134. The
package's `UAT-CHECKLIST.md` contains the broader retained Beta 1 regression
list. Automated checks do not constitute human acceptance; full T4 was not run.

## 132-008 — active insertion formatting

1. Open a manuscript scene and place the caret in plain text.
2. Use the Format menu to turn on Bold, type a phrase, turn on Italic, and type
   a second phrase.
3. Turn Bold off and type a third phrase; turn Italic off and type a final
   plain phrase.
4. Confirm the active menu labels track the enabled/off styles, rendered text
   has the expected styles, and the caret remains after the inserted prose.
5. Move the caret into existing formatted and unformatted prose; confirm a
   toggle adopts the destination's formatting.
6. Save, close and reopen. Confirm the formatting and source content persist;
   test undo/redo and compile to DOCX and EPUB.

Expected: first phrase bold, second bold+italic, third italic only, final
phrase plain. Repeat with Underline and Strikethrough. Ctrl+I remains
unavailable on conventional terminals because it collides with Tab; use the
Format menu and preserve normal Tab navigation.

## 131-001 / 128-001 — archived Book-root position reuse

1. In a disposable synthetic project, create then remove a Book-level Section
   so the visible outline is empty while an archived item remains available
   for recovery.
2. Use Outline > Insert Multiple Items to create 25 Chapters with three Scenes
   each directly under Book.
3. Confirm order, titles, parentage and 75 Scene placements. Save, close and
   reopen; confirm the outline is unchanged.
4. Duplicate a populated Book-level Part when an archived root item occupied
   the next position. Confirm the copy receives fresh identities and preserves
   descendant order, prose, metadata and associations after reopening.
5. Confirm the removed original remains recoverable.

Expected: neither operation reports `UNIQUE constraint failed:
structural_node.position`; no partial or orphaned records appear. Migration 69
preserves archived rows and only releases their old positions from the active
Book-root uniqueness constraint.

## Verification and limitations

- Focused terminal unit and production PTY tests passed for active insertion
  formatting and save/reopen.
- Focused storage reproductions, schema-68-to-69 migration/backup tests, and
  production PTY tests for bulk creation and populated subtree duplication
  passed.
- Full `story-storage` suite: 194 passed, 0 failed (`--test-threads=4`).
- Package release build, synthetic sample validation, launch/clean-exit smoke,
  pane smoke, diagnostics smoke and checksums passed.
- Full T4 regression was not run. Human acceptance of all findings remains
  open.
