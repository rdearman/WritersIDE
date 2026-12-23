# Character Generator — Implementation Plan

**Status:** Phases 1, 1A, 2, 2A and 3 complete. Phase 4+ out of scope.
**Directory:** `plugins/character-generator/` (mandatory boundary; everything below is relative to it).

## 1. Environment

- Python 3.12.3 (system), isolated venv at `.venv/` (all deps inside the boundary).
- Pinned dependencies (tested versions, installed into `.venv`):
  | Package | Version | Purpose | Licence |
  |---|---|---|---|
  | textual | 8.2.8 | TUI | MIT |
  | PyYAML | 6.0.5 | YAML schema/rules/datasets | MIT |
  | pytest | 8.4.2 | tests | MIT |
  | pytest-cov | 5.0.0 | coverage | MIT |
  | rich | 15.0.0 | (textual dep) terminal rendering | MIT |
  | coverage | 7.18.0 | (pytest-cov dep) | Apache-2.0 |
- No WIDE dependency, no database, no network at runtime.

## 2. Requirements traceability (Phase 1 acceptance criteria → work items/tests)

| Criterion | Work items | Test evidence |
|---|---|---|
| P1-01 standalone Linux install, no WIDE/DB | venv + `run.sh`; pure-Python package | `tests/test_offline.py`, manual UAT step 1 |
| P1-02 custom field/category w/o code changes | dynamic schema loader + service + export | `tests/test_schema_extension.py`, UAT step 8 |
| P1-03 starter dossier offline; depth profiles; 4 genre examples | bundled schema/datasets/profiles/rules | `tests/test_generation.py`, `tests/test_profiles.py`, UAT steps 1-3 |
| P1-04 CSV/YAML/JSON load+validate; errors w/o partial damage | dataset registry + importers | `tests/test_datasets.py`, `tests/test_importers.py`, UAT step 11 |
| P1-05 primitives + probability modes | engine primitives | `tests/test_primitives.py`, `tests/test_distributions.py` |
| P1-06 deps ordered, cycles diagnosed, bounded; hard/soft constraints | dependency graph + rules | `tests/test_dependencies.py`, `tests/test_constraints.py` |
| P1-07 reproducible generation (cross-process) | seeded PRNG + stable ordering + provenance | `tests/test_reproducibility.py` |
| P1-08 locked fields/manual values survive regeneration | service lock/regenerate | `tests/test_locking.py` |
| P1-09 manual edits; dependent stale-marking | service edit + dependency review | `tests/test_editing.py` |
| P1-10 alternatives cancel/accept; acceptance undoable | service alternatives | `tests/test_alternatives.py` |
| P1-11 undo/redo single + atomic multi-field; duplicate non-mutating | service transaction/snapshot | `tests/test_undo_redo.py`, `tests/test_duplicate.py` |
| P1-12 save/reopen round-trip; failure-safe writes; versioning | persistence store | `tests/test_persistence.py` |
| P1-13 JSON/MD/plain-text export | export module | `tests/test_export.py` |
| P1-14 metric canonical + display conversion; repeat toggles | units module | `tests/test_units.py` |
| P1-15 CLI batch, alternatives, import, schema validate; exit codes + JSON stdout | `cli.py` | `tests/test_cli.py` |
| P1-16 TUI keyboard-only ops | `tui/` | `tests/test_tui.py` (Textual pilot) + UAT steps |
| P1-17 public name importer (SSA) + fixture | `importers/ssa.py` | `tests/test_importers.py` |
| P1-18 stable entity IDs + reference/relationship model | models/entity, persistence | `tests/test_entities.py` |
| P1-19 documented Python API, same engine, no WIDE | public package API | `tests/test_api.py` |
| P1-20 confined to authorised dir | `.gitignore` venv, no external writes | documented |
| P1-21 docs, examples, data/licence inventory, test cmds, UAT checklist | docs + examples | files present |
| P1-22 evidence of outcomes, explicit failures/skips/limitations | TEST_REPORT.md, KNOWN_ISSUES.md | maintained |

## 3. Module layout

