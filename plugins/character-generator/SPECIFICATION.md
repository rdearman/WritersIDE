# WritersIDE — Standalone Character Generator
## Software requirements and phased development specification

**Version:** 0.1  
**Date:** 22 December 2026  
**Status:** Agreed functional direction; Phase 1 implementation baseline  
**Target directory:** `plugins/character-generator/`  
**Product:** WritersIDE (WIDE) companion application

## 1. Purpose and scope

Provide an offline, standalone, data-driven random character generator for fiction authors. The eventual application combines:

1. A comprehensive character dossier generator.
2. A source of creative inspiration through random attributes and alternatives.
3. A narrative character generator producing motivations, problems, contradictions and consequential relationships.
4. A cast generator producing interconnected characters and competing interests.

The tool is a creative stimulus, not an authority on human behaviour, narrative consistency or literary quality. Generated characters are starting points which authors can refine. An implausible but intriguing combination can be more useful than a statistically ordinary one. Do not attempt to simulate human psychology exhaustively.

Character generation must not require an LLM, API subscription or internet connection. Optional data acquisition tools may download public datasets separately.

The product must run independently of WIDE. Eventual integration is anticipated but is expressly outside the standalone implementation scope.

### 1.1 Development phases

| Phase | Scope | Deliverable |
|---|---|---|
| 1 | Dynamic engine, dossier generation, datasets, CLI, TUI, persistence and exports | Usable standalone dossier generator |
| 2 | Personality and psychological frameworks | Configurable personality generation |
| 3 | Narrative attributes and structured problems | Characters with multiple motivations and personal difficulties |
| 4 | Relationships and conflicts | Interconnected editable characters and shared narrative entities |
| 5 | Cast generation | Generate and expand casts around relationships or conflicts |
| 6 | WIDE integration | Separate future assignment; not authorised by this specification |

**Implementation gate:** Implement Phase 1 only until the author has reviewed and accepted it and explicitly authorises the next phase. Later requirements define the intended architecture; they are not permission to implement later work prematurely.

## 2. Repository boundaries

For implementation within WritersIDE:

- All created or modified files MUST reside under `plugins/character-generator/`.
- The remainder of the repository, including other plugins, is read-only. Read relevant AGENTS.md instructions, character models, architecture, plugin documentation and conventions to inform future compatibility.
- Do not modify WIDE source, Rust crates, application configuration, root Cargo files, root dependency manifests, tests, fixtures, documentation, build tools, manuscripts, existing databases, Git configuration or other plugins.
- Do not run WIDE builds, migrations, importers or commands that can write outside the permitted subtree.
- Isolate virtual environments, dependency caches, Python bytecode, test artefacts, temporary files, logs, generated data and downloads within the permitted subtree. Do not install packages globally.
- Do not create symlinks or use paths that escape the permitted subtree; validate resolved destinations. Do not modify permissions outside it.
- No commits, pushes, branch operations or external publishing without explicit authorisation. Do not revert or interfere with concurrent WIDE development.
- Do not implement integration, invoke WIDE, or write to WIDE's storage.
- If a prerequisite cannot be satisfied within the permitted boundary, report the blocker and stop before crossing it.

The author should constrain the agent's filesystem access independently of these instructions where practicable. The restrictions above are development-time boundaries; the finished application may allow the author explicitly to select ordinary save/import/export locations when used outside a restricted development session.

## 3. Architecture and technology

### 3.1 Technology baseline

- Python 3.11+; Linux first, portable to Windows and macOS.
- Textual terminal user interface.
- Pytest automated tests.
- Versioned JSON project files; no SQLite dependency in Phase 1.
- YAML for attribute schemas, generation rules, profiles and modest structured datasets.
- CSV for large tabular datasets and simple author imports.
- TOML for application settings and Python packaging.
- Markdown and plain-text human-readable exports.
- Unicode throughout (UTF-8 files by default).
- Typed public Python APIs, clear module boundaries and documented error contracts.

Prefer a small number of justified dependencies. Pin or lock tested dependency versions locally and record their licences. Runtime installation may require package downloads, but an installed application and its bundled starter datasets must work offline.

### 3.2 Separation of concerns

Suggested layout (internal module names may be adjusted; directory boundary is mandatory):

```text
plugins/character-generator/
    SPECIFICATION.md
    README.md
    pyproject.toml
    character_generator/
        __init__.py
        engine/
        models/
        persistence/
        providers/
        cli.py
        tui/
    schemas/
    rules/
    profiles/
    data/
    importers/
    tests/
    docs/
    examples/
```

- **Engine:** generic schema interpretation, probabilities, constraints, dependencies, generation, alternatives and regeneration; no TUI or WIDE dependency.
- **Models:** typed values, dynamic fields, entities, relationships, profiles, provenance and validation findings.
- **Service/application layer:** commands, transactions, locking, editing, undo/redo and session state shared by interfaces.
- **Data/providers:** load normalised records, resolve dataset versions, supply reproducible selections and adapt optional third-party libraries.
- **Persistence:** validate, save, load, migrate and convert project/character data without data loss.
- **CLI and TUI:** use the same service and engine. Neither may duplicate generation or validation logic.
- **Importers:** separate explicit, offline-capable file conversion and optional acquisition tools.
- **Future integration:** versioned JSON exchange and documented Python API; do not assume a WIDE plugin ABI before it is agreed.

