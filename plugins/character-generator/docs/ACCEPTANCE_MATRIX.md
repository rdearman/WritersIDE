# Phase 1 + Phase 1A Acceptance Matrix

Maps each mandatory acceptance criterion (spec §15.1) plus the Phase 1A
(CG-002/CG-003) requirements to implementation and test evidence.

| ID | Criterion | Automated evidence | Manual evidence | Status |
|---|---|---|---|---|
| P1-01 | Clean isolated install runs standalone on Linux without WIDE/DB | `test_offline.py` (no Textual/WIDE/DB import in fresh process; offline generation) | UAT step 1 | ✅ |
| P1-02 | Custom field/category available to generation/UI/edit/validation/persistence/export w/o code | `test_schema_extension.py` | UAT step 10 | ✅ |
| P1-03 | Starter data → useful basic dossier offline; depth selects fields; 4 genre examples | `test_generation.py`, `test_profiles.py`; `profiles/default.yaml` | UAT steps 1–3 | ✅ |
| P1-04 | CSV/YAML/JSON load+validate; errors w/o partial damage | `test_importers.py`, `test_dependencies.py` | UAT step 14 | ✅ |
| P1-05 | Primitives + probability modes validated & statistically tested | `test_primitives.py`, `test_distributions.py` | — | ✅ |
| P1-06 | Deps ordered, cycles diagnosed, bounded; hard/soft constraints | `test_dependencies.py`, `test_constraints.py` | UAT step 6 | ✅ |
| P1-07 | Reproducible generation incl. across processes | `test_reproducibility.py`, `test_cli.py::test_generate_reproducible_across_processes` | UAT step 13 | ✅ |
| P1-08 | Locked fields/categories & manual values survive all regeneration | `test_locking.py` | UAT steps 3, 5 | ✅ |
| P1-09 | Manual edits; dependency marks stale, no silent overwrite | `test_editing.py` | UAT steps 4, 6 | ✅ |
| P1-10 | Alternatives generate/cancel/accept; cancel intact, accept undoable | `test_alternatives.py` | UAT steps 7–8 | ✅ |
| P1-11 | Undo/redo single + atomic multi-field; duplicate non-mutating | `test_undo_redo.py` | UAT step 8 | ✅ |
| P1-12 | Save/reopen round-trip; failure-safe writes; versioning; malformed input | `test_persistence.py` | UAT step 11 | ✅ |
| P1-13 | JSON/MD/plain-text export; JSON documented, machine-readable, lossless | `test_export.py` | UAT step 12 | ✅ |
| P1-14 | Metric canonical storage + display conversion; rounding; repeat toggles | `test_units.py` | UAT step 9 | ✅ |
| P1-15 | CLI batch/alternatives/import/schema-validate w/o TUI; exit codes + JSON stdout | `test_cli.py` | UAT steps 13–15 | ✅ |
| P1-16 | TUI keyboard-only generation/selection/edit/lock/alternatives/regenerate/undo/redo/save/open/export; focus & menus | `test_tui.py` (headless pilot) | UAT steps 2, 16 | ✅ |
| P1-17 | Real public name-file importer tested against fixtures; provenance/licensing + acquisition | `test_importers.py` (SSA), `DATA_SOURCES.md` | UAT step 14 | ✅ |
| P1-18 | Stable entity IDs + extensible reference/relationship representation persist safely | `test_entities.py` | — | ✅ |
| P1-19 | Documented Python API uses same engine, no WIDE dependency | `test_api.py` | — | ✅ |
| P1-20 | Behaviour within authorised dir; no WIDE integration/repo-wide changes/global installs | `test_offline.py::test_confined_to_directory`; `.venv` isolated | — | ✅ |
| P1-21 | README, examples, schema/rules docs, data/licence inventory, test commands, UAT checklist | Files present (README, ARCHITECTURE, DATA_SOURCES, KNOWN_ISSUES, UAT-CHECKLIST, examples/) | — | ✅ |
| P1-22 | Claimed outcomes have evidence; failures/skips/limitations/missing data recorded | `TEST_REPORT.md`, `KNOWN_ISSUES.md`, `DATA_SOURCES.md` | — | ✅ |

## Phase 1A (CG-002 / CG-003) acceptance

