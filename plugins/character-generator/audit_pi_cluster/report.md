# Character generator data audit

Model: qwen3:8b
Files: 161. Chunks: 265. Reviewed: 8. Pending: 250. Errors: 7.
Findings: {'medium': 32, 'info': 40}.

LLM findings are suggestions requiring human review. No external licensing or demographic facts verified.
A clean report is not proof of correctness. Static checks and LLM excerpts do not replace the engine's regression and schema validation tests.

## Coverage

| File | Records | Reviewed / chunks |
|---|---:|---:|
| DATA_SOURCES.md | — | 0 / 2 |
| KNOWN_ISSUES.md | — | 1 / 2 |
| README.md | — | 3 / 3 |
| SPECIFICATION.md | — | 4 / 15 |
| data/achievements.csv | 8 | 0 / 1 |
| data/adaptability_levels.csv | 5 | 0 / 1 |
| data/ambitions.csv | 15 | 0 / 1 |
| data/assertiveness_levels.csv | 6 | 0 / 1 |
| data/authority_attitudes.csv | 5 | 0 / 1 |
| data/beliefs.csv | 9 | 0 / 1 |
| data/builds.csv | 11 | 0 / 1 |
| data/classical_temperaments.yaml | — | 0 / 1 |
| data/competing_interests.csv | 8 | 0 / 1 |
| data/complexions.csv | 10 | 0 / 1 |
| data/concrete_objectives.csv | 20 | 0 / 1 |
| data/confidence_levels.csv | 6 | 0 / 1 |
| data/conflict_styles.csv | 5 | 0 / 1 |
| data/consequences.csv | 7 | 0 / 1 |
| data/contradictions.csv | 8 | 0 / 1 |
| data/cultural_locales.csv | 26 | 0 / 1 |
| data/decision_making_styles.csv | 5 | 0 / 1 |
| data/desired_outcomes.csv | 8 | 0 / 1 |
| data/desires.csv | 16 | 0 / 1 |
| data/disposition_summaries.csv | 6 | 0 / 1 |
| data/dispositions.csv | 10 | 0 / 1 |
| data/distinctive_features.csv | 15 | 0 / 1 |
| data/education_levels.csv | 10 | 0 / 1 |
| data/emotional_intelligence_levels.csv | 5 | 0 / 1 |
| data/emotional_tendencies.csv | 9 | 0 / 1 |
| data/employment_statuses.csv | 9 | 0 / 1 |
| data/enneagram_types.yaml | — | 0 / 1 |
| data/eye_colours.csv | 7 | 0 / 1 |
| data/failures.csv | 7 | 0 / 1 |
| data/family_circumstances.csv | 12 | 0 / 1 |
| data/fears.csv | 20 | 0 / 1 |
| data/fields_of_study.csv | 20 | 0 / 1 |
| data/financial_circumstances.csv | 8 | 0 / 1 |
| data/formative_backgrounds.csv | 12 | 0 / 1 |
| data/formative_experiences.csv | 12 | 0 / 1 |
| data/genders.csv | 3 | 0 / 1 |
| data/given_names.csv | 40 | 0 / 1 |
| data/grievances.csv | 9 | 0 / 1 |
| data/habits.csv | 15 | 0 / 1 |
| data/hair_colours.csv | 12 | 0 / 1 |
| data/hair_styles.csv | 14 | 0 / 1 |
| data/hobbies.csv | 24 | 0 / 1 |
| data/humour_styles.csv | 6 | 0 / 1 |
| data/impulsiveness_levels.csv | 5 | 0 / 1 |
| data/income_bands.csv | 8 | 0 / 1 |
| data/insecurities.csv | 6 | 0 / 1 |
| data/interests_list.csv | 18 | 0 / 1 |
| data/languages.csv | 34 | 0 / 1 |
| data/lifestyles.csv | 10 | 0 / 1 |
| data/mannerisms.csv | 7 | 0 / 1 |
| data/mbti_types.yaml | — | 0 / 1 |
| data/moral_boundaries.csv | 5 | 0 / 1 |
| data/moral_principles.csv | 6 | 0 / 1 |
| data/nationalities.csv | 30 | 0 / 1 |
| data/needs.csv | 11 | 0 / 1 |
| data/nicknames.csv | 14 | 0 / 1 |
| data/obligations.csv | 15 | 0 / 1 |
| data/obsessions.csv | 13 | 0 / 1 |
| data/obstacles.csv | 8 | 0 / 1 |
| data/occupations.csv | 41 | 0 / 1 |
| data/patience_levels.csv | 5 | 0 / 1 |
| data/personal_problems.csv | 15 | 0 / 1 |
| data/personal_stakes.csv | 8 | 0 / 1 |
| data/personality_traits.csv | 14 | 0 / 1 |
| data/places.csv | 42 | 0 / 1 |
| data/preferred_names.csv | 9 | 0 / 1 |
| data/prejudices.csv | 5 | 0 / 1 |
| data/principles.csv | 8 | 0 / 1 |
| data/qualifications.csv | 11 | 0 / 1 |
| data/regrets.csv | 13 | 0 / 1 |
| data/relationship_statuses.csv | 9 | 0 / 1 |
| data/risk_tolerances.csv | 5 | 0 / 1 |
| data/score_bands.yaml | — | 0 / 3 |
| data/secrets.csv | 16 | 0 / 1 |
| data/skills.csv | 17 | 0 / 1 |
| data/social_behaviours.csv | 6 | 0 / 1 |
| data/social_classes.csv | 9 | 0 / 1 |
| data/speech_patterns.csv | 6 | 0 / 1 |
| data/strengths.csv | 10 | 0 / 1 |
| data/surnames.csv | 24 | 0 / 1 |
| data/temperament_terms.csv | 10 | 0 / 1 |
| data/temptations.csv | 12 | 0 / 1 |
| data/training_types.csv | 12 | 0 / 1 |
| data/upbringings.csv | 16 | 0 / 1 |
| data/values.csv | 12 | 0 / 1 |
| data/vices.csv | 10 | 0 / 1 |
| data/virtues.csv | 10 | 0 / 1 |
| data/vulnerabilities.csv | 12 | 0 / 1 |
| data/weaknesses.csv | 10 | 0 / 1 |
| docs/COHERENCE_ASSESSMENT.json | — | 0 / 1 |
| docs/COHERENCE_ASSESSMENT.md | — | 0 / 1 |
| docs/NARRATIVE_3A_ASSESSMENT.json | — | 0 / 1 |
| docs/NARRATIVE_3A_ASSESSMENT.md | — | 0 / 1 |
| docs/NARRATIVE_ASSESSMENT.json | — | 0 / 1 |
| docs/NARRATIVE_ASSESSMENT.md | — | 0 / 1 |
| docs/PERSONALITY_ASSESSMENT.json | — | 0 / 1 |
| docs/PERSONALITY_ASSESSMENT.md | — | 0 / 1 |
| examples/character_basic.md | — | 0 / 1 |
| examples/character_basic.txt | — | 0 / 1 |
| examples/character_comprehensive.md | — | 0 / 1 |
| examples/character_comprehensive.txt | — | 0 / 1 |
| examples/character_comprehensive_phase3.md | — | 0 / 3 |
| examples/character_comprehensive_phase3.txt | — | 0 / 2 |
| examples/character_detailed.md | — | 0 / 1 |
| examples/character_detailed.txt | — | 0 / 1 |
| examples/custom_profile.example.md | — | 0 / 1 |
| examples/custom_schema.example.md | — | 0 / 1 |
| examples/example_project.json | — | 0 / 9 |
| examples/example_project_phase3.json | — | 0 / 14 |
| examples/samples/sample_contemporary_basic_1001.md | — | 0 / 1 |
| examples/samples/sample_contemporary_basic_1001.txt | — | 0 / 1 |
| examples/samples/sample_contemporary_comprehensive_1004.md | — | 0 / 4 |
| examples/samples/sample_contemporary_comprehensive_1004.txt | — | 0 / 4 |
| examples/samples/sample_contemporary_detailed_1003.md | — | 0 / 3 |
| examples/samples/sample_contemporary_detailed_1003.txt | — | 0 / 3 |
| examples/samples/sample_contemporary_minimal_1000.md | — | 0 / 1 |
| examples/samples/sample_contemporary_minimal_1000.txt | — | 0 / 1 |
| examples/samples/sample_contemporary_standard_1002.md | — | 0 / 2 |
| examples/samples/sample_contemporary_standard_1002.txt | — | 0 / 2 |
| examples/samples/sample_fantasy_basic_1021.md | — | 0 / 1 |
| examples/samples/sample_fantasy_basic_1021.txt | — | 0 / 1 |
| examples/samples/sample_fantasy_comprehensive_1024.md | — | 0 / 4 |
| examples/samples/sample_fantasy_comprehensive_1024.txt | — | 0 / 3 |
| examples/samples/sample_fantasy_detailed_1023.md | — | 0 / 3 |
| examples/samples/sample_fantasy_detailed_1023.txt | — | 0 / 3 |
| examples/samples/sample_fantasy_minimal_1020.md | — | 0 / 1 |
| examples/samples/sample_fantasy_minimal_1020.txt | — | 0 / 1 |
| examples/samples/sample_fantasy_standard_1022.md | — | 0 / 2 |
| examples/samples/sample_fantasy_standard_1022.txt | — | 0 / 2 |
| examples/samples/sample_historical_basic_1011.md | — | 0 / 1 |
| examples/samples/sample_historical_basic_1011.txt | — | 0 / 1 |
| examples/samples/sample_historical_comprehensive_1014.md | — | 0 / 4 |
| examples/samples/sample_historical_comprehensive_1014.txt | — | 0 / 3 |
| examples/samples/sample_historical_detailed_1013.md | — | 0 / 3 |
| examples/samples/sample_historical_detailed_1013.txt | — | 0 / 3 |
| examples/samples/sample_historical_minimal_1010.md | — | 0 / 1 |
| examples/samples/sample_historical_minimal_1010.txt | — | 0 / 1 |
| examples/samples/sample_historical_standard_1012.md | — | 0 / 2 |
| examples/samples/sample_historical_standard_1012.txt | — | 0 / 2 |
| examples/samples/sample_science_fiction_basic_1031.md | — | 0 / 1 |
| examples/samples/sample_science_fiction_basic_1031.txt | — | 0 / 1 |
| examples/samples/sample_science_fiction_comprehensive_1034.md | — | 0 / 4 |
| examples/samples/sample_science_fiction_comprehensive_1034.txt | — | 0 / 4 |
| examples/samples/sample_science_fiction_detailed_1033.md | — | 0 / 3 |
| examples/samples/sample_science_fiction_detailed_1033.txt | — | 0 / 3 |
| examples/samples/sample_science_fiction_minimal_1030.md | — | 0 / 1 |
| examples/samples/sample_science_fiction_minimal_1030.txt | — | 0 / 1 |
| examples/samples/sample_science_fiction_standard_1032.md | — | 0 / 2 |
| examples/samples/sample_science_fiction_standard_1032.txt | — | 0 / 2 |
| profiles/default.yaml | — | 0 / 1 |
| rules/cross_framework.yaml | — | 0 / 1 |
| rules/narrative.yaml | — | 0 / 1 |
| rules/narrative_context.yaml | — | 0 / 1 |
| rules/occupation.yaml | — | 0 / 1 |
| rules/personality.yaml | — | 0 / 1 |
| rules/physical.yaml | — | 0 / 1 |
| schemas/basic.yaml | — | 0 / 15 |