The engine must not require code changes when authors add ordinary attributes, categories, datasets, rules, depth profiles, culture profiles or personality frameworks that use existing supported primitives.

## 4. Dynamic data model

### 4.1 Definitions and values

Each attribute definition supports, as applicable:

- Stable unique ID, display label, help/description, category ID, ordering and applicability.
- Type: string, boolean, integer, decimal, date/year, enumeration, list, structured entity, or entity reference.
- Cardinality (single, optional, repeated; minimum/maximum counts), nullability and default.
- Unit and display conversion metadata.
- Generation method and parameters, dataset/provider ID, dependencies and constraints.
- Tags, profile/depth applicability and optional association rules.

Category definitions support stable IDs, labels, descriptions and order. The UI discovers them from the schema. A new schema field must appear in the appropriate UI category, import/export and persistence without new Python code.

An individual value records the typed value, lock/protection state and provenance (manual, generated, imported or derived, with relevant generator, dataset and rule identifiers). Distinguish an ungenerated value from zero, false, an empty list or a deliberately chosen blank.

### 4.2 Entities and relationships

Design storage for:

- **Attribute:** a scalar or list value such as height or interests.
- **Entity:** an object with an ID, type and dynamically defined attributes, e.g. character, secret, problem, formative experience or conflict.
- **Relationship:** a typed link between entity IDs, optionally directional, with its own dynamic properties.

Use stable IDs (UUIDs or equivalent); never use a character's mutable name as a reference. Shared entities must be stored once and referenced, not copied into unrelated independent fields. Multiple links and cycles in the entity graph are legitimate. Generation dependency cycles are a separate issue and must be detected.

Phase 1 must establish the extensible representation, versioned storage and basic validation for entity IDs/references. Narrative entity generation and cast relationship editing belong to later phases.

### 4.3 Project and character interchange

Versioned JSON files should support project metadata, entities, typed attributes, relationships, generation profiles, settings, dataset versions, seeds, schema identifiers, locks and variants when present. Store exact generated values, not merely a seed. Preserve IDs across save/reopen; duplicating an entity creates a new ID.

Use stable field IDs rather than display labels for exchange. Preserve custom data and avoid silent truncation when a schema or dataset changes. If a file cannot be understood safely, report the incompatibility without overwriting it. Validate references and provide useful diagnostics. Document the actual format with examples, field types, required keys and version handling.

### 4.4 Metric canonical units

Metric is mandatory for stored physical measurements. Conversions are presentation concerns only.

| Quantity | Canonical unit |
|---|---|
| Height | cm |
| Weight/mass | kg |
| Distance | km |
| Small dimensions | mm |
| Temperature | °C |
| Area | m² |
| Volume | litres |
| Speed | km/h |
| Age | years or date of birth |

Default display is metric; permit optional imperial display (e.g. feet/inches and pounds or stone/pounds) without mutating canonical data or introducing cumulative rounding error. If imperial editing is supported, convert once on input. Currency amounts retain their currency code (ISO 4217 where applicable); do not perform automatic currency conversion.

Illustrative definition (syntax is not binding):

```yaml
id: height
label: Height
category: physical
type: decimal
unit: cm
display_units: [cm, ft_in]
precision: 1
generator:
  type: normal_distribution
  parameters_from: demographics.height
```

## 5. Generation engine

### 5.1 Generic generation primitives

| Mechanism | Example |
|---|---|
| Uniform selection | Random eye colour |
| Weighted selection | Name frequencies |
| Integer range | Age 25–65 |
| Decimal range | Height 150–200 cm |
| Distribution | Bounded normal distribution |
| Conditional selection | Occupation given education |
| Multiple selection | Three distinct hobbies |
| Derived value | Birth year from age and setting year |
| Template composition | Combine records into a description |
| Entity reference | Select another character as a rival |
| External provider | Local Faker provider for a name |
| Manual value | Author-supplied attribute |

Phase 1 must support all primitives needed by the dossier schema, including uniform/weighted selection, numerical ranges, bounded normal distribution, conditional rules, multiple selection, derived values and manual input. Include basic safe template composition and provider extension points. Entity-reference generation for narrative relationships may be deferred to the relevant later phase; the model must already support the references.

Support weights, tags, eligibility filtering, optional absence and repeated values. Never silently select an ineligible record when all candidates are filtered out. Return an actionable diagnostic and preserve existing data on failed regeneration.

### 5.2 Probability modes

- **Realistic:** retain source frequencies when known.
- **Balanced:** compress frequency dominance to increase variety.
- **Uniform:** select eligible records equally.
- **Unusual:** favour relatively rare eligible attributes.

Document the precise transformations and defaults. If population frequencies are unavailable, state that weights are author/curator-defined rather than presenting them as demographic estimates. Hard constraints apply in every mode. Probability mode is independent of narrative coherence mode. Set Balanced as the provisional default; profiles may override it.

### 5.3 Constraints, dependencies and validation

- **Hard constraints:** enforce type, valid ranges, data integrity and genuinely impossible combinations; negative age is invalid.
- **Soft constraints:** influence weights or produce warnings; an unusually young retired professor may be unlikely, not forbidden.
- **Deliberate contradictions:** permit and later generate interesting incompatible beliefs, desires or behaviours.

