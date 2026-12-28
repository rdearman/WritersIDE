# Requirements traceability

**Revision:** `33cd407c97c74f1b9c494fefcc5a6c2c9009191f`  
**Status vocabulary:** Complete and independently verified; Implemented but not independently verified; Partially implemented; Implemented internally but inaccessible through the author interface; Missing; Defective or regressed; Blocked; Explicitly deferred with author approval.

The original tables below describe the pinned audit revision, not current
implementation acceptance. The dated supplement at the end reconciles later
Alpha 89 findings and #81; it overrides conflicting historical observations
only where explicitly stated. Current source evidence is also recorded in
`../DEVELOPMENT_STATUS.md` and `../KNOWN_ISSUES.md`.

## Authority and scope reconciliation

1. `docs/software-requirements-v0.2-addendum.md` explicitly says the original SRS v0.1 is not present. It supplements, but does not reproduce, that baseline.
2. `docs/adr/0001-wysiwym-document-model.md` (accepted 21 November) supersedes conflicting v0.1 assumptions on Markdown/WYSIWYM, direct non-fiction chapter prose, browser scope, DOCX review and publication architecture.
3. `docs/interaction-design-v1.0.md` (author-approved 27 November) is normative for interaction, not a replacement for functional scope. Its §11 narrowly supersedes earlier UX proposals: flexible hierarchy, flat menus, four panes, custom keymaps and semantic-editor direction. It explicitly states that a full requirements reconciliation remains outstanding.
4. The #79 author-approved temporary-pane ownership amendment (30 November) permits retirement/reuse only for application-owned temporary panes. It does not reinstate primary/reference pane categories or permit losing author content.
5. `docs/wysiwym-contract-v0.3.md` freezes only canonical Markdown, semantic projection, Compile IR identity/order and source-map boundaries; typed insets, target fidelity and full publication diagnostics remain partial.
6. Engineering addenda are an un-consolidated implementation/decision history. The newest checked addenda are v2.46 and v2.47, but `docs/DEVELOPMENT.md` still identifies v2.43 as latest. Earlier conflicting menus, pane shortcuts and project-creation rules are superseded only where the approved interaction document says so. Issue #75 is explicitly post-freeze/vNext; no other capability is silently removed from v1.0.
7. GitHub issue state is evidence of tracked work, not acceptance. At audit time #44, #76, #77 and #79 remained open; #79 comments record failed author UAT. Issues #7/#53/#73 (publication/import), #33 (proofing), #57/#80 (reference/structure), #69/#70 (recovery) and #61 (editor) also remain open.

**Completeness limitation:** the table covers every uniquely identified requirement in the available SRS addendum, WYSIWYM contract and approved interaction specification, plus the principal cross-cutting acceptance obligations. It cannot certify coverage of absent SRS v0.1 or the non-consolidated historical backlog. No percentage is calculated.

## Available SRS and WYSIWYM requirements

Production entry-point column: **Yes** means a route exists in CLI/TUI; it does not assert that the full requirement is usable or accepted. “Partial” means an author-visible path exists but behavior, parity or acceptance is incomplete.

