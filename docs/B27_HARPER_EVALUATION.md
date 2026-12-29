# B27 Harper grammar engine evaluation

**Checkpoint:** 29 December 2026  
**Status:** Harper is already WIDE's embedded default grammar provider. This
checkpoint adds an explicit provider boundary and validated custom Weirpack
entry point; it does not replace an alternate grammar engine.

## Audit and comparison baseline

`git` history shows that Harper 3.2.0 was introduced as WIDE's first English
grammar checker. The earlier `story_analysis::proofread` implementation is a
small deterministic mechanical checker for repeated words, double spaces,
spaces before punctuation and author regex rules. It is not a grammar engine,
and it remains useful alongside Harper. There is therefore no prior grammar
provider whose quality can honestly be compared as an equivalent competitor.

Representative synthetic British fiction and non-fiction inputs are covered by
`story-analysis` tests and an opt-in workload measurement. The synthetic fiction
includes a multibyte name, British spelling and intentional colloquial dialogue;
the non-fiction input uses British spelling and factual explanatory prose.
Quality comparison must be interpreted by capability: Harper provides
contextual English grammar and suggestions, while WIDE's older checker provides
deterministic mechanical/style patterns. A larger human-reviewed corpus is
still required before claiming comparative false-positive or correction
quality for fiction and non-fiction.

## Findings

| Requirement | Current evidence/status |
|---|---|
| Direct Rust integration, local/offline operation | Implemented with locked `harper-core 3.2.0`, no runtime network/service. Cargo lockfile pins the crate and checksum. |
| Default language and dialects | WIDE's project language selects Harper's dialect; supported tags are `en-GB`, `en-US`, `en-CA`, `en-AU`, `en-IN`. British English is the project default. Unsupported passage languages are reported rather than silently checked as British English. |
| Existing review UI, highlighting, correction and Undo/Redo | Existing workflow remains intact: findings use UTF-8 byte ranges, source revisions/hashes gate corrections, and existing production terminal tests cover source following and Undo/Redo. Human acceptance is still open. |
| Asynchronous work | Background post-save checking uses a worker and rejects superseded/stale/dirty results. Manual and compile paths retain existing behavior. In the latest debug benchmark, Harper took 7.755 s for a 510-word fiction sample and 3.638 s for a 5,032-word fiction sample. The 80,000-word case did not complete within a 180-second command limit, so full-book latency is not qualified. |
| Duplicate spelling reports | Harper's `Spelling` category is now disabled by default because WIDE has a separate Aspell/Hunspell Spell Check workflow. Authors can still enable it deliberately through the existing category preference. |
| Provider interface | Added `GrammarProvider` and `HarperGrammarProvider` in `story-analysis`. The WIDE finding contract is engine-neutral and retains byte spans, severity, message and suggestions. |
| Individual rule controls | Project settings now persist a map of Harper rule IDs to enabled/disabled overrides. The Grammar Settings view lists curated Harper lint names, and `grammar-settings rule RULE_ID on|off` changes an override. Unspecified rules retain Harper defaults. This first command-level workflow is automated-test covered; broader discoverability and human acceptance remain open. |
| Global/project dictionaries and narrative vocabulary | Existing project spelling dictionaries are separate from Harper's grammar dictionary. Global/project dictionary merge and vocabulary from character/place/plot entities are not integrated with Harper yet. |
| Custom Weirpacks | Added an analysis API accepting caller-validated bytes. Harper parses and compiles the archive, runs embedded rule tests, rejects invalid packs and curated/custom rule-name collisions, then maps accepted findings into WIDE's normal revision-safe model. No terminal loader, persisted profile association, engine-version compatibility declaration or author-facing enable/disable workflow exists yet. |
| Profiles | Project-local grammar categories/exclusions/background/compile settings exist. Global grammar profiles and named project profile selection are incomplete. |
| Markup and source mapping | Harper's Markdown parser is used; character spans map to UTF-8 byte ranges. Existing coverage includes multibyte text and fenced code. Inline semantic formatting and all multiline source projections still require broader targeted verification. |

## Dependency and upstream compatibility

The direct crate is Apache-2.0 licensed and supports English grammar; the
upstream project describes Harper as offline and Rust-powered. Its Weir
documentation defines `.weirpack` as a ZIP with a root `manifest.json` and
`.weir` rules. The Rust crate exposes pack parsing, rule-test execution and
conversion to a linter group. The archive manifest requires author, version,
description and license, but the inspected format has no engine compatibility
range. WIDE therefore validates structure, rule compilation, embedded tests and
name collisions; it cannot promise compatibility beyond the Harper version
actually bundled.

The repository has no `rust-toolchain.toml`; the checked build environment used
Rust/Cargo 1.98.1. The locked `harper-core 3.2.0` built successfully in this
environment. Package qualification must still verify offline builds and target
platform artifacts as part of the release gate.

## Verification

Added focused tests for the provider boundary, default spelling-category
separation, Weirpack success and invalid-pack rejection. The workload benchmark
is intentionally ignored during ordinary tests and can be run with:

```sh
cargo test --locked -p story-analysis grammar_provider_benchmark_synthetic_fiction_and_nonfiction -- --ignored --nocapture
```

The latest bounded run measured 510 words (Harper 7,755 ms, 30 findings;
mechanical checker 1 ms, 0 findings) and 5,032 words (Harper 3,638 ms, 296
findings; mechanical checker 9 ms, 0 findings). Each comparison includes
seeded defects, so these finding counts are workload output, not a precision or
recall score. Timing varies substantially and these debug-build samples do not
establish production performance. The 80,000-word case exceeded the 180-second
command limit and did not complete. Do not infer a full-book latency from this
run; optimize and measure a representative release build before making that
claim.

## Remaining B27/B29/B67 work

1. Benchmark optimized release builds on representative human-reviewed British
   fiction and non-fiction at scene, chapter and whole-book scopes.
2. Add per-rule preference IDs while preserving category settings and old TOML
   compatibility.
3. Integrate global/project vocabulary and opted-in narrative entity terms
   without merging grammar and spelling workflows or leaking private project
   data.
4. Add managed Weirpack discovery, project/global profiles, explicit
   compatibility metadata policy, rule toggle UI and production PTY tests.
5. Expand markup/source mapping and human false-positive review for dialogue,
   dialect, fragments and semantic formatting.
6. Expose the provider abstraction to B29 language routing and B67 only through
   a permissioned proofreading capability; do not give plugins direct database
   access or claim non-English grammar support from Harper.

No full T4 was run and no human acceptance is claimed.
