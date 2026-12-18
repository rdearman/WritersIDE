
## Alpha 177 revision-pane retest

- [ ] Open Revisions in one pane, select a named snapshot and open its diff. Focus a different pane. Confirm the unfocused Revisions pane still shows its selected snapshot and both removed and added text, with the selected hunk visible.
- [ ] Keep an unsaved manuscript change while the revision diff is displayed in another pane. Confirm the diff indicates it is showing the saved revision only and does not overwrite the draft.
- [ ] Return focus to Revisions and verify its selected snapshot/hunk remain available. Use the existing restore/cancel workflow only on synthetic test content; verify explicit cancellation leaves manuscript text unchanged.
- [ ] Recheck the Alpha 176 unfocused Dashboard, Plot Grid, Timeline, Revisions list, Assemblies and Planning Boards; Alpha 175 Analytics snapshot behavior; and Alpha 174 Reference Library, Research, Issues and Story Bible panes.

Focused TestBackend coverage verifies the pane-local selected snapshot and visible old/new diff text while Editor owns focus. The existing production named-snapshot comparison/selective-restore PTY passes (1/1, 12.91 seconds). This is targeted coverage only: no T4 run or human acceptance is claimed.
