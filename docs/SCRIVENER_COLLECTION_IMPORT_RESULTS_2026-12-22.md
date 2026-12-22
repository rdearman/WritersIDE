# Scrivener collection import results — 22 December 2026

This report summarizes a read-only pass over 26 author-owned Scrivener folders. Project names, source paths, manuscript text, metadata values, identifiers and content-bearing diagnostics are intentionally omitted. Imports were written only to isolated temporary destinations.

## Method and limits

- The source manifest and supported document layout were inspected, then the shared Scrivener importer and CLI were used for each folder with a new temporary destination.
- Word counts are Unicode word-token estimates over converted source manuscript text and imported manuscript files. Equal counts are evidence against loss of tokenized prose, but do not prove formatting, hierarchy, synopsis, notes or metadata fidelity.
- `Warnings` and `Unsupported` are importer diagnostic counts. All successful imports are marked `incomplete`; inspect each local project report before accepting a migration. This report does not assert all warnings are benign.
- Source unchanged is reported from before/after fingerprints for successful imports. For folders rejected before import, source integrity was not fingerprint-verified.

## Per-project results

| Ref | Format | Layout | Binder items | Manuscript items | Source words | Imported scenes | Content units | Structural nodes | Imported words | Warnings | Unsupported | Result | Source unchanged |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| P01 | 2.0 | modern-Files/Data | 133 | 104 | 17660 | 72 | 3 | 32 | 17660 | 10 | 1 | Imported (incomplete) | Yes |
| P02 | 2.0 | modern-Files/Data | 34 | 21 | 37081 | 12 | 5 | 7 | 37081 | 8 | 1 | Imported (incomplete) | Yes |
| P03 | 1.0 | legacy-Files/Docs | 22 | 12 | 6625 | 5 | 3 | 7 | 6625 | 10 | 13 | Imported (incomplete) | Yes |
| P04 | 2.0 | modern-Files/Data | 113 | 106 | 93254 | 54 | 44 | 52 | 93254 | 10 | 4 | Imported (incomplete) | Yes |
| P05 | 1.5 | legacy-Files/Docs | 132 | 121 | 8388 | 85 | 2 | 36 | 8388 | 10 | 160 | Imported (incomplete) | Yes |
| P06 | 1.5 | legacy-Files/Docs | 115 | 106 | 3129 | 74 | 2 | 32 | 3129 | 10 | 147 | Imported (incomplete) | Yes |
| P07 | 1.5 | legacy-Files/Docs | 89 | 79 | 4837 | 76 | 1 | 3 | 4837 | 10 | 109 | Imported (incomplete) | Yes |
| P08 | 1.5 | legacy-Files/Docs | 115 | 104 | 0 | 72 | 0 | 32 | 0 | 10 | 162 | Imported (incomplete) | Yes |
| P09 | 2.0 | modern-Files/Data | 39 | 33 | 20936 | 21 | 0 | 12 | 20936 | 6 | 3 | Imported (incomplete) | Yes |
| P10 | 1.5 | legacy-Files/Docs | 158 | 121 | 37482 | 90 | 0 | 31 | 37482 | 10 | 143 | Imported (incomplete) | Yes |
| P11 | 2.0 | modern-Files/Data | 160 | 121 | 37482 | 90 | 0 | 31 | 37482 | 8 | 3 | Imported (incomplete) | Yes |
| P12 | 1.0 | legacy-Files/Docs | 11 | 2 | 0 | 0 | 0 | 2 | 0 | 8 | 17 | Imported (incomplete) | Yes |
| P13 | 2.0 | modern-Files/Data | 96 | 79 | 39284 | 54 | 2 | 25 | 39284 | 8 | 1 | Imported (incomplete) | Yes |
| P14 | 1.5 | legacy-Files/Docs | 115 | 107 | 3252 | 75 | 2 | 32 | 3252 | 10 | 149 | Imported (incomplete) | Yes |
| P15 | 1.0 | legacy-Files/Docs | 138 | 19 | 0 | 10 | 0 | 9 | 0 | 10 | 73 | Imported (incomplete) | Yes |
| P16 | — | — | — | — | — | — | — | — | — | — | — | Rejected: missing .scrivx manifest | Not verified |
| P17 | 2.0 | modern-Files/Data | 56 | 48 | 17155 | 29 | 1 | 19 | 17155 | 8 | 30 | Imported (incomplete) | Yes |
| P18 | 1.5 | legacy-Files/Docs | 136 | 129 | 93362 | 112 | 1 | 17 | 93362 | 10 | 5 | Imported (incomplete) | Yes |
| P19 | — | — | — | — | — | — | — | — | — | — | — | Rejected: missing .scrivx manifest | Not verified |
| P20 | 1.5 | legacy-Files/Docs | 124 | 107 | 65618 | 75 | 2 | 32 | 65618 | 10 | 73 | Imported (incomplete) | Yes |
| P21 | 2.0 | modern-Files/Data | 14 | 4 | 14 | 1 | 0 | 3 | 14 | 8 | 5 | Imported (incomplete) | Yes |
| P22 | 2.0 | modern-Files/Data | 71 | 40 | 6891 | 31 | 0 | 9 | 6891 | 8 | 7 | Imported (incomplete) | Yes |
| P23 | 1.5 | legacy-Files/Docs | 13 | 7 | 16 | 4 | 1 | 3 | 16 | 10 | 9 | Imported (incomplete) | Yes |
| P24 | 2.0 | modern-Files/Data | 160 | 121 | 37482 | 90 | 0 | 31 | 37482 | 8 | 3 | Imported (incomplete) | Yes |
| P25 | 1.5 | legacy-Files/Docs | 67 | 56 | 11 | 36 | 3 | 20 | 11 | 10 | 73 | Imported (incomplete) | Yes |
| P26 | 2.0 | modern-Files/Data | 41 | 3 | 28 | 0 | 1 | 3 | 28 | 8 | 1 | Imported (incomplete) | Yes |

## Summary

- 26 folders inspected: 24 imported to isolated temporary destinations and 2 rejected before import because the Scrivener manifest/project files were absent.
- For all 24 imported projects, normalized source and imported manuscript word-token counts matched. The total estimated words across these imports were 529,987.
- All 24 successful imports are marked incomplete and have warnings and unsupported-item diagnostics. Counts range from 6 to 10 warnings and 1 to 162 unsupported items.
- Fingerprint checks reported unchanged for 24 of 24 imported source projects.
- These results do not establish full Scrivener compatibility or human acceptance. Review the importer-generated report for each migrated project, compare hierarchy, prose, synopsis, notes, supported metadata and formatting, then save and reopen before relying on the migration.
- Two folders could not be imported because they lacked a `.scrivx` manifest and project files; their source integrity was not fingerprint-verified.

## Verification references

- Alpha UAT 204 packages the importer changes at source commit `b29fded77bbd037c9fc95ed72abf189b6f4d3067`.
- Focused CLI integration tests: 7/7 passed; storage concurrent-destination no-replace test: 1/1 passed.
- Package build, launch/sample-open/clean-exit smoke and checksum verification passed. The package critical production gate failed at workflow 2; full T4 was not run. Human acceptance remains pending.
