# Architecture — Character Generator (Phase 1)

Implemented architecture and significant design decisions.

## Module layout

```
character_generator/
  __init__.py        # public API re-exports (no Textual import at top level)
  bootstrap.py       # assembles Session from schemas/rules/profiles/data
  models/            # typed values, schema, entity, project, units, errors
  providers/         # dataset records, manifests, loaders, registry
  engine/            # rng, primitives, probability modes, rules, dependency, generator
  service/           # Session: commands, transactions, undo/redo
  persistence/       # versioned JSON store (atomic), exports
  importers/         # csv/json author import, SSA name importer
  cli.py             # argparse CLI (no Textual import)
  tui/               # Textual app (only place Textual is imported)
```

## Layering / separation of concerns

1. **Models** (`models/`) — pure data structures and serialisation. No I/O, no
   randomness.
2. **Providers** (`providers/`) — load and normalise datasets into `Record`s.
   The engine never contains source-specific selection logic.
3. **Engine** (`engine/`) — generic schema interpretation. Pure functions of
   (schema, registry, rules, rng, current values). No TUI/CLI dependency.
4. **Service** (`service/`) — the application layer shared by CLI and TUI:
   commands, transactions, locking, undo/redo, session state. Neither CLI nor
   TUI duplicate generation or validation logic.
5. **Persistence** (`persistence/`) — validate, save, load, export.
6. **CLI/TUI** (`cli.py`, `tui/`) — thin interfaces over the service.

Textual is imported **only** by `character_generator/tui/`. Importing the
public API, engine or service never imports Textual or WIDE (verified by
`tests/test_api.py` and `tests/test_offline.py` in fresh subprocesses).

## Key design decisions

### 1. Dynamic schema (no code changes)
Attributes/categories are declared in `schemas/basic.yaml`. The UI, generation,
validation, persistence and export all discover fields from the `Schema` object,
so a new attribute or category requires only a YAML edit (P1-02).

### 2. Value model (spec §4.1)
A `FieldState` wraps `value` + `locked` + `provenance` + `stale`. An *unset*
field (provenance origin = unset) is distinct from zero/false/empty/blank.
Provenance records origin (manual/generated/imported/derived) plus generator,
dataset, rule and parent identifiers for reproducibility/explanations.

### 3. Stable IDs (spec §4.2)
Entities and relationships use UUID4 strings. A character's mutable name is
never used as a reference. Deleting an entity removes relationships that
reference it (no silent dangling references).

### 4. Metric canonical units (spec §4.4)
Stored physical measurements are always metric. Display conversion (e.g. cm →
ft/in) recomputes from the canonical value on each render and never mutates
storage, so repeated metric/imperial toggles cannot accumulate rounding error.

### 5. Probability modes (spec §5.2)
| Mode | Transformation |
|---|---|
| realistic | weight unchanged |
| balanced | weight^0.5 (compresses dominance) |
| uniform | weight → 1 |
| unusual | 1/(weight + ε) (favours rare) |

"Balanced" is the provisional default. Starter data weights are
author/curator-defined creative weights, not demographic estimates.

### 6. Reproducibility (spec §5.4)
`SeededRNG` wraps `random.Random` with a fixed seed, isolated from global
random state. All random draws iterate over deterministic orderings (sorted or
insertion-ordered) — never unordered sets. The same seed + schema + rules +
data versions + operation sequence reproduces values across processes. The
profile (including seed) is persisted on the entity so subsequent regenerate
operations reuse the same seed deterministically.

### 7. Declarative rule language (spec §5.3)
Rules are YAML with whitelisted operators (`lt/lte/gt/gte/eq/neq/in/not_in/
contains`). Unknown fields/operators are rejected with locations. No Python
expressions, shell commands or arbitrary code are ever evaluated.

### 8. Dependency graph
The generator topologically orders fields from `dependencies` + rule
`depends_on`. Cycles are detected with explanatory paths. Non-attribute
dependencies (e.g. `setting_year`, `locale`) are supplied as generation
*context*, not generated as attributes.

### 9. Undo/redo as atomic snapshots (spec §5.5)
Each mutating operation captures a snapshot. Multi-field regeneration is one
step. New edits after undo invalidate redo. Snapshots are restored by mutating
surviving entities in place (matched by stable ID), preserving object identity
for external references. Undo history is bounded (500 entries).

### 10. Depth selects fields (spec §6)
Depth is not a different storage schema. Each attribute carries a `depth` map
(minimal/basic/standard/detailed/comprehensive); `custom` populates all fields.
Unpopulated fields remain accessible and editable.