Use a declarative, validated rule language with explicit operators, field paths, values, tags, exclusions and weight modifications. Never execute Python expressions, shell commands or arbitrary code from configuration. Safe YAML loading is mandatory. Reject unknown fields/operators, malformed weights and invalid definitions with file/field locations.

Illustrative rule:

```yaml
field: occupation
depends_on: [age, education]
conditions:
  - when: {field: age, operator: lt, value: 18}
    exclude_tags: [adult_only]
  - when: {field: education, operator: eq, value: doctorate}
    weight_multiplier: {academic: 5.0, research: 4.0}
```

Build and validate a dependency graph, topologically order generation and detect cycles with explanatory paths. Use bounded retries for unsatisfiable generation and report missing data or conflicting constraints rather than looping indefinitely. Treat author-imposed constraints and locks as preserved inputs. Warn if manual edits invalidate dependent fields; never silently change them. Allow authors to dismiss soft warnings. Hard-invalid data must not be represented as valid.

Distinguish constraints based on factual conditions from creative heuristics. Do not hard-code stereotypes about personality, intelligence, morality or aptitude based on culture, sex, gender or other demographic attributes.

### 5.4 Reproducibility and explanations

Use a locally controlled seeded PRNG; isolate it from global random state. The same seed, schema, rule set, data/provider versions, settings and generation operation sequence must produce the same generated values. Define stable ordering, document reproducibility boundaries and avoid iteration over unordered collections for random draws. Entity identifiers/timestamps may be independently assigned; they must not influence generated values unless explicitly part of the input.

Show or retain the seed and relevant provenance. For weighted/conditional selections provide an understandable account of influencing inputs and rules. Distinguish factual source statistics from heuristic associations.

### 5.5 Author operations

Phase 1:

- Generate a character from blank or partially supplied inputs; generate multiple independent characters through the CLI.
- Generate an individual field, or an entire category/all unlocked fields.
- Lock/unlock a field or category. Protect author-supplied/manual values by default, with explicit unlock to permit replacement.
- Regenerate field only; field and unlocked dependants; or all unlocked fields.
- Manually edit/clear/reset individual attributes. User-initiated changes to locked values require explicit intention; generation never overwrites them.
- Show potentially stale dependants when a field changes; preserve values until author requests regeneration.
- Produce 5, 10, 25 or a custom bounded number of alternatives without modifying the character. Accept one explicitly or cancel; avoid unnecessary duplicates and report exhausted unique candidates.
- Undo/redo edits, lock changes, accepted alternatives and regeneration as atomic operations. One regeneration affecting several fields must be one undo step; new edits after undo invalidate redo.
- Duplicate a character to explore alternatives.

Phase 3 adds named variants and side-by-side comparison. Use an extensible storage model in Phase 1. Cancellation or failed validation must leave state unchanged.

## 6. Profiles and setting

Allow settings for genre, setting year, geographic region, culture/locale, age bounds, gender preferences, character depth, probability mode, selected personality frameworks and narrative coherence (as supported by the active phase).

Supply extensible genre profiles for contemporary, historical, fantasy and science fiction, plus custom profiles. Fictional cultures and populations must be definable from user data rather than forced into modern countries or naming conventions. Do not silently substitute contemporary records for unsupported historical/cultural selections: explain coverage limits and offer a documented fallback or alternate selection.

Name frequency data should use the character's estimated birth year, not automatically the setting year. Dates/ages are relative to the fictional setting. If only age and year are known, derive an approximate birth year and label it as such. Separate nationality, birthplace, residence, cultural naming locale and languages.

Depth selects fields to populate, not a different storage schema. Unpopulated fields remain accessible.

| Depth | Use |
|---|---|
| Minimal | Walk-on/incidental character |
| Basic | Minor recurring character |
| Standard | Supporting character |
| Detailed | Major character |
| Comprehensive | Protagonist/antagonist |
| Custom | Author-selected categories and fields |

Phase 1 supplies functional depth profiles for available dossier attributes; later phases extend profiles to meaningful psychological and narrative depth. Defaults should be editable; no assumption that every character is an adult or has a conventional family or occupation.

## 7. Character dossier (Phase 1)

The default dynamic schema should cover these groups, with appropriate optionality and depth:

| Category | Representative fields |
|---|---|
| Identity | Given names, surname/family name, full display name, preferred name, nickname (separate), age, date/birth year, gender, pronouns |
| Geography and culture | Nationality, birthplace, residence, cultural locale, languages |
| Physical | Height, weight, build, hair colour/style, eye colour, complexion, distinctive features, general appearance |
| Background | Upbringing, family circumstances, social class, formative background, relationship/marital status |
| Education | Level, qualification, field of study, relevant training |
| Occupation and finances | Occupation, employment status, career background, income/wealth band, financial circumstances |
| Interests and daily life | Hobbies, interests, skills, lifestyle and basic habits |

These are starter fields, not a closed list; authors must be able to define their own. Support naming systems that do not assume Western given-name/surname order or that every person has a surname. Preferred name and nickname must not overwrite each other.

Use sensible ranges/conditional rules for demographics and occupations, but do not invest in exhaustive realism. Keep unsupported attributes explicit and editable. Basic dossier generation must work using bundled legal starter data even without external datasets.

## 8. Personality generation (Phase 2)

Implement personality frameworks through dynamic schema and profile definitions. Allow zero, one or multiple frameworks to be selected.

