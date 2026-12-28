# Alpha 214 — focused human UAT checklist

**Status:** Exploratory Alpha snapshot. Human acceptance is pending. This is
not a Beta 1 release candidate.

## Changes since Alpha 213

- Character dossiers now expose the standard optional Age/age range,
  Pronunciation, Initials, Pronouns, Occupation/function, Personality,
  Birthplace/origin, Family situation, Education and Formative experience
  fields through the existing typed metadata editor. Existing values are
  preserved and field creation is idempotent.
- The ODS Ranperen importer ignores empty repeated rows used as sheet-layout
  padding. Populated repeated rows above the 100-row expansion bound are
  explicitly reported as unsupported instead of silently truncated.
- The Ranperen mapper recognizes `Conflict / Conflict Type` and persists it
  in the Scene's source metadata.
- A production PTY check now compares the rendered hierarchy column of a
  Chapter moved across Sections against its destination sibling.

## Retest

1. Open Characters and edit a dossier's standard fields, including Gender and
   the newly exposed fields. Save, quit and reopen; check that names, aliases,
   existing dossier content, plotline and relationships remain intact.
2. On a disposable Ranperen workbook copy, run from the repository root:

   ```sh
   test-builds/current-test/bin/writers-ide import-ranperen \
     ranperen/Ranperen_Plotting_Sheet_v20.ods /tmp/wide-ranperen-uat-v20
   ```

   Use a new destination for each run. Existing destinations are refused.
   Review `exports/ranperen-import-report.json`, open the resulting project,
   inspect the Book/Section/Scene structure, cast, plotlines, locations,
   chronology and source notes, then save and reopen it. The import currently
   returns an incomplete status for known chart/layout/cast diagnostics; do
   not treat a created project or matching row counts as a fidelity pass.
3. For a Chapter moved between Sections, verify it appears at the same
   indentation as its destination sibling after movement and after Save,
   Quit and reopen. Check its Scenes and metadata remain beneath it.

## Verification and limitations

- Focused importer tests: ODS repeated-row boundary 1/1; synthetic
  Ranperen import, source immutability and save/reopen 1/1.
- Strict Clippy passed for `story-import` and `story-app`; formatting check
  passed. The character production journey passed 1/1 (53.46 s), and the
  moved-Chapter production PTY passed 1/1 (8.51 s).
- The three supplied Ranperen workbooks were inspected read-only and imported
  only into disposable temporary directories. Their source files were not
  changed or copied into the repository. The ODS chart data is retained as
  source provenance/Research, but WIDE does not render the source charts.
  Name-only dossiers and merged-layout notices remain in the import report.
- The first package-critical 39-workflow gate attempt on `75025061` failed at
  `production_pty_can_explicitly_exit_while_backup_worker_is_stalled`; the
  PTY remained on the editor screen past the prompt check. The same exact
  current-source test then passed four isolated runs (4/4, 2.52–4.34 s).
  This is intermittent suite-context evidence, not a proven application fix
  or a passed gate; the package manifest records the subsequent gate result.
- Full T4 has not been run on this source. The latest full T4 on an earlier
  revision failed; consult the development handover for exact counts and
  classifications. Automated checks do not constitute human acceptance.