| Requirement / authoritative source | Status | Implementation and production access | Automated evidence | Human status, limitations and remaining work |
|---|---|---|---|---|
| HYP-001, stable-ID typed links/backlinks — SRS v0.2 §register | Implemented but not independently verified | `story-core`, `story-storage`, `story-app`; CLI and terminal entity/link workflows | Storage/app/CLI tests are present in workspace | No complete author journey acceptance. Verify renames, moves, deletion/recovery and linked-reference navigation in production TUI. |
| HYP-002, stable passage anchors/revalidation — SRS v0.2 | Implemented but not independently verified | Storage/app anchor APIs; terminal inspect/reattach commands | Anchor persistence, stale-source and reattachment tests | Anchor UI and human reattachment workflow remain incomplete; verify edits with duplicate/missing passages. |
| HYP-003, broken endpoints rejected/reported — SRS v0.2 | Implemented but not independently verified | SQLite constraints, app validation, diagnostics; CLI/TUI | Storage constraints and application tests | Broad corruption/recovery acceptance outstanding. |
| HYP-004, non-copying inclusion/transclusion/cycle checks — SRS v0.2 | Implemented but not independently verified | `story-app`, `story-pipeline`, Compile IR; CLI/TUI commands | App/pipeline tests check source immutability and cycles | Renderer fidelity and complete author workflow remain open. |
| QRY-001, saved typed queries — SRS v0.2 | Implemented but not independently verified | Storage/application query model; Search workspace and CLI | Query persistence/filter tests | Rich expression coverage exists but interface discoverability and full criteria acceptance remain open. |
| QRY-002, dynamic read-only results that do not reorder — SRS v0.2 | Implemented but not independently verified | Search workspace maps by stable ID | Terminal/storage tests check dynamic result refresh and order preservation | Human interaction acceptance outstanding. |
| IDX-001, project-wide indexed search — SRS v0.2 | Implemented but not independently verified | SQLite FTS5, application search; terminal Search and CLI | Index rebuild, content search and navigation tests | Full expression syntax and source mapping for all result types remain incomplete. |
| TUI-001, full terminal workspace and author-facing coverage — SRS v0.2 | Partially implemented | `apps/terminal/src/main.rs`; broad menus, views, palette, keymaps and panes | 400 unit tests in `main.rs`, PTY suite and author workflows | #44/#76/#77/#79 remain open. Many registered operations lack end-to-end coverage; human acceptance is not established. |
| TUI-002, typed registry/shared dispatch — SRS v0.2 | Partially implemented | Registry and dispatcher in terminal; menu/palette/keybindings | Unit and production PTY coverage for selected commands | A 384-entry command audit says registry existence is not workflow evidence. Audit every exposed command/context and reconcile contextual availability. |
| TUI-003, Ctrl+/ menu plus fallback — SRS v0.2 | Implemented but not independently verified | Terminal key normalization, root menu and F10 | Synthetic key tests and PTYs | Terminal host/SSH modifier delivery remains unverified; no cross-platform real-terminal proof. |
| READ-001, read-only imported reading library/annotations — SRS v0.2 | Partially implemented | Reading workspace, source fingerprints, notes/highlights and search | Synthetic EPUB and application/terminal tests | Real-source compatibility and richer reading interactions remain. |
| LLM-001, optional local Ollama extraction with explicit approval — SRS v0.2 | Partially implemented | `story-ollama`, app, CLI and terminal proposal review | Offline HTTP mock, evidence/staleness/promotion tests | Live Ollama compatibility unverified; proposal editing/retraction and entity-specific promotion remain. Optional network/service behavior not release-accepted. |
| REV-001, snapshots/diffs/selective restore — SRS v0.2 | Partially implemented | `story-git`, journal-backed restore; Revisions workspace and CLI | Storage/Git/app/PTY tests | Selective structural/custom metadata restoration and snapshot naming/retention remain; #69 open and no human UAT. |
| PIPE-001, dependency-aware compilation/analysis/export — SRS v0.2 | Partially implemented | `story-pipeline`, `story-app`; Compile UI and CLI | Pipeline tests include dependency, skip/failure and cache behavior | Declarative recipes and full user workflow remain; ensure every failure is visible and no partial success is reported. |
| ANA-001, read-only analyses and uncertainty-aware reports — SRS v0.2 | Partially implemented | `story-analysis` and terminal Analytics/Timeline | Analysis/app tests cover uncertainty and read-only behavior | Richer visualization and policy editing remain; no complete author review. |
| CHRON-001, optional independent chronology — SRS v0.2 | Implemented but not independently verified | Typed times/events in storage/app; Timeline/CLI | Storage/app tests cover interval boundaries and preferences | Calendar entry, broader authoring forms and full human chronology workflow remain. |
| WRK-001, outline synchronization — SRS v0.2 §Issue #2 | Partially implemented | Outliner/cards and Compile IR order | Storage/app/terminal tests | Mixed prose/structural ordering and entire approved hierarchy remain incomplete. |
| WRK-002, entity mention index — SRS v0.2 | Implemented but not independently verified | Mention cues and entity navigation in terminal | Mention indexing and appearance tests | Candidate resolution and complete human review workflow remain. |
| WRK-003, scratchpad/quick capture — SRS v0.2 | Implemented but not independently verified | Scratchpad and promotion commands in terminal/CLI | App/storage tests | Verify crash/session lifecycle and discoverability through ordinary author paths. |
| WRK-004, session restoration — SRS v0.2 | Partially implemented | `.writers-ide/session.json`; terminal startup/session restore | Session and PTY restore tests | #79 cursor/focus/buffer state is not fully equal-pane; multiple-open-project isolation is not accepted. |
| WRK-005, anchored private comments — SRS v0.2 | Implemented but not independently verified | App/storage plus terminal comment commands | Anchor/comment persistence tests | Editor selection/reanchoring acceptance and complete review workflow remain. |
| WRK-006, alternate manuscript assemblies — SRS v0.2 | Implemented but not independently verified | Assemblies and assembly draft editor; terminal/CLI | Assembly persistence, source immutability and recovery tests | Human usability and renderer fidelity remain; verify large multi-document draft recovery. |
| WRK-007, portable archive backup/restore — SRS v0.2 | Implemented but not independently verified | `ProjectStore` archive APIs, menu/CLI | Archive validation, relocation and production PTY tests | #70 remains open for rolling backup/retention; independently verify full recovery matrix. |
| REQ-WYS-001, canonical UTF-8 Markdown — WYSIWYM v0.3 | Implemented but not independently verified | `story-document`, `story-storage`, `story-app`; author editor and CLI | Source-preservation and compile tests | Editor remains incomplete as a semantic word processor; preserve source bytes across every author edit and conversion. |
| REQ-WYS-002, versioned semantic projection/ranges — WYSIWYM v0.3 | Implemented but not independently verified | `SemanticDocument` in `story-document` | Parser, Unicode byte-range and exact-source tests | Contract validates supported Markdown subset, not all imported RTF fidelity or semantic editing. |
| REQ-WYS-003, stable ordered Compile IR — WYSIWYM v0.3 | Implemented but not independently verified | `story-pipeline::compile_ir`, `WriterApp::compile_artifact` | IR identity/order/hierarchy tests | Full mixed-content structures and all render targets remain partial. |
| REQ-WYS-004, source maps — WYSIWYM v0.3 | Implemented but not independently verified | Compile artifact source maps | Unit/integration range and source identity assertions | No visual page-coordinate mapping; complete review/renderer validation remains open. |
| REQ-WYS-005, typed semantic insets — WYSIWYM v0.3 | Partially implemented | Markdown semantic nodes in `story-document` | Markdown subset tests | No persistent schemas/fallbacks for several approved constructs (e.g. figures, citations, cross-references, index terms, equations, endnotes). |
| REQ-WYS-006, explicit import/render loss accounting — WYSIWYM v0.3 | Partially implemented | Import reports and renderer diagnostics | Import/compile diagnostics tests | Target-specific omissions and complete semantic loss reports remain #6/#7/#21 work. |

## Author-approved interaction requirements

Sources: [interaction-design-v1.0.md](../interaction-design-v1.0.md), especially §§2–10. `apps/terminal/src/main.rs` owns most TUI state/render/dispatch; storage/app/domain references are noted per group. Automated coverage means tests exist in the relevant crate or terminal PTY suite, not that every criterion passed this audit. Human acceptance is **open** except the narrow mouse-click focus behavior, which the author explicitly accepted in the #79 discussion; that is not overall pane acceptance.

