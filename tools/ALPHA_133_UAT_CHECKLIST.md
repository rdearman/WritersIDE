# Alpha 133 — focused corrective retest

Alpha 133 includes the Alpha 132 character workspace plus a correction for finding 132-007. A character save previously refreshed the shared scene catalogue and clamped the selected cast index against the manuscript's scene count. In an empty/small manuscript, that could redirect the inspector to another character after the first save. The refresh now clamps against the active Characters view. Focused production PTY verification edits, deletes, replaces, and saves a populated Notes field on the second character, then verifies save/reopen and relationship persistence. Human acceptance remains pending; full T4 was not run.

## Retest 132-007 — repeated dossier editing

- [ ] In a project with few or no manuscript scenes, create at least two characters and select the second.
- [ ] Edit and save Public Mask or Notes; verify the same character remains selected.
- [ ] Reopen the same field, replace the existing text, save, reopen again, delete its entire value and save.
- [ ] Confirm no other character changed, and verify values after project close/reopen.
- [ ] Repeat for Goals and Motivations; verify multiline paragraphs, undo/cancel behavior, and correct target identity.

## Preserve Alpha 132 character workflow

- [ ] Navigate → Characters, use the contextual Characters menu to create two characters, edit dossier fields with Tab/Up/Down/Enter, assign a primary plotline, edit both directions in the relationship matrix, return to profiles, and save/reopen.
- [ ] Confirm character creation/edit/delete and relationship actions remain available through the visible menu and command palette. Human acceptance of the contextual menu mnemonic and complete command coverage remains pending.

## Other open findings — unchanged in this package

- [ ] 132-010: apply and remove Bold, Italic, Underline and Strikethrough on existing and mixed-format selections; verify undo/redo, save/reopen and compilation. This shared formatting defect is not fixed in Alpha 133. Ctrl+I remains separately unresolved; do not sacrifice Tab navigation.
- [ ] 132-008: persistent insertion formatting, combined styles and toggling off remain outstanding.
- [ ] 132-014: modified scratch Save/Discard/Cancel quit flow remains outstanding.
- [ ] 132-012: restore manuscript viewport and cursor-relative position after reopening; not addressed.
- [ ] 131-001: bulk insertion into a fresh empty Book can still hit a structural position collision; use the documented workaround and report exact reproduction. Not addressed.
- [ ] 132-002/003/004/005/006: relationship field help, contextual keybindings, large-cast grouping/metadata and cursor visibility remain unverified or outstanding.
- [ ] 132-009, 132-011 and 132-013 were explicitly deferred during this corrective session. 132-013 remains a mandatory Beta 1 workflow; this package does not satisfy it.

Record actual field, selected character, manuscript scene count, keystrokes, visible result and persisted result for any failure. Do not use private manuscript data in public reports.
