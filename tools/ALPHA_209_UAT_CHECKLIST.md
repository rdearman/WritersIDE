# Alpha 209 — focused author retest

This package is an exploratory UAT snapshot from the exact revision named in
`BUILD-MANIFEST.md`. The package's critical regression result is authoritative;
this checklist does not claim a complete T4 pass or human acceptance.

## #126 external text and clipboard

1. Open a disposable project and choose **File → New External Text File…**.
   Save it outside the project, enter text, press Ctrl+S, quit, and confirm the
   external file contains the saved text. Confirm the project manuscript was
   not changed by this operation.
2. Open a manuscript Scene and choose **File → Export Current Scene…**. Confirm
   the Markdown file contains the Scene text, the editor remains open, and a
   second export refuses to overwrite the existing file.
3. With two manuscript panes, select text and use WIDE's **Edit → Copy** and
   **Edit → Paste** to transfer it between panes. Then test the host clipboard
   through Windows Terminal over SSH/tmux. For tmux host copy, enable
   `set -g allow-passthrough on`; host clipboard access also depends on the
   terminal and SSH client's OSC 52 policy. Shift+Insert remains the host-paste
   route when the terminal supports it.

## #126 project resume and proofreading

4. With two recent synthetic projects, edit and discard a change in the first,
   quit, restart, select **Resume Last Project**, and verify the exact project
   path, title and saved text. This UAT remains required even though the
   synthetic critical-gate journey checks this sequence.
5. In a two-error manuscript, open **Review → Spell Check**. Verify the first
   exact text is yellow-highlighted; move to the next error and verify the
   highlight follows it while review focus remains active. Press Escape and
   verify the temporary highlight clears and the original author pane regains
   focus.
6. In Characters, verify canonical Full Name remains distinct from Preferred
   Name; edit aliases, physical description and background, then save, quit
   and reopen to check the values.

## Known limits

- Full manuscript export is available through the existing Markdown compile
  workflow; this package's new direct export action is for the focused Scene.
- Windows Terminal/SSH clipboard interoperability cannot be confirmed by the
  Linux PTY test. WIDE's internal cross-pane clipboard and tmux OSC 52 wrapping
  are separately tested.
- The exact full T4 result is not green: revision `a1f36084` completed the
  workspace phase (1,423 passed, 4 ignored) and PTY phase (253 passed, 12
  failed, 1 ignored). Two failures cover deferred B34 recursive Scenes; ten
  other cases passed individual reruns but remain suite-context-sensitive.
  No T4 pass is claimed for this package revision.
- Automated checks do not close human acceptance findings. Report the tested
  package revision, terminal/multiplexer, exact key sequence, visible result,
  and whether the outcome persisted after reopening. Do not attach private
  manuscript content.
