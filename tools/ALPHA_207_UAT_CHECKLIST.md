# Alpha UAT 207 — Backup/exit safeguards and Scrivener import

This is an exploratory UAT build. Review `BUILD-MANIFEST.md` and
`CRITICAL-REGRESSION-LOG.txt` for exact revision and automated evidence.
Automated checks do not constitute human acceptance. Full T4 was not run.

## P0: backup, close and exit

- [ ] With a disposable project and an invalid/unavailable backup destination,
  request Quit. Confirm WIDE reports the backup failure and requires an
  explicit choice. Cancel must keep the project open. Explicit Exit Anyway
  must exit without modifying conflicting/external project files.
- [ ] Repeat with Close Project. Cancel must leave the current project open;
  explicit Close Anyway must return to the start screen without losing the
  saved manuscript.
- [ ] Start a backup that remains active for more than 30 seconds. Confirm the
  terminal remains interactive and then offers Cancel or Exit/Close/Open
  Anyway. Retry must not be offered while that worker is still active. Cancel
  the transition, verify the project remains usable, and then exit explicitly.
- [ ] With a valid destination, verify the whole-project backup completes
  before normal close/exit and can be inspected/restored using existing
  project recovery procedures.
- [ ] Reopen each saved project and verify manuscript contents. Do not use
  Exit Anyway when you intend to preserve unsaved changes.
- [ ] If the host reports an uninterruptible filesystem wait, retain the
  diagnostic evidence. WIDE cannot cancel Linux kernel D-state I/O; the
  application timeout is not a guarantee that a blocked kernel operation
  itself has completed.

## Scrivener import (retained functionality in this package)

- [ ] Run `./bin/writers-ide import-scrivener /path/to/source.scriv
  /path/to/new-project` against a new destination. The source must remain
  unchanged. Inspect `exports/scrivener-import-report.json` and resolve every
  warning; an `incomplete` result needs review.
- [ ] Check modern direct/nested front matter and a legacy project using
  `Files/Docs/<ID>.rtf`; verify hierarchy, prose, synopses and notes.
- [ ] Try a pre-existing destination and an unresolved mapping. The command
  must refuse/reject safely, provide diagnostics and leave existing files
  untouched.
- [ ] Save, quit, reopen and compile an imported project. Verify output and
  content rather than relying on the import success message.
- [ ] Review the sanitized collection inventory at
  `docs/SCRIVENER_COLLECTION_IMPORT_RESULTS_2026-12-22.md`; no personal source
  projects are included in this package.

## Verification status

- [ ] Review the exact package manifest, checksum results and critical-gate
  log. A package smoke pass is not a full T4 result.
- [ ] Record host distribution/filesystem, backup target, terminal, observed
  prompt timings, outcome and any process or kernel wait diagnostics.