## High (0)


## Medium (32)

- **SPECIFICATION.md**:30 [llm; Implementation Phases] — The deliverable for Phase 1 is described as 'usable standalone dossier generator,' but the specification does not define what 'usable' means or what features are required.
  - Evidence: \| 1 \| Dynamic engine, dossier generation, datasets, CLI, TUI, persistence and exports \| Usable standalone dossier generator \|
  - Suggested fix: Define the minimum requirements for a 'usable standalone dossier generator' to ensure clarity and alignment with the project goals.
- **SPECIFICATION.md**:35 [llm; Implementation Phases] — The phase is marked as 'not authorised by this specification,' which may lead to confusion about its status and implementation.
  - Evidence: \| 6 \| WIDE integration \| Separate future assignment; not authorised by this specification \|
  - Suggested fix: Clarify whether WIDE integration is a future phase or an optional feature that can be added later.
- **SPECIFICATION.md**:36 [llm; Implementation Phases] — The implementation gate is ambiguous and lacks a clear process for author review and phase progression.
  - Evidence: **Implementation gate:** Implement Phase 1 only until the author has reviewed and accepted it and explicitly authorises the next phase.
  - Suggested fix: Define a formal review process and criteria for author approval of each phase before proceeding.
- **SPECIFICATION.md**:42 [llm; Repository Boundaries] — The requirement is overly restrictive and may hinder necessary development, such as using external libraries or tools within the permitted subtree.
  - Evidence: - All created or modified files MUST reside under `plugins/character-generator/`.
  - Suggested fix: Clarify that the permitted subtree includes all necessary dependencies and tools, and allow for isolated development within the subtree.
