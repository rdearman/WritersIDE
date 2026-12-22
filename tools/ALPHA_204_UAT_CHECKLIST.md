# Alpha 204 — Scrivener import and destination-safety retest

This package includes the shared modern/legacy Scrivener import corrections,
one-command import, and atomic no-replace publication through the storage
service. Automated checks are not human acceptance.

## Command-line import

From the repository root:

```sh
cargo run -p writers-ide -- import-scrivener \
  "/path/to/source.scriv" "/path/to/new-wide-project"
```

- Import a project whose proposed mapping is fully resolved. Confirm that the
  new destination opens as a usable WIDE project and includes
  `exports/scrivener-import-report.json`.
- Try an existing destination containing a marker file. The command must fail
  without changing or deleting the marker or any project data.
- If an unresolved mapping is reported, confirm the command emits a JSON plan
  with unresolved items and exits nonzero; it must not claim that import
  completed.
- Review the report and warnings for skipped, unsupported or placement-review
  items. Do not infer fidelity from exit code zero alone.

## Existing Scrivener acceptance coverage

- Verify direct and nested front/back matter imports retain valid hierarchy,
  prose, ordering and descendant content.
- Verify a legacy project using `Files/Docs/<ID>.rtf` imports available prose,
  synopses and notes.
- Verify blank binder titles receive a clear proposed title plus a warning.
- Open imported projects and inspect hierarchy, word counts, synopsis, notes,
  supported metadata and output. Save, close and reopen before accepting.
- Confirm the original source project remains unchanged.

The automated read-only collection pass attempted 26 folders: 24 had
inspectable Scrivener manifests and imported to temporary destinations; two
folders had no manifest or project files. The sanitized per-project report is
local at `/tmp/WIDE_Scrivener_collection_import_2026-12-22_final.json`; it
contains no manuscript text or item identities. Broad version and formatting
fidelity remains open for human review.

## Data-preserving destination publication

The CLI now delegates final staging-directory publication to
`story_storage::publish_project_directory`. On Linux this uses an atomic
no-replace rename. The author-facing check remains that an existing destination
must never be overwritten. A storage-level concurrent-destination regression
test covers a destination created immediately before publication.

## Verification limits

Focused CLI import tests and the storage concurrent-destination test pass.
Alpha 203's packaged critical gate stopped at workflow 2 before project
rendering while the process was in Linux `D` state at
`jbd2_log_wait_commit`; this package's critical-gate result is recorded in its
manifest and log. Full T4 and human acceptance remain outstanding.
