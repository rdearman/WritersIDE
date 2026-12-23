# UAT Checklist — Character Generator (Phase 1)

Human acceptance testing instructions. Automated tests do not close the human
acceptance gate; the author performs these steps and records the outcome.

## Prerequisites

- Linux machine with Python 3.11+.
- A terminal (the TUI is keyboard-first; mouse optional).

## Setup

```bash
cd plugins/character-generator
python3 -m venv .venv
.venv/bin/pip install -e '.[dev]'
```

## Acceptance sequence

| # | Step | Expected | Criterion |
|---|---|---|---|
| 1 | Run `./run.sh` | TUI launches; a Basic contemporary character appears with name, age, gender, etc. | P1-01, P1-03 |
| 2 | Navigate all categories with **Tab/arrows only** (no mouse) | Selected row and focus indicator visible on small terminal | P1-16 |
| 3 | Select given name and age; press **F4** to lock each | Both show `L` in the Locked column | P1-08 |
| 4 | Press **F2** on preferred name, type a value, Enter; repeat for nickname independently | Preferred name and nickname hold different values | P1-09, spec §7 |
| 5 | Press **F6** (regenerate all) | Locked given name and age survive; other unlocked fields change | P1-08 |
| 6 | Press **F2** on age; change it substantially (e.g. 17 → 65) | Dependent fields (birth year, occupation) are marked for review (`!`), values preserved | P1-09 |
| 7 | Select occupation; press **F5**; choose Cancel | Character unchanged | P1-10 |
| 8 | Press **F5** again; select an alternative; Accept; then **Ctrl+Z**, then **Ctrl+Y** | Alternative accepted; undo restores; redo reapplies | P1-10, P1-11 |
| 9 | (Optional) verify metric/imperial via code/CLI: generate a character and check stored `height` remains `cm`; see `test_units.py` | Canonical value unchanged after display conversion | P1-14 |
| 10 | Add a custom attribute+category to `schemas/basic.yaml` (or a new schema file); `./run.sh schema validate`; reload; generate/edit it | New field appears in UI/export/persistence without code changes | P1-02 |
| 11 | Press **Ctrl+S**; enter a path; close and reopen with **Ctrl+O** | Locks, Unicode values, custom attributes and IDs preserved | P1-12 |
| 12 | Press **Ctrl+E**; export as `.json`, `.md`, `.txt`; inspect files | Values grouped by category; JSON machine-readable | P1-13 |
| 13 | Run `./run.sh generate --count 5 --depth basic --format json --seed 1` twice; diff outputs | Generated field values identical both times (IDs differ) | P1-07, P1-15 |
| 14 | Run `./run.sh data import tests/fixtures/ssa_names.txt --format ssa --json` | 8 records imported; then test a malformed file → useful error, non-zero exit | P1-04, P1-17 |
| 15 | Run `./run.sh schema validate --json` | JSON output, exit 0 | P1-15 |
| 16 | Small terminal (~24×80): scroll, search (Ctrl+F), Escape to cancel dialogs, unsaved-change behaviour | No destructive shortcut fires in text input; focus restored after dialog close | P1-16 |

## Phase 1A acceptance sequence (CG-002 / CG-003)

| # | Step | Expected | Criterion |
|---|---|---|---|
| 17 | Generate a comprehensive character; lock **Full display name** (F4) | Given name and surname also become locked (inherited); shown with `L` | CG-002 |
| 18 | Lock **surname** independently first, then lock full name, then unlock full name | Surname stays locked (explicit); given name unlocks | CG-002 |
| 19 | Unlock full name, edit **given name** (F2) | Full display name recomputes to match the new given name | CG-002 |
| 20 | Lock **birth year**; press F6 (regenerate all) | Age survives (birth-year composite protects it) | CG-002 |
| 21 | Generate several comprehensive characters | Names match gender; nationalities/birthplace/residence/languages cluster with cultural locale; occupations match age and education; no unrelated nicknames | CG-003 |
| 22 | Set coherence mode to `independent` and `contradictory` via profile/CLI; compare | `contradictory` produces the most unusual combinations; `coherent` the most consistent | CG-003 |
| 23 | Run `./run.sh assess --count 1000 --modes coherent independent contradictory --locks` | Report prints structural inconsistencies = 0, age/occupation violations = 0, locked preservation = 100% | CG-003 |

## Phase 2 acceptance sequence (personality generation)