- **SPECIFICATION.md**:45 [llm; Repository Boundaries] — This list is extensive and may prevent necessary modifications to support the character generator, such as integrating with existing WIDE components.
  - Evidence: - Do not modify WIDE source, Rust crates, application configuration, root Cargo files, root dependency manifests, tests, fixtures, documentation, build tools, manuscripts, existing databases, Git configuration or other plugins.
  - Suggested fix: Clarify which components are off-limits and which can be modified or extended within the permitted subtree.
- **SPECIFICATION.md**:47 [llm; Repository Boundaries] — This may prevent the use of necessary tools or libraries that are commonly installed globally, which could hinder development.
  - Evidence: - Isolate virtual environments, dependency caches, Python bytecode, test artefacts, temporary files, logs, generated data and downloads within the permitted subtree. Do not install packages globally.
  - Suggested fix: Clarify that virtual environments and dependencies should be managed within the permitted subtree, and that global installations are not required.
- **SPECIFICATION.md**:49 [llm; Repository Boundaries] — This may prevent necessary integration with WIDE in future phases, even though it's stated that integration is outside the current scope.
  - Evidence: - Do not implement integration, invoke WIDE, or write to WIDE's storage.
  - Suggested fix: Clarify that integration is not permitted in Phase 1 but may be considered in later phases with explicit authorization.