| ID | Criterion | Automated evidence | Status |
|---|---|---|---|
| 1A-01 | Schema-driven dependency locking: locking a composite protects constituents; inherited vs explicit locks distinguished; unlock preserves independent constituent locks | `test_cg002_locking.py` | ✅ |
| 1A-02 | Derived attributes recalculated when sources change; conflicting locked values detected | `test_cg002_locking.py` (recalc, conflict detection) | ✅ |
| 1A-03 | Author-defined display-name override supported (edit full_name directly with force) | `test_cg002_locking.py::test_derived_recalc_on_source_change`, existing `set_value(force=True)` | ✅ |
| 1A-04 | Equivalent consistency applied to age/birth_year and other structural dependants (not hard-coded to names) | `test_cg002_locking.py::test_birth_year_lock_protects_age`; composites declared in schema | ✅ |
| 1A-05 | Lock relationships survive undo/redo and persistence | `test_cg002_locking.py` (undo/redo + persistence) | ✅ |
| 1A-06 | Name/geo/culture/age-education-occupation/income/skill associations produce coherent dossiers | `test_cg003_coherence.py` | ✅ |
| 1A-07 | Preferred names and nicknames derive from given name or remain unset (never unrelated) | `test_cg003_coherence.py::test_nickname_derives_from_given_name` | ✅ |
| 1A-08 | Configurable coherence modes (balanced default); probability modes remain independent | `test_cg003_coherence.py::test_coherence_modes_differ` | ✅ |
| 1A-09 | ≥10,000 dossiers generated and assessed with reproducible seeds | `docs/COHERENCE_ASSESSMENT.json` (30,000 dossiers) | ✅ |
| 1A-10 | No demographic statistics fabricated; associations labelled creative heuristics | `DATA_SOURCES.md` | ✅ |
| 1A-11 | Manual values and locks never silently overwritten | `test_cg002_locking.py`, assessment (4000/4000 preserved) | ✅ |

## Legend

- ✅ = implemented and evidenced by executed, passing tests (213 passed) plus
  documentation/artifacts.
- Human acceptance (UAT) remains the author's responsibility; automated
  evidence does not close the human gate (spec §15.6, §16).

## Phase 2 (personality) acceptance

| ID | Criterion | Automated evidence | Status |
|---|---|---|---|
| P2-01 | All 16 MBTI-style types reachable | `test_phase2_personality.py::test_all_16_mbti_types_reachable`; 10k assessment (16/16) | ✅ |
| P2-02 | All 9 Enneagram types reachable | `test_all_nine_enneagram_types_reachable`; 10k assessment (9/9) | ✅ |
| P2-03 | All 4 temperaments reachable | `test_all_four_temperaments_reachable`; 10k assessment (4/4) | ✅ |
| P2-04 | Continuous scores within 0–100 | `test_continuous_scores_within_range`; 10k assessment | ✅ |
| P2-05 | Selected frameworks influence generation | `test_personality_coherence_influences_traits` | ✅ |
| P2-06 | Unselected frameworks not populated | `test_unselected_frameworks_not_populated` | ✅ |
| P2-07 | Custom frameworks without Python changes | `test_custom_framework_works_without_python_changes` | ✅ |
| P2-08 | Probability/coherence modes behave as documented | `test_cg003_coherence.py` (still passing) | ✅ |
| P2-09 | Personality editable/lockable/regenerable | `test_personality_attributes_editable_lockable_regenerable` | ✅ |
| P2-10 | Undo/redo via actual TUI keyboard input | `test_tui.py` (undo/redo bindings) | ✅ |
| P2-11 | Persistence preserves personality + framework selection | `test_personality_persistence_round_trip` | ✅ |
| P2-12 | All exports include personality info | `test_personality_in_exports` | ✅ |
| P2-13 | Phase 1/1A functionality remains operational | Full regression suite (198 passed) | ✅ |
| P2-14 | Framework selection in TUI | `test_tui.py::test_personality_framework_selection` | ✅ |

## Phase 2A (CG-006 / CG-007) acceptance

| ID | Criterion | Automated evidence | Status |
|---|---|---|---|
| 2A-01 | Stronger probabilistic cross-framework associations in Balanced mode | `test_cg006_cross_framework.py` | ✅ |
| 2A-02 | Positive/negative/neutral associations via declarative engine | `rules/cross_framework.yaml` + `test_cg006` | ✅ |
| 2A-03 | Unusual combinations preserved in Independent/Unusual modes | `test_cg006::test_independent_mode_preserves_unusual_combinations` | ✅ |
| 2A-04 | Locked personality values never overwritten | `test_cg006::test_locked_personality_survives_cross_framework` | ✅ |
| 2A-05 | No framework-specific engine logic | `range_map`/`score_band` primitives; `test_cg007` | ✅ |
| 2A-06 | Human-readable interpretations for all frameworks | `test_cg007_interpretations.py` | ✅ |
| 2A-07 | Score-band boundaries + data-driven config | `test_cg007::test_score_band_boundaries` | ✅ |
| 2A-08 | Interpretations in TUI + JSON/Markdown/plain-text exports | `test_cg007::test_interpretations_in_exports` | ✅ |

