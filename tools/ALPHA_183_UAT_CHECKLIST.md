# Alpha 183 focused retest

This package includes the shared file-dialog location correction for UAT finding
167-34. Existing image insertion, semantic image removal, compilation, Find
navigation, pane behavior and previous acceptance gates remain subject to the
package's generated checklist.

- [ ] In File → Open Text File, navigate to a nested directory, then cancel.
- [ ] Open Insert → Picture. Confirm it starts in that nested directory.
- [ ] Cancel, open a different file-browser workflow (for example Import or
  Save Buffer As), and confirm it starts in the same last-used directory.
- [ ] Change directories using the directory tree and repeat across two
  different commands. Confirm the last location is shared.
- [ ] Remove or rename the remembered directory outside WIDE, then reopen a
  chooser. Confirm it falls back to that workflow's valid default directory.
- [ ] Quit and relaunch. Directory preference across application restarts is
  not implemented in this correction; verify only if evaluating that optional
  refinement.

Focused Linux verification for this correction: the shared chooser state test
passes, and the production Insert Picture PTY navigates to `pictures`, cancels,
reopens at that location, inserts the PNG, checks rendered semantic deletion
and Undo, saves, reopens the project, and inspects EPUB/DOCX image assets.
These targeted tests do not constitute full T4 regression or human acceptance.
