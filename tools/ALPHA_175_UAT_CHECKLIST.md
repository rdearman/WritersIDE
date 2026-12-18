
## Alpha 175 focused Analytics pane retest

- [ ] Open Analysis in a pane, expand Linguistic Analysis, select a report, then focus a manuscript Editor pane. Confirm the inactive Analytics pane still displays its report hierarchy and selected result rather than a generic placeholder.
- [ ] With a manuscript passage selected, open Selection Readability in Analytics. Confirm the report identifies that passage. Split the workspace and focus another pane; verify the selected-passage report remains in the Analytics pane that owns it.
- [ ] Save and reopen the project. Verify Analytics panes restore their own expansion, selected category/result and view position.
- [ ] Recheck the Alpha 174 Reference Library, Research, Issues and Story Bible inactive-pane workflows, plus the accepted pane content and focus behaviour.

This package contains focused TestBackend and unit regression evidence for Analytics inactive rendering and its pane-local selected-passage snapshot, plus strict terminal Clippy and formatting checks. It is not a full T4 regression or human acceptance. Report any mismatch between visible reports, pane identity and selected passage.
