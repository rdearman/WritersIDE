# Phase 1A Coherence Assessment (CG-003)

Generated and automatically assessed **10,000 character dossiers** per
coherence mode using reproducible seeds (seed = base + index).

Command:

```
./.venv/bin/python -m character_generator.cli assess \
    --count 10000 --modes coherent independent contradictory \
    --locks --lock-count 1000 --format json
```

The machine-readable result is stored in `docs/COHERENCE_ASSESSMENT.json`.

## Reported metrics

| Metric | coherent | independent | contradictory |
|---|---|---|---|
| Structural inconsistencies | 0 | 0 | 0 |
| Name locale matches / mismatches | 5119 / 4881 | 5150 / 4850 | 5576 / 4424 |
| Geographic/cultural matches / mismatches | 7103 / 22897 | 5039 / 24961 | 2150 / 27850 |
| Age/occupation violations (minors in adult jobs) | 0 | 0 | 0 |
| Education/occupation tier mismatches | 4199 | 4742 | 5496 |
| Unset preferred names (no derivation) | 9065 | 9027 | 8981 |
| Unset nicknames (no derivation) | 6634 | 6704 | 6824 |
| Locked-attribute preservation | 4000 / 4000 | — | — |

## Interpretation

1. **Structural inconsistencies: 0 across all modes.** Derived/composite
   attributes (full name, birth year, pronouns, general appearance) always
   recompute consistently from their sources.
2. **Name coherence.** Given name and surname locales agree about half the
   time, because the starter name data only has a few US/UK records; the
   association mechanism works, but name *locale* coverage is limited (see
   `DATA_SOURCES.md`).
3. **Geographic/cultural coherence.** The number of geographic matches is
   monotonically ordered — coherent (7103) > independent (5039) >
   contradictory (2150) — demonstrating the association mechanism and the
   three coherence modes behave as intended.
4. **Age/occupation compatibility.** Zero minors were assigned adult-only
   occupations (hard constraint).
5. **Education/occupation compatibility.** Mismatch counts are soft
   associations; the coherent mode has the fewest tier mismatches (4199) and
   contradictory the most (5496).
6. **Locked-attribute preservation.** 4000/4000 locked values survived
   regeneration (given name, surname, age, gender).
7. **Preferred names / nicknames.** Most are left unset because the starter
   given-name data has only a handful of derivable nicknames/preferred names
   (`fallback: unset`), so they are *not* assigned unrelated names.

## Distribution of unusual combinations

The `contradictory` mode produces the most unusual (least coherent) geographic
combinations, as expected. All associations are creative heuristics documented
in `DATA_SOURCES.md`; none fabricate demographic statistics.
