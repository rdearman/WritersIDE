
## Alpha 149 — B31 split selection and failure-safety regression

Please use a disposable project. Alpha 149 extends Alpha 148's split workflow
with a production-terminal test of selection-based splitting and safer
rollback when a concurrent edit is detected.

- [ ] In a Scene containing `The opening passage remains intact.`, use Edit →
  Split Document at Caret or Selection… with no selection. Confirm the
  suggested title is editable and defaults to `Opening (continued)`.
- [ ] In that resulting Scene, select `opening`, invoke the same command, and
  confirm the selected passage is offered as the editable new Scene title.
  Accept and verify the new adjacent Scene is titled `opening`, while the
  selected word is removed from prose and the remaining text appears in the
  correct documents.
- [ ] Save, quit and reopen. Confirm original and new Scene identities,
  hierarchy order, titles and exact prose are preserved.
- [ ] Repeat using formatted prose and check formatting at the split boundary.
- [ ] Verify proportional planned-word targets, inherited synopsis and
  associations, and the pre-split snapshot as described in Alpha 148's
  checklist.
- [ ] Cancel the title prompt and verify no new Scene or content change.
- [ ] If another process or external editor changes the source during a
  failing split, verify WIDE preserves that external edit and retains both
  Scene records for recovery rather than restoring stale content over it.

Automated evidence: application split tests (2/2) cover ordering, metadata,
proportional budgets, snapshots, reopen, invalid UTF-8 boundaries and stale
hash rejection. The production PTY now performs both the caret split and the
selection-as-title split through the actual Edit menu, then reopens and checks
all three Scene records and exact text. Full T4 was not run. Human acceptance
remains open.

**Still incomplete:** merge selected adjacent documents, one-step undo of a
split, and explicit resolution of merge-time metadata/association conflicts.
This package does not claim B31 completion or Beta 1 acceptance.

For the packaged diagnostic entry point, launch diagnostic mode with
`./run.sh --debug`.