## Phase 3 (narrative) acceptance

| ID | Criterion | Automated evidence | Status |
|---|---|---|---|
| P3-01 | Configurable multiple ambitions/desires/fears/problems/secrets etc. | `test_phase3_narrative.py::test_narrative_attributes_multiple_instances` | ✅ |
| P3-02 | Structured problems/entities with stable IDs + relevant attributes | `test_phase3_narrative.py::test_structured_problem_entity` | ✅ |
| P3-03 | Causal/probabilistic associations; contradictory results supported | `test_phase3_narrative.py::test_causal_association_poverty_fear` | ✅ |
| P3-04 | Independent/coherent/contradictory modes produce different behaviour | `test_cg003_coherence.py` + narrative rules | ✅ |
| P3-05 | Named variants saved/compared without changing original | `test_phase3_narrative.py::test_character_variant_does_not_mutate_source` | ✅ |
| P3-06 | Authors can edit/reject all narrative suggestions; no imposed plot | `test_phase3_narrative.py` (edit/lock/delete) | ✅ |
| P3-07 | Context-sensitive generation (related entity, another instance) | `test_phase3_narrative.py` + `Session.generate_related_entity` | ✅ |
| P3-08 | Atomic undo/redo for multi-entity operations | `test_phase3_narrative.py::test_atomic_undo_redo_for_entity_creation` | ✅ |
| P3-09 | Narrative in all export formats; backward compatibility | `test_phase3_narrative.py::test_narrative_in_exports` | ✅ |
| P3-10 | ≥10,000 dossiers assessed | `docs/NARRATIVE_ASSESSMENT.md` | ✅ |

## Phase 3A (CG-008 / CG-009) acceptance

| ID | Criterion | Automated evidence | Status |
|---|---|---|---|
| 3A-01 | Interpretations in all export formats, regardless of depth | `test_cg008_export_interpretations.py` | ✅ |
| 3A-02 | Interpretations update when values change | `test_cg008::test_interpretations_update_when_value_changes` | ✅ |
| 3A-03 | Concrete, specific narrative objectives supplement abstract motivations | `test_phase3a_narrative_quality.py::test_concrete_objectives_are_specific` | ✅ |
| 3A-04 | Structured personal objectives with typed fields | `test_phase3a_narrative_quality.py::test_structured_objectives_generated` | ✅ |
| 3A-05 | Automatic problems by depth (0/0–1/1–3/3–5/4–7) | `test_phase3a_narrative_quality.py::test_depth_specific_problem_counts` | ✅ |
| 3A-06 | Problems span multiple domains | `test_phase3a_narrative_quality.py::test_problems_span_domains` | ✅ |
| 3A-07 | Context-sensitive narrative generation | `test_phase3a_narrative_quality.py::test_context_sensitive_generation` | ✅ |
| 3A-08 | Competing interests | `test_phase3a_narrative_quality.py::test_competing_interests_generated` | ✅ |
| 3A-09 | Edit/lock/delete problems | `test_phase3a_narrative_quality.py::test_problems_editable_lockable_deletable` | ✅ |
| 3A-10 | 20 reproducible sample dossiers (4 genres × 5 depths) | `examples/samples/` | ✅ |
| 3A-11 | Narrative dataset sizes + duplicate/problem distributions reported | `docs/NARRATIVE_3A_ASSESSMENT.md/.json` | ✅ |

## Known gaps disclosed (do not reduce scope silently)

1. Starter data is illustrative (curator weights), not demographic — disclosed
   in `DATA_SOURCES.md` (spec §12.2 permits this when frequencies unavailable).
2. Live SSA data not downloaded/bundled — importer fixture-tested only, with
   acquisition instructions disclosed (spec §12.1 permits legal starter data +
   tested importer + disclosure).
3. Imperial input editing is display-only (spec §4.4 defines display conversion
   as presentation-only; canonical is metric).
4. Undo stack not persisted across restart (spec §14 explicitly exempts this).