- **SPECIFICATION.md**:50 [llm; Repository Boundaries] — This may prevent necessary development if a prerequisite is not met, even if it's within the permitted subtree.
  - Evidence: - If a prerequisite cannot be satisfied within the permitted boundary, report the blocker and stop before crossing it.
  - Suggested fix: Clarify that the permitted subtree includes all necessary resources and that development should proceed within it.
- **SPECIFICATION.md**:285 [llm; Schema Consistency] — The 'Background' field includes 'relationship/marital status', which may conflict with 'formative background' and 'family circumstances' in terms of scope and overlap.
  - Evidence: \| Background \| Upbringing, family circumstances, social class, formative background, relationship/marital status \|
  - Suggested fix: Clarify the boundaries between 'formative background', 'family circumstances', and 'relationship/marital status' to avoid redundancy or confusion.
- **SPECIFICATION.md**:287 [llm; Schema Consistency] — The 'occupation and finances' field includes 'career background', which may overlap with 'formative background' and 'occupation' in other sections.
  - Evidence: \| Occupation and finances \| Occupation, employment status, career background, income/wealth band, financial circumstances \|
  - Suggested fix: Ensure that 'career background' is clearly differentiated from 'formative background' and 'occupation' to avoid redundancy.
- **SPECIFICATION.md**:288 [llm; Schema Consistency] — The 'Interests and daily life' field includes 'basic habits', which may overlap with 'habits' in other sections.
  - Evidence: \| Interests and daily life \| Hobbies, interests, skills, lifestyle and basic habits \|
  - Suggested fix: Clarify the distinction between 'basic habits' and 'habits' to avoid redundancy.
- **SPECIFICATION.md**:300 [llm; Schema Consistency] — The 'Myers–Briggs-style' framework includes all 16 types, which may be too rigid for a fictional character generator that allows for customization.
  - Evidence: \| Myers–Briggs-style \| E/I, S/N, T/F, J/P; all 16 four-letter types \|
  - Suggested fix: Allow for flexibility in the Myers–Briggs framework, such as selecting subsets of types or allowing custom combinations.
- **SPECIFICATION.md**:303 [llm; Schema Consistency] — The 'Enneagram' framework includes nine types, which may be too rigid for a fictional character generator that allows for customization.
  - Evidence: \| Enneagram \| Nine types, with creative core desire/fear associations \|
  - Suggested fix: Allow for flexibility in the Enneagram framework, such as selecting subsets of types or allowing custom combinations.
- **SPECIFICATION.md**:304 [llm; Schema Consistency] — The 'Dark Triad' framework includes continuous 0–100 scores, which may be too rigid for a fictional character generator that allows for customization.
  - Evidence: \| Dark Triad \| Machiavellianism, narcissism, psychopathy-related trait dimensions; continuous 0–100 \|
  - Suggested fix: Allow for flexibility in the Dark Triad framework, such as selecting subsets of traits or allowing custom combinations.
- **SPECIFICATION.md**:305 [llm; Schema Consistency] — The 'Four Temperaments' framework includes four types, which may be too rigid for a fictional character generator that allows for customization.
  - Evidence: \| Four Temperaments \| Sanguine, choleric, melancholic, phlegmatic \|
  - Suggested fix: Allow for flexibility in the Four Temperaments framework, such as selecting subsets of types or allowing custom combinations.
- **SPECIFICATION.md**:306 [llm; Schema Consistency] — The 'Custom' framework allows for author-defined frameworks, which may be too vague and require additional guidance for users.
  - Evidence: \| Custom \| Author-defined categorical or continuous framework \|
  - Suggested fix: Provide examples or guidelines for creating custom frameworks to ensure consistency and usability.
- **SPECIFICATION.md**:391 [llm; Data Source Strategy] — The strategy lacks specificity on how to normalize disparate sources into a common data contract, which could lead to implementation ambiguity.
  - Evidence: Do not hand-create massive name datasets already available publicly. Separate explicit acquisition/import/update from runtime generation. Normalise disparate sources into a common data contract so the engine does not contain source-specific selection logic.
  - Suggested fix: Define a clear normalization process or reference an existing standard for data contract design.
