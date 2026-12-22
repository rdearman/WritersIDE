# Alpha UAT 206 — Scrivener import and CLI diagnostics

Build source: exact revision recorded in `BUILD-MANIFEST.md`. This is an
exploratory Alpha snapshot. The critical production gate failed; see
`CRITICAL-REGRESSION-LOG.txt`. Full T4 and human acceptance remain outstanding.

## Command-line import

- [ ] From the package directory, run `./bin/writers-ide import-scrivener
      /path/to/source.scriv /path/to/new-project` using a disposable source
      copy or an author-owned read-only source and a destination that does not
      exist. The source must remain unchanged.
- [ ] Confirm the command prints the import status, source/provenance counts,
      warning or unsupported-item diagnostics when present, and the detailed
      report path. An `incomplete` status must explicitly say review is
      required; do not treat exit code zero as proof of fidelity.
- [ ] Inspect `exports/scrivener-import-report.json` in the new project.
      Reconcile every warning and unsupported item with the source before
      accepting it. Do not retry into the same destination.
- [ ] Retry against a destination containing a marker file. The CLI must
      refuse the destination and leave the marker and existing project data
      unchanged.
- [ ] Exercise an unresolved mapping. Confirm the CLI emits a useful JSON
      mapping plan, exits nonzero, and creates no destination.

## Import content and persistence

- [ ] Import a modern project with direct and nested Front Matter, then inspect
      manuscript hierarchy, prose, synopses, notes, supported metadata and
      ordering. Confirm front-matter warnings identify publication-placement
      review where needed.
- [ ] Import a legacy project using `Files/Docs/<ID>.rtf` and verify prose,
      synopsis and notes are present.
- [ ] Save, close and reopen an imported project. Verify manuscript text and
      outline remain intact, then compile a supported output and inspect it.
- [ ] Confirm generated title overrides are visible and explained when a
      source binder title is blank.

## Collection results and scope

- [ ] Review the anonymous per-project results in
      `docs/SCRIVENER_COLLECTION_IMPORT_RESULTS_2026-12-22.md`. Twenty-four of
      twenty-six folders imported; two lacked Scrivener manifests/project
      files. All 24 successful imports are marked incomplete and need content
      review despite matching normalized word counts and unchanged source
      fingerprints.
- [ ] Treat broad Scrivener version/formatting fidelity as unverified. Do not
      change, migrate or copy author source projects into the package.