| Requirement | Status | Production route and evidence | Human status / remaining |
|---|---|---|---|
| HIER-01 flexible typed hierarchy | Partially implemented | Structural nodes/content units and Outline/Cards | Flexible nested folders/documents, arbitrary depth, separate logical collections and complete parity remain. |
| HIER-02 own prose before children, stable identity, no fabricated nonfiction scenes | Partially implemented | Direct chapter prose content units; app/storage and TUI | Mixed ordering and safe type conversion remain; test all move/rename/conversion cases with links/metadata. |
| HIER-03 structural operations/recoverable removal | Partially implemented | Outline commands and recovery services | Creation/move/delete have tests, but #63/#80/#55 and complete discoverability/selection/reveal acceptance remain. |
| OUT-01 unified configurable outliner/columns | Partially implemented | Outline and Cards in terminal | Named column presets/reorder/resize and full custom metadata presentation incomplete. |
| OUT-02 total versus effective counts | Implemented but not independently verified | Word counts and compile inclusion in UI/analysis | Prove same resolver across collapsed rows, cards, profile previews and exports. |
| OUT-03 independent status/focus/inclusion indicators | Partially implemented | Outline and pane rendering | Rendering and indicators remain inconsistent across views; actual author acceptance open. |
| OUT-04 hoist/filter/sort without manuscript reorder | Partially implemented | Outline filters/queries | Full specified filters and proof that sort remains presentation-only need acceptance. |
| OUT-05 Cards are same identity/model | Implemented but not independently verified | Scene Cards and Outline share domain IDs | Verify all hierarchy/inclusion metadata and selection round trips in human workflow. |
| WS-01 equal panes; four-pane recursive workspace | Defective or regressed | `PaneLayout`, `PaneStates`, split/focus commands, mouse events; unit and PTY tests | **P0 #79.** User reports real focus failure; one global live editor and pane-1 compatibility route violate full equality. Mouse focus alone accepted. |
| WS-02 presets and views | Partially implemented | Workspace selector, named layouts, app views | Built-in Writing/Planning/Research/Review/Focus and user-defined full presets/parity incomplete. |
| WS-03 follow/pin/independent navigation and shared buffers | Partially implemented | `PaneState` source IDs/cursors; shared editor cache | Independent cursors/scroll are stored; document text/undo/dirty state are not owned by pane/document buffer abstractions. Pin/follow semantics and rebase under concurrent edits remain. |
| WS-04 collapse/restore on resize | Implemented but not independently verified | Responsive pane renderer and minimum-size logic | Linux synthetic/PTY coverage exists; test true terminals, all views, state restoration and host resize. |
| WS-05 persist preferences/session/projects | Partially implemented | Session JSON and project preferences | Session restore exists; multiple open projects and fully isolated per-project pane/history state are not shown accepted. |
| KEY-01 Standard/WordStar/custom profiles | Partially implemented | Keymap/registry files and keybinding manager | #31 open; complete profile coverage, conflicts, multi-stroke sequences and interactive editor incomplete. |
| KEY-02 standard chords/no essential F-keys | Partially implemented | Command registry and menus | Essential commands and effective shortcuts are not fully reconciled; test terminal protocol and every dialogue. |
| KEY-03 outline navigation/create/move bindings | Partially implemented | Outline handlers and structural actions | Full selected-context placement and all keyboard pathways need production acceptance. |
| KEY-04 typed single dispatch path/context | Partially implemented | Central registry plus legacy direct command/key handlers | Registry routes many actions, but 69k-line `main.rs` and contextual special handlers leave dispatch consistency insufficiently proven. |
| KEY-05 terminal protocol/fallbacks | Partially implemented | Crossterm event loop, Linux PTYs, Screen/tmux test | Windows Terminal over SSH and other hosts not tested; Tab/Backspace/Alt/function-key delivery remains host-sensitive. |
| KEY-06 Ctrl+Backslash prefix and pane actions | Defective or regressed | Prefix parser/handler and Linux PTY tests | Author reports real Windows Terminal/SSH failure; exact input cause unverified. Do not treat synthetic events as proof. |
| KEY-07 simultaneous/sequential key notation | Implemented but not independently verified | Shortcut parser/formatter | Unit tests exist; cross-host input path remains a separate unresolved requirement. |
| KEY-08 Enter/Esc/Tab/arrow/Space behavior | Partially implemented | Shared modal and field handlers | Numerous bespoke dialogs and contextual Tab meanings; cross-dialog consistency and real terminal acceptance incomplete. |
| KEY-09 previous/next position history | Implemented but not independently verified | Navigation history and production PTY tests | Prior load-sensitive failure is recorded; current full-suite result is in quality review; no human UAT. |
| MENU-01 persistent/context root menus | Partially implemented | Menu command registry and popup | Issue #54/#77 open; focus-context parity and root names not accepted. |
| MENU-02 flat conventional menus | Partially implemented | Menu popup | Historical cascading proposal is superseded; current actual flat menu inventory and all contexts need production audit. |
| MENU-03 Outline versus prose Insert ownership | Partially implemented | Command registry routes creation/insertion | Duplicate/type-specific commands, context availability and author wording remain. |
| MENU-04 all commands discoverable, no internals | Partially implemented | Palette/registry and `COMMAND_WORKFLOW_AUDIT.md` | Inventory has 384 unique entries but only a subset individually exercised; author-facing terminology and workflow proofs outstanding. |
| ED-01 semantic word-processor default | Partially implemented | Rendered Markdown projection and editor; source toggle | #61 open. Not all formatting is author-editable as semantic objects; table/image/annotation editing and Reveal Codes requirements incomplete. |
| ED-02 per-unit and continuous manuscript editing | Partially implemented | Scene/content-unit editor and assembly drafts | Individual units work; one continuous editor with visible stable boundaries/shared document undo is not complete. |
| ED-03 temporary/permanent autosave and find/replace | Partially implemented | Debounced save, journal, search UI | Search/regex and saves exist; temporary lifecycle, escape return, context and uninterrupted typing acceptance remain. |
| ED-04 proofreading, Unicode, clipboard, focus width | Partially implemented | Spell/grammar/thesaurus, Unicode hygiene and clipboard | #33/#61 open; spell-review pane and language selection remain incomplete; host clipboard is best-effort. |
| PUB-01 profiles/shared effective inclusion | Partially implemented | Compile profiles, assemblies, inclusion model | Profile overrides and consistent UI/compiler resolver not fully proven. |
| PUB-02 front/back matter/variables/preview | Partially implemented | Compile setup and Scrivener mappings | Variables and some matter/layout supported; preview, profiles, headings and human fidelity remain incomplete. |
| PUB-03 privacy/non-mutating publication/fidelity | Defective or regressed | Compile IR, safety rules, staged publishing, validators | Import/fidelity findings remain; human publication UAT reports material EPUB mismatch. Valid output container is not fidelity. |
| SHELL-01 startup/new/import/temp project | Partially implemented | Startup chooser, project creation, importer | First-run/tutorial behavior and import-to-temp flow not accepted end-to-end; #53/#59 open. |
| SHELL-02 Save/Save As/close/recovery | Partially implemented | Journal, staging, promotion, save browser | Multiple recovery paths tested, but #70 rolling backups and complete SSH/power-loss acceptance remain. |
| SHELL-03 identity/save state/accessible dialogs | Partially implemented | Status/footer, breadcrumbs, menus and prompts | #42/#45 open; displayed identity/focus/outcome remain inconsistent on reported paths. |
| SHELL-04 progress/responsiveness/help/themes | Partially implemented | Background grammar worker, help and responsive views | Long import/compile progress/cancel and complete context help/theme/terminal compatibility not established. |
| ACC cross-feature acceptance | Blocked | Three author workflows and many production PTYs | Acceptance explicitly requires full journeys and human review; #44/#76 remain open and pane/import/publication gates fail or remain unverified. |