- **SPECIFICATION.md**:393 [llm; Data Source Strategy] — The list of potential sources is not accompanied by specific licensing or terms verification guidance, which could lead to legal or ethical issues.
  - Evidence: Potential sources (verify availability, terms, attribution, licence and redistribution permission before use):
  - Suggested fix: Include a section or reference that outlines how to verify licensing, terms, and redistribution permissions for each listed source.
- **SPECIFICATION.md**:395 [llm; Data Source Strategy] — The use of UK Office for National Statistics data is not clearly defined in terms of how it will be integrated into character generation.
  - Evidence: \| UK Office for National Statistics (ons.gov.uk) \| UK regional/historical birth-name frequency data, surnames where available \|
  - Suggested fix: Clarify the intended use of this data, such as for generating names or historical context.
- **SPECIFICATION.md**:397 [llm; Data Source Strategy] — The data source is not clearly defined in terms of how it will be used for name generation, which could lead to implementation ambiguity.
  - Evidence: \| UK Office for National Statistics (ons.gov.uk) \| UK regional/historical birth-name frequency data, surnames where available \|
  - Suggested fix: Specify how the data will be used, such as for generating names based on regional or historical frequency data.
- **SPECIFICATION.md**:400 [llm; Data Source Strategy] — The recommendation to 'check locale coverage' is vague and lacks a defined process for verifying locale support.
  - Evidence: \| Faker (faker.readthedocs.io) or Mimesis (mimesis.name) \| Localised synthetic names and other basic attributes; check locale coverage \|
  - Suggested fix: Specify a method or tool for verifying locale coverage, such as a list of supported locales or a testing framework.
- **SPECIFICATION.md**:407 [llm; Data Source Strategy] — The use of WordNet for descriptive vocabulary is not clearly defined in terms of how it will be integrated into character generation.
  - Evidence: \| WordNet (wordnet.princeton.edu) \| Descriptive vocabulary \|
  - Suggested fix: Clarify the intended use of WordNet, such as for generating descriptive traits or vocabulary-based personality attributes.
- **SPECIFICATION.md**:409 [llm; Data Source Strategy] — The statement is somewhat redundant and could be more clearly structured to emphasize the importance of verification at implementation time.
  - Evidence: These are candidates, not dependencies or claims that every current dataset or API is freely redistributable. Verify actual versions, access requirements and licensing at implementation time.
  - Suggested fix: Rephrase to emphasize the necessity of verification and provide a checklist or reference for implementation.
- **SPECIFICATION.md**:410 [llm; Data Source Strategy] — The statement is a general guideline but lacks specific enforcement mechanisms or examples of synthetic records.
  - Evidence: Do not bundle datasets of individual real people's private details or use real individuals as pre-built fictional profiles. Use aggregate and synthetic records.
  - Suggested fix: Provide examples of synthetic records or a framework for generating synthetic data to ensure compliance.
- **examples/character_comprehensive_phase3.md**:267 [static; duplicate_entity_title] — Repeated problem title also at line 237; verify distinct entities
  - Evidence: A failing marriage
- **examples/samples/sample_contemporary_comprehensive_1004.md**:321 [static; duplicate_entity_title] — Repeated problem title also at line 246; verify distinct entities
  - Evidence: A friend who betrayed their trust
- **examples/samples/sample_contemporary_detailed_1003.md**:262 [static; duplicate_entity_title] — Repeated problem title also at line 217; verify distinct entities
  - Evidence: An unresolved feud with a sibling
- **examples/samples/sample_fantasy_comprehensive_1024.md**:276 [static; duplicate_entity_title] — Repeated problem title also at line 246; verify distinct entities
  - Evidence: The burden of caring for an ill parent
- **examples/samples/sample_historical_detailed_1013.md**:248 [static; duplicate_entity_title] — Repeated problem title also at line 218; verify distinct entities
  - Evidence: A friend who betrayed their trust
- **examples/samples/sample_historical_detailed_1013.md**:263 [static; duplicate_entity_title] — Repeated problem title also at line 218; verify distinct entities
  - Evidence: A friend who betrayed their trust
- **examples/samples/sample_science_fiction_comprehensive_1034.md**:307 [static; duplicate_entity_title] — Repeated problem title also at line 277; verify distinct entities
  - Evidence: A legal dispute that threatens everything
- **examples/samples/sample_science_fiction_comprehensive_1034.md**:322 [static; duplicate_entity_title] — Repeated problem title also at line 262; verify distinct entities
  - Evidence: Fear of losing their home

## Low (0)