| Framework | Representation |
|---|---|
| Myers–Briggs-style | E/I, S/N, T/F, J/P; all 16 four-letter types |
| Big Five (OCEAN) | Openness, conscientiousness, extraversion, agreeableness, neuroticism; continuous 0–100 |
| HEXACO | Honesty–humility, emotionality, extraversion, agreeableness, conscientiousness, openness; continuous 0–100 |
| Enneagram | Nine types, with creative core desire/fear associations |
| Dark Triad | Machiavellianism, narcissism, psychopathy-related trait dimensions; continuous 0–100 |
| Four Temperaments | Sanguine, choleric, melancholic, phlegmatic |
| Custom | Author-defined categorical or continuous framework |

Add temperament, virtues, vices, strengths, weaknesses, insecurities, prejudices, values, moral boundaries, habits, mannerisms and speech patterns as configurable attributes.

Optional associations between frameworks and traits must be probabilistic and editable. Avoid claiming scientifically validated cross-framework mappings, psychological diagnoses or predictive authority. These are fictional character heuristics; scores are creative parameters, not clinical results. Do not bundle proprietary questionnaires, test items, commercial assessment materials or branded descriptive text without permission.

## 9. Narrative character generation (Phase 3)

Goal: major characters have several simultaneous problems and competing personal stakes. Do not generate a predetermined plot, scene sequence, final resolution or compulsory character arc.

### 9.1 Narrative attributes

Support single or multiple instances; count ranges configurable by depth/profile and editable by the author.

| Attribute | Meaning |
|---|---|
| Desire | Conscious want |
| Need | Underlying requirement, possibly unrecognised |
| Ambition | Long-term objective |
| Obsession | Disproportionate preoccupation |
| Fear | Outcome the character wants to avoid |
| Secret | Deliberately concealed information |
| Regret | Past decision or experience they wish to change |
| Obligation | Responsibility difficult to escape |
| Vulnerability | Weak point, possibly exploitable |
| Principle | Behavioural or moral boundary |
| Prejudice | Entrenched negative assumption |
| Contradiction | Incompatible beliefs, goals or behaviour |
| Grievance | Perceived injustice |
| Temptation | Opportunity to compromise a principle |
| Current problem | Unresolved situation |
| Formative experience | Past event influencing the present |
| Achievement/failure | Significant past success or setback |

A comprehensive character could have three ambitions, two obsessions, four fears, two secrets, three obligations, five problems and two contradictions. These counts are illustrative and configurable, not quotas.

### 9.2 Structured problems and related entities

Represent problems and significant secrets/experiences as typed entities, not merely a description string. A default problem definition includes description, category, severity (1–10), urgency (1–10), visibility, origin, controllability, emotional investment (1–10), potential consequences, desired resolution and possible moral compromise.

Example: a character with substantial concealed gambling debts may face bankruptcy and marital breakdown, urgently wants to repay the debt without disclosure, and is tempted to misappropriate company funds. The software must not decide whether that happens.

Associate formative experiences, beliefs, fears, obsessions, behaviours, motivations and problems via editable, probabilistic rules. Example chain: childhood poverty → fear of poverty → obsession with accumulating wealth → neglect of family → marital strain. Alternative results, even contradictory ones, are valid creative stimuli.

### 9.3 Coherence modes

- Independent: select eligible attributes largely independently for unexpected combinations.
- Coherent: apply soft associations between existing characteristics and generated candidates.
- Contradictory: deliberately introduce competing desires, behaviours, duties or values while respecting structural constraints.

Support operations such as generating another problem, a secret related to that problem, a contradiction to a belief, a formative experience explaining an obsession, a potential consequence of behaviour, or an obstacle to an ambition.

Provide named character variants, duplication and side-by-side comparisons. Preserve original values while exploring alternatives.

## 10. Relationships and conflict (Phase 4)

Relationships are directed where appropriate; A's view of B may differ from B's view of A. Shared facts (e.g. marriage or joint history) may be modelled once with references into each perspective rather than conflicting duplicate copies.

Default dynamic attributes: relationship type, duration, trust, affection, respect, attraction, resentment, fear, loyalty, dependency, rivalry, obligation, perceived power, desired relationship, public perception, private perception, shared history and unresolved grievance. Numeric dimensions may use 0–100. Do not assume mutual affection, trust or loyalty.

Support first-class shared problems, secrets, experiences and conflicts with stable references to multiple characters. A secret may record its subject, who knows it, who is concealing it and who does not know it (when specified). Deleting or modifying an entity must not silently leave dangling references.

Conflict mechanisms include competing objectives, incompatible values, resource competition, unreciprocated feelings, conflicting obligations, information asymmetry, dependency, past grievance, power imbalance, unintended consequences and misunderstanding. Conflicts can arise between decent people without mutual hostility.

Provide relationship editing, directional relationship matrix, conflict workspace, and relationship/entity locking. Manage multiple simultaneous relationships between a pair. Allow authors to accept, reject or edit every generated relationship and conflict.

## 11. Cast generation (Phase 5)

Generate and manage collections of characters with configurable depth and conflict density.

- **Independent cast:** N unrelated characters.
- **Relationship-first:** generate characters to satisfy a specified relationship structure.
- **Conflict-first:** generate characters with personal investments in a specified conflict.
- **Cast expansion:** generate additional characters who complicate or extend an existing cast without silently altering existing characters or locked links.

