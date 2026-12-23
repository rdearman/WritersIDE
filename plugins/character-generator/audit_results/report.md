# Character generator data audit

Model: qwen3:8b
Files: 161. Chunks: 200. Reviewed: 0. Pending: 200. Errors: 0.
Findings: {'medium': 8}.

LLM findings are suggestions requiring human review. No external licensing or demographic facts verified.
A clean report is not proof of correctness. Static checks and LLM excerpts do not replace the engine's regression and schema validation tests.

## Coverage

| File | Records | Reviewed / chunks |
|---|---:|---:|
| DATA_SOURCES.md | — | 0 / 1 |
| KNOWN_ISSUES.md | — | 0 / 1 |
| README.md | — | 0 / 1 |
| SPECIFICATION.md | — | 0 / 7 |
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
| data/score_bands.yaml | — | 0 / 2 |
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
| examples/character_comprehensive_phase3.md | — | 0 / 2 |
| examples/character_comprehensive_phase3.txt | — | 0 / 1 |
| examples/character_detailed.md | — | 0 / 1 |
| examples/character_detailed.txt | — | 0 / 1 |
| examples/custom_profile.example.md | — | 0 / 1 |
| examples/custom_schema.example.md | — | 0 / 1 |
| examples/example_project.json | — | 0 / 4 |
| examples/example_project_phase3.json | — | 0 / 7 |
| examples/samples/sample_contemporary_basic_1001.md | — | 0 / 1 |
| examples/samples/sample_contemporary_basic_1001.txt | — | 0 / 1 |
| examples/samples/sample_contemporary_comprehensive_1004.md | — | 0 / 2 |
| examples/samples/sample_contemporary_comprehensive_1004.txt | — | 0 / 2 |
| examples/samples/sample_contemporary_detailed_1003.md | — | 0 / 2 |
| examples/samples/sample_contemporary_detailed_1003.txt | — | 0 / 2 |
| examples/samples/sample_contemporary_minimal_1000.md | — | 0 / 1 |
| examples/samples/sample_contemporary_minimal_1000.txt | — | 0 / 1 |
| examples/samples/sample_contemporary_standard_1002.md | — | 0 / 1 |
| examples/samples/sample_contemporary_standard_1002.txt | — | 0 / 1 |
| examples/samples/sample_fantasy_basic_1021.md | — | 0 / 1 |
| examples/samples/sample_fantasy_basic_1021.txt | — | 0 / 1 |
| examples/samples/sample_fantasy_comprehensive_1024.md | — | 0 / 2 |
| examples/samples/sample_fantasy_comprehensive_1024.txt | — | 0 / 2 |
| examples/samples/sample_fantasy_detailed_1023.md | — | 0 / 2 |
| examples/samples/sample_fantasy_detailed_1023.txt | — | 0 / 2 |
| examples/samples/sample_fantasy_minimal_1020.md | — | 0 / 1 |
| examples/samples/sample_fantasy_minimal_1020.txt | — | 0 / 1 |
| examples/samples/sample_fantasy_standard_1022.md | — | 0 / 1 |
| examples/samples/sample_fantasy_standard_1022.txt | — | 0 / 1 |
| examples/samples/sample_historical_basic_1011.md | — | 0 / 1 |
| examples/samples/sample_historical_basic_1011.txt | — | 0 / 1 |
| examples/samples/sample_historical_comprehensive_1014.md | — | 0 / 2 |
| examples/samples/sample_historical_comprehensive_1014.txt | — | 0 / 2 |
| examples/samples/sample_historical_detailed_1013.md | — | 0 / 2 |
| examples/samples/sample_historical_detailed_1013.txt | — | 0 / 2 |
| examples/samples/sample_historical_minimal_1010.md | — | 0 / 1 |
| examples/samples/sample_historical_minimal_1010.txt | — | 0 / 1 |
| examples/samples/sample_historical_standard_1012.md | — | 0 / 1 |
| examples/samples/sample_historical_standard_1012.txt | — | 0 / 1 |
| examples/samples/sample_science_fiction_basic_1031.md | — | 0 / 1 |
| examples/samples/sample_science_fiction_basic_1031.txt | — | 0 / 1 |
| examples/samples/sample_science_fiction_comprehensive_1034.md | — | 0 / 2 |
| examples/samples/sample_science_fiction_comprehensive_1034.txt | — | 0 / 2 |
| examples/samples/sample_science_fiction_detailed_1033.md | — | 0 / 2 |
| examples/samples/sample_science_fiction_detailed_1033.txt | — | 0 / 2 |
| examples/samples/sample_science_fiction_minimal_1030.md | — | 0 / 1 |
| examples/samples/sample_science_fiction_minimal_1030.txt | — | 0 / 1 |
| examples/samples/sample_science_fiction_standard_1032.md | — | 0 / 1 |
| examples/samples/sample_science_fiction_standard_1032.txt | — | 0 / 1 |
| profiles/default.yaml | — | 0 / 1 |
| rules/cross_framework.yaml | — | 0 / 1 |
| rules/narrative.yaml | — | 0 / 1 |
| rules/narrative_context.yaml | — | 0 / 1 |
| rules/occupation.yaml | — | 0 / 1 |
| rules/personality.yaml | — | 0 / 1 |
| rules/physical.yaml | — | 0 / 1 |
| schemas/basic.yaml | — | 0 / 7 |

## High (0)


## Medium (8)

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


## Info (0)