## Non-functional requirements that have no stable IDs in the available baseline

| Source | Status | Evidence and remaining work |
|---|---|---|
| SRS v0.1 local-first/eight invariants; original source absent | Blocked | Addendum says it extends an unavailable baseline; retrieve or formally replace it before claiming complete scope. |
| Durable file/SQLite consistency, migrations, crash recovery | Partially implemented | `story-storage` uses synced temp/candidate files and journals; tests include failpoints and restore. Older-schema rollback verification with supported historic projects remains open (`KNOWN_ISSUES.md`). |
| Cross-platform support | Defective or regressed | `acquire_project_lock` returns an error under `cfg(not(unix))`; Windows project editing cannot satisfy the requirement at this revision. |
| Sustained/large-project responsiveness | Blocked | A >60-second key-handler stress test is documented; no benchmark suite or large-manuscript performance baseline exists. |
| Dependencies/private data | Blocked | Advisory DB unavailable during this audit; private manuscript test is intentionally opt-in and was not run. |
| UAT build safety/reproducibility | Defective or regressed | Script relies on a previous mutable seed, reuses repository `target`, has non-atomic output creation and default retention deletion. |

## Acceptance and evidence summary

- At audit time the major release/acceptance issues #44, #76, #77, #79, #7, #53 and #73 remain open.
- Human mouse-click pane focus was explicitly accepted in a comment on #79, but only for that behavior. The same issue records failures of keyboard focus and the Scenes pane.
- No complete requirement is upgraded to “Complete and independently verified” solely because it has a command, migration, test or implementation status note. Evidence must include its full author-facing workflow and acceptance criteria.
- See `FUNCTIONAL_REVIEW.md`, `ARCHITECTURE_REVIEW.md`, `TEST_AND_QUALITY_REVIEW.md`, and `DATA_SAFETY_REVIEW.md` for detailed findings.

## Alpha 89 and author-approved #81 supplement (4 December 2026)

