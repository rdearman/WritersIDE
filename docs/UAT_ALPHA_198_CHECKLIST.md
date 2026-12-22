# Alpha 198 focused UAT checklist

Build source: `2e59bfe4` (full hash is recorded in the package manifest).
This is an exploratory Alpha snapshot. The critical production gate stopped
once at the 25 Chapter × 3 Scene workflow's clean-exit assertion; that exact
test passed on an immediate isolated rerun. Do not treat the gate as passed
unless the package manifest records a successful exact-revision rerun. T4 was
not run on this source. Alpha 193's earlier T4 result is historical evidence,
not a test of Alpha 198.

## Corrective retest

- [ ] Dismiss the Welcome screen with Escape, then immediately press Ctrl+/.
  Confirm the menu opens and its Navigate category can be selected.
- [ ] In Characters, open the contextual Characters menu with Ctrl+/. Open
  Group Characters By, choose an author-defined category, and collapse/expand
  a group. Confirm the selected category and cast remain visible.
- [ ] If an explicit Ctrl+Alt+7 command binding exists, verify it still runs
  that command and does not open the main menu.
- [ ] In Outline, multi-select Section/Chapter roots, duplicate them through
  Ctrl+C/Ctrl+V and the Duplicate command, then use one Ctrl+Z and Ctrl+Y.
  Save, quit and reopen; verify copied identities, descendants, prose and
  original content remain correct.
- [ ] Repeat 25 Chapters × 3 Scenes bulk generation, one-step Undo/Redo,
  save/reopen and normal exit. This workflow had one clean-exit timeout in the
  full gate and passed in isolation; report any recurrence with the displayed
  status and whether the process remains running.

## Existing authoring regression retests

- [ ] Exercise the three-pane editor, Character and Scene Metadata workflow;
  switch focus repeatedly and confirm all pane contents and document identity.
- [ ] Verify backup failure, project close, external conflict, Scratch discard
  and Save All scenarios remain operable without overwriting external data.
- [ ] Verify cross-parent outline movement, subtree conversion, independent
  selections, save/reopen, and generated EPUB/DOCX output for existing
  publication settings.

## Verification boundary

Automated test results and package smoke evidence are in the package manifest
and captured critical-gate log. No human acceptance is claimed. Beta 1 still
requires a later full release qualification and author acceptance.