### 11. Atomic persistence (spec §14)
Saves write a temp sibling then `os.replace` (same filesystem) with `fsync`.
Failure leaves the last valid file intact. Unsupported format versions and
malformed JSON raise diagnostics without overwriting.

### 12. Reproducibility boundary
Entity IDs and timestamps are assigned independently and never influence
generated values.

## Phase 1A design decisions (CG-002 / CG-003)

### 13. Lock model: explicit vs inherited (CG-002)
`FieldState` now carries `lock_kind` (`explicit` | `inherited` | `None`) and
`lock_sources` (which composite attribute ids imposed inherited locks).
`locked` remains the effective protection flag.

- Locking a *composite* attribute (marked `composite: true` with
  `constituents`) applies **inherited** locks to its constituents.
- Unlocking a composite releases only the inherited locks it imposed;
  independently applied explicit constituent locks are preserved.
- This is schema-driven: `full_name` (→ given_name, surname), `birth_year`
  (→ age), and `general_appearance` (→ build, hair_colour, eye_colour) are
  declared composites; the engine is not hard-coded to names.

### 14. Derived recalculation and conflict detection (CG-002)
When a source attribute changes (edit/clear/accept-alternative), unlocked
`derived`/`template`/`map` dependants are recomputed immediately; locked
dependants are left intact but marked stale. `Session.detect_conflicts()`
reports locked composite/derived attributes whose stored value no longer
matches what their sources would derive.

### 15. Coherence modes (CG-003)
`GenerationProfile.coherence_mode` ∈ {coherent (default), independent,
contradictory}. It is independent of the probability mode.

### 16. Declarative associations (CG-003)
Attribute generators may declare an `associate` block:

- `match: locale` — candidate's locale equals the source record's locale.
- `match: tag_group` + `tag_prefix` — records share a `<prefix>:` tag (used for
  `region:` and `tier:` grouping).
- `value_key` — candidate's `associations[<key>]` lists source field values it
  derives from (used for nickname/preferred-name derivation).

`exclude_unmatched: true` expresses a *hard structural* relationship (nicknames
derive from the given name) and applies in every mode. `fallback: unset` leaves
the field unset when nothing matches. The weight boost/penalty varies with the
coherence mode (boost in coherent, penalty in contradictory, none in
independent). The three generation-rule tiers (hard structural / soft
probabilistic / deliberately unusual) map to: `exclude_unmatched`+hard
constraints / `associate` weight boosts / `contradictory` mode.

### 17. Metric correlations via `mean_formula`
`normal`/`integer_range`/`decimal_range` generators accept a `mean_formula`
(or field-referenced min/max) so physical attributes can correlate (e.g.
height/weight), using the existing declarative formula evaluator.

## Phase 2 design decisions (personality generation)

### 18. Frameworks are data, not engine code
Personality frameworks are implemented entirely through schema attributes,
datasets and rules. The engine contains **no hard-coded knowledge** of MBTI,
Enneagram, Big Five, HEXACO, Dark Triad or the four temperaments. An attribute
declares `framework: <id>`; it is only populated when `<id>` is present in the
profile's `frameworks` list. This is demonstrated by the custom-framework test
(`test_phase2_personality.py::test_custom_framework_works_without_python_changes`).

### 19. Framework metadata primitives
Two generic primitives were added to derive framework metadata without
framework-specific code:
- `record_map` — recovers a source value's dataset record and returns
  `record.associations[key]` (used for Enneagram core desire/fear, MBTI
  descriptions, temperament descriptions).
- `char_at` — extracts a character from a source string at an index (used to
  derive the four MBTI preference dimensions from the type string).

### 20. Framework selection and depth
`GenerationProfile.frameworks` lists selected frameworks (default empty).
`Session._fields_for_depth(depth, frameworks)` filters framework attributes so
unselected frameworks are never populated. Depth profiles (`profiles/default.yaml`)
map depth → default framework sets (e.g. standard → Big Five; comprehensive →
all six). Authors may generate additional personality fields after initial
generation via `regenerate_field`/`generate_character(field_ids=...)`.

### 21. Personality coherence associations
`rules/personality.yaml` declares probabilistic associations between continuous
framework scores and trait selections (e.g. high conscientiousness →
disciplined/perfectionist traits). These are creative heuristics, not scientific
mappings. They operate through the existing declarative rule engine; the
existing coherence modes (coherent/independent/contradictory) apply.