Low density creates predominantly independent personal problems; moderate density creates shared interests/conflicts; high density creates multiple overlapping dependencies and conflicts; custom permits author-defined counts and conditions. Define density in terms of actual relationship/conflict generation rules rather than merely UI labels. Permit configurable secrets, alliances, rivalries, obligations and competing objectives.

Provide cast addition, deletion, duplication, editing, regeneration and export. Ensure all references remain valid after changes. Keep generated conflicts unresolved. Character goals and relationships should suggest possible stories, not dictate them.

Example four-character setting: a company founder wants to retain control, his spouse seeks financial security, his deputy wants succession but depends financially on the founder, and a company solicitor wishes to protect both family and professional reputation. A concealed debt can connect several characters. Each also has separate problems. The generator need not discover a perfect plot or make every possible pair antagonistic.

## 12. Data sources and dataset management

### 12.1 Strategy

Do not hand-create massive name datasets already available publicly. Separate explicit acquisition/import/update from runtime generation. Normalise disparate sources into a common data contract so the engine does not contain source-specific selection logic.

Potential sources (verify availability, terms, attribution, licence and redistribution permission before use):

| Source | Intended data/use |
|---|---|
| UK Office for National Statistics (ons.gov.uk) | UK regional/historical birth-name frequency data, surnames where available |
| US Social Security Administration (ssa.gov/oact/babynames/) | Given names and birth-year frequencies |
| US Census Bureau (census.gov) | Name and surname frequencies |
| Faker (faker.readthedocs.io) or Mimesis (mimesis.name) | Localised synthetic names and other basic attributes; check locale coverage |
| GeoNames (geonames.org) | Places and geographical hierarchy |
| Wikidata (wikidata.org) | Countries, languages, occupations and contextual data |
| O*NET (onetcenter.org/database.html) | Occupations, skills, qualifications and work activities |
| ESCO (esco.ec.europa.eu) | European occupations and skills |
| World Bank (data.worldbank.org) | Demographic/economic context |
| IPIP (ipip.ori.org) | Public personality dimensions/item resources, where appropriate |
| WordNet (wordnet.princeton.edu) | Descriptive vocabulary |
| ConceptNet (conceptnet.io) | Semantic associations |

These are candidates, not dependencies or claims that every current dataset or API is freely redistributable. Verify actual versions, access requirements and licensing at implementation time. Do not bundle datasets of individual real people's private details or use real individuals as pre-built fictional profiles. Use aggregate and synthetic records.

Phase 1 requires at least one functional public name-file importer (SSA or ONS recommended), with normalised weighted records and fixture tests. Support import from downloaded files without internet. Network download is optional and explicitly invoked, with timeouts, documented source URLs and meaningful errors. No source download is required to run the installed application. Record exact source/version, licence, records included, acquisition instructions and any transformations. If source access or redistribution is blocked, provide a legal starter dataset and tested importer with fixture; disclose any remaining acquisition limitation.

### 12.2 Data contract

A simple dataset can be a UTF-8 CSV containing a single value column. Rich records may contain stable ID, value, weight (default 1), locale/culture, category, date/year coverage, tags, applicability, genre, associations, source and dataset version. Use stable normalisation and defined duplicate-handling rules. Validate negative/non-finite weights, malformed records, conflicting IDs, file size and path limits. Store bulk dataset metadata in a manifest where appropriate.

Illustrative record (not actual frequency data):

```yaml
id: example_margaret_1950s
value: Margaret
category: given_name
locale: en-GB
name_gender: female
year_from: 1950
year_to: 1959
weight: 150
source: illustrative_example
```

Curated personality/narrative datasets may include association strengths and tags, for example an obsession with punctuality tagged control, time, routine and perfectionism and positively associated with conscientiousness. Associations are editable creative heuristics.

Support user CSV and JSON imports and YAML dataset definitions. Provide validation, preview/counts and documented mapping of imported columns. Do not overwrite source files. User datasets must extend or override defaults explicitly, not by silently dropping existing entries. Dataset updates should be versioned; do not invalidate existing saved values.

### 12.3 Data volume targets

Targets below are aspirations for the completed product, not Phase 1 acceptance quotas. Count unique meaningful records (document locale/year variants separately); prefer quality and legitimate acquisition over manufactured counts.

| Dataset | Target |
|---|---:|
| Given names | 50,000+ |
| Surnames | 50,000+ |
| Countries/nationalities | 200+ |
| Towns/cities | 10,000+ |
| Occupations | 1,000+ |
| Languages | 100+ |
| Educational qualifications | 50 |
| Physical characteristics | 200 |
| Personality characteristics | 300 |
| Hobbies/interests | 300 |
| Habits/mannerisms | 200 |
| Virtues/strengths | 100 |
| Vices/weaknesses | 100 |
| Obsessions | 200 |
| Fears | 200 |
| Ambitions/desires | 200 |
| Secrets | 200 |
| Regrets | 200 |
| Prejudices | 100 |
| Personal problems | 300 |
| Formative experiences | 200 |
| Moral principles | 100 |
| Relationship types | 100 |
| Conflict mechanisms | 100 |
| Personality contradictions | 200 |

Report actual dataset sizes/coverage at each gate. Avoid padding through duplicates or superficial rewording.

