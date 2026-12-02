# Outstanding v1.0 requirements and known defects

Status snapshot: 2 December 2026. This is an implementation handover, not a
change to scope. “Automated evidence” is not author acceptance; #44 and other
acceptance gates remain open until the author records acceptance. The GitHub
issue is the source for full acceptance text and later amendments.

## Priority blockers and acceptance dependencies

| Priority | Issue | Outstanding requirement / known gap | Current evidence and next acceptance step |
|---|---|---|---|
| P0 | [#79](https://github.com/rdearman/WritersIDE/issues/79) | Complete equal-pane architecture. Remove primary/secondary compatibility routing and duplicated editor ownership; every displayed working view must be registered, numbered, independently focusable, and share one geometry for rendering and mouse focus. Focus changes must not save, reload, copy, or swap document state. | Switch/List/Next/Previous Buffer plus Close Buffer and Close Buffer and Pane are exposed and covered by production PTYs. Closing a pane alone keeps its buffer open; explicit buffer close safely replaces all views. Editor cursor movement, semantic-render offsets, register/cursor commands, Spell Check, viewport checks, pane rendering and mouse hit testing, session restoration, undo/recovery, dirty-buffer quit checks, and challenge penalties now use registered buffer identity, with stale-facade regressions. The full terminal suite passed (510 unit, 3 author-workflow, 101 production PTYs; 1 protected PTY ignored). Release PTY baseline on a 100,013-byte synthetic scene: editing p95 27.1 ms, navigation p95 31.9 ms, max 51.9 ms. Still outstanding: AppState editor cache and active-buffer facade, pane-1 and primary/secondary compatibility routes, full shared-buffer multi-view acceptance, structured metadata form, and human verification of Ctrl+Backslash+Tab on target terminals. |
| P0 | [#44](https://github.com/rdearman/WritersIDE/issues/44) | Human release gate: coherent author workflows, regression evidence, known limitations and author acceptance. | Automated checks do not close this issue. Keep open pending author-led acceptance. |
| P0 | [#53](https://github.com/rdearman/WritersIDE/issues/53) | Reliable Scrivener import through the normal UI; preserve hierarchy, identities, prose, metadata, assets and source inclusion semantics; open an immediately editable project. | Backend and selected production PTY import paths exist. Retest representative nested/private source projects and complete import→edit→save→reopen→compile. Historical EPUB differences remain unresolved and are not authoritative for current source text. |
| P0 | [#55](https://github.com/rdearman/WritersIDE/issues/55), [#20](https://github.com/rdearman/WritersIDE/issues/20), [#68](https://github.com/rdearman/WritersIDE/issues/68) | One usable hierarchical manuscript outliner for chapters, sections, scenes and direct prose. Preserve inclusion, metadata, ordering, identity, branch operations and recovery. | Core hierarchy and authoring operations are implemented with partial PTY coverage. The Outline metadata action edits scene synopsis, purpose, goal, outcome, target words, POV character, and start/end location; these paths have focused automated coverage. Editable typed custom fields, character participation/arc and plotline associations, chronology, private notes, chapter/document metadata, configurable columns/views, sorting/filtering, subtree acceptance and human UAT remain incomplete. Verify all node types and transitions, empty structural nodes, branch moves/deletion/recovery, persistence and included-content output. |
| P0 | [#7](https://github.com/rdearman/WritersIDE/issues/7), [#73](https://github.com/rdearman/WritersIDE/issues/73) | Faithful import-to-publication, inspectable profiles, manuscript order/inclusion, valid output formats and useful diagnostics. | Real corpus harness and EPUBCheck are available. Historical output comparisons still contain material differences; classify source revision, compile settings and WIDE defects; obtain human visual acceptance. |
| P0 | [#70](https://github.com/rdearman/WritersIDE/issues/70), [#63](https://github.com/rdearman/WritersIDE/issues/63), [#46](https://github.com/rdearman/WritersIDE/issues/46) | Durable save/autosave, bounded loss window, temporary project promotion, recovery, atomic recoverable structural removal and safe project lifecycle. | Two-second bounded editor autosave, temporary project promotion and Unix exclusive writer lock are implemented with focused tests. Full continuous-typing, crash/reopen, process-lock, save-as and recovery drills remain required; migration rollback needs restore verification. |
| P1 | [#33](https://github.com/rdearman/WritersIDE/issues/33), [#15](https://github.com/rdearman/WritersIDE/issues/15) | Offline multilingual spelling/grammar and compiler-style manuscript diagnostics. Spell review must retain focus while the manuscript follows/highlights the finding; correction, ignore, dictionary and next/previous actions belong in the interactive workflow. | PTY covers selected spelling navigation/correction and focus retention, but the approved Word-style review pane, suggestions/count/language workflow remains incomplete. |

## Independent audit findings to carry into implementation

The eight reports in [`audit/`](audit/) review committed revision
`33cd407c97c74f1b9c494fefcc5a6c2c9009191f`. Confirmed source defects are not
all confirmed runtime failures; retain the distinction below.

| Classification | Finding | Existing scope / next action |
|---|---|---|
| Confirmed architectural defect | Live editor text/undo state is in `AppState` as well as pane state; pane 1 and primary/secondary compatibility paths persist; focus checkpoints and reloads editor state. | #79: migrate to document-identity keyed shared buffers and per-pane view state; remove compatibility routes incrementally with exact workflow regressions. |
| Confirmed architectural defect | Legacy view/layout state coexists with recursive layout; some views have promotion/synchronisation paths. | #79/#25: move all working views into one registry/lifecycle/geometry path and reuse it for rendering and hit testing. |
| Confirmed portability defect | Non-Unix project locking rejects project open. | #23 / existing portability scope: implement and test OS-level exclusive locking for supported platforms; Linux-only check is not portability acceptance. |
| Confirmed release-process defect | No repository-controlled CI workflow existed at the audited revision. | #44/#59/#76: add repeatable formatting, warnings-denied Clippy, full workspace tests and isolated package smoke. |
| Confirmed package safety defects | Prior implementation pruned writable bundles, copied mutable samples from previous builds, built at final destination without staging/atomic promotion, and did not run a packaged launch smoke. | Fixed in pushed commits `7e2e57e` and `667c896`; empty-root package at `/tmp/wide-uat-empty-retry.Sy9ObM/alpha-uat-900-667c896` passed generation, DB integrity, manifest checks, PTY open/exit and atomic promotion. Retain this synthetic package; never delete or overwrite existing author bundles. |
| Confirmed requirement-management defect | The exact SRS v0.1 source is not in the current checkout; its v0.2 addendum and phase report identify it as supplied in the original project brief. | The author confirms it was supplied. Recover the exact source text from the original project material and check it in verbatim; do not reconstruct it from the addendum. |
| Measured performance evidence | The 120-paragraph/7,450-character key-handler stress test now completes in 20.65s in isolation; key-handling batches are about 4.9–5.1s/30 paragraphs and save/reopen about 0.04–0.05s. | Keep the test in full regression. This measures unit key dispatch and storage, not terminal event-loop/render latency; establish a production PTY measurement separately. |
| Suspected, not reproduced | ZIP member reads may have no aggregate decompression/parser resource budget; path validation has a check/use interval for hostile local filesystem actors. | #53/import safety: add bounded resource tests. Path-race work needs reproduction/risk assessment; do not report either as an exploited vulnerability. |
| Unverified | Cross-process write interleaving and sustained real-terminal responsiveness were not reproduced by the audit. | Preserve hash conflicts and journals; add deterministic concurrency tests. Do not claim either data-loss defect or multi-writer safety without evidence. |
| Environment-blocked | `cargo audit --no-fetch` could not access a cached RustSec database. | Run a current advisory review in a network-enabled environment; unavailable is not pass. |

## Remaining approved v1.0 work register

The issue identifiers below link requirements to their existing GitHub records;
they do not imply that a feature is absent in every part. Audit the linked
acceptance criteria before changing code. A workflow is not complete until its
production interface, visible result, persisted result and restart behaviour
have been exercised.

| Workstream | Existing issues | Outstanding completion evidence |
|---|---|---|
| Project creation, temporary workspaces, open/recent/save/save-as/close/recovery | [#37](https://github.com/rdearman/WritersIDE/issues/37), [#38](https://github.com/rdearman/WritersIDE/issues/38), [#46](https://github.com/rdearman/WritersIDE/issues/46), [#52](https://github.com/rdearman/WritersIDE/issues/52), [#53](https://github.com/rdearman/WritersIDE/issues/53) | New fiction and non-fiction; immediate editing; first Save/Save As; close Save/Discard/Cancel; crash recovery; atomic WIDE-project opening; no destructive import or source mutation. |
| Pane/workspace architecture, layout and navigation | [#25](https://github.com/rdearman/WritersIDE/issues/25), [#37](https://github.com/rdearman/WritersIDE/issues/37), [#54](https://github.com/rdearman/WritersIDE/issues/54), [#77](https://github.com/rdearman/WritersIDE/issues/77), [#79](https://github.com/rdearman/WritersIDE/issues/79) | Every displayed working pane uses one registry/layout/focus identity; Ctrl+Backslash+Tab and pane number, mouse focus, shared-buffer behavior, pane ownership lifecycle, preserved layout and no focus-triggered content migration. |
| Keyboard, menus, contextual controls and commands | [#31](https://github.com/rdearman/WritersIDE/issues/31), [#40](https://github.com/rdearman/WritersIDE/issues/40), [#54](https://github.com/rdearman/WritersIDE/issues/54), [#76](https://github.com/rdearman/WritersIDE/issues/76), [#77](https://github.com/rdearman/WritersIDE/issues/77) | One documented key notation/dispatch model; ordinary actions available as named menus; no internal command syntax in routine UI; preserve contextual F6 and remove superseded pane bindings; verify real terminal input and visible effect. |
| Editor, selection, clipboard, rendering, undo and navigation | [#31](https://github.com/rdearman/WritersIDE/issues/31), [#48](https://github.com/rdearman/WritersIDE/issues/48), [#61](https://github.com/rdearman/WritersIDE/issues/61), [#78](https://github.com/rdearman/WritersIDE/issues/78) | Long-document cursor/viewport; Unicode display columns, tabs and formatting marks; shared internal clipboard across panes and external read-only text; undo scope; search/replace; preservation of selections and edits through focus/save/reopen. |
| Hierarchy and planning model | [#20](https://github.com/rdearman/WritersIDE/issues/20), [#55](https://github.com/rdearman/WritersIDE/issues/55), [#68](https://github.com/rdearman/WritersIDE/issues/68), [#80](https://github.com/rdearman/WritersIDE/issues/80) | Generic rename/move/type conversion/inclusion/status/delete/duplicate, safe descendant handling, bulk insertion, prose-bearing nodes, direct metadata inspection, single-selection extract/import; any bulk splitting beyond #80’s approved immediate scope awaits author review. |
| Proofreading, research and diagnostics | [#15](https://github.com/rdearman/WritersIDE/issues/15), [#26](https://github.com/rdearman/WritersIDE/issues/26), [#33](https://github.com/rdearman/WritersIDE/issues/33), [#57](https://github.com/rdearman/WritersIDE/issues/57) | Interactive navigable results with source ranges, focus-retaining spell review, offline dictionaries/language inheritance, custom dictionary, read-only external files in independent panes, references and actionable diagnostics. |
| Scrivener fidelity and publication profiles | [#6](https://github.com/rdearman/WritersIDE/issues/6), [#7](https://github.com/rdearman/WritersIDE/issues/7), [#35](https://github.com/rdearman/WritersIDE/issues/35), [#53](https://github.com/rdearman/WritersIDE/issues/53), [#60](https://github.com/rdearman/WritersIDE/issues/60), [#64](https://github.com/rdearman/WritersIDE/issues/64), [#66](https://github.com/rdearman/WritersIDE/issues/66), [#67](https://github.com/rdearman/WritersIDE/issues/67), [#73](https://github.com/rdearman/WritersIDE/issues/73) | Per-format compile inclusion/layout/numbering/separators; front/back matter selection; private planning exclusion; tables/assets/links/notes; valid and faithful EPUB/DOCX/PDF; regenerate all three controlled books after relevant repairs; no private assets or manuscript leakage. |
| Preferences, status configuration, metrics and command profiles | [#5](https://github.com/rdearman/WritersIDE/issues/5), [#32](https://github.com/rdearman/WritersIDE/issues/32), [#61](https://github.com/rdearman/WritersIDE/issues/61), [#74](https://github.com/rdearman/WritersIDE/issues/74) | Persistent discoverable settings; configurable ordered manuscript statuses; keyboard profiles without hidden conflicts; accurate statistics/targets/forecasting policy and correct project reopen behavior. |
| Backups, revisions, migrations and project integrity | [#38](https://github.com/rdearman/WritersIDE/issues/38), [#55](https://github.com/rdearman/WritersIDE/issues/55), [#63](https://github.com/rdearman/WritersIDE/issues/63), [#70](https://github.com/rdearman/WritersIDE/issues/70) | Verified backup/restore drills, pre-migration rollback copy, cross-process lock, bounded autosave under continuous input, crash injection and content/identity recovery for scenes and direct prose alike. |
| Regression, documentation and release acceptance | [#44](https://github.com/rdearman/WritersIDE/issues/44), [#59](https://github.com/rdearman/WritersIDE/issues/59), [#76](https://github.com/rdearman/WritersIDE/issues/76), [#77](https://github.com/rdearman/WritersIDE/issues/77) | Complete production PTY author journeys; synthetic public tests; protected local manuscript corpus; full suite with no unexplained exclusions; reproducible isolated UAT package; known issues and human acceptance status current. |

## Current verified checkpoint and next actions

- The complete terminal suite passed on the current working tree: 507 unit
  tests, 3 author-workflow tests, 101 production PTYs, and 1 protected ignored
  PTY. A measured PTY binary run completed in 385.87 seconds with a four-test
  concurrency cap, versus 1,455.97 seconds when serialized. Warnings-denied
  Clippy, formatting, and diff checks passed. Screen/tmux success and injected
  assertion, timeout, and interruption cleanup probes passed; no WIDE
  terminal debug processes remained. The
  `story-core` suite passed (38 tests); 25 manuscript-regression Python tests
  passed at the preceding checkpoint.
- Release PTY measurement on a synthetic 100,013-byte scene recorded editing
  median/p95/max 22.9/27.1/29.3 ms and navigation event-to-render
  25.7/31.9/51.9 ms (60 samples each). This meets the measurement targets but
  does not replace sustained real-terminal UAT.
- No new UAT package has been produced; Alpha UAT 76 remains the previous
  candidate. Existing packages and private manuscript data remain untouched.
- Continue #79 with shared-buffer multi-view semantics and removal of the
  active-buffer, positional, and primary/secondary compatibility paths. The
  structured Outline form and human verification of pane-prefix input remain
  acceptance blockers.
- GitHub CLI authentication is currently available. Keep #79 and human
  acceptance gates open until their full criteria are independently verified.
