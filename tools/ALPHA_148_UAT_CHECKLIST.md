
## Alpha 148 — B31 Scene splitting correction

Please retest the document split workflow against a disposable project. Alpha
147 contains the earlier split implementation; use Alpha 148 for these checks.

- [ ] Open a Scene, place the caret between two passages, then choose **Edit →
  Split Document at Caret or Selection…**. Confirm the editable title defaults
  to `<original title> (continued)`. Accept it. The original Scene retains its
  identity and text before the caret; the new adjacent Scene contains the text
  after the caret.
- [ ] Repeat with a selected passage. Confirm the selection is offered as the
  new Scene's editable title and is removed from the prose; the unselected
  text remains in the appropriate original/new Scene.
- [ ] Edit the suggested title before confirming; verify the changed title and
  manuscript text after Save Project, Quit, and reopening.
- [ ] Split a formatted passage and inspect the semantic formatting in both
  resulting documents and in compiled output.
- [ ] Give the original Scene a planned word target before splitting. Confirm
  that the two resulting targets sum to the original and follow the passage
  word-count proportions (with deterministic integer remainder).
- [ ] Verify synopsis, associations, status, inclusion and applicable custom
  metadata are carried to the new Scene, and the original stable identity is
  unchanged.
- [ ] Use the Scene revision history to confirm a pre-split snapshot exists.
- [ ] Cancel at the title prompt and confirm no Scene or manuscript changes.

**Not implemented in this candidate:** document merge, one-step structural
undo for a split, and merge-time metadata/association conflict resolution.
Automated verification is not human acceptance. Full T4 was not run.