## Info (40)

- **KNOWN_ISSUES.md**:19 [llm; Documentation Clarity] — The statement about dataset size may be unclear to users expecting larger datasets for character generation.
  - Evidence: 5. **Narrative datasets are original creative content** with modest counts (7–20 records each); quality and specificity are prioritised over volume.
  - Suggested fix: Clarify that the dataset size is intentional and based on quality over quantity.
- **KNOWN_ISSUES.md**:31 [llm; Documentation Clarity] — The term 'creative heuristics' may be unclear to users expecting more concrete definitions.
  - Evidence: 1. **Cross-framework associations are configurable creative heuristics.**
  - Suggested fix: Clarify what 'creative heuristics' means in this context.
- **KNOWN_ISSUES.md**:33 [llm; Documentation Clarity] — The distinction between 'creative tools' and 'clinical assessments' may need further elaboration.
  - Evidence: 3. **Personality frameworks are creative tools, not clinical assessments.**
  - Suggested fix: Add a brief explanation of the intended use of personality frameworks.
- **KNOWN_ISSUES.md**:37 [llm; Documentation Clarity] — The issue title is somewhat ambiguous without context on what 'F4 (lock)' refers to.
  - Evidence: ### CG-001 — F4 (lock) crashed the application (resolved)
  - Suggested fix: Add a brief description of what the F4 key does in the issue title for clarity.
- **KNOWN_ISSUES.md**:45 [llm; Documentation Clarity] — The reference to `move_cursor(row_key=...)` is unclear without context on what the function does.
  - Evidence: A second, related defect in `_search()` used the invalid `move_cursor(row_key=...)` keyword.
  - Suggested fix: Add a brief explanation or link to the function definition for clarity.
- **KNOWN_ISSUES.md**:50 [llm; Documentation Clarity] — The reference to `toggle_lock` and `alternatives` is unclear without context on what these functions do.
  - Evidence: The F2–F6 bindings were verified correct (F4→`toggle_lock`, F5→`alternatives`).
  - Suggested fix: Add a brief explanation or link to the function definitions for clarity.
- **KNOWN_ISSUES.md**:67 [llm; Documentation Clarity] — The term 'illustrative' may be ambiguous to users expecting data that reflects real-world demographics.
  - Evidence: 1. **Starter data is illustrative, not demographic.** Weights are author/curator-defined creative weights, not population frequencies.
  - Suggested fix: Clarify that the data is intended for creative use rather than statistical representation.
- **KNOWN_ISSUES.md**:70 [llm; Documentation Clarity] — The reference to 'SSA data' is unclear without context on what SSA stands for.
  - Evidence: 2. **Live SSA data not bundled or downloaded.** The importer is fixture-tested only; no real SSA file was acquired during development.
  - Suggested fix: Define what SSA refers to for clarity.
- **README.md** [llm; Missing Reference] — The README lacks concrete examples or references to the actual data files, which could help users understand the scope and structure of the data.
  - Evidence: The README.md mentions 'data/achievements.csv' and other CSV/YAML files, but no direct reference to their contents or structure is provided.
  - Suggested fix: Include brief examples or summaries of the data files to improve clarity and usability.
- **README.md** [llm; Missing Reference] — The absence of information about the structure of YAML files could confuse users attempting to modify or extend the data.
  - Evidence: The README mentions 'data/classical_temperaments.yaml' and 'data/enneagram_types.yaml', but no details about their structure or content are provided.
  - Suggested fix: Add a brief description of the YAML file structure or provide a sample format.
- **README.md** [llm; Missing Reference] — Users may not understand how cultural and national data are integrated into character generation.
  - Evidence: The README mentions 'data/cultural_locales.csv' and 'data/nationalities.csv', but no details about how they are used in the generator are provided.
  - Suggested fix: Include a brief explanation of how these files are used in the generation process.
- **README.md** [llm; Missing Reference] — Users may not understand how personality frameworks are implemented or how they interact with other data.
  - Evidence: The README mentions 'data/mbti_types.yaml' and 'data/decision_making_styles.csv', but no details about how these frameworks are integrated into the generator are provided.
  - Suggested fix: Include a brief explanation of how personality frameworks are integrated into the generation process.
- **README.md** [llm; Missing Reference] — Users may not understand how narrative elements like needs and ambitions are generated.
  - Evidence: The README mentions 'data/needs.csv' and 'data/ambitions.csv', but no details about how these are used in the generation process are provided.
  - Suggested fix: Include a brief explanation of how these narrative elements are generated and integrated into character profiles.
