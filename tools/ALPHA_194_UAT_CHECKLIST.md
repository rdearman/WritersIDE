## Focused retest — character categorical grouping

This checkpoint adds production PTY regression protection; no application
source behavior changed. Existing custom categorical grouping should remain
usable.

- [ ] Open Navigate → Characters, then Characters → Group by Character
      Category… and choose an author-defined Enum field.
- [ ] Confirm each populated category and the Unassigned group are visible.
- [ ] Collapse and reopen a category; verify cast members remain associated
      with the same category and the selected character identity is stable.
- [ ] Confirm ordinary role grouping, flat alphabetical cast and the existing
      dossier/relationship workflows still work.

The production test creates a synthetic cast with two assigned values and one
unassigned character, invokes the actual menu/dialogue, asserts rendered group
labels, collapses and reopens a group, and verifies persisted custom values.
Automated verification is not human acceptance.