| # | Step | Expected | Criterion |
|---|---|---|---|
| 24 | Launch `./run.sh`; navigate to the Personality, Temperament, Character, Social and MBTI categories | Personality categories appear; generated fields display with concise descriptions | P2 |
| 25 | Press **F7**; toggle frameworks (Enter to confirm) | Only selected frameworks' attributes appear; unselected frameworks are absent | P2 |
| 26 | Generate a comprehensive character with all frameworks | MBTI type + 4 dimensions, Big Five/HEXACO/Dark Triad scores (0–100), Enneagram type + desire/fear, temperament appear | P2 |
| 27 | Regenerate repeatedly (F6 / F3) | Different types/scores appear; all 16 MBTI, 9 Enneagram and 4 temperaments are reachable across runs | P2 |
| 28 | Edit, lock and regenerate a personality field (F2/F4/F3) | Edit works; locked value survives regeneration; unlock then regenerate changes it | P2 |
| 29 | Press **Ctrl+Z**/**Ctrl+Y** | Undo/redo works for personality edits | P2 |
| 30 | Save (**Ctrl+S**), reopen (**Ctrl+O**), export (**Ctrl+E**) | Personality attributes and framework selection persist; appear in JSON/Markdown/plain-text | P2 |
| 31 | Add a custom framework via schema+dataset+profile (no code); `./run.sh schema validate`; generate | New framework attributes appear without Python changes | P2 |
| 32 | Run `./run.sh assess --personality --count 10000` | Report shows 16 MBTI, 9 Enneagram, 4 temperaments reached; scores within 0–100 | P2 |

## Phase 2A acceptance sequence (CG-006 / CG-007)

| # | Step | Expected | Criterion |
|---|---|---|---|
| 33 | Generate several comprehensive characters with all frameworks | MBTI E/I matches Big Five extraversion; introverts have low extraversion; Enneagram Type 5 favours introversion; extreme discrepancies are rare | CG-006 |
| 34 | Set coherence mode to `independent`/`contradictory`; regenerate | Unusual framework combinations appear more often | CG-006 |
| 35 | Inspect personality interpretation fields (detailed depth) | Each continuous dimension shows a band label + description matching its score | CG-007 |
| 36 | Edit a score (e.g. conscientiousness) and regenerate its interpretation | Interpretation updates to match the new value | CG-007 |
| 37 | Export as JSON/Markdown/plain text | Interpretations appear alongside typed scores | CG-007 |

## Phase 3 acceptance sequence (narrative generation)

| # | Step | Expected | Criterion |
|---|---|---|---|
| 38 | Generate a comprehensive character | Desires, ambitions, fears, obligations, formative experiences, secrets, temptations and contradictions all populated with multiple instances | P3 |
| 39 | Press **F8** (new problem) several times | Structured problem entities appear with severity/urgency/domain; multiple domains across characters | P3 |
| 40 | Edit/lock/delete a narrative attribute or problem entity | Editing, locking and deletion work; undo/redo restores | P3 |
| 41 | Press **F9** (new variant); edit the variant | Variant has a new ID; source character unchanged | P3 |
| 42 | Generate a secret/temptation associated with a selected problem (via API/CLI) | Related entity links to the problem; persisted and exported | P3 |
| 43 | Export the complete dossier | Structured problems appear as headings with labelled attributes; JSON preserves IDs and links | P3 |
| 44 | Run `./run.sh assess --narrative --count 10000` | Report shows 0 structural inconsistencies, 0 duplicates, all 16 narrative attributes reachable | P3 |

## Phase 3A acceptance sequence (CG-008 / CG-009)

| # | Step | Expected | Criterion |
|---|---|---|---|
| 45 | Generate a standard-depth character with Big Five/MBTI; export as Markdown/plain-text/JSON | Interpretations appear alongside scores; JSON preserves both typed score and interpretation | CG-008 |
| 46 | Edit a personality score and re-export | Interpretation updates to match | CG-008 |
| 47 | Generate comprehensive characters across genres | Concrete objectives (not abstract motives) appear with obstacles, stakes and willingness to compromise | CG-009 |
| 48 | Generate characters at each depth | Problem counts match depth (minimal 0, comprehensive 4–7); no duplicate problems within a character | CG-009 |
| 49 | Generate an unemployed (or low-income) character vs a baseline | Financial/career problems are more common, but not exclusive | CG-009 |
| 50 | Generate comprehensive characters | Competing interests appear as creative tensions | CG-009 |
| 51 | Edit, lock, delete a problem; regenerate | All operations work; undo/redo restores | CG-009 |
| 52 | Review `examples/samples/` (20 dossiers, documented seeds) | Readable Markdown/plain-text exports across genres/depths | CG-009 |

## Record

For each step, record Pass / Fail / N/A and any notes. Report defects to the
development team; do not alter acceptance criteria.

## Signature

- Tester: ____________________
- Date: ____________________
- Outcome: Phase 3A accepted / not accepted