- **README.md** [llm; Missing Reference] — Users may not understand how obstacles and consequences are generated and integrated into character profiles.
  - Evidence: The README mentions 'data/obstacles.csv' and 'data/consequences.csv', but no details about how these are used in the generation process are provided.
  - Suggested fix: Include a brief explanation of how these narrative elements are generated and integrated into character profiles.
- **README.md** [llm; Missing Reference] — Users may not understand how formative backgrounds and experiences are generated and integrated into character profiles.
  - Evidence: The README mentions 'data/formative_backgrounds.csv' and 'data/formative_experiences.csv', but no details about how these are used in the generation process are provided.
  - Suggested fix: Include a brief explanation of how these narrative elements are generated and integrated into character profiles.
- **README.md** [llm; Missing Reference] — Users may not understand how obligations and grievances are generated and integrated into character profiles.
  - Evidence: The README mentions 'data/obligations.csv' and 'data/grievances.csv', but no details about how these are used in the generation process are provided.
  - Suggested fix: Include a brief explanation of how these narrative elements are generated and integrated into character profiles.
- **README.md**:147 [llm; Documentation] — The reference to `SPECIFICATION.md` is mentioned but not detailed in the excerpt.
  - Evidence: - `SPECIFICATION.md` — agreed requirements (read-only).
  - Suggested fix: Ensure the `SPECIFICATION.md` is properly linked and described in the documentation.
- **README.md**:148 [llm; Documentation] — The reference to `ARCHITECTURE.md` is mentioned but not detailed in the excerpt.
  - Evidence: - `ARCHITECTURE.md` — implemented architecture and design decisions.
  - Suggested fix: Ensure the `ARCHITECTURE.md` is properly linked and described in the documentation.
- **README.md**:149 [llm; Documentation] — The reference to `DATA_SOURCES.md` is mentioned but not detailed in the excerpt.
  - Evidence: - `DATA_SOURCES.md` — dataset provenance, licensing and coverage.
  - Suggested fix: Ensure the `DATA_SOURCES.md` is properly linked and described in the documentation.
- **README.md**:150 [llm; Documentation] — The reference to `KNOWN_ISSUES.md` is mentioned but not detailed in the excerpt.
  - Evidence: - `KNOWN_ISSUES.md` — unresolved defects and limitations.
  - Suggested fix: Ensure the `KNOWN_ISSUES.md` is properly linked and described in the documentation.
- **README.md**:151 [llm; Documentation] — The reference to `IMPLEMENTATION_PLAN.md` and `IMPLEMENTATION_STATUS.md` is mentioned but not detailed in the excerpt.
  - Evidence: - `IMPLEMENTATION_PLAN.md` / `IMPLEMENTATION_STATUS.md` — traceability and progress.
  - Suggested fix: Ensure the `IMPLEMENTATION_PLAN.md` and `IMPLEMENTATION_STATUS.md` are properly linked and described in the documentation.
- **README.md**:152 [llm; Documentation] — The reference to `TEST_REPORT.md` is mentioned but not detailed in the excerpt.
  - Evidence: - `TEST_REPORT.md` — executed tests and results.
  - Suggested fix: Ensure the `TEST_REPORT.md` is properly linked and described in the documentation.
- **README.md**:153 [llm; Documentation] — The reference to `UAT-CHECKLIST.md` is mentioned but not detailed in the excerpt.
  - Evidence: - `UAT-CHECKLIST.md` — human acceptance testing instructions.
  - Suggested fix: Ensure the `UAT-CHECKLIST.md` is properly linked and described in the documentation.
- **README.md**:154 [llm; Documentation] — The reference to `docs/ACCEPTANCE_MATRIX.md` is mentioned but not detailed in the excerpt.
  - Evidence: - `docs/ACCEPTANCE_MATRIX.md` — Phase 1 + 1A + 2 + 2A + 3 acceptance evidence.
  - Suggested fix: Ensure the `docs/ACCEPTANCE_MATRIX.md` is properly linked and described in the documentation.
- **README.md**:160 [llm; Documentation] — The section is titled 'Scope note,' but it does not provide a clear or detailed scope description.
  - Evidence: ## Scope note
  - Suggested fix: Expand the section to include a comprehensive scope description for better usability.
- **README.md**:161 [llm; Documentation] — The line is empty, which may indicate a formatting or content omission.
  - Suggested fix: Ensure all lines are filled with relevant content to maintain consistency and clarity.
- **README.md**:162 [llm; Scope Clarification] — The excerpt mentions phases but does not clearly define what each phase entails or its objectives.
  - Evidence: This is **Phases 1, 1A, 2, 2A, 3 and 3A**. Relationships/cast generation
  - Suggested fix: Add a brief description of each phase to improve clarity and context.
