# Independent technical audit — executive assessment

**Audited source:** `33cd407c97c74f1b9c494fefcc5a6c2c9009191f`  
**Audit date:** 30 November 2026  
**Scope:** committed source at the revision above. The working checkout already had modified `unicode_hygiene.rs`, two modified regression scripts, untracked `README_TMP.md`, and untracked `UAT/`. Those were preserved and excluded. An isolated detached worktree was used for source inspection and tests.

## Assessment

**WIDE is not ready for Beta 1.** There is meaningful, independently testable capability across project storage, Markdown content units, imports, analysis, revisions, compilation, and terminal workflows. The current build is still an engineering alpha: the author-approved terminal interaction model has not passed human acceptance, the actual pane/focus architecture remains a transitional dual-state design, import/publication fidelity is explicitly incomplete, and release packaging has unsafe lifecycle behavior.

The most important release blocker is **#79**. The production implementation contains a real pane layout and numbered panes, but it does not yet satisfy the equal, independently interactive pane contract end to end. In the latest linked human feedback, UAT 58 still could not focus the Scenes/Outline area and the Ctrl+Backslash + Tab workflow failed in the author’s Windows Terminal over SSH. The author corrected the initial report: Tab replacing a selected word was ordinary editor behavior after the prefix was not recognized, **not confirmed data loss**. The exact host/input cause remains unverified. Linux PTYs and synthetic `KeyEvent` tests are useful evidence, but do not discharge that acceptance gate.

**No manuscript corruption or silent manuscript loss was reproduced in this audit.** Storage has substantial safeguards: hashed external-change checks, optimistic writes, synced temporary files, write journals, conflict preservation, project-local snapshots and archive verification. Those controls reduce risk but do not substitute for interrupted-write, restore, cross-platform, and prolonged author UAT gates. The confirmed non-Unix project-lock path currently refuses project opening, which blocks supported-platform portability.

## Release-readiness decisions

| Target | Decision | Basis |
|---|---|---|
| Independent author UAT | **Not yet** | #79 remains open after failed UAT 55/57/58 reports; the current package mechanism depends on a pre-existing, mutable UAT seed and can prune prior bundles. A fresh, safe, independently reproducible candidate is not established by this audit. |
| Sustained real-world authoring | **Not ready** | No multi-hour human playtest is accepted; the 120-paragraph key-handler stress test took 135.45s in isolation. The full workspace regression took 31m 16.53s and failed one production PTY recovery/menu-navigation test; see `TEST_AND_QUALITY_REVIEW.md`. |
| Beta 1 | **Not ready** | P0 pane/focus gate; material import/publication fidelity gaps; incomplete recovery/backup acceptance; missing Windows lock support; no CI release gate. |
| Production v1.0 | **Not ready** | Approved functional requirements remain partial or unverified; human publication fidelity has been rejected/left open; the source SRS v0.1 is absent, preventing a defensible total-scope percentage. |

No percentage completeness is reported. The denominator is not authoritative: the SRS v0.1 is explicitly absent, the long engineering-addendum series is unconsolidated, and the v1.0 interaction specification says it does not claim a completed reconciliation. The detailed trace matrix records what can be established from the available sources without shrinking scope.

## Principal strengths

- Clear crate-level separation exists for domain, storage, app services, import, semantic document/compile, pipeline, analysis, Git history and terminal UI.
- Canonical Markdown is kept separate from structured metadata; content units and scenes have stable IDs.
- Storage implements optimistic hash checks, crash-recoverable write journals, synced writes, conflict retention, migration backup, safe-path checks and archive integrity checks.
- There is substantial synthetic unit/integration coverage and a production Linux PTY suite; requirements and known limitations are often honestly recorded.
- The author-approved v1.0 interaction specification, WYSIWYM contract and ADR provide a usable current authority when read together.

## Most serious risks

1. **P0 — Pane/focus contract not accepted.** `AppState.editor`, selection and undo state remain global while `PaneState` also stores buffer/cursor state; pane 1 has privileged accessors, and other panes flow through compatibility methods. This is not a buffer-owned, equal-pane architecture. Human keyboard/focus failures remain despite automated Linux coverage.
2. **P1 — Import/publication fidelity remains unproven and materially incomplete.** Scrivener mapping warnings and human EPUB fidelity findings remain; EPUBCheck validity alone is insufficient. Issue #53/#73/#7 and author acceptance remain open.
3. **P1 — Platform writer locking is Unix-only.** On non-Unix the storage open path returns an explicit “supported on Unix systems only” error.
4. **P1 — UAT packaging can delete prior bundles and is not atomic/concurrency-safe.** Default packaging prunes older UAT directories; package creation begins directly at its final path; the script reuses the repository target and copies a prior mutable UAT bundle as its seed.
5. **P1 — Full regression gate fails.** `cargo test --workspace --offline` exited 101 after 31m 16.53s: 926 passed, 1 failed, 1 ignored. The failed production PTY could not reach Review while the Navigate menu remained open during external-conflict recovery; the underlying cause is unclassified.
6. **P2 — Large terminal modules and cross-layer dependencies impede safe evolution.** `apps/terminal/src/main.rs` is 68,990 lines; `story-app` and storage are also very large single files, and the terminal depends directly on persistence and feature crates in addition to `story-app`.
7. **P2 — Requirements and release evidence are fragmented.** The original SRS is missing; the interaction design explicitly says full reconciliation remains; `DEVELOPMENT.md` cites v2.43 although v2.47 exists; no checked-in CI workflow was found.
8. **P2 — Dependency advisory verification is blocked in this environment.** `cargo audit --no-fetch` could not run because no cached advisory database exists. This is not a clean security result.

## Immediate priorities

1. Hold feature expansion. Close #79 by tracing real terminal input from host byte/event through Crossterm, prefix matching, focus routing and rendered pane hit-testing; retain ordinary Tab editing. Require both exact production PTY reproduction and author retest on Windows Terminal over SSH.
2. Replace the active-editor cache/primary-pane compatibility design with one pane/buffer ownership model (shared document buffer where required, per-view cursor/selection/scroll) before layering more panes or proofing workflows.
3. Make UAT packaging non-destructive, atomic, isolated and independent of prior bundles; do not prune any author-created build or project data.
4. Treat import and publication fidelity as release gates. Resolve documented material comparisons and unsupported-format reporting, then obtain visual/content human acceptance across approved formats.
5. Diagnose and resolve the failing external-conflict PTY regression; then establish a full, repeatable release gate with warnings-denied Clippy, formatting, workspace and PTY tests under load, recovery and large-manuscript tests, dependency audit, and CI.
6. Restore the absent SRS v0.1 or obtain an approved replacement and consolidate all current requirements/addenda into a versioned traceable baseline.

## Finding classifications

The severity definitions and detailed evidence are in the companion reviews. Confirmed facts are distinguished from suspected risks; a static code path or a test’s existence is not treated as human acceptance. In particular, the audit does **not** classify the #79 Tab symptom as data loss.
