# Data Sources — Character Generator

Dataset provenance, licensing, coverage and acquisition.

## Bundled starter datasets

All files under `data/*.csv` are **author/curator-authored starter data** for
Phase 1. They are small, illustrative datasets intended to make the generator
fully functional offline, *not* demographic estimates:

- Weights are creative/curator-defined, **not** population frequencies. Where a
  weight appears to suggest frequency, it is an authoring convenience to make
  generated characters feel varied, not a statistical claim.
- The occupation dataset carries tags `adult_only`, `young`, `elder` used by
  the declarative occupation↔age rule. These are authoring heuristics, not
  demographic facts.
- Given-name and surname starter data mix a few US and UK spellings/weights for
  variety. These are **illustrative**, not actual ONS/SSA/Census frequencies.

**Licence:** The curated starter data is original content authored for this
project and is provided under the same MIT licence as the code (see
`pyproject.toml`). No third-party data is bundled.

## Phase 1A association metadata (creative heuristics)

The bundled datasets carry association metadata that the Phase 1A coherence
engine uses. These are **author/curator-defined creative heuristics**, not
demographic statistics:

- **`region:` tags** on names, nationalities, cultural locales, places and
  languages group records into broad cultural regions (british_isles,
  north_america, western_europe, southern_europe, nordic, eastern_europe,
  east_asia, south_asia, south_east_asia, middle_east, africa, latin_america,
  oceania, indigenous). They bias geographic/cultural coherence.
- **`tier:` tags** on education levels, qualifications and occupations group
  them into secondary/vocational/advanced/any tiers, biasing education↔
  occupation compatibility.
- **`associations.given_name`** on nicknames and preferred names lists the
  given names each form derives from; a nickname/preferred name is only
  selected when it derives from the character's given name (or is left unset).
- **`era:` tags** on a few classic given names support historical-name
  association (mechanism present; limited by starter name coverage).

No population frequencies, demographic statistics or statistical claims are
fabricated. Where a weight appears to suggest frequency, it is an authoring
convenience, not a statistical fact.

## Phase 2 personality datasets

All personality datasets are **original, author-oriented creative content**
authored for this project:

- `mbti_types.yaml` — 16 Myers-Briggs-style types with original creative
  descriptions (no proprietary questionnaire or commercial assessment text).
- `enneagram_types.yaml` — 9 types with original core-desire/core-fear
  summaries (creative heuristics, not clinical descriptions).
- `classical_temperaments.yaml` — 4 classical temperaments with original
  descriptions.
- Trait datasets (`personality_traits.csv`, `strengths.csv`, `weaknesses.csv`,
  `virtues.csv`, `vices.csv`, `values.csv`, `beliefs.csv`, `insecurities.csv`,
  `prejudices.csv`, `emotional_tendencies.csv`, `social_behaviours.csv`, etc.) —
  original creative vocabulary with author-defined weights.

The names "Myers–Briggs", "Big Five", "HEXACO", "Enneagram" and "Dark Triad"
refer to publicly-known framework concepts; no copyrighted questionnaire items,
scoring keys, or branded descriptive text are reproduced. See
`docs/PERSONALITY_ASSESSMENT.md`.

## Phase 2A association metadata

- **`trait:` tags** on MBTI, Enneagram and temperament datasets enable generic
  cross-framework coherence (CG-006). These are creative heuristics.
- **`data/score_bands.yaml`** contains configurable score-band interpretations
  (CG-007) — original author-oriented descriptions, not clinical claims.

## Phase 3 narrative datasets

All narrative datasets are **original creative content** authored for this
project, aiming for variety and applicability across contemporary, historical,
fantasy and science-fiction settings:

- Motivations: `desires.csv`, `needs.csv`, `ambitions.csv`, `obsessions.csv`.
- Internal states: `fears.csv`, `secrets.csv`, `regrets.csv`,
  `vulnerabilities.csv`, `grievances.csv`, `temptations.csv`.
- Character: `principles.csv`, `contradictions.csv`.
- History: `formative_experiences.csv`, `achievements.csv`, `failures.csv`.
- Structured entities: `personal_problems.csv` (with category/domain
  associations), `concrete_objectives.csv`, `obstacles.csv`,
  `consequences.csv`, `personal_stakes.csv`, `desired_outcomes.csv`,
  `competing_interests.csv`.

Weights are author/curator-defined creative weights. Records are original,
specific and varied; no superficial rewording or fabricated provenance. See
`docs/NARRATIVE_ASSESSMENT.md` and `docs/NARRATIVE_3A_ASSESSMENT.md` for
coverage and instance-count reporting.

## Public dataset importers

### US Social Security Administration (SSA) — given names

- **Source:** https://www.ssa.gov/oact/babynames/ (national data file,
  `names.zip` → `yobYYYY.txt`).
- **Format:** comma-separated `name,sex,count` per line, UTF-8, no header.
- **Importer:** `character_generator/importers/ssa.py`
  (`import_ssa_file`, `SSAImporter`).
- **Normalisation:** records → `locale=en-US`, `category=given_name`, tag
  `name_gender:male|female`, weight = birth count, source annotation.
  Duplicate name/sex across years aggregate weights.
- **Licence:** US government public-domain data (public domain under US law);
  the SSA provides the data for public use. Attribution recommended.
- **Acquisition (manual, offline-capable):** download `names.zip` from the
  SSA URL above, extract, then import a `yobYYYY.txt` file:
  ```bash
  ./run.sh data import yob2020.txt --format ssa --year 2020
  ```
- **Status:** the importer is fixture-tested against representative
  SSA-format data (`tests/fixtures/ssa_names.txt`). **Live SSA data was NOT
  downloaded or bundled during development** (no network acquisition was
  performed), so no real SSA file is redistributed.

### Author CSV/JSON import

- Any UTF-8 CSV with a `value` column (single-column, or `value,weight`, or
  header with `value`/`weight`/`locale`/`category`/`tags`) is accepted.
- JSON lists or `{"records": [...]}` are accepted.
- Imports are validated and returned; they never overwrite source files or
  silently drop existing entries.

## Dataset volume vs targets

Spec §12.3 lists long-term volume targets (50,000+ names, etc.). Those are
**not Phase 1 acceptance quotas**. Actual bundled coverage:

| Dataset | Bundled records | Notes |
|---|---|---|
| Given names | 40 | illustrative, mixed en-US/en-GB |
| Surnames | 24 | illustrative |
| Occupations | 41 | with adult_only/young/elder tags |
| Other dossier datasets | 8–34 each | 31 additional small datasets |

Coverage is honestly reported here; long-term volumes require importing the
public sources above and are explicitly deferred.

## No fabricated provenance

No population statistics, dataset provenance or licensing information has been
fabricated. Where data is illustrative, that is stated. Where a source is
named (SSA), its actual format, licensing and acquisition are documented above.