- **README.md**:162 [llm; Documentation] — The phrase 'Relationships/cast generation' is incomplete and lacks context.
  - Evidence: This is **Phases 1, 1A, 2, 2A, 3 and 3A**. Relationships/cast generation
  - Suggested fix: Complete the sentence to clarify what 'Relationships/cast generation' refers to.
- **README.md**:163 [llm; Scope Clarification] — The excerpt does not explain why Phases 4–5 and WIDE integration are out of scope.
  - Evidence: (Phases 4–5) and WIDE integration (Phase 6) are explicitly out of scope and
  - Suggested fix: Include a rationale for excluding these phases to provide better context for users.
- **README.md**:163 [llm; Documentation] — The phrase 'WIDE integration' is not defined, which may confuse readers.
  - Evidence: (Phases 4–5) and WIDE integration (Phase 6) are explicitly out of scope and
  - Suggested fix: Define 'WIDE integration' to ensure clarity for all users.
- **README.md**:164 [llm; Scope Clarification] — The excerpt lacks information on the current status of the implemented phases.
  - Evidence: not implemented.
  - Suggested fix: Specify which phases are implemented and their current status for transparency.
- **README.md**:164 [llm; Documentation] — The phrase 'not implemented' is vague and lacks context about the implementation status.
  - Evidence: not implemented.
  - Suggested fix: Clarify the implementation status of the excluded phases for better understanding.
- **SPECIFICATION.md**:52 [llm; Technical Specification] — This line discusses filesystem access constraints but does not directly relate to the character generation process or narrative data.
  - Evidence: The author should constrain the agent's filesystem access independently of these instructions where practicable. The restrictions above are development-time boundaries; the finished application may allow the author explicitly to select ordinary save/import/export locations when used outside a restricted development session.
  - Suggested fix: This line may be better placed in a security or deployment section rather than the architecture specification.
- **SPECIFICATION.md**:54 [llm; Technical Specification] — The section title is generic and does not clearly indicate the focus of the content.
  - Evidence: ## 3. Architecture and technology
  - Suggested fix: Consider adding a more specific title, such as '3. Architecture and Technology Stack' to clarify the content.
- **SPECIFICATION.md**:62 [llm; Technical Specification] — The use of YAML for structured datasets may not be optimal for large datasets, which are better suited for CSV.
  - Evidence: YAML for attribute schemas, generation rules, profiles and modest structured datasets.
  - Suggested fix: Clarify the intended use of YAML for schema definitions and rules, while reserving CSV for large datasets.
- **SPECIFICATION.md**:70 [llm; Technical Specification] — This line discusses dependency management but does not directly relate to the character generation process or narrative data.
  - Evidence: Prefer a small number of justified dependencies. Pin or lock tested dependency versions locally and record their licences. Runtime installation may require package downloads, but an installed application and its bundled starter datasets must work offline.
  - Suggested fix: This line may be better placed in a deployment or packaging section rather than the architecture specification.
- **SPECIFICATION.md**:107 [llm; Technical Specification] — This line discusses extensibility but does not directly relate to the character generation process or narrative data.
  - Evidence: The engine must not require code changes when authors add ordinary attributes, categories, datasets, rules, depth profiles, culture profiles or personality frameworks that use existing supported primitives.
  - Suggested fix: This line may be better placed in a design or extensibility section rather than the architecture specification.
- **SPECIFICATION.md**:113 [llm; Technical Specification] — The line is incomplete and does not provide a clear definition of attribute definitions.
  - Evidence: Each attribute definition supports, as applicable:
  - Suggested fix: Complete the line to provide a clear definition of attribute definitions.
- **SPECIFICATION.md**:115 [llm; Technical Specification] — The line is incomplete and does not provide a clear definition of attribute definitions.
  - Evidence: - Stable unique ID, display label, help/description, category ID, ordering and applicability.
  - Suggested fix: Complete the line to provide a clear definition of attribute definitions.
- **SPECIFICATION.md**:116 [llm; Technical Specification] — The line is incomplete and does not provide a clear definition of attribute definitions.
  - Evidence: - Type: string, boolean, integer, decimal, date/year, enumeration, list, structured entity, or entity reference.

## Uncompleted requests

- DATA_SOURCES.md, chunk 1: Output token limit reached; increase --num-predict
- DATA_SOURCES.md, chunk 2: Output token limit reached; increase --num-predict
- KNOWN_ISSUES.md, chunk 2: Output token limit reached; increase --num-predict
- SPECIFICATION.md, chunk 3: Output token limit reached; increase --num-predict
- SPECIFICATION.md, chunk 4: timed out
- SPECIFICATION.md, chunk 5: timed out
- SPECIFICATION.md, chunk 7: Output token limit reached; increase --num-predict
