# Phase 3 Narrative Assessment

Generated and automatically assessed **10,000 dossiers** with reproducible
seeds to verify narrative generation coverage, variety, instance counts and
structural integrity.

Command:

```
./.venv/bin/python -m character_generator.cli assess --narrative --count 10000 --format json
```

Machine-readable result: `docs/NARRATIVE_ASSESSMENT.json`.

## Results

| Metric | Result |
|---|---|
| Dossiers generated | 10,000 |
| Structural inconsistencies (derived/composite) | 0 |
| Duplicate instances within repeated attributes | 0 |
| Total narrative instances generated | 240,000 |

## Narrative attribute coverage (all 16 attributes reachable)

| Attribute | Coverage | Avg instances | Max |
|---|---|---|---|
| Desires | 100% | 2.0 | 2 |
| Ambitions | 100% | 2.0 | 2 |
| Fears | 100% | 2.0 | 2 |
| Obligations | 100% | 2.0 | 2 |
| Formative experiences | 100% | 2.0 | 2 |
| Obsessions / Secrets / Temptations / Contradictions / etc. | 100% | 1.0 | 1 |

All narrative attributes populate at the configured depth; instance counts
follow the declarative `count`/`min`/`max` configuration (no duplicated or
truncated instances).

## Structured narrative entities

Personal problems, secrets, formative experiences, obstacles, consequences and
temptations are generated as first-class entities with stable UUIDs, `owner_id`
references and typed attributes (severity, urgency, domain, etc.). See
`test_phase3_narrative.py` for entity creation, persistence, deletion and
atomic undo/redo coverage.

## Causal associations

Causal chains (childhood poverty → fear of financial insecurity → obsession
with wealth → temptation) are implemented as declarative probabilistic rules in
`rules/narrative.yaml`. They bias, never force, generation; identical formative
experiences can produce substantially different outcomes.

## Internal contradictions

`contradictions` is a comprehensive-depth narrative attribute drawing from an
original dataset of interesting incompatible beliefs/desires/behaviours. These
are creative contradictions, not data-integrity defects.

## Distinguishing deterministic vs subjective

The assessment reports only deterministic structural metrics (0 inconsistencies,
0 duplicates) and objective coverage/counts. Literary quality and narrative
value remain the author's judgement and are not asserted by automation.
