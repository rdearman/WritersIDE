# Alpha 132 — Character authoring UAT

This focused corrective build addresses Alpha 131 findings 131-002, 131-003 and 131-004 from #105 / #121. Human acceptance remains pending. This is an exploratory Alpha package; full T4 regression was not run.

## Character menu and empty cast

- [ ] Open **Navigate → Characters** in a project with no characters. Confirm the cast list is empty and its instructions identify the visible **Characters** menu.
- [ ] Confirm the contextual **Characters** menu appears while the Characters workspace is active and is absent from unrelated workspaces.
- [ ] Use **Characters → New Character** to create two characters without using command search or internal commands.
- [ ] Use **Characters → Character Relationship Matrix** and **Characters → Character Profiles** to move between the two authoring views.

## Character inspector

- [ ] Select each character, press Tab to focus its inspector, and use Up/Down to select visibly marked dossier fields.
- [ ] Press Enter to edit text fields using the normal text editor; verify multiline text, Escape cancellation and save behavior.
- [ ] Edit role using the choice list. Edit Primary plotline using the plotline selection list, including the None option.
- [ ] Confirm the inspector shows human-readable field names and no `field | value` instructions or identifiers such as `primary_plotline_id`.
- [ ] Use Tab to return to the cast list and verify selection remains on the same character.

## Directional relationships

- [ ] Open the Relationship Matrix from the Characters menu. Use arrows to select an off-diagonal cell and Enter or Tab to focus its detail fields.
- [ ] Create A → B and edit its public relationship, private attitude, hidden agenda, leverage, trust and notes as needed.
- [ ] Select B → A and enter different values. Verify reciprocal details identify the reverse direction and remain independent.
- [ ] Use Escape to return from relationship fields to the matrix, then Escape again to return to character profiles.

## Persistence

- [ ] Save, quit WIDE, reopen the same project and verify both character dossiers, primary plotline assignment and both asymmetric relationship directions.
- [ ] Verify the current-test launcher starts Alpha 132 and the package manifest identifies its exact source revision and verification evidence.

## Report

For any failure, record the menu sequence, selected field or relationship direction, expected and observed text, and whether the failure persists after reopening. Do not include private manuscript text or local paths in public reports.
