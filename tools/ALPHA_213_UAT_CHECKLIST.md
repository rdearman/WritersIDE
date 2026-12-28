# Alpha UAT 213 — focused acceptance checklist

## Whole-manuscript Markdown export

1. Open a project with prose in multiple Scenes.
2. Choose **File → Export Manuscript as Markdown…** or search for “export
   manuscript” in the command palette.
3. Choose the destination and output filename, then confirm.
4. Verify the file contains all included Scene prose in manuscript order and
   that the existing editor/Outline remains open.
5. Reopen the project and verify its original manuscript documents were not
   changed by export.
6. Try a destination that already exists. Confirm the existing output stays
   untouched until the explicit overwrite confirmation.

The command delegates to the existing Markdown compile service; it does not
add a second renderer. **File → Export Current Scene…** remains the direct
single-document copy workflow. The production PTYs for both workflows pass.

## P0 project-close and backup regression

Use a disposable synthetic project. Exercise Close Project with a delayed
project-state check and with a backup destination made unavailable. Verify
the interface remains responsive, Escape cancels the close decision, Ctrl+Q
provides an explicit no-save exit while the check is pending, and backup
failure offers clear retry/cancel/explicit-exit choices. Never inject these
failures into an author project.

## Historic #126 findings to retest

- Discard unsaved edits, restart, then Resume Last Project; confirm exact
  project path, title and saved text.
- Navigate multiple Spell Check findings; confirm the yellow manuscript
  highlight follows each selected finding and is removed after Escape.
- Test app copy/paste through Windows Terminal → SSH → tmux. OSC 52 requires
  host-terminal permission and tmux `set -g allow-passthrough on`; WIDE's
  internal clipboard and host clipboard are separate.
- Edit Character dossier values and verify they remain on the intended
  character after repeated edits and reopening.

## Verification and release status

- Critical production gate: 37/37 workflows passed, zero failures and zero
  ignored cases on the exact packaged source.
- Whole-manuscript export PTY and current-Scene export PTY: 1/1 each.
- Release build, sample databases, package integrity, checksum verification,
  launcher/sample-open/clean-exit, debug-sidebar and prefix create/restore
  smokes passed.
- Full workspace + production PTY T4 was not run for this package.
- Human acceptance remains pending; automated verification is not acceptance.

