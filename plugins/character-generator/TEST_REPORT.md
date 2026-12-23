# Test Report — Character Generator

Executed tests and results for Phases 1, 1A, 2, 2A, 3 and 3A.

## Summary

| Metric | Value |
|---|---|
| Command | `.venv/bin/pytest -q` |
| Result | **213 passed, 0 failed, 0 skipped** |
| Framework | pytest 8.4.2 + pytest-asyncio 1.5.0 + pytest-cov 5.0.0 |
| Python | 3.12.3 |
| Date | 2026-12-22 |

## Phase 3A (CG-008 / CG-009) regression tests

- `test_cg008_export_interpretations.py` — 6 tests: interpretations present at
  all depths; Markdown/plain-text/JSON exports include them; update on value
  change; all framework interpretations present. Uses the actual export
  workflow.
- `test_phase3a_narrative_quality.py` — 9 tests: structured objectives;
  concrete-objective specificity; depth-specific problem counts; problems span
  domains; context-sensitive generation; competing interests; association
  metadata; edit/lock/delete; objective persistence.

### 20 sample dossiers

`examples/samples/` — 20 randomly generated dossiers (4 genres × 5 depths) with
documented seeds, exported as Markdown and plain text. See
`docs/NARRATIVE_3A_ASSESSMENT.md`.

## Phase 3 (narrative) regression tests

- `test_phase3_narrative.py` — 13 tests: multiple instances; edit/lock;
  depth-controlled counts; structured problem entity; entity persistence;
  entity delete; causal association; contradictions; variant non-mutating;
  variant compare+persist; multiple problems across domains; atomic undo/redo;
  narrative exports.

### 10,000-dossier narrative assessment

`./.venv/bin/python -m character_generator.cli assess --narrative --count 10000`

See `docs/NARRATIVE_ASSESSMENT.md`.

## Phase 2A (CG-006 / CG-007) regression tests

- `test_cg006_cross_framework.py` — 6 tests: MBTI E/I ↔ Big Five extraversion;
  MBTI ↔ temperament; Enneagram Type 5 introversion; extreme-discrepancy rarity;
  independent mode preserves unusual combinations; locked values survive.
- `test_cg007_interpretations.py` — 6 tests: score-band generation; value
  reflection; band boundaries; exports; all continuous frameworks; categorical
  descriptions.

## Phase 2 (personality) regression tests

- `test_phase2_personality.py` — 12 tests: all 16 MBTI types reachable; all 9
  Enneagram types reachable; all 4 temperaments reachable; continuous scores in
  range; unselected frameworks not populated; MBTI dimension consistency;
  Enneagram core desire/fear; editable/lockable/regenerable; persistence;
  exports; custom framework without Python changes; personality coherence.
- `test_tui.py::test_personality_framework_selection` — F7 framework selector.

## Phase 2 batch assessment (10,000 dossiers)

`./.venv/bin/python -m character_generator.cli assess --personality --count 10000`

See `docs/PERSONALITY_ASSESSMENT.md`. All 16 MBTI types, 9 Enneagram types and
4 temperaments reached; all continuous scores within 0–100.

## Phase 1A (CG-002 / CG-003) regression tests

- `test_cg002_locking.py` — 8 tests: composite locking, inherited vs explicit,
  recalc, conflict detection, persistence, undo/redo.
- `test_cg003_coherence.py` — 10 tests: birthplace→nationality/culture, residence
  same-country with migration, country-IDs on every place, nickname derivation,
  preferred-name association, pronoun/birth-year consistency, no adult
  occupation for minors, coherence-mode differences, physique plausibility.

### 10,000-dossier assessment (CG-003 verification)

`./.venv/bin/python -m character_generator.cli assess --count 10000 --modes coherent independent contradictory --locks --lock-count 1000`

See `docs/COHERENCE_ASSESSMENT.md` / `docs/COHERENCE_ASSESSMENT.json`.

## CG-001 regression (UAT defect)

8 additional TUI tests were added to `test_tui.py` after UAT defect CG-001:

- `test_selected_attr_id_uses_supported_api`
- `test_f4_toggle_lock_binding`
- `test_f2_edit_binding`
- `test_f3_generate_field_binding`
- `test_f5_alternatives_binding`
- `test_f6_regenerate_all_binding`
- `test_empty_table_graceful`
- `test_missing_selection_graceful`

These simulate actual keypresses via Textual's `run_test` pilot harness and
guard against the `cursor_row_key` regression (see `KNOWN_ISSUES.md`).

## Test files and coverage mapping

