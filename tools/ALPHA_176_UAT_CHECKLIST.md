
## Alpha 176 registered-workspace pane retest

- [ ] Keep Analytics/Outline/Characters/Manuscript panes visible while moving focus. Confirm Analytics retains its report selection and captured passage independently.
- [ ] Place Dashboard, Plot Grid and Timeline in separate panes; focus another pane and confirm each still shows project status, plot/scene rows and chronology state rather than a generic workspace label.
- [ ] Place Revisions, Assemblies and Planning Boards in separate panes. Confirm the visible revision label, assembly and board contents belong to each pane's selected project view after focus moves.
- [ ] Recheck Alpha 175's inactive Analytics report and selection-readability snapshot, plus Alpha 174 Reference Library, Research, Issues and Story Bible rendering.
- [ ] Repeat a focus transfer and project reopen; ensure the editor remains the input target only when focused, and unfocused views do not borrow another pane's selection identity.

The new workspace rendering has focused TestBackend coverage for Dashboard, Plot Grid, Timeline, Revisions, Assemblies and Planning Boards, with a separate Analytics-pane regression. It is not a full T4 regression or human acceptance. If a pane still displays a generic placeholder, record its workspace, pane layout, focused pane and visible title.
