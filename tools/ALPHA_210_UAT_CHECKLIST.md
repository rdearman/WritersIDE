# Alpha 210 UAT checklist

This package contains the P0 project-close preflight correction from
`7f527188f0899660f83506bd93f5019ac7830011` plus the checklist/documentation
checkpoint that follows it. Confirm the exact packaged revision and critical
gate status in `BUILD-MANIFEST.md` and `CRITICAL-REGRESSION-LOG.txt`.

## P0 project save, backup and exit

Use a disposable synthetic project, never the only copy of an author
manuscript.

- [ ] File → Close Project shows a visible “Checking project state” status
  while the read-only project/file check runs. WIDE remains responsive.
- [ ] Press Escape during that check. The project remains open, the manuscript
  identity and contents remain intact, and ordinary authoring input resumes.
- [ ] Retry Close Project after a cancelled check. It starts a fresh check;
  it does not route commands to another document or silently close.
- [ ] With an unsafe backup destination configured, verify the failed backup
  offers Retry, Close Anyway and Cancel Close. Cancel leaves the project open.
- [ ] Choose Close Anyway explicitly. Confirm WIDE closes and the saved
  manuscript bytes and project database remain readable and unchanged.
- [ ] During the pending state, press Ctrl+Q. WIDE exits without attempting
  further project writes; reopen the project and verify the saved content.
- [ ] If project-state inspection fails, verify the explicit “Close without
  save” choice and Escape cancellation. Do not interpret a failed check as a
  clean project.

The new delayed-check PTY validates UI responsiveness and explicit exit using
a controlled delay. It does not reproduce an uninterruptible kernel I/O wait.
WIDE cannot cancel a syscall already stuck in Linux kernel `D` state. Retest
the synthetic safeguards on the filesystem implicated in the author's report.

## Previously reported Alpha 208/209 workflows for retest

- [ ] Discard changes, restart, select Resume Last Project, and verify the
  exact project path/title and saved manuscript—not another recent project.
- [ ] In Spell Check, follow the first and subsequent findings; the yellow
  manuscript highlight must move to the exact current occurrence while the
  review activity retains focus, then disappear on Escape.
- [ ] In the Characters workspace, edit canonical/preferred names, aliases,
  gender and dossier fields; verify grouping, associations and save/reopen.
- [ ] In three panes, edit manuscript, Characters and Scene Metadata, switch
  focus repeatedly, and confirm cursor, selection, viewport, buffer identity
  and unsaved prose are preserved.
- [ ] Copy/paste between manuscript panes and to the desktop clipboard in the
  author's Windows Terminal → SSH → tmux setup. For OSC 52 passthrough, tmux
  needs `set -g allow-passthrough on` and the terminal must permit OSC 52.
- [ ] Use Write or Die Kamikaze mode. Check the visible countdown/warning,
  repeated one-word penalties, stop-on-typing, completion and a second
  challenge; verify pre-existing prose is untouched.
- [ ] Move Chapters across Sections and verify their hierarchy indentation,
  descendants, metadata and persistence. Retest cross-parent keyboard moves.
- [ ] Compile publication profiles with different Section/Chapter/Scene
  heading visibility and independent TOC inclusion; verify prose remains
  included when headings are hidden.
- [ ] Create a new external text file and export the focused Scene. Verify
  exact external bytes, no overwrite, and continued access to the source.

For the external text/clipboard, dossier and earlier hierarchy steps, also
refer to `tools/ALPHA_209_UAT_CHECKLIST.md`.

## Automated verification and limits

- Exact source `7f527188f0899660f83506bd93f5019ac7830011`: serial critical
  production PTY gate passed 37/37, 0 failed, 0 ignored (847.38 seconds).
- Focused storage inspection test passed 1/1; terminal close-flow group passed
  3/3; strict Clippy for `story-storage`, `story-app`, and terminal all targets
  passed. Formatting, Python syntax, and scoped diff checks passed.
- Full workspace/production-PTY T4 has not been run on this revision. The
  critical gate is not T4, and automated passes do not constitute human
  acceptance.
- Known residuals: an uninterruptible kernel I/O wait itself cannot be
  cancelled by WIDE; the pending inspection runs in a background worker.
  Windows/macOS behavior and the author's exact storage failure remain human
  retest requirements.
