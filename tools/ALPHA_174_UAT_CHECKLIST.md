
## Alpha 174 focused pane-rendering retest

- [ ] Open the Reference Library, select and open a reference document, split the pane, and focus a different pane. Confirm the unfocused Reference Library retains its own selected document, source text and annotations. Return focus and verify its selection remains intact.
- [ ] Open Research and Story Bible in separate registered panes with different records selected. Focus an Editor pane; confirm each inactive pane still shows its own current project records and selected row rather than a generic `… view` placeholder.
- [ ] Open Issues in a pane, select a non-first issue, then focus another workspace. Confirm the issue list and pane-local selection remain visible; focus it again and verify the selected issue is unchanged.
- [ ] Close only a test Scratch pane and confirm the other author-owned panes, contents, selections and focus remain unchanged.
- [ ] Repeat in both split orientations and with at least three panes. Save, quit and reopen; confirm pane registrations and their workspace selections restore.

This package contains targeted renderer changes and focused Linux tests. It is not a full T4 regression and has not received human acceptance.
