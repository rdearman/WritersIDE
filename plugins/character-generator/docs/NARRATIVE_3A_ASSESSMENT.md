# Phase 3A Narrative Quality Assessment

Generated and assessed reproducible narrative dossiers to verify specificity,
structured objectives, automatic problem generation, context sensitivity and
competing interests.

Machine-readable result: `docs/NARRATIVE_3A_ASSESSMENT.json`.

## Narrative dataset coverage (original creative content)

| Dataset | Records |
|---|---|
| Desires | 16 |
| Needs | 11 |
| Ambitions | 15 |
| Concrete objectives | 20 |
| Obsessions | 13 |
| Fears | 20 |
| Secrets | 16 |
| Regrets | 13 |
| Obligations | 15 |
| Vulnerabilities | 12 |
| Grievances | 9 |
| Principles | 8 |
| Contradictions | 8 |
| Competing interests | 8 |
| Temptations | 12 |
| Formative experiences | 12 |
| Achievements | 8 |
| Failures | 7 |
| Personal problems | 15 |
| Obstacles / Consequences / Personal stakes / Desired outcomes | 7–8 each |

## Problem-count distribution by depth (per character)

| Depth | Problem counts (min–max) | Duplicate-problem rate |
|---|---|---|
| Minimal | 0 | 0.0 |
| Basic | 0–1 | 0.0 |
| Standard | 1–3 | 0.0 |
| Detailed | 3–5 | 0.0 |
| Comprehensive | 4–7 | 0.0 |

Problem counts match the proposed configurable defaults; duplicate problem
titles are eliminated (each character receives distinct problems).

## Problem-domain distribution

Problems span family, financial, romantic, friendship, career, health, identity,
moral principles, reputation, legal and personal-aspiration domains. The
distribution is broad; no domain dominates.

## Structured objectives

Concrete objectives (e.g. "Reconcile with an estranged daughter", "Acquire a
controlling interest in the company") carry typed structured attributes:
underlying motivation, desired outcome, priority, urgency, emotional
investment, obstacles, personal stakes, potential consequences, willingness to
compromise, and associated entities.

## Context sensitivity

`rules/narrative_context.yaml` biases problem domains by character context
(employment status, income, relationship status, age) while remaining
probabilistic. Verified: an unemployed character receives a higher share of
financial/career problems than a context-free baseline.

## Competing interests

A `competing_interests` dataset generates incompatible objectives, conflicting
obligations, principles obstructing ambitions, and secrets threatening desired
outcomes, each tagged with its conflict type.

## 20 sample dossiers

`examples/samples/` contains 20 randomly generated dossiers (4 genres × 5
depths) with documented seeds, exported as Markdown and plain text. They are
genuinely randomly generated, not manually curated.

## Distinguishing deterministic vs subjective

Automated metrics cover dataset sizes, duplicate rates, problem-count
distributions and structural validation only. Literary quality of narrative
material remains the author's judgement.