Authority: [#81](https://github.com/rdearman/WritersIDE/issues/81) is the
later author-approved refinement, now incorporated into
[interaction-design-v1.0.md](../interaction-design-v1.0.md). It adds to the
agreed scope; it does not replace the SRS, remove prior defects or waive UAT.
The source-pinned pane increment `96ce4f6` has 561 passing terminal units,
strict workspace Clippy/formatting and targeted production PTY evidence;
it is not evidence that the new #81 requirements are complete.

Implementation references below identify existing integration points, not
proof that every listed operation is implemented. No new requirement is
classified complete without its actual production workflow.

| Requirement / authority | Classification | Existing implementation / production accessibility | Automated evidence and remaining implementation | Human acceptance / limits |
|---|---|---|---|---|
| KEY-10 / #81 contextual Standard formatting/alignment/link/page-break bindings | Partially implemented | Terminal registry/dispatch and editor keymaps in `apps/terminal/src/main.rs`; named formatting/menu foundations, Standard/WordStar/custom profiles | Audit contextual conflicts, enhanced/legacy encoding, defaults, configurable alternatives and menu parity. Preserve Ctrl+I/Tab, Ctrl+J/LF, Ctrl+Enter/Enter safety, Outline Rename and Ctrl+Backslash pane prefix; no global Ctrl-to-Alt substitution | Target-terminal reception and complete keyboard/menu parity outstanding |
| ED-06 / #81 selection and insertion formatting; styles, bold/italic/underline/strike, colours/attributes, indent/alignment | Partially implemented | `story-document` semantic/source projection, shared document buffers and terminal formatting commands; author routes incomplete | Complete selection/subsequent-typing state, shared canonical operations and undo/redo; test persisted semantics, source/formatted parity and unchanged display toggles | Full semantic word-processor journey outstanding |
| ED-07 / #81 optional ruler, margins/guides, 60/72/80/100/full width, centred text, persistent view preferences | Partially implemented | Existing terminal focus-width/view and pane-local display infrastructure; complete ruler workflow not established | Implement/integrate ruler/tab markers/guides and width/resize behavior without clipping or hard-break insertion; test narrow/monochrome/themes and unchanged source | Width 80 is proposed, not adopted default; human presentation acceptance outstanding |
| ED-08 / #81 first/hanging indent, tab stops, line/column/width/style/word-count status | Partially implemented | Terminal editor cursor/status and semantic rendering foundations | Complete applicable commands/preferences and coherent status; test Unicode display/caret, tabs, indents and persistence | Human editing ergonomics outstanding |
| ED-09 / #81/#64 native interactive tables | Partially implemented | `story-document` semantic tables and terminal insertion/rendering foundations; full interactive grid not established | Rows/columns dialogue, active cell/multiline editing, row/column changes/resizing, alignment/header/borders, Tab/Shift+Tab, undo, always-visible editing grid, import/export/shared-view tests; no mandatory Markdown-pipe manipulation | Actual production table creation/edit/export and human acceptance outstanding |
| ED-10 / #81 semantic paragraph styles, stored publication font/layout, portable terminal presentation | Partially implemented | Semantic roles in `story-document`, terminal renderer/themes and compilation profile/renderer foundations | Integrate distinguishable title/heading/normal/quote/footnote/code attributes/indents/colours and semantic/publication font properties; fixed-cell baseline, safe optional enhancements, future GUI reuse | Illustrative point sizes are not mandates; monochrome/theme acceptance outstanding |
| ED-11 / #81 page-break indicators, image/equation placeholders and assets | Partially implemented | Semantic/source projection and existing asset/compile paths | Complete author-facing insertion/rendering and lossless shared-buffer/export behavior without a second presentation document | Persisted semantics and actual output inspection outstanding |
| PUB-04 / #81 Preview Publication | Partially implemented | Existing named profiles and `story-app`/`story-pipeline` compilation; dedicated external-preview workflow not established | Reuse selected profile/Compile IR for temporary PDF/HTML, external viewer/path alternative, headless/SSH/missing-viewer/failure/privacy handling; assert unchanged manuscript and explicit baseline | Actual layout, paginated PDF fidelity and failure-path UAT outstanding |
| #81 cross-feature acceptance | Partially implemented | Existing production PTYs in `apps/terminal/tests/pty_smoke.{rs,py}`, semantic/compile tests and private local corpus | Add focused real-event-loop evidence for completed deltas, actual persisted semantics, menu/key parity, undo, resize/ruler, tables/output, shared carets, monochrome and preview failures; preserve performance/privacy/recovery | No blanket acceptance; #44/#76/#77/#79 remain open |
| OUT-07 / #79 Alpha 89 counts | Defective or regressed | Terminal scene catalogue, Outline cache/rows, Cards/detail and document-save paths | Reproduce paste/autosave/explicit-Save/return stale counts; correct revision-targeted scene/ancestor invalidation and test edit/paste/undo/redo/inactive panes/reopen without whole-project per-key scans | [Author failure](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7410406736); independent root cause still unverified |
| SHELL-05 / #77 explicit-save identity and clean switching | Defective or regressed | Terminal project-transition confirmation/status, application working-state and explicit-save baseline | Preserve project if destination fails; omit confirmation only for genuinely clean state. Distinguish current project/state/location, explicit Save, recovery and buffer cleanliness across pane focus | [Clean-switch failure](https://github.com/rdearman/WritersIDE/issues/77#issuecomment-7409910855), [misleading saved indicator](https://github.com/rdearman/WritersIDE/issues/77#issuecomment-7410104137); no loss confirmed |
| HIER-04 / #77 Change Outline Type on scenes | Partially implemented | Existing terminal conversion registry/availability and application/storage conversion services; scene command disabled in observed UI | Inspect backend and predicate; safely integrate valid scene/chapter/section conversions with identity/prose/metadata/inclusion/relationships/order, constraints and undo; actual menu/save/reopen tests | [Author failure](https://github.com/rdearman/WritersIDE/issues/77#issuecomment-7410584315); enabling menu alone is not completion |
| OUT-06 / #79 editable composite Selected Outline Item | Implemented internally but inaccessible through the author interface | Metadata services and Edit Metadata dialogue exist; approved direct composite form inaccessible | Reuse services for typed tree/form controls, Tab/Shift+Tab/mouse, read-only counts, validation/persistence; retain pane-prefix focus | [Author failure](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7410465307); dialogue workaround does not satisfy composite interaction |
| ED-12 / #79 clipboard and target-terminal delivery | Partially implemented | Shared application clipboard and Edit > Paste; diagnostic input facility and keyboard dispatch | Keep working clipboard; investigate missing Ctrl+V reception, document/configure usable alternative, test cut/menu-paste exact semantics/newlines, repeated paste, separate undo and save/reopen | [Later menu-Paste/copy-retention PASS](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7410339967) supersedes suspected lifetime failure. Keyboard delivery remains unresolved; no permanent loss confirmed |
| KEY-03 / #77 #105 structural insertion | Partially implemented | Outline and Scene Cards dispatch use Alt+Insert for Chapter and Alt+Shift+Insert for Section; Insert remains Scene | Production Linux PTY sends the actual xterm modified-Insert sequences and verifies visible creation/persistence. Windows Terminal/SSH delivery remains unverified; retain host UAT gate and confirm Shift+Insert paste behavior | Alpha115 records human failure of Shift+Insert/Ctrl+Shift+Insert and author-proposed Alt replacements; Linux PTY is not human acceptance |
| SHELL import / #53 observation | Implemented but not independently verified for the complete requirement | Existing production import/open pipeline | Retain corpus fidelity, privacy, import/edit/save/reopen/compile and quantitative performance gates | [Human PASS](https://github.com/rdearman/WritersIDE/issues/53#issuecomment-7411032634) observed import/open and qualitative responsiveness only; not full fidelity/publication acceptance |

Existing equal-pane work supersedes the original table's assertion that all
live text/undo necessarily remains global: canonical document buffers now own
text/revision/dirty/undo, while pane-local Outline/search projections and
common Search rendering are verified in `96ce4f6`. Project-wide search hits,
saved-query/Find ownership, legacy compatibility controls and full equal-view
acceptance remain outstanding. This is progress, not closure of #79.

### Subsequent stale-written-count correction

The Alpha 89 defect above has now been independently reproduced and corrected
in the next increment. `DocumentBuffer::word_count` caches per-line counts;
Outline cache keys include live document revisions, and displayed scene/prose
counts roll up to chapter/section ancestors. `persist_manuscript_buffer_impl`
updates the changed saved catalogue row, including after buffer closure.
Outline/detail, Cards and scene Search use live counts; metadata-only storage/
application reads avoid reloading/counting manuscript files in those lookups.
Canonical text, policy inheritance, shared buffer ownership and undo are
preserved.

Evidence: all 446 non-terminal tests and 564 terminal units pass, together
with author-workflow/diagnostic integrations, nine preserved production
journeys, the new normal/debug two-process menu-paste/autosave/Save/undo/restart
journey, strict Clippy and formatting. Exact manuscript bytes/order are
asserted; incremental-count tests cover changed lines, insert/delete, Unicode
policies and cache reuse. Metadata lookup is tested with the file absent.
The existing exact section-label assertion now checks the intentional total
and subsequent prose roll-up, rather than removing its equality assertion.

Correction source `e2698d5` also has retained optimised 66-scene production
measurements, including normal/debug and inactive Cards peers, with exact-byte
assertions. Editing p95 is 21.9–26.7 ms and navigation p95 10.3–15.8 ms in these
local shared-host samples; sustained SSH/human acceptance remains open.

Later Alpha 89 comments add SHELL-06 (Recent Projects picker/confirmation
sequencing, **Defective or regressed**) and reaffirm ED-13 (#33 spell-review
interaction, **Partially implemented**). The former is recoverable with an
extra Esc, not a proven hard lock. The latter has human passes for detection/
initial highlighting but failed discoverable controls/exit and false source
status. Shared two-pane manuscript editing is separately human-pass; preserve
it without inferring acceptance of the checker or complete pane architecture.
Relevant implementation remains the terminal recent-picker/modal dispatcher
and pane-local spelling activity; regression and human acceptance are open.

Classification remains **Partially implemented** for OUT-02/OUT-07 as a whole:
the reported stale written-count path is automated-verified, but separate
effective-publication/profile counts and human UAT
remain outstanding. Contextual help must be updated alongside each shipped
#81 editor workflow; unimplemented ruler/table/preview controls must not be
presented as available.

SHELL-06 subsequent correction: `handle_recent_project_picker_key` retires the
picker on successful activation, including deferred confirmation.
The mode-X Discard path uses `switch_to_project`'s prepare-before-replace
behavior rather than closing into scratch first. Temporary cleanup is shared
with Close and occurs after successful replacement. Two failing-before-fix
units cover picker ownership and unavailable destinations; the production
File > Recent Projects journey checks immediate Cancel, Save, Discard,
temporary Save As cancellation and exact persisted source/target bytes.
This narrow path is independently automated-verified; human/mouse acceptance
and SHELL-05 global identity/clean-startup behavior remain outstanding.

SHELL-05 subsequent implementation: project title, temporary ownership,
location and explicit-baseline status now occupy a common bottom footer row,
including Outline, Cards, confirmation and full-height Save As views.
Working-state autosave retains `[UNSAVED]`; `[AUTOSAVED]` is a separate notice,
not an explicit-save claim. Dirty assembly drafts count as project changes;
scratch/named text has a separate unsaved-buffer notice. Persistence failure
retains the recovery controls and a visible failure state.

Open, replacement browsers and Close share a confirmation predicate that
exempts only clean application-owned startup scratch. Dirty buffers and
named/imported temporary projects remain protected. Rendered-view and
startup-state units cover these distinctions; production startup and
live-count journeys assert actual manuscript contents and baseline status
across pane focus and autosave. Classification remains **Partially
implemented** for the complete lifecycle requirement pending a clean
single-invocation full PTY gate and target-terminal human acceptance; frozen
Alpha 89 is unchanged. The full serial gate passed 116 production journeys
but exposed two footer/overlay collisions. Both failed journeys subsequently
pass in a focused normal run after the help overlay was kept clear of the
status row. The no-project diagnostic harness sentinel was also corrected;
the startup, Recent, live-count and pane-prefix debug journeys pass. Terminal
units, workspace Clippy and formatting pass. One earlier intermittent Recent
initial-input readiness failure remains unexplained.

The 4 December author decisions on [#31](https://github.com/rdearman/WritersIDE/issues/31)
supersede conflicting earlier menu designs and proposed shortcut assignments.
All thirteen menus are approved under the consolidated implementation issue
[#83](https://github.com/rdearman/WritersIDE/issues/83); see
[the target specification](../menu-design-v1.0.md). The existing review-only
TOML/reference are not approved or activated. Visible-menu
keyboard routes, custom-bindable registry actions and the 80% default shortcut
target are distinct acceptance measures. Registry, context-aware dispatch,
mnemonic handling, dialogue and keymap-schema gaps remain implementation work;
item-level mapping, implementation and human acceptance are outstanding.

Publication correction: the later [author comment](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7417160973)
withdraws mandatory MOBI/KF8 **output**, superseding earlier output scope;
legacy import remains required. PDF publication remains required; PDF
manuscript import is not mandatory. Verify the complete Scrivener-supported
compile/export matrix against official Windows/macOS manuals and separately
track manuscript imports, structured imports and reference attachments.

### Mandatory non-fiction amendments (#84/#85)

| Requirement | Existing evidence | Status / remaining acceptance |
|---|---|---|
| Figures, tables, boxes, equations and rules with stable identity, editable properties, undo, captions, alt text and numbering | `crates/story-document/src/lib.rs` semantic Markdown nodes include images, tables, footnotes and horizontal rule; `crates/story-import/src/lib.rs` extracts supported Scrivener embedded assets and simple RTF tables | Partial. Stable semantic object IDs, complete properties/editing/undo, boxes, LaTeX objects and cross-reference fidelity need implementation and production/human acceptance. |
| Preserve source object and property fidelity with actionable unsupported diagnostics | Scrivener picture inventory records source dimensions/scaling/crop per occurrence and warns in preview/import report that these are not applied; generic DOCX/ODT imports report flattened tables and missing embedded images | Partial. Layout metadata is not persisted into editable documents or compiled output. Protected source inspection observed embedded pictures and display dimensions; full property preservation, malformed/unsupported fallback and rendered comparisons remain open. |
| Index, TOC, lists of figures/tables, notes, numbering and cross-references regenerated semantically | Markdown projection recognises footnote nodes; existing compile IR and publication formats provide reusable infrastructure | Partial/unverified. Persistent identity, settings, profile inclusion, pagination, links, unresolved-target diagnostics, undo and real publication fidelity remain open. |
| Updated Insert/Format/Publish rows, registry IDs, keyboard routes and dialogues | `docs/menu-design-v1.0.md`; review-only `docs/default-keybindings-v1.0.proposed.toml`; `docs/non-menu-keybindings-v1.0.proposed.md` | Required functionality recorded; placement/mnemonics, command mapping, dispatch and human keymap review pending. No fictitious IDs or activated defaults. |

[#86](https://github.com/rdearman/WritersIDE/issues/86) is deferred to v1.1;
[#87](https://github.com/rdearman/WritersIDE/issues/87) targets v2.0. Preserve
semantic and service boundaries but do not implement these deferred features.

ED-13 / #33 remains **Partially implemented**. A narrow lifecycle increment
checks successful application-owned pane allocation before attaching spelling
state, closes the temporary review on Escape and restores the originating
pane/layout, including a maximised review. The breadcrumb now identifies the
source and the footer exposes Escape. A focused unit preserves two shared
document views' identities/cursor/selection and rejects a four-author-pane
allocation; a production correction/undo/save/reopen PTY verifies Escape
closes the review. Word-style controls, automatic source-following,
shared-author-pane production interaction and human acceptance remain open.

### Scrivener comparison follow-up (#88–#93)

The [#83 amendment](https://github.com/rdearman/WritersIDE/issues/83) and
the individual issues are authoritative v1.0 additions. This source-backed
initial audit does not certify every existing route or human acceptance.
The [menu target](../menu-design-v1.0.md) and
[non-menu inventory](../non-menu-keybindings-v1.0.proposed.md) record
unassigned operations; no proposed keymap is activated. Each row remains open.

The later [keyboard scope amendment](https://github.com/rdearman/WritersIDE/issues/83#issuecomment-7418867752)
supersedes historical KEY-01/WordStar release obligations: bundled WordStar
compatibility and emulation are not required. Standard and configurable,
loadable user profiles remain required. Further multi-cursor development is
deferred to v1.1; preserve existing working commands as custom-bindable without
defaults, while ordinary selection and find/replace remain mandatory. The
approved contextual Table menu, case prefix, bookmarks, pane controls, outline,
dialogue and reference bindings are recorded in the menu and keymap review
documents; registry/schema/dispatcher gaps and human acceptance remain open.
Uppercase, lowercase and title case now transform the selection or the word
at the caret and advance to the next word, with undo; title case lowercases
the rest of each Unicode word. Document-language-aware casing, semantic editing,
sentence/invert case and the approved Alt+C prefix remain incomplete.

The latest #84/#85 decisions require independent optional object numbering and
caption visibility, profile defaults and per-object overrides, plus semantic
index/cross-reference/numbering generation. #93 requires recognised Scrivener
fields to be converted in place and unsupported placeholders preserved and
reported. Multiple independent indexes (#101) and advanced field expressions
(#100) are deferred to v1.1; a single subject index and basic fields remain
v1.0. None of these clarifications constitutes human acceptance.

| Requirement / source | Status and production access | Existing evidence and automated tests | Human acceptance / remaining work |
|---|---|---|---|
| Continuous multi-document editing [#88](https://github.com/rdearman/WritersIDE/issues/88) | Partially implemented; existing `assembly.edit` opens a separate scene-only draft, not the required shared-buffer continuous view. Individual scenes and content units use document buffers in `apps/terminal/src/pane_registry.rs`. | `open_assembly_draft`, `format_assembly_draft`, `parse_assembly_draft` and `save_assembly_buffer` in `apps/terminal/src/main.rs`; `create_assembly_draft` and `commit_assembly_draft_impl` in `crates/story-storage/src/lib.rs` persist a marker-delimited snapshot with hashes and resumable journaled scene writes. Project-persistence tests cover ordinary editor input, undo, save and the independently dirty buffer guard. | No human acceptance. Implement chapter/section/book and multi-selected-item projection over originals; preserve IDs, revisions, metadata, independent pane state, cross-boundary selection/search/proofing, transactional undo, explicit saves, conflict detection and restart recovery. Collections are deferred to #90. Do not equate the separate assembly snapshot with #88. |
| Structural operations [#89](https://github.com/rdearman/WritersIDE/issues/89) | Partially implemented; Outline commands and `move_outline_horizontal` exist, but generic split/merge/group/ungroup and the complete productivity set are not established. | `apps/terminal/src/main.rs` outline handlers and `outline_chapters_collapse_expand_and_restore_without_changing_scene_order` test; existing structural services in `story-app`/`story-storage`. | No human acceptance. Audit and implement each operation with reference remapping, metadata conflict handling, ordering, inclusion, undo/recovery and actual keyboard routes. |
| Manual/dynamic collections [#90](https://github.com/rdearman/WritersIDE/issues/90) | Explicitly deferred to v1.1 by author; not a Beta 1 gate. Saved searches and Outline filters remain v1.0. | `save_scene_query` and query expression persistence in `story-storage`; existing saved-query tests do not establish collections. | No v1.0 collections work or acceptance obligation; continuous chapter/section/book and selected-item editing remain required under #88. |
| Document reference associations [#91](https://github.com/rdearman/WritersIDE/issues/91) | Partially implemented; project templates, Story Bible profile templates and typed entity links do not establish full document-reference workflows. | `project_template_from_current`, `save_story_bible_template`, `create_story_link`, `outgoing_links` and `backlinks` in `story-app`. | No human acceptance. Implement safe manuscript/research/external reference associations and non-destructive removal. Individual document templates and entity/title autocomplete are deferred to #98 v1.1. |
| Semantic formatting and editor productivity [#92](https://github.com/rdearman/WritersIDE/issues/92) | Partially implemented; text find/replace and semantic-format editing exist, but semantic-property search/replacement and format-only clipboard are not established. | Terminal `execute_ex_substitution`, semantic format commands and `semantic_format_commands_edit_selected_prose_and_remain_undoable_in_rendered_view`; `story-document` projections preserve authored line breaks. | No human acceptance. Implement preview/scope/undo for semantic formatting, format clipboard and explicit non-breaking space/soft line-break workflows. Typewriter scrolling is deferred to #99 v1.1. |
| Publication fields and printing [#93](https://github.com/rdearman/WritersIDE/issues/93) | Partially implemented; compile resolves a small set of Scrivener placeholders, not the full semantic fields, conditional content and replacement-rule requirements. | `resolve_variables_in_source` in `crates/story-document/src/lib.rs` resolves project title, author and sequence and emits VAR001/VAR002 for unsupported or missing values; tests cover source preservation and diagnostics. | No human acceptance. Implement supported field types and import fidelity, profile-specific conditions/rules, deterministic resolution and current-document/selection printable output. Validate private source fidelity and actual rendered output without publishing source data. |
| Narrative and non-fiction analysis [#102](https://github.com/rdearman/WritersIDE/issues/102) | Partially implemented: the navigable Analysis browser includes deterministic English readability formulas, Swedish LIX, manuscript language grouping, per-Scene/prose-document and per-Chapter/effective-language readability with exact source drill-down, explicit unsupported/short-sample handling, fiction coverage, chronology, budgets, required metadata completeness, text-based parallel story-event lanes, standard Scene Purpose distribution and SVG export, author-entered internal/external character conflict profile coverage with scene drill-down, semantic image alt-text completeness diagnostics, and a semantic Markdown heading-hierarchy inventory with source-document drill-down. | Focused formula, document/chapter-scope and source identity, metadata-completeness, event-lane, Scene Purpose calculation/SVG, conflict-profile, image-alt and heading-hierarchy tests plus production Analysis PTY journeys; other tests cover report calculations and drill-down subsets. | No human acceptance. English syllable estimates are heuristic; additional language algorithms, selection-level comparison, reading-level targets, saved configurable report definitions, graphical character timelines, explicit off-camera event roles, typed conflict classification, remaining fiction/non-fiction reports, figure captions/asset metadata/equations/cross-references, broader SVG chart coverage where suitable, full T4 and human acceptance remain outstanding. |
| Extensible metadata [#68](https://github.com/rdearman/WritersIDE/issues/68) | Partially implemented: scene custom fields and recoverable deletion are accessible in Outline; broad many-to-many applicability, relationship metadata and schema workflows remain incomplete. | Scene custom-field storage and Outline metadata handlers in `story-storage` and `apps/terminal/src/main.rs`; field deletion, restore, default and metadata PTY regressions cover the scene subset. | No human acceptance. Add approved types and applicable entities, schemas, inheritance/provenance, safe migration and analysis dimensions; preserve optional defaults and progressively disclose advanced settings. Tools F/H entries are not yet implemented. |

Assembly draft safety increment: direct assembly-buffer save now rejects a
separately dirty constituent scene before replacing the draft or refreshing
loaded scenes; the legacy save path shares the guard and refreshes clean
loaded scene buffers. On a subsequently saved conflicting scene, optimistic
hash checks retain the draft instead of overwriting the scene. The
`project_persistence_tests` exercise both save routes, preservation and the
conflict; this is not a shared-buffer implementation or an atomic multi-file
transaction. Existing project save can save individual buffers before an
assembly conflict is reported.

Publication safety increment: the guided Compile / Export path flushes all
dirty manuscript buffers to project working state and refuses to compile if
they or another project buffer remain unresolved. It preserves the destination
dialogue on save, rendering or publication failure; it does not mark the
project explicitly saved. Unit tests cover hidden dirty documents, a conflicting
scene and a protected destination; the existing DOCX menu PTY still passes.
Named publication profile forms, clear result navigation and full #93 remain
open.

The existing Compile Configuration menu and command search now open a
keyboard chooser instead of an opaque argument prompt. Authors can create a
configuration under a built-in preset's name and run an existing
configuration; an existing name is never replaced. Running from the chooser
first checks manuscript working buffers. A production PTY covers creation and
Markdown output. Custom naming, editing, duplication, deletion, structured
profile settings and the complete approved Publication Profiles workflow
remain open; the chooser is an incremental repair, not #83 acceptance.

[#94](https://github.com/rdearman/WritersIDE/issues/94),
[#95](https://github.com/rdearman/WritersIDE/issues/95) and
[#96](https://github.com/rdearman/WritersIDE/issues/96) are deferred to v1.1;
[#97](https://github.com/rdearman/WritersIDE/issues/97) to a future graphical
frontend. The author's 28 December 2026 scope decision adds **B67 — Stable
external plugin architecture** as a mandatory Version 1.0 requirement and
supersedes the earlier post-v1.0 classification of [#82](https://github.com/rdearman/WritersIDE/issues/82)
and the V2.0 host deferral in [#123](https://github.com/rdearman/WritersIDE/issues/123).
Optional AI from [#127](https://github.com/rdearman/WritersIDE/issues/127) must
use the B67 host rather than a competing integration mechanism. The current
implementation and ordered outstanding B67 work are recorded in
`docs/BETA1_COMPLETION_REGISTER.md`; human acceptance remains open.
