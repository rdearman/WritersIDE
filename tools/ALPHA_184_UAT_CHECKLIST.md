# Alpha 184 focused retest

This package adds shared multiline-field selection and field-local Undo/Redo,
including Character dossier text. It also includes Alpha 183's shared file
chooser directory correction; prior checklist items remain applicable.

- [ ] In Characters, create or open a character and edit a multiline Notes or
  Goals field.
- [ ] Use Shift+Up/Down across paragraphs and confirm selected text is visibly
  highlighted. Copy, cut, replace and delete the selection; verify paragraph
  breaks and the exact resulting value.
- [ ] Undo and redo field edits with Ctrl+Z and Ctrl+Y. Confirm Undo does not
  change manuscript text or document undo history.
- [ ] Save, leave the field, reopen it, and verify the final dossier value.
- [ ] Repeat in a Synopsis and long custom metadata field; confirm each new
  field starts with an independent empty Undo history.
- [ ] Retest Alpha 183 file-dialog location reuse: navigate to a nested folder,
  cancel, and reopen another chooser at the same location. A chooser location
  is not yet persisted across application restarts.

Focused Linux verification: multiline field unit/renderer test (1/1), adjacent
multiline synopsis persistence unit (1/1), and the production Character
authoring/save/reopen PTY (1/1). Formatting, warnings-denied terminal Clippy,
Python syntax, and diff checks pass. Full T4 and human acceptance are pending.
