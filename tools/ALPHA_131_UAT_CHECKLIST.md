# Alpha 131 — UAT checklist

Alpha 131 implements the approved character workspace and directional relationship design from #121, plus the outstanding Alpha 128-004 subtree conversion correction. Human acceptance remains open. This is an exploratory UAT package; full T4 was not run.

## Entry-point regression (the Alpha 130 UAT blocker)

- [ ] Press Alt+N or open Navigate from the menu bar. Confirm **Characters** is visible alongside Manuscript, Outline and Reference.
- [ ] Select Characters from the Navigate menu and confirm the character workspace opens. The command palette is an additional route, not a substitute for the named menu action.

## Character workspace and cast

- [ ] Open **Navigate → Characters** (also available through the command palette); verify this is a registered, independent pane.
- [ ] Create a character with the minimum required information. Edit role (Major, Supporting, Walk-on), public mask, primary motivation/objective, vulnerability/leverage, moral boundary, notes, and primary plotline using the existing character entity and metadata workflows.
- [ ] Verify the existing Story Bible/custom metadata remains available and does not require extra setup for ordinary cast work.
- [ ] Rename a character and verify its identity, scene associations and relationships remain attached. Delete a character only through the confirmation workflow and verify its references are handled safely.
- [ ] Browse scenes associated with a character; open one and verify the correct manuscript document is targeted.

## Directional relationships and matrix

- [ ] Open the **Character Relationship Matrix** from the Characters workspace or command palette.
- [ ] Navigate both row and column axes using the keyboard. Confirm characters label both axes, blank cells are available for creation, and diagonal cells display N/A and cannot be edited.
- [ ] Create A → B and enter public relationship, private attitude, hidden agenda, leverage, trust and notes as appropriate.
- [ ] Inspect B → A and verify it is an independent perspective. Edit and delete one direction without changing the reciprocal direction.
- [ ] Verify selected-pair details update with matrix navigation; test a cast larger than the visible area and confirm scrolling/navigation reach off-screen characters.
- [ ] Save, close and reopen. Verify both directions and all entered fields persist.

## Scene-linked Character Reference

- [ ] Open a manuscript pane, then choose **View → Character Reference**. Confirm it opens alongside the manuscript as its own pane without stealing focus or replacing the manuscript buffer.
- [ ] Verify the reference initially shows the active scene's associated characters and relevant profiles/relationships.
- [ ] Navigate to a different scene in the manuscript and confirm a linked reference follows the scene while preserving its pane identity and view state.
- [ ] Pin or detach the reference using the existing pane context controls; confirm it remains independent while manuscript context changes.
- [ ] Verify ordinary focus changes do not close the reference, reset the manuscript cursor, or change another pane's selection or scroll position.

## Scene associations and persistence

- [ ] From an Outline scene inspector, assign POV and participating characters using existing association controls; verify the Character workspace reflects those associations.
- [ ] Save, quit cleanly and reopen the project. Verify character fields, plotline association, scene associations, directional relationships and workspace pane state.
- [ ] Open an existing project created before this schema migration. Confirm migration backup/completion, existing character content and identities remain intact.

## P0 subtree conversion (Alpha 128-004 / #120 B33)

- [ ] Convert a Section containing leaf Chapter children into a Chapter with corresponding Scene children. Verify stable identities, order, prose, synopsis, metadata, budgets and existing character/plot associations.
- [ ] Convert it back to a Section and verify the same identities and data remain. Save, close and reopen to compare rendered hierarchy with persisted structure.
- [ ] Repeat with nested Sections and valid leaf descendants.
- [ ] Attempt a conversion whose result would give a Scene descendants. Confirm the operation is rejected with an actionable message and no partial hierarchy, metadata or manuscript changes.
- [ ] Confirm no recursive Scene hierarchy is required for this workflow; Scenes remain leaves for Beta 1 acceptance.

## Regression checks

- [ ] Verify existing panes, mouse-click focus, Ctrl+Backslash pane navigation, manuscript editing, Save/Discard, scratch buffers and existing Story Bible workflows still operate.
- [ ] Verify existing character names, aliases and associations are unchanged after migration and project reopen.
- [ ] Report any discrepancy with project type, exact menu/command sequence, expected/observed result, and whether it reproduces after reopen.

## Automated verification recorded for this package

- Targeted storage tests: character relationship persistence/directionality, character profile migration, subtree conversion round trip, and atomic rejection of incompatible conversion.
- Production PTY journey: create/edit cast, navigate and edit asymmetric matrix relationships, open Character Reference beside Manuscript, retain manuscript focus, save and cleanly quit.
- Formatting check and package smoke tests: see `BUILD-MANIFEST.md`.
- Full T4 workspace/PTY regression: not run for this intermediate Alpha package.
