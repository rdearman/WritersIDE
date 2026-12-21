## Alpha 195 — changes since Alpha 194

- [ ] In a synthetic project with Sections A and B, focus a Chapter in Section A and use the advertised Move Later key. Confirm it becomes a child of Section B, Section B expands, and that exact Chapter remains selected.
- [ ] Press Ctrl+Z once. Confirm the Chapter returns to Section A with its original sibling order; press Ctrl+Y once and confirm it returns to Section B.
- [ ] Repeat after save and project reopen. Confirm the Chapter identity, descendant Scenes, prose, metadata and associations survive both moves.
- [ ] If an intervening structural edit makes history stale, confirm Undo reports a conflict and leaves both hierarchies unchanged.
- [ ] Recheck the existing three-pane author workflow, especially closing a clean Scene pane to reveal Scratch in that same pane. The critical gate had one intermittent failure for this workflow; a standalone rerun passed, so human verification remains required.
- [ ] Recheck the failed-backup Save/Discard/Cancel and Quit workflows. The packaging gate had intermittent startup failures in the close tests; one missing onboarding fixture was corrected, but the exact subsequent gate failure classification remains recorded in the handover.
- [ ] Check `CRITICAL-REGRESSION-LOG.txt` and `BUILD-MANIFEST.md` for the exact critical-gate result. Package smoke tests and a critical-gate failure are reported separately; this exploratory Alpha is not a Beta release candidate.

Automated verification: see `CRITICAL-REGRESSION-LOG.txt` and
`VERIFICATION.md`. Human acceptance remains pending.