### 22. Cross-framework honesty
Cross-framework associations are configurable and documented as creative
heuristics. The generator never assigns personality, morality or intelligence
based on nationality, ethnicity, gender or other demographic attributes.

## Phase 2A design decisions (CG-006 / CG-007)

### 23. Cross-framework coherence (CG-006)
Cross-framework associations use generic **tag-based weight boosts/penalties**
(``boost_tags``/``penalize_tags`` rule actions) applied to dataset records
carrying ``trait:`` tags. The engine contains no framework-specific knowledge:
- MBTI, Enneagram and temperament datasets are tagged with ``trait:`` markers
  (``trait:introverted``, ``trait:analytical``, etc.).
- ``rules/cross_framework.yaml`` declares configurable positive/negative
  associations between framework attributes.
- Generation order is established via schema ``depends_on`` (temperament →
  MBTI → Enneagram; MBTI E/I → Big Five extraversion via a ``range_map``).
- A new generic ``range_map`` primitive maps a categorical value to a numeric
  ``[min, max]`` band (e.g. MBTI I → extraversion 0–40), so the Big Five
  extraversion score is coherent with the MBTI E/I dimension.
- In ``independent``/``contradictory`` coherence modes the band is ignored,
  preserving deliberately unusual combinations.
- Locked/manually edited attributes are never overwritten.

### 24. Score-band interpretations (CG-007)
A new generic ``score_band`` primitive maps a numeric score to a human-readable
band (``label`` + ``description``) using configurable bands stored in
``data/score_bands.yaml``. Interpretation attributes are ``structured_entity``
values (dicts) derived from their source dimension and are recomputed when the
source changes. They appear in Markdown/plain-text exports as "Label —
description" and in JSON as structured objects (without replacing the typed
score).

## Phase 3 design decisions (narrative generation)

### 25. Narrative attributes are repeated schema fields
16 narrative categories (desires, needs, ambitions, obsessions, fears, secrets,
regrets, obligations, vulnerabilities, grievances, principles, contradictions,
temptations, formative experiences, achievements, failures) are declared as
repeated list attributes with configurable `count`/`min`/`max` and depth flags.
No new storage schema is required for simple narrative values.

### 26. Structured narrative entities
Significant problems, secrets, formative experiences, obstacles, consequences
and temptations are first-class `Entity` objects with stable UUIDs and an
`owner_id` back-reference to the character. Problem entities carry typed
structured attributes (title, category, domain, severity, urgency, visibility,
origin, controllability, emotional investment, etc.). The generic entity model
also supports later relationship/cast generation.

### 27. Causal associations (probabilistic, not deterministic)
`rules/narrative.yaml` declares probabilistic causal chains (childhood poverty →
fear of financial insecurity → obsession with wealth → temptation) via
`weight_multiplier` on repeated attributes. The ``contains`` rule operator
matches list membership and substrings. Associations bias, never force;
identical formative experiences can produce different outcomes.

### 28. Context-sensitive generation and variants
`Session.generate_narrative_instance()` appends one new repeated attribute
instance; `Session.generate_related_entity()` creates a narrative entity linked
to an existing one via `related_to`. `Session.create_variant()` /
`compare_variants()` / `variant_source_id()` provide named character variants
that never mutate their source. All multi-entity operations are atomic
undo/redo transactions.

### 29. Exports include narrative entities
Markdown/plain-text exports render structured narrative entities as headings
with labelled attributes (not flattened tables). JSON preserves stable IDs,
typed values, `owner_id`/`related_to` links, lock states, provenance and
interpretations, remaining backward-compatible with Phase 1/2 files.

## Data contract (spec §12.2)

A `Record` has `value`, `weight` (default 1), and optional `id`, `locale`,
`category`, `year_from`/`year_to`, `tags`, `genre`, `source`, `associations`.
CSV/JSON/YAML loaders normalise to this contract; the registry filters by
locale/category/year/tags/genre and selects by weight or uniformly.

## Compatibility with WIDE (observations, read-only)

- WIDE `Character` uses a `CharacterId` newtype over `uuid::Uuid`
  (`id_type!` macro). Our UUID-string entity IDs align with this.
- WIDE characters have `full_name`/`preferred_name` fields; our schema uses
  `full_name`, `preferred_name`, plus separate `given_name`/`surname`/`nickname`
  (never overwriting each other).
- WIDE stores canonical metric? (units not observed in `Character`); our model
  mandates metric canonical storage per spec §4.4.
- No WIDE code, storage or build was modified.
