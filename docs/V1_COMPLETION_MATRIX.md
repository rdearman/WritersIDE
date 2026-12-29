# WIDE Version 1.0 completion matrix

**Updated:** 29 December 2026
**Authority:** original B01–B66 catalogue, subsequent approved clarifications,
and mandatory B67.
**Evidence policy:** this is an implementation register, not an acceptance
claim. Automated tests and human acceptance are separate columns. The full T4
gate has not passed on current source.

The repository does not contain the original numbered B01–B66 catalogue as a
single normative file. The short names below are a traceability crosswalk from
issue #120 and the existing `BETA1_COMPLETION_REGISTER.md`; where #120 groups
several B IDs, the per-ID title is provisional and must be reconciled to the
original source before release. Do not interpret that limitation as a scope
reduction. Use the completion register for detailed evidence and exact
outstanding behavior.

| ID | Requirement crosswalk | Functional implementation | Outstanding functionality | Automated verification | Human acceptance |
|---|---|---|---|---|---|
| B01 | Stable manuscript editing | Substantially implemented | Complete editor workflows and regressions listed in the register | Focused tests exist; current critical gate unpassed | Prior partial acceptance; current workflow retest pending |
| B02 | Save, reopen and quit | Substantially implemented | Resolve all save/backup/recovery edge cases and qualify integrated gate | Focused lifecycle tests; T4 not current | Backup/exit correction pending author acceptance |
| B03 | Independent panes and document identity | Partially implemented | Complete equal-pane behavior, identity, focus, rendering and recovery combinations | Focused multi-pane PTYs; not full qualification | Current multi-pane workflow pending retest |
| B04 | Scratch and session restoration | Partially implemented | Complete scratch isolation and workspace restoration edge cases | Focused PTYs and state tests | Retest across project lifecycle |
| B05 | Project operations and outline CRUD | Substantially implemented | Complete collective operations and all boundary cases | Focused structural tests | Latest structural acceptance pending |
| B06 | Book/Section/Chapter/Scene hierarchy | Substantially implemented | Reconcile B33 conversions, ordering and compilation across all levels | Storage and production PTYs | Human hierarchy acceptance pending |
| B07 | Outline movement and restructuring | Partially implemented | Complete collective movement, Undo/Redo and destination reveal | Focused storage/PTY cases | Retest required |
| B08 | Bulk outline creation | Substantially implemented | Verify full author workflow and persistence at scale | Production PTY coverage exists | Human acceptance pending |
| B09 | Characters and narrative entities | Partially implemented | Finish dossier, grouping, search, metadata and navigation requirements | Focused app/PTY tests | Character workspace retest pending |
| B10 | Entity associations | Substantially implemented | Complete all applicable associations and cross-view consistency | Focused tests | Human acceptance pending |
| B11 | Synopsis, status and POV | Substantially implemented | Verify parity across inspectors, outline and reports | Focused PTYs | Human acceptance pending |
| B12 | Hierarchical budgets and all-level metadata | Partially implemented | Complete applicability, reporting, editing and migration coverage | Budget/metadata PTYs | Human acceptance pending |
| B13 | Find and Replace | Substantially implemented | Complete remaining semantic-format and cross-document cases | Focused editor PTYs | Human acceptance pending |
| B14 | Semantic manuscript formatting | Substantially implemented | Complete interoperability and combined workflow regressions | Formatting PTYs and units | Human acceptance pending |
| B15 | Scrivener and Ranperen import | Partially implemented; all three author-provided Ranperen workbooks imported read-only into disposable destinations with source-row counts 40/119/125 and scene counts 21/61/62; CLI correctly returned incomplete when fidelity diagnostics existed | Resolve or explicitly map workbook-only content; reconcile real Scrivener projects and retained Ranperen associations, then human-review warnings | Existing synthetic Ranperen app/import tests; real template smoke is exploratory and not a fidelity claim | Acceptance pending; no source workbook changed or imported copy retained |
| B16 | Publication outputs / compile formats | Partially implemented | Full supported-format fidelity and diagnostics | EPUB/DOCX focused output tests | Publication acceptance pending |
| B17 | Book publication defaults | Substantially implemented | Verify every applicable profile/output combination | Focused compile PTYs | Human acceptance pending |
| B18 | One-command Quick Compile | Substantially implemented | Retest defaults, output existence and failure reporting | Focused production PTY | Human acceptance pending |
| B19 | Backup and recovery requirements in grouped #120 scope | Partially implemented | Complete retention/history, restore and failure matrix; integrated critical gate still needs a clean pass | Alpha 217 gate failed once in the stalled-backup exit PTY after the explicit-backup-failure PTY passed. On the exact package source, the stalled-backup test then passed alone and after the adjacent failure test (1/1 each); failure not reproduced, root cause unconfirmed | P0 human acceptance pending |
| B20 | Configurable shortcuts and reproducible packaging in grouped #120 scope | Partially implemented | Complete cross-host routes and successful current critical package gate | Focused keymap tests; UAT 217 publication blocked | Terminal-host and package acceptance pending |
| B21 | Narrative analytics | Partially implemented | Complete retained reports, independent calculations and drill-down | Multiple focused Analysis PTYs | Human report acceptance pending |
| B22 | Custom report builder | Substantially implemented | Compare calculations against independent reference datasets; finish remaining approved report measures/scopes | Structural-scope engine tests; app verifies canonical and assembly profile inclusion; production PTY selects a publication profile, verifies its 4/4 result and saved identity; cross-tab/AND-filter tests | Human acceptance pending |
| B23 | Saved reports and CSV export | Substantially implemented | End-to-end edit of saved multi-filter definitions, independent calculations and human acceptance | Saved profile identity persists and missing profiles are detected; production PTY exports the active scoped report to CSV, TSV, Markdown, plain text, HTML and SVG with cross-tab result and explicit denominator; app-level test preserves multiple filters into edit state | Human acceptance pending |
| B24 | Parallel timelines | Partially implemented; Analysis exposes fictional-time-ordered plotline lanes with stable Scene-ID drill-down; Timeline selection starts at a valid contextual item and opens the chosen Scene in an existing manuscript pane when available, preserving Timeline and unsaved source buffers | Complete remaining linked-pane and parallel timeline/continuity workflow; human retest pane retention, dirty-buffer preservation, and duplicate-label drill-down | `plotline_timeline_drilldown_uses_stable_identity_for_duplicate_scene_labels` (1/1); `timeline_navigation_uses_manuscript_pane_and_keeps_unsaved_buffer_and_timeline` (1/1); production PTY `production_pty_analysis_drills_down_from_chronological_plotline_lanes` (1/1, 7.84 s) exercises a two-pane Timeline-to-manuscript navigation; no T4 | Human acceptance pending |
| B25 | Continuity checking | Partially implemented; explicit event-precedence, character-interval overlap and incompatible-location results are visible in Analysis with stable Event/Scene drill-down | Complete remaining retained continuity rules and Timeline/continuity author workflow | `analytics_continuity_exposes_explicit_results_and_stable_navigation_targets`; production PTY validates visible event failure and Event drill-down (1/1; 7.61 s). Strict terminal Clippy, formatting, scoped diff and Python syntax checks pass; no T4 | Human acceptance pending |
| B26 | British English spelling | Substantially implemented | Finish workflow/interoperability acceptance and dictionary coverage | Focused production PTYs | Human acceptance pending |
| B27 | Interactive grammar | Substantially implemented | Weirpack/profile management, vocabulary and performance qualification | Harper/provider/rule tests and grammar PTY | Human acceptance pending |
| B28 | Thesaurus | Substantially implemented | Complete retained workflow and terminal-host acceptance | Focused production PTYs | Human acceptance pending |
| B29 | Multilingual proofreading | Partially implemented; opt-in local LanguageTool provider now shares the revision-safe grammar finding contract, accepts service-installed language tags, maps UTF-16 offsets to UTF-8 and filters spelling duplicates | Add installed-language discovery, formatting-aware source projection, fully nonblocking continuous-view checks and human-reviewed multilingual rule quality | story-analysis LanguageTool span/privacy tests (2); terminal grammar provider settings persistence test (1); no live LanguageTool server test in sandbox | Human acceptance pending; Harper default retained |
| B30 | Continuous multi-document editing | Partially implemented; current-scope Spell Check, Unicode inspection and Grammar Check cover ordered container prose and descendant Scenes; revision-checked Grammar correction updates container prose; inline and block-quote formatting now update each authoritative source separately with grouped Undo/Redo | Complete cross-boundary selection/edit/recovery and remaining supported source workflows; verify formatting toggle parity for all semantic styles and source-boundary edge cases | `continuous_cross_document_formatting_preserves_sources_and_undoes_as_one_edit` (1/1, inline apply/toggle-off and block-quote apply with grouped Undo/Redo); production PTY `continuous_outline_edits_ordered_source_buffers_and_explicitly_switches_to_outline` (1/1, 12.34 s) exercises both Format menu operations across Chapter prose/Scene boundary and grouped Undo; existing continuous proofreading and clipboard PTYs remain evidence. No T4 | Human acceptance pending |
| B31 | Document split and merge | Substantially implemented | Complete selected-text split/merge workflow and interoperability | Focused production PTYs | Human acceptance pending |
| B32 | Advanced restructuring | Partially implemented | Complete remaining approved group/ungroup and structural operations | Existing structural tests cover subsets | Human acceptance pending |
| B33 | Subtree promotion/demotion and type conversion | Substantially implemented | Complete integrated Undo/Redo and all valid/invalid transformations | Storage and production PTYs | Mandatory human acceptance pending |
| B34 | Recursive Scene hierarchy | Partially implemented; known regressions | Reconcile against reinstated V1.0 scope after core hierarchy; two deferred-scope failures are no longer automatically exempt under the V1.0 decision | Existing recursive tests include failures | Human acceptance not established |
| B35 | Document references | Substantially implemented | Verify external/reference lifecycle and cross-pane workflows | Focused production PTY | Human acceptance pending |
| B36 | Research library | Substantially implemented | Complete retained workflow and project persistence cases | Focused Analysis/research tests | Human acceptance pending |
| B37 | Name generation | Not implemented in WIDE | Author-owned character-generator plugin integration remains unapproved for modification | No WIDE integration evidence | Author-owned plugin boundary; acceptance not reached |
| B38 | Writing forecasts/deadlines | Partially implemented | Reconcile story-clock/deadline requirements and finish forecasting UI | Chronology/storage coverage exists | Human acceptance pending |
| B39 | Linguistic analysis | Partially implemented; English, Swedish and Spanish readability plus case-insensitive Unicode word-form counts, TTR, Guiraud's R and Herdan's C are exposed in the existing Linguistic Analysis report | Complete the remaining approved measures and validate formulae against independent references; determine whether advanced lexical measures need an optional provider | Terminal unit `lexical_diversity_is_unicode_case_insensitive_and_labels_short_samples` (1/1); production document-readability/lexical-result PTY (1/1, 21.83 s); targeted Clippy and formatting checked | Human acceptance pending |
| B40 | Snapshots and recovery | Substantially implemented | Verify complete restoration/history and project-integrity matrix | Focused snapshot/recovery PTY | Human acceptance pending |
| B41 | DOCX tracked changes | Partially implemented / incomplete | Complete approved import, review and reconciliation workflow | Existing interchange coverage does not establish full workflow | Human acceptance pending |
| B42 | Formatting-aware search | Not implemented | Search and replace semantic formatting properties | No complete author workflow evidence | No acceptance |
| B43 | Formatting-only clipboard | Partially implemented / incomplete | Complete independent format-copy/paste semantics | Existing ordinary clipboard tests do not establish this requirement | Human acceptance pending |
| B44 | Reveal Codes | Substantially implemented | Complete semantic/source round-trip and usability verification | Focused source/render tests | Human acceptance pending |
| B45 | Footnotes and endnotes | Partially implemented | Complete author editing, persistence and publication outputs | Parser/compile subsets exist | Human acceptance pending |
| B46 | Annotations | Substantially implemented | Verify anchoring, re-anchoring and persistence workflows | Focused app/storage tests | Human acceptance pending |
| B47 | Tables | Partially implemented | Complete author-facing table editing and publication fidelity | Basic Markdown/import coverage exists | Human acceptance pending |
| B48 | Inline illustrations | Partially implemented | Complete selection/edit/removal and supported output round trips | Image insertion/EPUB focused tests | Human acceptance pending |
| B49 | Illustrated non-fiction fidelity | Partially implemented | Complete retained figure/table/asset fidelity and actionable loss reports | Synthetic importer/compiler tests | Human acceptance pending |
| B50 | Indexes | Not implemented | Add semantic index terms and publication generation | No complete workflow evidence | No acceptance |
| B51 | Cross-references and generated content | Partially implemented | Complete persistent targets, generation and diagnostics | Existing link/compile tests cover subsets | Human acceptance pending |
| B52 | Publication metadata substitutions | Substantially implemented | Complete supported fields and format consistency | Focused compile PTY verifies built-in/custom substitutions | Human acceptance pending |
| B53 | Conditional publication | Partially implemented | Complete conditional passages and deterministic replacement rules | Existing compile conditions cover subsets | Human acceptance pending |
| B54 | Printing / print-ready publication | Not implemented | Evaluate and integrate suitable typesetting path; Typst candidate recorded | No WIDE print acceptance evidence | No acceptance |
| B55 | Additional publication formats | Partially implemented | Complete original supported format matrix | EPUB/DOCX/text coverage is partial | Human acceptance pending |
| B56 | LaTeX output | Substantially implemented | Complete fidelity and diagnostics verification | Focused compiler tests exist | Human acceptance pending |
| B57 | Publication preview | Substantially implemented | Complete profile/result navigation and fidelity checks | Focused preview tests exist | Human acceptance pending |
| B58 | Tutorial | Partially implemented | Complete delivered-feature coverage without obscuring controls | Focused tutorial/menu tests | Human acceptance pending |
| B59 | Help | Substantially implemented | Reconcile help with actual commands/shortcuts and remaining workflows | Focused help tests | Human acceptance pending |
| B60 | Optional AI integration | Partially implemented | Provider success/failure PTY and completed provisional-claim review; keep B67 boundary | Host/client tests and limited PTY coverage | Human acceptance pending |
| B61 | Browser planning | Not implemented / not reconciled | Recover exact requirement wording and implement only original V1.0 behavior | No current completion evidence | No acceptance |
| B62 | Bootable USB portability | Not implemented | Complete only after core behavior and release packaging requirements are reconciled | No current completion evidence | No acceptance |
| B63 | Cross-platform validation | Partially implemented | Windows runtime and terminal acceptance; Linux/TUI remains current evidence | Windows compile-only checks and Linux PTYs | Human acceptance pending |
| B64 | Series libraries | Not implemented | Implement original V1.0 series-management requirements | No current completion evidence | No acceptance |
| B65 | Refactoring / technical integrity | Partially implemented | Close only safety or requirement-driven gaps; avoid unrelated rewrites | Technical audits and focused tests, not release-complete | Human acceptance not applicable until behavior is covered |
| B66 | Essential documentation | Partially implemented | Complete accurate author guide, required docs and independent workflows | Documentation checks only | Author usability acceptance pending |
| B67 | Stable external plugin architecture | Partially implemented | Complete justified mutation/read APIs, lifecycle/platform qualification and shared B60 provider paths | Plugin host/SDK suites and focused PTYs; no full T4 | Human plugin UAT pending |

**Current-source note:** B23 saved-report editing, rename and confirmed delete
were added on this worktree and are automatically verified; the 29 December
critical production gate failed earlier in a character-reference menu journey,
so there is no new package or full-gate pass. Update this matrix alongside each
functional increment and replace provisional scope summaries when the
canonical B01–B66 source is restored to the repository.