## 13. User interface

### 13.1 Terminal workspace

The Textual interface must be keyboard-first, with optional mouse interaction. It should adopt familiar WIDE interaction conventions where practical without copying or depending on the WIDE UI.

```text
 Character Generator                     Contemporary | en-GB | 2026
 ┌───────────────────┬─────────────────────────────────────────────┐
 │ CATEGORIES        │ Margaret Elizabeth Shaw                     │
 │ Identity          │ Detailed | Seed 829147                      │
 │ Physical          │                                             │
 │ Background        │ Attribute       Value             Locked    │
 │ Education         │ Given name      Margaret             [L]    │
 │ Occupation        │ Middle name     Elizabeth            [ ]    │
 │ Interests         │ Surname         Shaw                 [L]    │
 │                   │ Preferred name  Maggie               [ ]    │
 │                   │ Nickname        —                    [ ]    │
 │                   │ Age             47                   [L]    │
 │                   │ Gender          Female               [L]    │
 │                   │ Nationality     British              [ ]    │
 │                   │ Birthplace      Bristol              [ ]    │
 │                   │ Pronouns        She/her              [ ]    │
 └───────────────────┴─────────────────────────────────────────────┘
 F2 Edit  F3 Generate  F4 Lock  F5 Alternatives  F6 Regenerate  F10 Menu
```

This is an illustrative layout, not a pixel-exact design. Populate category/field rows dynamically. Display selected field, its value, lock state, provenance/validation status where useful, character name, active profile, depth and seed. Show actionable warnings; distinguish unset from deliberately empty. Long values must be editable without truncation.

Provide character creation, selection, duplication, deletion with confirmation, category navigation, field search, editing, generation (field/category/all), alternatives, locking and undo/redo. Include save/open, JSON/Markdown/plain-text export and access to generation settings. Show unsaved changes and prompt before discarding them.

### 13.2 New character dialogue

Provide accessible controls for depth, genre, setting year, culture/locale, age/range, gender preferences, generation mode, seed, constraints and optional author inputs. Later phases enable framework selection and narrative coherence choices. The author must be able to set an arbitrary schema-defined field constraint or initial value, rather than being restricted to a fixed list of identity fields.

Use sensible editable defaults and show a concise configuration summary before generation. Do not promise unsupported data coverage or display later-phase operations as if functional.

### 13.3 Alternative selection

A selected field can request alternative values (5, 10, 25 or a custom count). Display eligible candidates with selection, more alternatives and cancel actions. No changes to the character until acceptance. If the field is locked, generation can offer suggestions but replacement requires an explicit author decision to unlock/edit it. Acceptance is undoable.

### 13.4 Workspaces by phase

| Workspace | Target |
|---|---|
| Character dossier | Phase 1 |
| Basic character collection/navigation | Phase 1 |
| Generation profiles | Phase 1, expanded later |
| Dataset inspection/import/validation | Phase 1 CLI and essential TUI operations; full visual manager may follow |
| Schema/category configuration | Phase 1 through editable files and validation; visual schema editor later |
| Personality | Phase 2 |
| Narrative problems, motivations and variants | Phase 3 |
| Relationships, relationship matrix and conflicts | Phase 4 |
| Cast generation and management | Phase 5 |

The eventual UI should support dataset and schema management without requiring the author to edit Python. A full graphical configuration editor is not required for the Phase 1 gate.

### 13.5 Keyboard conventions

| Shortcut | Intended action |
|---|---|
| Insert | Create entity/character |
| Delete | Delete selected entity/item, with appropriate confirmation |
| Ctrl+S | Save |
| Ctrl+Z | Undo |
| Ctrl+Y | Redo |
| Ctrl+F | Search |
| Ctrl+Space | Multi-select where relevant |
| Tab / Shift+Tab | Change focus |
| F10 | Main menu |
| Escape | Cancel/close dialogue |
| F2 | Edit selected attribute |
| F3 | Generate selected attribute |
| F4 | Toggle lock |
| F5 | Show alternatives |
| F6 | Regeneration options |

Function keys are proposed defaults; document any justified adjustments made to avoid framework/terminal conflicts. Context-sensitive Delete and text input editing must behave correctly. No destructive global shortcut should fire accidentally in an editable text widget. All essential operations must work without a mouse, show meaningful focus/cursor indicators, and allow scrolling and reliable selection, including on small terminals. Dialogues must restore focus correctly after close.

### 13.6 CLI and Python API

The application must expose the engine programmatically and provide automation-friendly CLI commands. Illustrative syntax:

```bash
# Launch the standalone TUI
character-generator

# Generate a detailed dossier
character-generator generate --depth detailed --culture en-GB --year 2026 --seed 12345

# Generate multiple independent characters
character-generator generate --count 20 --depth basic --format json

# Generate alternatives for an attribute
character-generator alternatives --attribute occupation --count 10

# Import and validate author data
character-generator data import names.csv
character-generator schema validate custom.yaml
```

Document actual command syntax, parameters, profiles, formats, exit status and environment. Provide --help. Accept author-supplied constraints, seed and setting configuration. Support structured input for existing context where alternatives/regeneration depend on it. JSON-mode stdout must contain machine-readable output only; progress/warnings go to stderr or a documented JSON diagnostics field. Failures return non-zero exit codes; no TUI required for batch operations.

