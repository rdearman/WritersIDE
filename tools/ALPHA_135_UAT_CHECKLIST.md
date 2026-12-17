# Alpha 135 — three-pane authoring workflow

This exploratory package adds the mandatory #105 132-013 workflow. It is not a
Beta release candidate. Full T4 regression and human acceptance remain open.

## Manuscript + Characters + Scene Metadata

- [ ] Open a project with a populated manuscript scene.
- [ ] Open that scene in the editor and add unsaved prose at a known insertion
  point.
- [ ] Split side-by-side, switch the right pane to Characters, and split that
  pane top-to-bottom.
- [ ] Confirm the rendered layout has the manuscript full-height at left,
  Characters at upper-right, and Scene Metadata at lower-right.
- [ ] Use View > Open Scene Metadata Pane in the lower-right pane. Confirm it
  shows the existing scene inspector fields without a duplicate Outline tree.
- [ ] In the upper-right Characters pane, use the contextual Characters menu
  to create a character; edit Goals and another dossier field through the
  normal Tab / Up / Down / Enter controls.
- [ ] In Scene Metadata, select Characters and associate the new character
  with the linked manuscript scene. Confirm the inspector identifies the
  correct scene and character.
- [ ] Return to the left manuscript with Ctrl+\\ followed by pane number 1.
  Confirm the original unsaved prose, selection, cursor position and viewport
  are retained; type more text at the same insertion point.
- [ ] Switch between all panes by keyboard and mouse. Confirm the selected
  character dossier remains visible in the inactive Characters pane and
  changes affect the focused pane only.
- [ ] Save, quit and reopen. Confirm all three views and their layout restore;
  verify the exact manuscript text, character dossier and scene association.
- [ ] Resize the terminal and verify the three pane contents remain usable.

## Known limitations and evidence

- Automated evidence on the packaged commit: focused production PTY creates
  the three-pane arrangement using normal menus and pane commands, edits a
  dossier and scene association, preserves unsaved manuscript text and its
  insertion position, saves/reopens, and checks stored content and pane
  identities. The prior three-pane editor/clipboard journey also passes.
- This package has not passed the complete workspace/production PTY T4 suite.
- Human acceptance is pending. In particular, selection, cursor/viewport and
  unsaved-prose retention during longer editing sessions require author
  retesting.
- Other unaccepted Beta 1 findings remain open; consult
  `docs/BETA1_COMPLETION_REGISTER.md` in the source repository.