```
character_generator/
  __init__.py            # public API re-exports + __version__
  models/                # schema, values, entity, project, units, validation
  engine/                # rng, primitives, probabilities, rules, dependency, generator
  providers/             # dataset records, registry, manifest, loaders
  service/               # application service: commands, transactions, undo/redo
  persistence/           # versioned JSON store (atomic), export (json/md/txt), migration
  importers/             # csv/json/ssa importers (offline-capable)
  cli.py                 # argparse CLI
  tui/                   # Textual app + screens
schemas/  rules/  profiles/  data/  tests/  docs/  examples/
```

## 4. Key design decisions (documented in ARCHITECTURE.md)

1. **Canonical units are metric**; display conversion computed on-the-fly from canonical value each render, so repeated toggles cannot accumulate error (P1-14).
2. **Values carry provenance + lock + unset flags**; an unset field is distinct from zero/false/empty/blank (spec §4.1).
3. **Probability modes** (spec §5.2): `realistic` = source weights unchanged; `balanced` = weight^0.5; `uniform` = equal; `unusual` = 1/weight (epsilon-guarded). Documented and statistically tested (P1-05).
4. **Deterministic ordering**: all random draws iterate over sorted/insertion-ordered collections; no unordered-set iteration. Seeded PRNG isolated from global state (P1-07).
5. **Rule language** is declarative YAML with whitelisted operators; never evaluates Python/shell; unknown fields/operators rejected with locations (P1-06).
6. **Undo/redo** = atomic snapshots per operation; multi-field regeneration is one step; new edit after undo clears redo (P1-11).
7. **Starter datasets are author/curator-defined** (weights are creative, not demographic estimates); SSA importer targets the public national babynames format (name,sex,count). Live SSA data NOT downloaded during development (network optional); fixture-tested (P1-17).
8. **Atomic saves**: temp sibling + `os.replace`; failure keeps last valid file; no silent overwrite of concurrent changes (P1-12).

## 5. Increment order

1. models (schema/values/entity/project/units/validation)
2. providers (dataset + registry + loaders) + engine (rng/primitives/probabilities/rules/dependency/generator)
3. service (commands/transactions/undo-redo)
4. persistence (store/export/migration) + importers
5. CLI + TUI
6. starter schema/rules/profiles/datasets + tests + docs

## 6. Verification commands

- `.venv/bin/pytest -q` — full plugin test suite (serial).
- `.venv/bin/python -m character_generator.cli --help`
- `./test.sh` — regression launcher.
- `./run.sh` — TUI launcher.

## 3. Phase 2A (CG-006 / CG-007) and Phase 3 traceability

| Requirement | Work items | Test evidence |
|---|---|---|
| CG-005 Ctrl+Y redo | verify + regression | `test_tui.py::test_undo_redo_full_sequence_via_keyboard` |
| CG-006 cross-framework coherence | `boost_tags`/`penalize_tags` rule actions, `trait:` tags, `range_map` primitive, `rules/cross_framework.yaml`, schema `depends_on` | `test_cg006_cross_framework.py` |
| CG-007 interpretations | `score_band` primitive, `data/score_bands.yaml`, interpretation attributes, export rendering | `test_cg007_interpretations.py` |
| P3 narrative attributes | 16 repeated categories + datasets + depth config | `test_phase3_narrative.py` |
| P3 structured entities | `Entity.owner_id`, `generate_personal_problem`, `create_narrative_entity` | `test_phase3_narrative.py` |
| P3 causal associations | `rules/narrative.yaml` + `weight_multiplier` on `multiple` | `test_phase3_narrative.py::test_causal_association_poverty_fear` |
| P3 contradictions | `contradictions` dataset + comprehensive depth | `test_phase3_narrative.py::test_internal_contradictions_generated` |
| P3 context-sensitive ops | `generate_related_entity`, `generate_narrative_instance` | `test_phase3_narrative.py` |
| P3 variants | `create_variant`, `variant_source_id`, `compare_variants` | `test_phase3_narrative.py::test_character_variant_does_not_mutate_source` |
| P3 exports | narrative entity headings in MD/txt, structured JSON | `test_phase3_narrative.py::test_narrative_in_exports` |
| P3 assessment | `assess_narrative`, `assess --narrative` | `docs/NARRATIVE_ASSESSMENT.md` |