The Python API must allow loading definitions/data, generation, alternatives, edit/lock/regenerate operations, validation and serialisation without importing Textual or WIDE.

## 14. Persistence, safety and quality requirements

- Save and reopen without losing custom fields, generated values, locks, profile selections, provenance, IDs or applicable references. Undo/redo must work within the editing session; persistence of the undo stack across application restart is not a Phase 1 requirement.
- Use atomic file saves (temporary sibling followed by atomic replacement on the same filesystem). On failed saves, preserve the last valid file and report the error. Reject or handle unexpected concurrent file changes; never silently overwrite another session's modifications.
- JSON exports must retain machine-readable values and metadata; Markdown/plain-text should group user-facing labels and rendered values by category. Support Unicode names/scripts, headings and multiline text. Preserve canonical units in structured interchange.
- No telemetry, automatic background downloads, LLM calls or remote generation. Optional data acquisition is a separate explicit action.
- Validate imported content, limits, encodings and references. Do not evaluate arbitrary expressions, dynamically execute configuration, or unpack untrusted archives without appropriate path and resource protections.
- Use practical, clear diagnostics rather than raw tracebacks for typical input errors.
- Document dependencies, licences, dataset provenance and known limitations.
- Initial performance objective: ordinary interactive generation/edit/lock operations complete in approximately 100 ms after dataset load on a typical system; measure and report results and hardware rather than asserting an untested guarantee. Large imports, batch generation and startup may take longer; maintain responsive status and bounded resource usage.
- Do not optimise prematurely or introduce database/caching layers without demonstrated need.

## 15. Verification and phase gates

Use deterministic automated unit/integration tests, fixture data, CLI subprocess smoke tests and Textual test/pilot tests. Add tests alongside implementation rather than postponing them. Distribution tests should use fixed seeds, adequate sample sizes and reasonable tolerances; avoid flaky statistical assertions. A manual UAT checklist supplements automated tests.

### 15.1 Phase 1 acceptance criteria (mandatory)

| ID | Testable criterion |
|---|---|
| P1-01 | A clean isolated installation runs standalone on Linux without a WIDE installation or database. |
| P1-02 | Adding a custom field and category in configuration makes them available to generation, UI, editing, validation, persistence and export without Python changes. |
| P1-03 | Bundled starter data produces a useful complete basic dossier offline; depth profiles select different sets of fields. Provide contemporary, historical, fantasy and science-fiction profile examples and custom extension documentation. |
| P1-04 | CSV/YAML datasets load and validate; simple CSV and JSON imports work. Invalid files produce useful errors without partial destructive changes. |
| P1-05 | Uniform/weighted selection, integer and decimal ranges, bounded normal distribution, repeated selection and derivation operate with validated parameters. Probability modes are documented and statistically tested. |
| P1-06 | Dependencies are ordered correctly, cycles diagnosed and impossible requests bounded. Hard constraints reject invalid data; soft warnings are overridable. |
| P1-07 | Identical seed, inputs, versions and operation sequence reproduce generated values, including across fresh processes. Record the reproducibility contract. |
| P1-08 | Locked fields/categories and protected manual values survive all regeneration modes, including dependent regeneration. |
| P1-09 | Manual edits work on custom and built-in fields. Editing a dependency marks affected values for review and does not silently overwrite them. |
| P1-10 | Alternatives can be generated, cancelled or accepted; cancellation leaves the character intact and acceptance is undoable. |
| P1-11 | Undo/redo works for single edits and multi-field atomic operations. Character duplication does not mutate its source. |
| P1-12 | Save, reopen and round-trip editable Unicode/custom data, locks, IDs, provenance, schema versions and profile information without loss. Test failure-safe writes, unsupported versions and malformed input. |
| P1-13 | JSON, Markdown and plain-text export function and include appropriate values; JSON is documented, machine-readable and lossless for supported character data. |
| P1-14 | Metric canonical storage and display conversion are tested, including rounding and unchanged stored values after repeated display toggles. |
| P1-15 | CLI generation/batch generation, alternatives, import and schema validation run without a TUI. Test exit codes and JSON stdout. |
| P1-16 | TUI supports keyboard-only generation, selection, edit, lock, alternatives, regenerate, undo/redo, save/open and export, with correct focus and menus. |
| P1-17 | At least one real public name dataset file format has a functioning importer tested against representative fixtures, with provenance/licensing notes and instructions for acquiring actual data. Report if live data was not obtained/tested. |
| P1-18 | Stable entity IDs and extensible reference/relationship representations persist safely. Narrative relationship generation is not required at this gate. |
| P1-19 | A documented Python API exercises the same engine as the CLI and TUI and has no WIDE dependency. |
| P1-20 | Verified development behaviour remains within the authorised directory; no WIDE integration, repository-wide changes or global installations. |
| P1-21 | README, example schemas/data, schema/rules documentation, data/licence inventory, test commands and manual UAT checklist are complete. |
| P1-22 | All claimed test outcomes have evidence; failures, skipped tests, limitations, missing datasets and unfinished work are recorded explicitly. |

Example manual acceptance sequence:

