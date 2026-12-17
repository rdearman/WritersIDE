# Alpha 161 — focused human retest

Source: latest pushed revision containing the Grammar Undo/Redo status
synchronization. This exploratory package does not have a full T4 result and
does not close any human acceptance gate.

## Grammar review and manuscript focus

- [ ] Open a project with at least two grammar findings in a manuscript Scene,
  plus a separate Outline pane.
- [ ] Start Grammar Check and accept a suggestion. Confirm keyboard focus stays
  in Grammar while the manuscript pane follows and highlights the finding.
- [ ] Confirm the manuscript pane's prior cursor and selection remain intact;
  the diagnostic highlight must not become an editable selection.
- [ ] Press Ctrl+Z while Grammar remains focused. Confirm the source text returns
  to the checked wording and the selected finding visibly returns to Pending.
- [ ] Press Ctrl+Y while Grammar remains focused. Confirm the corrected text
  returns and the finding visibly changes to Accepted.
- [ ] Move to another finding, then save, close and reopen. Confirm the final
  source text persists, the Outline selection is unchanged, and no unrelated
  Scene was edited.
- [ ] Repeat with a manual edit that makes the diagnostic range stale; confirm
  WIDE does not highlight an unrelated range and requests a fresh check.

## Periodic whole-project backup

- [ ] In a disposable synthetic project, set Automatic Backup Preferences to a
  five-minute interval, choose a separate backup destination and enable
  changed-only backups.
- [ ] Leave the project open and idle through the interval. Confirm WIDE shows
  backup progress and then successful completion without requiring project
  close or application exit.
- [ ] Restore the archive using File → Restore Project Backup into a new
  directory. Verify the project opens and contains the expected manuscript.
- [ ] Do not use a private manuscript as a backup test fixture.

## Evidence and limits

- Automated verification includes focused Grammar unit/PTy tests and a
  production periodic-backup PTY that waits for the configured five-minute
  timer, restores the archive into a separate directory, and checks exact text.
- Targeted packaging smoke, sample integrity, launch/clean-exit and checksums
  are recorded in `BUILD-MANIFEST.md` and `VERIFICATION.md`.
- Full T4, Windows Terminal/SSH/tmux human acceptance, backup rotation policy,
  mounted-destination behavior and broader grammar/language coverage remain
  outstanding.