| File | Criterion | Tests |
|---|---|---|
| `test_offline.py` | P1-01, P1-20 | standalone, no WIDE/Textual import, directory confinement, offline generation |
| `test_schema_extension.py` | P1-02 | custom field/category via config: generate, export, persist, validate |
| `test_generation.py` | P1-03 | full dossier, name gen, no LLM/network, birth-year derivation, pronouns↔gender |
| `test_profiles.py` | P1-03, P1-06 | depth selects fields, genre profiles present |
| `test_primitives.py` | P1-05 | integer/decimal range, bounded normal, multiple, weighted, derived, map, template, unknown-type rejection |
| `test_distributions.py` | P1-05 | uniform/balanced/unusual/realistic statistical tests, deterministic PRNG |
| `test_dependencies.py` | P1-05, P1-06 | topological order, cycle detection, bounded normal bounds, hard-constraint rejection, no silent ineligible selection |
| `test_constraints.py` | P1-06 | rule parsing/operators, adult-occupation exclusion for young, arbitrary-code rejection, failed-generation preservation |
| `test_reproducibility.py` | P1-07 | same seed, operation sequence, seed recorded |
| `test_locking.py` | P1-08 | locked field/category/manual survival, locked regeneration raises |
| `test_editing.py` | P1-09 | manual edit, dependent stale-marking, no silent overwrite, clear |
| `test_alternatives.py` | P1-10 | non-mutating, distinct, accept, undoable accept, exhausted signal |
| `test_undo_redo.py` | P1-11 | single edit undo/redo, redo invalidation, single-step generation, duplicate non-mutating, delete restore |
| `test_persistence.py` | P1-12 | round-trip, IDs/locks/provenance, unsupported version, malformed JSON, failure-safe write, dumps/loads |
| `test_export.py` | P1-13 | JSON lossless/machine-readable, Markdown groups, plain text, metric units |
| `test_units.py` | P1-14 | cm/ft-in, kg/lb/stone, °C/°F, non-mutation, no cumulative error, rounding, invalid unit |
| `test_importers.py` | P1-04, P1-17 | CSV/JSON loading + validation, SSA import fixture, invalid sex/count, duplicate aggregation, empty |
| `test_cli.py` | P1-15 | generate JSON/batch/reproducible, alternatives, schema validate, invalid exit code, SSA import, machine-readable stdout |
| `test_tui.py` | P1-16 | app mounts, new-character binding, undo/redo binding, regenerate binding, footer, **CG-001 regression: F2–F6 keypresses, empty table, missing selection**, F7 framework selector |
| `test_cg002_locking.py` | CG-002 | derived/composite attribute locking, inherited vs explicit locks, recalc, conflict detection |
| `test_cg003_coherence.py` | CG-003 | associations, coherence modes, name/geo/age/education coherence |
| `test_phase2_personality.py` | Phase 2 | framework reachability, score ranges, framework selection, edit/lock/regenerate, persistence, exports, custom frameworks |
| `test_cg006_cross_framework.py` | CG-006 | cross-framework coherence (MBTI↔Big Five↔Enneagram↔temperament), independent mode, locks |
| `test_cg007_interpretations.py` | CG-007 | score-band interpretations, boundaries, exports, all frameworks |
| `test_phase3_narrative.py` | Phase 3 | narrative attributes, structured entities, causal associations, contradictions, variants, atomic undo/redo, exports |
| `test_cg008_export_interpretations.py` | CG-008 | interpretation exports across all formats/depths |
| `test_phase3a_narrative_quality.py` | CG-009 | concrete objectives, structured objectives, depth problem counts, context sensitivity, competing interests, dedup |
| `test_entities.py` | P1-18 | UUID validity/uniqueness, entity/relationship round-trip, invalid ID, no name-as-reference, duplicate new ID |
| `test_api.py` | P1-19 | public exports, same engine, no Textual/WIDE (fresh subprocess), full lifecycle |

## Manual / targeted verification (performed)

- `./run.sh generate --depth basic --seed 99 --format json` → exit 0, valid JSON.
- `./run.sh schema validate` → exit 0, "7 categories, 42 attributes".
- `./run.sh alternatives --attribute occupation --count 3` → exit 0.
- `./run.sh data import tests/fixtures/ssa_names.txt --format ssa --json` → exit 0, 8 records.
- Save → reopen → export (JSON/Markdown/plain-text) round-trip verified in-process.
- Headless TUI smoke test (Textual `run_test`): mount, new character, regenerate, undo.

## Notes

- All statistical/distribution tests use fixed seeds and tolerances; none are
  flaky by construction.
- The TUI is exercised via Textual's headless pilot (`run_test`), which is the
  supported automated test approach for Textual apps (no live terminal needed).
- No tests were skipped, weakened or removed to obtain a passing result.
