# Alpha 203 — Scrivener import acceptance checklist

This focused checklist covers the shared Scrivener importer correction in
`aa7d8e24` and the resolved-plan command-line import path. Automated checks are
not human acceptance.

## Prepare safely

- Keep each original `.scriv` source unchanged and retain a separate backup.
- Choose a destination directory that does not already exist.
- The command must refuse an existing destination without modifying anything
  inside it.

## Command-line import

From a source checkout, run:

```sh
cargo run -p writers-ide -- import-scrivener \
  "/path/to/source.scriv" "/path/to/new-wide-project"
```

- Confirm a fully resolved proposed import completes in one command.
- Confirm the destination contains a usable WIDE project and an import report.
- Open the destination in WIDE. Check manuscript prose, structure and word
  counts, then save, close and reopen.
- For unresolved binder mappings, confirm the command emits a JSON plan and a
  nonzero exit rather than claiming a completed import.
- `cargo run -p writers-ide -- inspect-scrivener "/path/to/source.scriv"`
  should remain a non-mutating inventory/plan operation.

## Direct and nested front matter

Retest `The Perfect Crime (screenplay)`, `TimeMachine2`, and
`Note-Taking.2nd.Edition` if available:

- Direct `Front Matter / Title Page` content imports and remains available.
- Nested `Front Matter / Manuscript Format / Title Page` content and all
  descendants remain present with valid hierarchy.
- A nested compile-selected matter container produces a placement warning
  explaining that its hierarchy was retained for review.
- Normal manuscript content is still editable and compiles; front-matter
  mapping does not block unrelated manuscript import.
- Verify destination titles, hierarchy, synopses, notes and supported metadata
  against the source. Inspect generated EPUB/DOCX output before accepting
  publication fidelity.

## Legacy layout and blank titles

- Import a legacy project using `Files/Docs/<ID>.rtf` and available synopsis
  and notes sidecars. Confirm visible prose, synopsis and notes survive save,
  quit and reopen.
- When a binder item has a blank title, verify the proposed placeholder is
  clear and the import report warns that the title needs author review.

## Collection results and limitations

A temporary read-only pass attempted all 26 top-level folders in
`fixtures/Listed_Projects/`: 24 were importable and imported to isolated
temporary destinations; two folders had no `.scrivx` manifest or project
files and could not be inspected. Importer fingerprints remained identical
for all 24 inspectable sources. Normalized manuscript word-token estimates
matched after accounting for proposed research mappings. The sanitized
per-project report remains local at
`/tmp/WIDE_Scrivener_collection_import_2026-12-22_final.json`.

Broad Scrivener-version and RTF formatting fidelity remains unverified.
Review import warnings and publication output; do not treat a successful
operation or automated test as acceptance. Full T4 regression was not run for
this package. The package manifest records the actual critical-gate result and
human acceptance remains pending.
