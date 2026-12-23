# Phase 2 Personality Assessment

Generated and automatically assessed **10,000 dossiers** with reproducible seeds
to verify personality framework reachability and score ranges.

Command:

```
./.venv/bin/python -m character_generator.cli assess --personality --count 10000 --format json
```

Machine-readable result: `docs/PERSONALITY_ASSESSMENT.json`.

## Results

| Metric | Result |
|---|---|
| Myers-Briggs-style types reached | **16 / 16** |
| Enneagram types reached | **9 / 9** |
| Classical temperaments reached | **4 / 4** |
| Continuous score ranges (Big Five, HEXACO, Dark Triad) | **0–100** (all within bounds) |

All 16 MBTI-style types, all 9 Enneagram types, and all 4 classical
temperaments were reached under unconstrained generation. Every continuous
dimension (Big Five OCEAN, HEXACO six factors, Dark Triad three traits) stayed
within its configured 0–100 range.

## Cross-framework associations

Cross-framework and trait associations are implemented as configurable creative
heuristics in `rules/personality.yaml` (e.g. high conscientiousness biases
disciplined/perfectionist traits). They are probabilistic, not deterministic,
and are not presented as scientific one-to-one mappings. No personality,
morality or intelligence is assigned on the basis of nationality, ethnicity,
gender or other demographic attributes.

## Original vs sourced material

All personality framework descriptions (MBTI-style summaries, Enneagram core
desires/fears, temperament descriptions) and trait datasets are **original,
author-oriented creative descriptions** written for this project. No
proprietary questionnaires or copyrighted commercial assessment materials are
reproduced.