1. Launch in a terminal using the documented local command; generate a Basic contemporary character.
2. Navigate all categories with keyboard only; check the selected row and focus.
3. Lock given name and age; edit preferred name and nickname independently.
4. Regenerate the entire character; verify locked/author-protected values survive.
5. Change age substantially; verify dependent occupation/education fields remain unchanged but are marked for review where relevant.
6. Generate alternatives for occupation, cancel once, then accept an alternative; undo and redo.
7. Toggle metric/imperial display and verify canonical stored height/weight remain identical.
8. Add a custom attribute and category through configuration; validate and reload; generate/edit it without code changes.
9. Save, close, reopen, compare locks, Unicode values and custom attributes; export JSON/Markdown/plain text.
10. Run CLI with a fixed seed twice, compare generated values; generate multiple independent characters.
11. Import a simple name CSV and public-format fixture; test validation errors and recovery.
12. Test a small terminal, focus movement, text editor shortcuts, search, escape/cancel and unsaved-change confirmation.

### 15.2 Phase 2 acceptance criteria

- All 16 Myers–Briggs-style types, nine Enneagram types and four temperaments are reachable under unconstrained generation.
- Big Five, HEXACO and Dark Triad dimensions generate configurable continuous scores in declared ranges.
- New framework definitions work without new engine code.
- Multiple selected frameworks can influence trait generation using documented optional associations without asserting a scientific mapping.
- Depth profiles, field/category locking, alternatives, manual editing, persistence and export work for the new attributes.
- Tests cover distribution bounds, conditional influences and deliberately unusual results.

### 15.3 Phase 3 acceptance criteria

- Configurable multiple ambitions, desires, needs, fears, problems, secrets and other narrative instances.
- Structured problems and other entities carry stable IDs and relevant attributes.
- Related generation operates on selected existing attributes/entities; causal associations and contradictory results are supported.
- Independent, coherent and contradictory generation modes produce demonstrably different behaviour with documented rules.
- Named variants can be saved and compared without changing the original.
- Authors can edit or reject all narrative suggestions; no automatically imposed plot or resolution.

### 15.4 Phase 4 acceptance criteria

- A→B and B→A relationships can carry different values; cycles are legitimate.
- New relationship attributes and types can be defined through configuration.
- Shared entities retain a single identity across multiple references and save/reopen.
- Conflict generation produces editable competing goals, interests and obligations.
- Relationship matrix and conflict workspaces support navigation, editing and locking.
- Regeneration preserves locked relationships; deleting entities does not leave silent dangling references.

### 15.5 Phase 5 acceptance criteria

- Generate a requested number of independent characters (subject to documented practical resource limits).
- Relationship-first and conflict-first generation produce casts satisfying declared structural inputs or return actionable failure.
- Cast expansion introduces new connected characters without unexpected mutation of the existing cast.
- Configured conflict density changes generated counts/intensity according to documented criteria.
- Cast add, delete, edit, duplicate, regenerate, save/reopen and export work, maintaining identity/references.
- Results remain author-editable and no plot outcome is forced.

### 15.6 Phase 6 — excluded future integration

The standalone interchange contract and stable IDs should make future field mapping into WIDE possible. Integration will require an independently approved assessment of the then-current character model, extension/plugin APIs, schema mapping, units and provenance, duplicate/merge behaviour, transactional staged imports, and integration tests.

Do not make assumptions about the current WIDE plugin protocol. Do not modify WIDE code or storage to facilitate it now.

## 16. Phase 1 implementation and handover process

1. Read relevant repository rules and inspect WIDE character models/plugin documentation read-only. Record compatibility observations without modifying those components.
2. Review this specification and identify ambiguities. Make small, justified implementation choices and document them; seek approval for scope or architectural changes.
3. Establish isolated paths, package structure, virtual environment/dependencies and reproducible local build/test commands.
4. Implement models, definitions, dataset loading, generic engine, validation and editing service with tests.
5. Add legal bundled datasets, examples and at least one public name importer.
6. Implement persistence, CLI and exports, then Textual TUI.
7. Run all plugin tests, focused deterministic checks, CLI and TUI smoke tests; record exact commands and outcomes.
8. Deliver a runnable local installation or launcher, complete instructions, known limitations, dataset inventory, Phase 1 acceptance matrix, and a manual UAT checklist.

The handover must name the implemented/rejected/deferred requirements, paths changed, actual dependency versions, data coverage, test evidence (pass/fail/skip), unresolved blockers and any deviations from this specification. Do not describe unimplemented features as complete, or call the phase accepted solely because automated tests pass.

**Stop after Phase 1 handover and await the author's UAT and instruction.** If the phase cannot meet all criteria, report the exact gaps and stop for direction rather than silently reducing scope or starting Phase 2.

## 17. Explicit exclusions and unresolved decisions

- No WIDE integration, manuscript generation, plot planning, automatic conflict resolution, external paid AI, telemetry or clinical psychological assessment.
- Public dataset coverage/licences and exact upstream file formats require verification before bundling; named sources are candidates, not an audited inventory.
- Exact schema grammar, probability transformations, package module layout, CLI flags and keyboard mappings may be refined within the agreed architecture, documented and tested.
- Full visual dataset/schema editors, named variants, relationship matrix and cast generation are later work, not reasons to delay Phase 1.
- Data-volume targets describe the long-term product; record actual coverage honestly at every phase.
- The 100 ms performance figure is an engineering objective, not an established benchmark.
- The author retains the final judgement on character plausibility and narrative value.

**End of specification.**
