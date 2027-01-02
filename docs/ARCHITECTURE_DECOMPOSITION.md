# WIDE architecture decomposition

## Purpose and current status

This document records the pre-decomposition architecture and the measured
starting point for the terminal application. It is an engineering record, not
a scope change. Existing commands, persisted data, plugin contracts and
acceptance gates remain authoritative.

At the start of this work, `apps/terminal/src/main.rs` was 141,620 lines and
5,795,807 bytes. It contained one 50,813-line root test module (805 tests),
additional inline test-only helpers, a 521-function application implementation,
and the terminal entry point. The first decomposition checkpoint has moved the
root tests into subsystem-oriented files and extracted several cohesive
production seams. Most stateful workflows still live in the root module; this
is an incremental architecture change, not completion.

## Crate responsibilities

The workspace dependency graph is acyclic at the crate level. The principal
direction is from domain/storage/provider crates towards `story-app`, then to
the CLI, terminal and optional web frontends. The terminal currently depends
directly on several lower-level crates as well as `story-app`, so the facade
does not yet form a strict boundary.

| Crate | Current responsibility | Important coupling or boundary |
| --- | --- | --- |
| `story-core` | Shared IDs, domain records, value types and domain operations. | Foundation for most other crates. Some broad domain operations remain in this single crate. |
| `story-storage` | SQLite schema/migrations, queries, snapshots, recovery and project persistence. | Depends on `story-core` and `story-reading`; its `lib.rs` is also unusually large (34,623 lines). |
| `story-reading` | Read and extract supported research/reference documents. | Depends on core identity/types only where needed; consumed by storage and app workflows. |
| `story-document` | Source-preserving semantic manuscript representation, edits, continuous editing, compilation IR and the extracted spelling provider/dictionary service. | Owns manuscript semantics; compilation integration still includes external-process concerns. Spelling review interaction remains in the terminal. |
| `story-analysis` | Narrative projections, proofreading providers and reports. | Read-only analysis over core; report builder is already a submodule. |
| `story-pipeline` | Dependency-aware processing of saved manuscript snapshots. | Composes analysis, document and core models. |
| `story-import` | Scrivener, Ranperen and supported-document inspection/staging. | Import parsing is separated from application acceptance and persistence. |
| `story-ollama` | Optional local Ollama HTTP client. | Provider boundary; should remain isolated from terminal UI. |
| `story-git` | Local project Git snapshots/history. | Receives a project path and snapshot barrier from callers; no app dependency. |
| `story-series` | Cross-project series store and membership. | Depends on core and storage. |
| `story-plugin-host` | Versioned external-plugin IPC, permissions, bounded execution and proposal validation. | It does not mutate the WIDE database; app services apply accepted proposals. |
| `story-web` | Optional loopback planning/review frontend. | Uses app/core/document/storage/provider crates; no reverse dependency from those crates. |
| `story-app` | Application use cases, project/session operations and orchestration. | Depends on most domain services. It is the intended shared application boundary, but it is itself about 20,030 lines. |
| `apps/cli` | CLI commands, import/export and application workflows. | Uses app plus several lower-level crates directly. |
| `apps/terminal` | Ratatui/crossterm frontend, menu/command dispatch, pane orchestration, editor/workspace interactions and rendering. | Main monolith is the primary decomposition target; it reaches through the app facade into many lower layers. |

There are no declared crate-level dependency cycles. This does not rule out
logical cycles in callbacks or shared state inside a crate. Verify the crate
graph after structural changes with `cargo tree` and manifest inspection.

## Terminal application: current subsystem map

The following is a responsibility map of the existing implementation, not a
claim that each responsibility is already an independent component.

| Subsystem | Current location | Current concern |
| --- | --- | --- |
| Composition and startup | `main.rs` near `main`, `run_application`, startup/session helpers | Startup, terminal setup/restore, project selection and session lifecycle are mixed with workflow dispatch. |
| Application/session state | `AppState` near line 842 and its large `impl` beginning near line 13,328 | One state object holds project facade, editor buffers, pane state, menu/input state, dialogs, workflow state, plugin state and analytics selections. Many unrelated handlers mutate it directly. |
| Commands and dispatch | `command_registry.rs` command metadata and lookup; `main.rs` menu tables, palette, contextual availability and dispatch paths | Registry metadata is now in a dedicated module, but it still depends on root command/domain types and root-owned menu/dispatch state. Menu lists and command behavior can still drift. |
| Menus and key bindings | `command_registry.rs` owns command metadata and curated menu taxonomy; `key_sequence.rs` owns chord parsing; `keymap.rs` owns scoped keymap data/validation/persistence; `menu_render.rs` owns menu-strip cell rendering and geometry; `main.rs` owns interaction and dispatch; `keymap_proposal.rs` is a test-only policy audit | Registry, parsing, configuration and a pure renderer are separated. Dropdown/menu-availability behavior and live event dispatch still depend on root application state. |
| Buffers and panes | `pane_registry.rs`, `pane_layout.rs`, plus buffer-aware handlers and renderers in `main.rs` | Identity/layout data is extracted, but buffer lifecycle, selection, focus and activity transitions still cross the root `AppState`. |
| Outline and hierarchy | outline command/selection/movement helpers, `outline_cache.rs`, and broad `AppState` methods | Persistence rules are in domain services, while several structural workflows and UI state transformations remain in the terminal. |
| Characters and narrative entities | workspace handlers, inspectors, association and relationship workflows in `main.rs`; domain records/services below | Presentation and interaction logic are mixed with service invocation and proposal application. |
| Research, Story Bible and references | workspace and file/reference workflows in `main.rs`; reading/storage services | Temporary activity lifecycle and originating-pane restoration are frontend-owned. |
| Timeline and chronology | timeline workspace/rows and navigation in `main.rs`; chronology types/analysis below | Query/projection logic should be separated from drawing and key handling. |
| Analytics and reports | analysis services in `story-analysis`/`story-pipeline`; terminal report selection, drilldown and rendering in `main.rs` | The UI still owns report orchestration and much result navigation state. |
| Proofreading | providers/projections in `story-analysis`; review activities and highlights in `main.rs`/`pane_registry.rs` | Diagnostic identity/revision handling crosses activity, buffer and renderer state. |
| Publication and compilation | semantic IR in `story-document`, services in app/CLI; menus, compile setup, dialogs and preview in `main.rs` | Configuration and UI dispatch still reach into several lower layers. |
| External processes and plugins | `external_process.rs` system viewer and print submission; reusable plugin IPC in `story-plugin-host`; terminal prepare/preview/apply workflows in `main.rs`; process calls in document and Git crates | The extracted process seam is narrow and has no `AppState`; process lifecycle in other crates and user-facing proposal review are still separated inconsistently. |
| Dialogues | numerous typed state records plus central input dispatch in `main.rs` | Data structures exist, but rendering, validation and state transitions share the main event dispatcher. |
| Rendering | menu, outline, editor, activity, report and status render functions in `main.rs`; a few supporting modules | Rendering frequently reads the entire `AppState`, making independent testing and ownership boundaries difficult. |
| Diagnostics | `diagnostics.rs`, `diagnostic_log.rs`, with event-loop hooks in `main.rs` | Useful extractions exist; diagnostics still depend on terminal lifecycle call sites. |

### Coupling and state findings

- `AppState` is a large mutable aggregate. Handler and renderer functions
  receive it directly, so pane identity, active editor facade, workspace,
  dialogue and application services can be coupled by mutation order.
- The source imports `Arc`, `Mutex`, channels, thread and process types at the
  root. Some worker operations are isolated, but task ownership and result
  routing are still wired in the terminal module.
- The code uses module-level immutable registries and lookup tables. The audit
  has not found a single mutable global application state object; the dominant
  risk is shared mutation through `&mut AppState` and multiple aliases/facades
  for the same document.
- The terminal directly depends on `story-core`, `story-storage`,
  `story-analysis`, `story-pipeline`, `story-series`, `story-import`,
  `story-document`, `story-plugin-host`, `story-reading` and `story-ollama`,
  alongside `story-app`. That permits UI code to bypass application use cases.
- The root test module can exercise private state directly. This is valuable
  regression coverage but makes test ownership and independent subsystem tests
  difficult. Extraction must preserve the same production paths and assertions.

## Baseline measurements and evidence

Measurements are environment-sensitive. The test gate observed below was
interrupted and is not a qualification result.

| Measurement | Baseline | Evidence / qualification |
| --- | ---: | --- |
| Terminal `main.rs` | 141,620 lines / 5,795,807 bytes before; 75,171 lines / 3,132,245 bytes at the latest checkpoint | `wc -lc apps/terminal/src/main.rs`. The reduction includes moved tests and extracted production responsibilities; it does not mean those responsibilities disappeared. |
| Embedded root tests | 50,813 lines / 805 tests before; 10 subsystem modules under `apps/terminal/src/tests/` at the checkpoint | Test IDs and assertion-macro counts were compared with `HEAD`; separate inline and PTY tests remain. |
| Terminal PTY source | 20,259 lines / 778,340 bytes | Includes roughly 302 `#[test]` cases in `pty_smoke.rs`; test source is also a large module. |
| Other largest crate files | storage 34,623 lines; app 20,030; document 8,364; import 6,578; plugin host 4,941 | Source inventory via `wc` and file-size listing. These need their own justified plans, not automatic splitting. |
| rustfmt failure peak | about 42,179,484 KiB process RSS (~40.2 GiB) | Kernel OOM evidence from 2026-12-31. A separate observation was about 41.7 GiB. The failing `rustfmt --check` path was diff construction (`rustfmt_diff::make_diff`) on the large, unformatted source. |
| rustfmt write-mode follow-up | about 170 MiB RSS | Controlled invocation completed; after formatting, `cargo fmt --all -- --check` completed in about 4.09 s with peak RSS about 184 MiB. This indicates the pathological check-diff path was a major contributor; source size alone is not proven to cause all OOM cases. |
| Full regression | no complete result for the current tree | The prior 39-workflow production gate was interrupted at workflow 14. The preserved partial log is `/tmp/wide-critical-39-audit.log`; it is not a pass. |
| Targeted unit verification | Full terminal binary unit command executed serially at the first test-extraction checkpoint: 908 total, 887 passed, 17 failed, 4 ignored; 928.49 s | `/tmp/wide-terminal-unit-extraction.log`. The failing tests are not yet proven pre-existing because a clean pre-extraction run was not captured. Three isolated key-sequence tests were added and passed afterwards. |
| Focused verification | 33 proofreading tests passed; story-document spelling tests 3/3 passed; key-sequence tests 3/3 passed; seven existing keybinding/configuration workflows passed after `keymap.rs` extraction; command taxonomy test 1/1 passed; menu renderer tests 2/2 passed; pane, buffer-recovery and editor-search representative tests each passed 1/1 after test repartition; selected real-PTY startup/menu/resize/exit test 1/1 passed; command registry lookup 1/1 passed; print failure workflow 1/1 passed | Exact commands and full outputs are retained in task logs. These are focused results, not complete qualification. |
| Formatter after extraction | Latest `cargo fmt --all -- --check`: 3.96 s / 174,848 KiB peak RSS; rustfmt write-mode on touched terminal files: 1.20 s / 170,120 KiB | Measured with `/usr/bin/time -v`; check completed successfully on this worktree. Both are far below the prior OOM observation. |
| Compilation | terminal crate `cargo check --locked --offline -p writers-ide-terminal` passed after the process and registry extractions; observed incremental check was about 10.55 s | Environment-local incremental result, not a clean build baseline. Test binary builds took about 51–103 s in observed focused runs. |
| Full regression | no complete result for the current tree | The prior 39-workflow production gate was interrupted at workflow 14. `/tmp/wide-critical-39-audit.log` is preserved and is not a pass. |

At inspection, the host reported 46 GiB RAM, 8 GiB swap (4.5 GiB occupied),
about 36 GiB available RAM and 92% usage on the development filesystem. These
are a point-in-time resource readings, not build peak measurements. The
interrupted PTY gate log was still open at a long workflow; its detached tool
session could not be reattached, and the sandbox process listing did not expose
the outer test process. Treat that run as incomplete and preserve its log.

## Decomposition sequence

1. Move the large root test module out of `main.rs` without changing test
   bodies or IDs, then split it into domain-oriented child modules while
   retaining shared fixtures/helpers in a narrow test-support module.
2. Extract stable, independently testable terminal seams that currently need
   no `AppState` access (process supervision, command metadata, pure
   projections) before moving stateful workflows.
3. Extract cohesive stateful subsystems behind explicit request/result APIs;
   reduce direct lower-level crate access in the terminal in favor of
   `story-app` use cases where those use cases already exist.
4. Break up `AppState` by ownership and activity lifecycle, keeping pane and
   buffer identity explicit. Do not create a second global bag of state.
5. Extract dispatch, menus, workspace interactions, rendering and diagnostics
   in dependency order. Make the terminal entry point a composition root only
   after the extracted boundaries are proven.
6. Compare per-crate compilation, focused tests, formatter peak RSS and
   production PTY behavior at coherent checkpoints; run full integration
   qualification only after decomposition reaches a stable candidate.

Each step must preserve command IDs, bindings, menu routes, project data and
all existing assertions. `include!` is not an extraction strategy.

### AppState ownership audit and boundaries

The live `AppState` field inventory is maintained in
[`APP_STATE_ACCESS_INVENTORY.csv`](APP_STATE_ACCESS_INVENTORY.csv). It is a
static call-site inventory, not a claim that the suggested owner or mutation
classification has been proven: each candidate is reviewed against receiver
types, lifecycle, persistence and cross-subsystem consumers before extraction.
The present inventory still reports the application façade and several
unassigned fields as highly shared. Those rows are active decomposition work,
not accepted architecture.

For each state extraction, the owner is responsible for its invariants and
lifecycle. Cross-subsystem callers should use typed operations or read-only
projections; they should not independently update owner bookkeeping. Existing
owner slices include project transitions, writing activity, pane-navigation
chords and registered panes. The next slices must address layout/session
ownership and then the remaining dialogue, editor/buffer, plugin and activity
state clusters. Tests should construct the relevant owner or use-case state,
not the entire terminal application, unless they are intentionally verifying
the integrated author workflow.

The registered pane collection now owns stable identity changes. Live pane
identity reads use `PaneState::id()`; `PaneStates::reassign_identity()` checks
registration/collision and updates focus, preferred-peer, maximized-scroll
and ID allocation bookkeeping as one operation. Direct identity mutation is
rejected by `tools/check_terminal_architecture.py`. The `PaneState` identity
field remains crate-visible for existing lifecycle constructors while those
construction paths are progressively moved behind owner APIs; this is an
explicit remaining boundary gap, not full encapsulation. Session snapshot ID
normalization applies only to the persisted DTO before restoration.

The current AppState inventory still shows `pane_states` accessed from 1,047
syntax-classified call sites across terminal modules, including tests. That
number is a coupling signal, not a count of mutations: review the CSV's
receiver-uncertainty note before treating any row as an ownership fact. The
current incremental correction replaces live-pane identity reads with the
typed `id()` accessor at production call sites and moves identity changes to
the registry operation. Regression tests verify collision and missing-ID
rejection, focus/preferred-peer updates, maximized-scroll key migration,
allocation advancement, session restoration and temporary-pane routing.

Focused verification for this checkpoint: `cargo check --locked --offline
-p writers-ide-terminal`; the two `registered_identity_reassignment` tests;
`legacy_reference_views_promote_to_layout_by_stable_pane_identity`;
`pane_identity_allocation_never_reuses_closed_pane_ids`;
`temporary_pane_cleanup_prefers_registered_peer_identity_without_layout`;
`failed_pending_project_open_keeps_the_current_project_after_save_or_discard`;
and `python3 tools/check_terminal_architecture.py`. All passed. This was not a
full terminal suite or T4 result. The check now rejects new direct live pane
identity assignments outside `pane_registry.rs`; persisted session DTO
normalization remains explicitly separate.

The same ownership review applies to `story-app`, `story-storage` and every
large subsystem: inventory readers/writers and persistence obligations before
moving fields, keep state in its real owner, avoid duplicate façade state, and
add a ratchet for any boundary whose accidental bypass could break identity,
data integrity or lifecycle invariants.

The next AppState slice moved horizontal/vertical split preferences into
`PaneLayoutRatios`. The owner clamps restored values, selects a ratio by typed
layout orientation, and applies bounded adjustments. The event path, pane and
workspace renderers, pointer layout, and session persistence use those
operations; the SessionSnapshot's two serialized fields remain for on-disk
compatibility. This removes two independently writable values from AppState
without duplicating persisted state. Focused tests cover bounds, orientation,
keyboard resize and session restoration. The architecture ratchet rejects raw
split-ratio fields returning to AppState.

The project transition owner now also holds the pending replacement-browser
choice. This value belongs to the save/discard/cancel/continue lifecycle and
is consumed or cleared by the transition owner. The application handler and
project-lifecycle workflow no longer maintain a parallel pending-choice field
on AppState. The guard prevents that field from returning to the root.

The asynchronous project-close inspection is now owned by
`ProjectTransitionState` as well. Its receiver, cancellation flag and start
time are encapsulated; polling returns a typed pending/cancelled/finished/
disconnected result to the workflow. The UI workflow decides what the author
sees, while the owner controls task lifetime and prevents stale check state
from being managed through unrelated AppState fields.

The follow-up close-start-screen task also moved into the transition owner.
Its receiver, cancellation token, start time and discarded-project staging
path now leave AppState together. Polling returns typed ready, failed,
disconnected or pending outcomes; cancellation signals and removes the task
through the owner. Existing UI copy, cancellation behavior, project cleanup
and reopen/close workflow remain in their application workflow layer.

Focused verification for these transition-state slices: `cargo check
--locked --offline -p writers-ide-terminal`; owner tests for project-close
check cancellation/completion, close-start cancellation, and distinct
creation-failure/disconnect outcomes; plus the production-path tests
`replacement_discard_resolves_scratch_before_opening_the_project_picker`,
`replacement_discard_conflict_keeps_the_current_project_and_external_version`,
`quit_reports_failure_to_inspect_project_files`,
`project_close_start_screen_preparation_can_be_cancelled_without_switching_projects`,
and `close_project_safely_returns_to_start_and_preserves_the_closed_project`.
All passed. No full terminal regression or T4 suite was run.

Focused verification for the close-check ownership slice: terminal
`cargo check`; `project_close_check_keeps_cancellation_and_completion_with_its_owner`;
`replacement_discard_resolves_scratch_before_opening_the_project_picker`;
`replacement_discard_conflict_keeps_the_current_project_and_external_version`;
`quit_reports_failure_to_inspect_project_files`; and
`close_project_safely_returns_to_start_and_preserves_the_closed_project`. All
passed. No complete terminal suite or T4 run was started.

Verification for the ratio slice: `cargo check --locked --offline
-p writers-ide-terminal`; `split_ratios_clamp_restore_and_adjust_by_orientation`;
`editor_slash_is_text_and_menu_invocation_preserves_edit_state` (covers the
keyboard resize and session path); `narrowed_outline_and_split_layout_restore_after_restart`;
and the architecture guard all passed. These focused checks are not full-suite
qualification.

## First decomposition checkpoint

The first checkpoint made the following behavior-preserving moves:

- The former root `tests` module is now declared through `tests/mod.rs` and
  divided into analytics, commands/interactions, manuscript editing, narrative
  entities, outline, panes/buffers, plugins, project lifecycle, proofreading,
  and publication/import modules. Shared fixtures remain in `tests/mod.rs`.
  The original test identifiers were matched against the previous committed
  source. The `assert!`, `assert_eq!`, `assert_ne!`, and `panic!` macro counts
  were unchanged by the test move. One moved `include_str!` path now resolves
  from `CARGO_MANIFEST_DIR` so it is independent of the child module depth.
  The extracted module root was also cleaned of duplicated platform `cfg`
  attributes accidentally left around its child module declaration; those
  declarations match the original root test module's unconditional scope.
- Local spelling provider calls, suggestions, and project dictionary file
  operations moved to `crates/story-document/src/spelling.rs`. The terminal
  retains review activity lifecycle, navigation and source highlighting. The
  moved code has provider failure, allowed-vocabulary and suggestion-limit
  tests.
- System printer submission and opening a document through the OS viewer moved
  to `apps/terminal/src/external_process.rs`. It is a narrow function boundary;
  external-process policy in other crates was not changed in this extraction.
- Command action/spec metadata and registry lookup moved to
  `apps/terminal/src/command_registry.rs`. Menus, dispatch, command availability
  and contextual behavior remain in `main.rs`. The registry is not yet an
  independent crate and still uses root-owned command types, so further
  boundary work is required.
- Stateless key-sequence parsing, normalization, comparison, formatting and
  reserved-shortcut rules moved to `apps/terminal/src/key_sequence.rs`. Three
  local tests exercise sequential chords, the terminal Ctrl+Backslash alias,
  comma-as-a-key syntax, normalization and reserved shortcuts. The application
  keybinding manager and dispatch paths remain in the root and were checked by
  seven existing focused tests.
- The command-ID-to-menu taxonomy moved from the root into
  `command_registry.rs`, beside the registry it classifies. Its direct unit
  test verifies representative Outline, Format, Publish, Help and Tools routes.
  The 16 menu labels, stable menu command IDs, default menu shortcuts, curated
  command-ID lists and static menu indices also moved into the registry module.
  Menu rendering, active menu state and context-dependent availability remain
  in `main.rs`.
- User/project keyboard configuration now lives in `apps/terminal/src/keymap.rs`:
  schema types, workspace and command binding loads, reserved/conflicting
  binding validation, context sequence merging, atomic save/read and profile
  precedence. The module has no terminal rendering or `AppState` methods and
  composes with `command_registry` and `key_sequence`. The editor's keybinding
  manager UI and event routing remain in `main.rs`.
- The persistent menu strip's formatting and narrow-terminal fallback moved to
  `apps/terminal/src/menu_render.rs`. The root now builds a small menu-bar
  presentation model from the active project, visible categories and effective
  shortcuts, then calls the renderer. Two renderer tests cover highlighted
  mnemonics/active state and narrow-terminal fallback. One existing production
  PTY test that opens a menu, resizes and exits passed after this extraction.
- Linguistic metrics and report projections now live in
  `crates/story-analysis/src/linguistic.rs`. This moves Unicode lexical
  diversity, English/Swedish/Spanish readability measures and their report-row
  projection out of terminal `main.rs`; the terminal retains activity routing,
  document collection and drill-down navigation. The reference-example test
  `lexical_diversity_mattr_and_mtld_match_published_reference_examples` moved
  with its assertions into the analysis crate. The module can now be tested
  without compiling or initializing terminal UI state.
- The 172-test pane/buffer block was repartitioned without changing any test
  body into `pane_identity.rs` (90 tests, 6,427 lines),
  `document_buffers.rs` (41 tests, 2,380 lines), and `editor_in_panes.rs` (41
  tests, 1,948 lines). Comparison against the pushed source confirms all 172
  identifiers remain unique and each body is byte-identical apart from
  trailing whitespace. One representative test in each new module passed.

After the outline projection extraction, the terminal root was 76,055 lines. The tests remain
part of the same crate, as intended; extraction improves ownership and review
boundaries but does not by itself reduce total code or prove independent test
execution. The module-sized source still has shared fixtures/private-state
access, and the command registry's dependency on root types is an explicit
remaining coupling.

The serial terminal unit run completed all 908 cases, with 887 passing, 17
failing and 4 ignored in 928.49 seconds. No test was removed or weakened. The
failures are preserved in `/tmp/wide-terminal-unit-extraction.log`; because a
complete pre-move baseline was not captured, they are not asserted to be
pre-existing. The 39-workflow production gate stopped before completion and remains
unqualified. Focused pass results are recorded below. No UAT package was built
during this architecture checkpoint.

The next extraction should continue with a cohesive boundary where state can be
owned without borrowing the whole `AppState`, likely a pure editor/rendering or
diagnostic projection. The linguistic report projection is now independently
owned by `story-analysis`; do not move terminal activity routing or drill-down
state into that domain crate. Stateful work should follow only after a request/result
boundary can replace direct mutation; creating another `Application`-sized
module is not an acceptable outcome.

### Preserved terminal unit failures

The first completed terminal binary run reported these 17 failures; they were
not removed or changed by extraction. Later focused menu execution reproduced
the same three menu-related failures, confirming they predate the menu taxonomy
move and remain unresolved against current source:

1. `keymap_proposal::proposal_and_reference_are_valid`
2. `tests::interaction_and_commands::guided_tutorial_requires_real_actions_and_resumes_at_the_current_lesson_context`
3. `tests::interaction_and_commands::main_menu_uses_compact_writer_familiar_menu_roots_and_blank_dashboard_has_actions`
4. `tests::interaction_and_commands::persistent_menu_bar_adapts_to_available_width_and_effective_menu_keymap`
5. `tests::interaction_and_commands::scene_menu_is_contextual_and_exposes_reversible_scene_actions`
6. `tests::manuscript_editing::find_replace_case_toggle_is_visible_and_changes_search_options`
7. `tests::manuscript_editing::kill_ring_persists_and_yank_pop_is_undoable`
8. `tests::manuscript_editing::multi_cursors_move_and_delete_graphemes_across_lines_together`
9. `tests::manuscript_editing::text_expansion_is_configurable_undoable_contextual_and_not_applied_to_paste`
10. `tests::outline::insert_new_chapter_from_outline_renders_and_selects_empty_sibling`
11. `tests::outline::tab_preserves_view_context_and_scene_cards_remain_an_outline_presentation`
12. `tests::pane_identity::narrow_editor_bootstrap_uses_common_layout_and_restores_panes_on_resize`
13. `tests::project_lifecycle::selected_passage_readability_is_a_labeled_snapshot_and_groups_in_linguistics`
14. `tests::project_lifecycle::session_checkpoint_does_not_replace_damaged_or_foreign_session`
15. `tests::publication_import::ambiguous_cross_reference_target_phrase_creates_no_link_or_anchor`
16. `tests::publication_import::compile_format_command_uses_book_default_and_can_create_docx`
17. `tests::publication_import::publication_profile_replacement_dialog_adds_toggles_compiles_and_removes_rule`

The three observed menu failure conditions, reproduced before the taxonomy move
and again after it, are: curated File menu expected-list
drift because `file.print` is present; narrow persistent menu rendering omits
the Plugins root; and a scene menu workflow renders Outline actions while the
active menu is Characters. These need separate root-cause work and should not
be folded into a behavior-preserving taxonomy extraction.


### Analytics report output extraction

Chart-data parsing, SVG generation and CSV/TSV/text/Markdown/HTML output
formatting moved to `apps/terminal/src/analytics_output.rs`. The module owns
serialization and output-file creation; report scope, selection, activity
lifecycle and drill-down remain in the terminal. Existing tests still assert
chart denominators, escaping, overlaps, budget totals and unsaved-buffer
counts. Eight focused chart/export tests passed, and the production PTY
Scene Purpose report plus SVG export workflow passed (23.78 s).

The resulting terminal root is 75,171 lines / 3,132,245 bytes. No full T4 suite
or UAT package was run.

### Outliner and scene-card projection extraction

Outliner and scene-card row construction, presentation sorting, configurable
column projection and selection indexing moved to
`apps/terminal/src/outline_projection.rs` (1,557 lines). The module is a
read/query boundary over the existing `AppState` and `WriterApp` data; it does
not mutate hierarchy or replace `outline_cache`. Only callers and regression
tests that need projection functions import them from the module. Four focused
unit tests passed for saved columns/sorts, hierarchy indentation, card ordering
and inactive-pane rendering. The production PTY chapter-insertion/reopen
workflow passed (29.46 s). The current terminal root is 76,055 lines / 3,168,065 bytes. No UAT package or full T4 suite was run.

### Subsequent editor and session lifecycle extractions

The terminal editor operations were moved out of `main.rs` into
`apps/terminal/src/editor_ops/`, with separate modules for clipboard/insertion,
formatting, undo/redo history, navigation/selection, tables and pictures, and
text edits. The largest child (`navigation.rs`) is 1,288 lines; no second
monolithic application state was introduced. Each child implements operations
on the existing `AppState`, so document and pane identity remain canonical.
The use of `pub(crate)` is limited to this terminal crate; no public WIDE API
was added. Focused formatting, insertion, clipboard, continuous-edit and
structural-object tests passed.

Session checkpoint and restoration orchestration was moved to
`apps/terminal/src/session_lifecycle.rs`; the integrity, parsing and atomic
checkpoint primitives remain in `session_recovery.rs`. Four focused lifecycle
tests and the production typing/autosave/reopen PTY workflow passed after the
move. Session lifecycle is a coherent large module at 1,905 lines because the
snapshot mapping and restore-state reconciliation remain one operation; future
splits should follow those data-ownership boundaries rather than merely split
at arbitrary line counts.

At the latest checkpoint, `main.rs` is 77,590 lines / 3,224,150 bytes. A
focused editor test binary compiled in 41.09 s. The most recent format check
was 4.05 s / 171,336 KiB peak RSS. Neither is a clean-build measurement. No
full T4 suite or UAT package was run for this decomposition work.

### Subsequent linguistic analysis extraction

At the linguistic checkpoint, `main.rs` was 84,153 lines / 3,508,960 bytes and
`story-analysis/src/linguistic.rs` was 577 lines. The extraction moved the pure
measures and report-row projection into a domain crate without terminal
dependencies. The same author-visible report strings remain covered by terminal
tests. Subsequent editor and session extractions reduced the root to 77,590 lines /
3,224,150 bytes; the outline projection extraction reduced it to 76,055 lines /
3,168,065 bytes; the analytics output extraction reduced it to 75,171 lines /
3,132,245 bytes.

The 39-workflow production gate stopped before completion and remains
unqualified. The linguistic extraction then passed the full `story-analysis`
unit target (38 passed, 1 ignored) with loopback permission for the two local
LanguageTool mock-server tests. Five focused terminal linguistic/report tests
passed, and the production PTY workflow
`production_pty_analysis_compares_document_readability_and_drills_down` passed
(25.90 s). The broader terminal `readability` filter also surfaced
`selected_passage_readability_is_a_labeled_snapshot_and_groups_in_linguistics`,
which fails at the same assertion in the preserved earlier full run; this is a
known unrelated failure, not evidence against the pure-metric move. The latest
formatter check completed in 3.96 s with 174,848 KiB peak RSS. No UAT package
was built during this architecture checkpoint.

### Character workspace and relationship projection extraction

Character profile rows, dossier-detail formatting, associated-scene projection,
relationship matrix rendering and reference-pane text now live in
`apps/terminal/src/character_workspace_projection.rs` (817 lines). The module
has explicit imports for its terminal state and rendering dependencies; it
owns no persistence or mutation. Character creation, dossier edits, relationship
changes and scene associations still flow through the existing application
services. This extraction therefore narrows the rendering/query boundary
without creating a second character model or service.

`main.rs` is now 74,388 lines / 3,104,781 bytes, down from the 141,620-line /
5,795,807-byte captured baseline (47.5% fewer lines in the composition root).
The Character projection remains separately compiled as a child module in the
terminal binary, while its tests use the existing production-state fixtures.
Fifteen character-focused binary tests passed, including dossier display,
large-cast and role-group behavior. The production PTY workflow
`production_pty_character_authoring_workflow_is_discoverable_and_persistent`
passed (59.88 s). `cargo check --locked --offline -p writers-ide-terminal` and
`cargo fmt --all -- --check` passed. The PTY test duration includes compilation
of its dedicated test binary; it is not a clean compile-time measurement.

The current boundary still depends on `AppState` and `WriterApp` read APIs for
projection inputs. Further decoupling should introduce explicit immutable
projection data only when it reduces actual state coupling; this extraction did
not alter entity services or persistence. No full T4 suite or UAT package was
run.

Character pane presentation is now part of the same focused projection module:
profile/cast rendering, associated-scene rendering and wrapped-field scroll
positioning moved alongside the existing dossier and relationship projections.
The module uses explicit imports for its UI collaborators and exports only the
functions needed by the composition root and existing tests. Pane dispatch and
focus remain in the root; the extracted functions only render their supplied
pane state and read-only projections.

The current module is 950 lines and `main.rs` is 74,261 lines / 3,100,847
bytes. Formatting and terminal `cargo check` passed. Fifteen character-focused
unit tests passed, and the production PTY journey
`production_pty_character_authoring_workflow_is_discoverable_and_persistent`
passed again on the post-render-extraction source (60.47 s). No full workspace
regression or UAT package was run.

### Reference Library pane rendering extraction

The Reference Library pane's terminal presentation moved to
`apps/terminal/src/reference_pane.rs` (126 lines). Its source text, per-pane
buffer, annotations and selection are still resolved from the canonical
`AppState` and `WriterApp`; no duplicate buffer or reference model was added.
The composition root retains workspace routing and calls this renderer for the
appropriate pane. The module depends on a small explicit set of pane, rendering
and text-projection helpers.

Formatting and `cargo check --locked --offline -p writers-ide-terminal`
passed. `reading_render_styles_notes_and_ignores_stale_annotations` passed.
The production PTY journey
`production_pty_independent_pane_buffers_external_reference_and_focus_workflow`
passed, confirming the reference pane remained compatible with the full
independent-pane/clipboard/save/quit author path. It took 215.94 seconds in
this environment (including its production PTY interactions); this duration
is recorded to avoid treating the case as a hang or repeating it unnecessarily.
No full T4 suite or UAT package was run.

At this checkpoint `main.rs` is 74,148 lines / 3,096,866 bytes.

### Shared Outline and Scene Metadata inspector extraction

The selected-item detail projection, custom metadata and planned-word summary,
field-count/index rules, and visible inspector rendering now live together in
`apps/terminal/src/outline_inspector.rs` (390 lines). This is one author-facing
inspector shared by Outline and the linked Scene Metadata pane. Its hierarchy
rows come from `outline_projection`; persistence and edits remain in existing
application services and command workflows. The composition root keeps only
imports and pane-routing calls.

Formatting and terminal `cargo check --locked --offline -p
writers-ide-terminal` passed. Focused tests passed for synopsis detail
paragraphs, per-pane inspector state and inactive-outline selected-item panel.
The production PTY workflow
`production_pty_creates_and_edits_section_and_chapter_custom_metadata` passed
(14.46 s), covering author-visible metadata editing through this inspector.
`main.rs` is now 73,784 lines / 3,082,680 bytes. No full T4 suite or UAT
package was run.

### Architecture rules made persistent

The repository AGENTS.md now requires new functionality to live in an
appropriate subsystem, keeps business logic out of the terminal frontend,
requires independent tests where practical, rejects cosmetic file-splitting
and include! disguises, and makes module-size justification and
maintainability part of definition of done. This records the user's permanent
architectural rule for subsequent work. It does not change runtime behavior.

### Registered pane layout and rendering dispatch extraction

Manual layout traversal, inactive-pane rendering and stable-pane-ID dispatch
now reside in `apps/terminal/src/pane_rendering.rs` (547 lines). This module
owns the traversal from pane geometry to the appropriate existing renderer for
Outline, scene cards, Search, Research, Story Bible, Analytics, Timeline,
Revisions, Series, Characters, References and other registered workspaces. It
does not own focus policy, selection mutation, buffers or workspace domain
services. The active pane still goes through its normal interactive render and
input path.

`cargo check --locked --offline -p writers-ide-terminal` and formatting passed.
The focused production-render tests
`inactive_registered_workspaces_render_pane_owned_project_views` and
`inactive_outline_pane_keeps_its_full_list_and_selected_item_panel` passed.
The three-pane production PTY workflow
`production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist`
passed (54.37 s). `main.rs` is now 73,263 lines / 3,065,856 bytes. No full T4
suite or UAT package was run.

### Latest formatter and incremental-check measurement

On the `58283626` checkpoint, `/usr/bin/time -v cargo fmt --all -- --check`
completed successfully in 4.21 s at 169,980 KiB maximum RSS with no swap. The
incremental `/usr/bin/time -v cargo check --locked --offline -p
writers-ide-terminal` completed in 0.56 s at 128,520 KiB maximum RSS. A test
binary compilation after the pane extraction took 36.39 s; its focused test
execution was under one second. These are warm incremental measurements, not
clean build or clean test-compilation measurements. The current root size is
73,263 lines / 3,065,856 bytes versus the captured 141,620-line baseline.
The earlier roughly 42 GiB rustfmt OOM remains associated with rustfmt's
check-mode diff construction on the oversized, unformatted source; the
successful controlled formatting and current peak do not establish that source
splitting alone fixed its cause.

### Interactive manuscript editor workspace renderer extraction

The active manuscript editor branch has been extracted to
`apps/terminal/src/editor_workspace.rs` (438 lines). It now owns the visible
editor-buffer projection, source/rendered text mapping, cursor and selection
rendering, spelling and proofreading highlights, mention spans, challenge
background and editor pane presentation. `draw_workspace` retains overall
workspace routing and delegates the Editor branch. The extraction preserves
the existing pane identity and buffer selection inputs; it does not move edit
commands or persistence into the renderer.

Verification on the current worktree: `cargo fmt --all -- --check` passed;
`CARGO_BUILD_JOBS=1 cargo check --locked --offline -p
writers-ide-terminal` passed; the focused tests
`paragraph_indentation_changes_rendered_columns_and_survives_reopen`,
`rendered_editor_navigation_and_typing_map_to_canonical_markdown_boundaries`
and `editor_wrap_metrics_match_the_rendered_caret_and_word_wrapping` passed;
the production PTY journey
`production_pty_sustained_typing_autosaves_and_reopens_exact_manuscript_text`
passed in 34.08 s. No full T4 suite or UAT package was run. A test-only import
keeps existing direct layout-renderer tests source-compatible after the
production renderer import was narrowed. The new editor module is 438 lines;
this size reflects one cohesive rendering path and is documented here rather
than moving the branch into another application-sized module.

### Analytics report dialogue extraction

The Report Builder and Saved Reports overlay rendering and keyboard interaction
now live in `apps/terminal/src/analytics_report_dialog.rs`. The application
command dispatcher delegates key events to this handler, and the overlay stack
delegates rendering to the module. Report definitions, querying, persistence,
and scene drill-down remain in the existing application and analysis services;
this boundary is the interactive dialogue, not a replacement report engine.

Formatting and terminal compilation passed. The focused saved-report service
test `saved_custom_report_supports_multiple_filters_and_drills_down_by_scene_identity`
passed. The production PTY test
`report_builder_saves_runs_and_reopens_a_definition_in_a_real_pty` passed in
57.36 s, covering the actual dialogue route. No full T4 suite or UAT package
was run. The new module is 346 lines and remains scoped to one interactive
report-management workflow.

### Backup transition state and messaging extraction

The close/open/quit backup transition enum, retry/progress/stalled prompts and
bounded transition wait policy now live in the existing
`apps/terminal/src/backup_policy.rs` subsystem. The application loop uses that
shared policy for each transition. Backup execution and scheduling remain
orchestrated by the loop for now; this increment does not change the worker,
snapshot, cancellation, timeout, explicit-continue or data-integrity policy.

Formatting and terminal compilation passed. The production PTY regressions
`production_pty_can_explicitly_exit_while_backup_worker_is_stalled` and
`production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`
both passed (2.66 s and 12.15 s test execution, respectively). No full T4 or
UAT package was run. This extraction puts transition policy beside backup
operations without moving the entire event loop into another large module.

### Session shutdown and recovery checkpoint extraction

Project exit preparation and signal-triggered recovery checkpoints now reside
on `AppState` in `apps/terminal/src/session_lifecycle.rs`. The runtime loop
retains signal registration, timing, diagnostic reporting and loop termination;
the lifecycle subsystem owns challenge recovery, dirty-buffer persistence,
session checkpointing and safe retirement of explicitly discarded temporary
projects.

Terminal compilation passed. The production PTY journey
`production_pty_flushes_dirty_manuscript_on_sighup_and_sigterm` passed in
15.81 s, and
`recent_projects_confirmation_routes_the_first_response_through_the_production_pty`
passed in 26.74 s, including save, discard and Save As confirmation paths. No
full T4 or UAT package was run. The existing session module remains a sizeable
cohesive subsystem; its `super::*` import is recorded as coupling to narrow in
follow-up boundary work.

### Pane identity and lifecycle extraction

The `AppState` methods that resolve focused pane and buffer identities, route
focus to existing document views, synchronize layout state, create/split and
resize panes, close buffers, and maximize/restore panes now live in
`apps/terminal/src/pane_management.rs`. `pane_layout.rs` continues to own
layout-tree geometry and validation; `pane_registry.rs` continues to own
pane/buffer state structures; the new module owns application transitions
across those existing boundaries.

Terminal compilation and the unit test
`splitting_a_registered_pane_preserves_its_identity_and_view_state` passed.
The production three-pane author journey
`production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard`
passed in 205.99 s with its full original persistence and independence
assertions. Three earlier runs failed because the PTY harness sent a 20-byte
typing burst and consistently omitted its final byte before the 2 s visual
assertion. Pacing that final byte as a separate write made the unchanged
assertion pass. This was classified as a test-harness input timing defect;
the harness update and successful full journey are recorded here. No full T4
or UAT package was run. The new pane-management module uses a broad parent
import and remains coupled to `AppState`; this is an incremental transition
boundary, not a claim that pane management is already independently buildable.

### Spelling and proofreading workflow extraction

The spelling/proofreading `AppState` workflow methods (finding selection,
source follow, re-anchoring after edits, spell-check startup, document and
occurrence navigation, suggestions and dictionary actions) now reside in
`apps/terminal/src/proofreading_workflow.rs`. These methods share the existing
pane-owned review state and document services; no command or data model was
duplicated. Existing test call sites were updated to use the relocated
session/backup methods and policy names without changing their assertions.

Formatting and terminal compilation passed. The focused unit test
`spelling_review_keeps_focus_rebases_findings_and_rejects_stale_text` passed,
and production PTY test
`spell_check_from_review_can_correct_and_reopen_the_open_document` passed in
21.51 s. No full T4 or UAT package was run. The new file is a focused module
within the existing application state architecture; its broad parent import
remains an explicit follow-up coupling issue rather than a claimed final
interface boundary.

### Terminal event queue dependency boundary

`apps/terminal/src/event_queue.rs` now imports only the Crossterm event types
and standard I/O/time services it uses; the prior parent-module glob import was
removed. Its replaceable-event coalescing predicate is a pure helper with four
focused tests covering resize, mouse motion, clicks and preservation of
author key events. The main loop no longer imports the event polling module as
an accidental side effect of that helper's parent scope.

The four event-queue unit tests passed. No runtime command behavior changed;
the production three-pane journey passed immediately before this pure
predicate extraction. Formatting and terminal compilation passed after the
import boundary was narrowed. No full T4 or UAT package was run.

### Outline structural operations extraction

Outline container/Section/Chapter creation, selected-row handling, ancestor
reveal, mixed-sibling ordering, movement destinations, Scene-card movement and
cross-parent structural movement now reside in
`apps/terminal/src/outline_operations.rs`. Data projections remain in
`outline_projection.rs`; detail presentation remains in
`outline_inspector.rs`; persistence still goes through existing application
services. This establishes a domain-operation boundary without replacing the
outline model or command routes.

Terminal compilation passed. The unit test
`outline_chapter_earlier_later_crosses_section_boundaries_and_reverses`
passed, as did the production PTY workflow
`outline_move_earlier_later_reorders_mixed_structural_types_through_the_pty`
(6.59 s). No full T4 or UAT package was run. The module remains coupled to
`AppState` while related operation groups are progressively moved behind
smaller service interfaces.

### Audit response: local HTTP, Git snapshots, and bounded processes

The 2026-12-31 kernel log confirms repeated `rustfmt` OOM kills, including
processes with RSS of 42,273,664 KiB (20:55), 43,735,764 KiB (20:58),
42,214,508 KiB (21:01), 42,341,244 KiB (21:05), and 42,179,484 KiB (21:16).
The log identifies the killed process and RSS, but does not identify the
invoking command line or establish whether multiple formatter invocations
overlapped. No build, test, or formatter process was active during the
2027-01-01 inspection. At that point the host reported 46 GiB RAM, about 37
GiB available, 4.3 GiB swap occupied, and 3.7 GiB swap free; the project
filesystem had 35 GiB free. No system limits or configuration were changed.

`main.rs` is 69,856 lines / 2,921,375 bytes at this checkpoint, down from the
captured 141,620-line baseline. The latest timed full-workspace formatter
check, `/usr/bin/time -v cargo fmt --all -- --check`, passed in 3.91 seconds
with 168,272 KiB maximum RSS and no swaps. This demonstrates the current
formatter invocation is bounded in this state. It does not establish that
source-file splitting alone caused the improvement or identify the exact
historical rustfmt allocation path. The preceding documented formatter
measurement was about 170 MiB. Compilation and test builds below were run
serially with one Cargo job. Their durations are recorded, but their peak RSS
was not captured in this checkpoint, so no compilation/test memory figure is
claimed.

The WIDE-02 local clients refuse redirects and bypass proxy configuration.
Ollama and LanguageTool loopback tests each submitted a sentinel manuscript
string to a redirecting local endpoint and verified the second local endpoint
received no connection. Both passed. A sandbox attempt initially failed at
socket bind with `PermissionDenied`; the same existing loopback tests passed
with the narrowly approved local-test execution.

Internal Git snapshot operations isolate system/global Git configuration,
remove inherited Git configuration overrides, disable hooks and project
filters, and run under bounded execution. Synthetic pre-commit-hook and
clean-filter tests passed; the latter now requires the changed manuscript
bytes to appear in the created commit instead of accepting an errored
snapshot. Non-snapshot Git functionality retains its existing behavior.

The new `story-process` crate centralizes bounded non-interactive process
execution. It drains stdout/stderr concurrently while retaining only configured
limits, writes optional stdin concurrently, applies a deadline, and terminates
the isolated process group on Unix at timeout or when descendants retain pipes.
Git history, PDF/Kindle publication inspection, and the terminal print handoff
use it. The publication checks allow 30 seconds for `pdftotext`, 120 seconds
for `ebook-convert`, cap captured output at 1 MiB per stream, and cap extracted
text at 16 MiB. Printing has a 30-second limit and 1 MiB per output stream.
Input is borrowed by the runner rather than copied. Interactive plugin
terminal handoffs retain their specialised cancellable process lifecycle.

Verification for this audit increment:

- `cargo check --locked --offline -p story-process -p story-git -p story-app
  -p writers-ide-terminal` passed; the final warm check completed in 4.25 s.
- `cargo test --locked --offline -p story-process`: 3 passed, including
  timeout, descendant cleanup, bounded output, and blocked-stdin timeout.
- `cargo test --locked --offline -p story-git`: 11 passed, including hook and
  filter non-execution and snapshot persistence.
- `cargo test --locked --offline -p story-app generated_ --
  --test-threads=1`: 10 passed in 21.53 s. A preceding default-parallel run
  had one `ETXTBSY` spawn failure in the synthetic PDF extractor test; that
  test passed alone, in the serial group, and in a subsequent default-parallel
  group. The source was not changed to hide or weaken the failure. Its cause
  remains unconfirmed, so preserve it as a rare concurrency observation.
- `cargo test --locked --offline -p writers-ide-terminal
  system_print_surfaces_spooler_failure_without_consuming_the_document`: 1
  passed; test execution took 0.01 s after a 2m28s test-binary rebuild.
- Ollama and LanguageTool redirect-denial tests passed individually. No full
  workspace/T4 qualification or UAT package was run.

Remaining WIDE-05 limits: on non-Unix platforms the runner can terminate the
direct child but does not yet use a platform job object to guarantee
descendant-tree termination. External commands used only inside test code are
not routed through this runtime helper. The observed single `ETXTBSY` in a
parallel generated-output test group is recorded as an unresolved
test-concurrency observation, not an application pass or a confirmed product
regression.

This security/process increment does not finish the decomposition. At that
checkpoint, the terminal composition root was 69,856 lines;
`pane_management.rs`,
`outline_operations.rs`, and several other extracted modules still depend
broadly on `AppState`. Continue extracting cohesive responsibilities and
narrowing service interfaces. The current full-workspace formatter check is
well below the historic OOM peak, while the historical root cause remains
unconfirmed.

### Continuous editor projection extraction

The continuous multi-document editor view builder now resides in
`apps/terminal/src/editor_workspace.rs`. It owns source-buffer projection,
rendered-markdown cursor/selection mapping, proofreading highlight mapping,
viewport selection, and non-editable separators between source documents.
`main.rs` retains only the shared view result type and an internal re-export
for existing pane-rendering and test call sites. The editor module now totals
748 lines; it remains one coherent projection/rendering subsystem. Buffer
ownership, edit operations, history and persistence remain in their existing
owners.

`CARGO_BUILD_JOBS=1 cargo check --locked --offline -p
writers-ide-terminal` passed in 9.01 s. The focused tests
`continuous_editor_view_renders_live_source_buffers_with_noneditable_boundaries`
and `continuous_editor_view_renders_only_the_visible_large_manuscript_rows`
passed (2/2). Production PTY workflow
`selected_scenes_open_as_continuous_view_through_outline_menu_in_a_real_pty`
passed in 10.63 s. Full-workspace format check passed in 5.25 s at 168,324
KiB maximum RSS with no swaps. `main.rs` is now 69,548 lines / 2,908,942
bytes. No full T4 suite or UAT package was run.

Continuous-document text selection and source-range mapping are now isolated
in `apps/terminal/src/editor_ops/continuous.rs`. The module handles the
logical selection across multiple source buffers and maps it back to
document-local UTF-8 byte ranges; it does not own buffers or persist changes.
The existing editor operations and callers use the extracted functions
through the editor-operations boundary. `main.rs` is now 69,395 lines / 2,903,960 bytes, with no behavior intended to change.

Verification: `CARGO_BUILD_JOBS=1 cargo check --locked --offline -p
writers-ide-terminal` passed in 11.99 s after narrowing the module imports. The
focused command `CARGO_BUILD_JOBS=1 cargo test --locked --offline -p
writers-ide-terminal continuous -- --test-threads=1` passed 17 unit tests in
17.93 s and 5 production PTY workflows in 62.46 s; the test binary rebuilt in
57.16 s. This covers continuous selection, clipboard, editing, recovery,
proofreading and author-visible PTY paths. No failures or ignored tests.

### Manuscript object helper extraction

Table-dimension validation and semantic image alternative-text parsing now live
with `editor_ops::objects`, beside the existing table and picture operations.
The terminal root imports these internal helpers for menu/dialogue dispatch;
their behavior and source-coordinate rules are unchanged. The moved code
contains no application state or I/O.

`CARGO_BUILD_JOBS=1 cargo check --locked --offline -p
writers-ide-terminal` passed in 8.47 s. The table-dimension validation test
passed. The three picture edit/import tests passed, as did the production PTY
picture insertion and EPUB compilation workflow (24.73 s). The test binary
rebuild took 55.63 s. This is focused subsystem verification, not full T4.

### Semantic formatting helpers

Pure inline-format projection helpers (format-state inspection, formatting
labels, selected-format range calculation, and clipboard normalization) now
reside in `editor_ops::formatting` beside the editing operations that consume
them. Test-only strict uniform-selection inspection remains test-only. The
root imports these internal functions for dispatch and existing test modules;
no command, shortcut, rendering, or document format changed.

The focused formatting run initially exposed a test-loop off-by-one in the
DOCX chooser test: after selecting DOCX, nine more presses correctly landed on
EPUB in a ten-format cycle. The test now advances ten times to verify a full
cycle and return to DOCX; the application behavior was unchanged. After that
correction, `CARGO_BUILD_JOBS=1 cargo test --locked --offline -p
writers-ide-terminal format -- --test-threads=1` passed 21 unit tests, 1
production find PTY test, and 9 production PTY workflows. The unit group took
14.07 s; the PTY groups took 3.54 s and 220.02 s. The focused compilation
passed. This is not a full T4 result.

### Find and Replace dialogue extraction

`apps/terminal/src/find_panel.rs` now owns the Find and Replace panel model,
search-signature behavior, grapheme-safe field editing and caret projection,
keyboard-control classification, and atomic persistence of the per-project
query/history session. The terminal root retains command routing and review
lifecycle. Existing command IDs and shortcuts are unchanged.

Verification: terminal `cargo check` passed in 8.60 s. The focused
`find_panel_` group passed 7 unit tests; the production PTY test
`find_replace_fields_show_focus_caret_and_remain_editable_before_search_in_a_real_pty`
passed in 10.67 s. No full-suite verification was run.

### Spelling, grammar review, and thesaurus workflow extraction

The `AppState` operations for spell-check occurrence management, source-pane
identity, spelling corrections and suggestions, thesaurus replacement, and
interactive grammar finding acceptance/ignore now live in the existing
`proofreading_workflow.rs` subsystem. Provider analysis remains in its domain
crates; this module owns terminal review lifecycle and buffer-safe interaction.
No review commands or keyboard bindings changed.

Verification: terminal `cargo check` passed. The spelling-focused unit group
passed 13/13; proofreading identity/rebase/render tests passed 5/5. Production
PTY grammar correction and spelling correction/reopen workflows passed 2/2
(35.44 s combined). No full T4 run was started.

### Pane ownership, activity, and reference lifecycle extraction

The terminal's focus decisions, application-temporary activity retirement,
linked scene metadata and character references, pane buffer opening, and
reference-window layout mutations now reside in `pane_management.rs` with the
existing pane lifecycle operations. This keeps identity and origin-pane
transitions together. The root still owns menu/command dispatch, while these
methods continue to mutate the single `AppState`; further narrowing of that
stateful interface remains necessary and this is not yet an independent pane
service.

Verification: terminal `cargo check` passed. The focused temporary-pane
lifecycle and linked Scene Metadata identity tests passed (2/2). The production
PTY workflow `production_pty_independent_pane_buffers_external_reference_and_focus_workflow`
passed in 188.79 s. Full T4 was not run.

The Find and Replace module now also owns the panel's keyboard event handler
and saved-query history navigation. Command palette argument/invocation helpers
remain with command dispatch; they were deliberately kept out of the Find
module. `find_panel_` unit tests passed 7/7 and the real-PTY editable-field
workflow passed in 10.74 s after the handler move. This reduces one direct UI
subsystem from the root while leaving the broader Find/Replace search and
replacement algorithms as a later extraction.

### Find and Replace search workflow extraction

The Find panel's scoped query execution, continuous-document search, result
navigation, and symbol-definition search now live in
`find_replace_workflow.rs` as `AppState` use cases. The panel module owns
input/state, and the workflow module owns query execution; root command
routing continues to invoke the same methods. This boundary remains coupled to
`AppState` and is a staged extraction rather than a separate search service.

Verification: terminal `cargo check` passed in 18.35 s. Focused Find-panel
search-signature navigation passed 1/1. Production PTY repeated-match
navigation and continuous-document search/navigation passed 2/2 (4.64 s and
5.89 s). No full-suite run was performed.

### Replacement review and execution extraction

Scoped replacement preview navigation, match/file inclusion, staging, one-shot
replacement, command-style substitution, undo/recovery checks, and source text
resolution now live in `find_replace_workflow.rs` with query execution. This
keeps search and replacement workflows together while the input panel remains
in its own module.

Verification: terminal `cargo check` passed in 8.34 s. The focused replacement
preview unit group passed 6/6, scoped-replace identity/undo passed 1/1, and the
production PTY workflow for reviewing, skipping, and applying individual
matches passed in 9.88 s. Full T4 remains unrun.

### Grammar provider and rule settings dialogue extraction

The grammar provider/rule settings models, application interaction handlers,
and their terminal overlay renderers now live together in
`grammar_dialog.rs`. This gives settings persistence and the visible dialogue
one owner; grammar analysis and spelling review remain in the domain/provider
and proofreading workflow components respectively. Existing author-facing
Review-menu access and controls are unchanged.

Verification: production terminal check passed. Provider settings persistence
and LanguageTool rule-ID dialogue unit tests passed (2/2). The production PTY
workflow opening and editing provider settings from Review passed in 10.46 s.
The first test compile identified test-visible state fields that needed
parent-module visibility; that internal visibility was corrected, with no
behavior change. No full T4 run was started.

### Editor input and writing-challenge lifecycle extraction

The WordStar keymap handler is now in `editor_ops/wordstar.rs`; it imports its
application dependencies explicitly rather than wildcard-importing the root.
The existing profile/key-dispatch test continues to cover the production
Ctrl+E route. Prefix sequences are still implemented through the shared
pending-command state and do not yet have a dedicated author-visible PTY
journey; the module move does not claim that gap is closed. Text insertion,
text-expansion and cursor-aware insertion-format application moved to
`editor_ops/text.rs`. Write-or-Die setup, draft persistence/recovery,
challenge completion, inactivity ticking and penalty state transitions moved
to `writing_challenge.rs`, grouped by lifecycle rather than mixed into editor
text operations. The root event loop and shared `AppState` still own routing
and activity state, so this is a cohesive module extraction, not an independent
challenge service boundary.

Verification: `cargo check --locked --offline -p writers-ide-terminal` passed
after extraction. The production WordStar profile/navigation workflow passed
before the extraction and its regression test remained unchanged. The focused
challenge test group passed 11/11 unit tests and 2/2 PTY tests on rerun; one
initial grouped run had one PTY failure, while that exact PTY passed in
isolation before the complete focused group passed. The failure is recorded as
an unconfirmed PTY timing/harness event, not silently treated as a product
pass. Real timed Kamikaze inactivity/restart passed in 69.04 s, and the
early-exit Save/Discard isolation workflow passed in 21.18 s. Focused buffer
identity tests passed 5/5, and the production PTY active-formatting workflow
passed in 12.22 s. The attempted WordStar prefix route extension was reverted
after the new assertion showed the existing top-level command dispatcher
intercepts that chord; no behavior was changed in response. No full T4 run was
started.

### Command-ID routing extraction

The command-ID entry points (including argument-aware dispatch and special
routes for proofreading, reports, project operations and registered actions)
now live in `command_dispatch.rs` with the existing action dispatcher. The
terminal composition root no longer owns these forwarding/selection methods;
the action registry and behavior remain unchanged. The dispatcher is 761
lines and `main.rs` is 52,732 lines.

Serial terminal check passed, as did the focused command-palette action
dispatch unit test (1/1). The production Publish-menu PTY failed before it
invoked the extracted command route: its script searched for the old menu text
“Heading and Contents for Selected Item”, while the rendered UI offers
“Publication Settings for Selected Item…”. This is recorded as a pre-existing
test/UI label mismatch outside the moved command-ID route. No menu label or
test was changed, and no full T4 run was started.

### File browser, key handling and print workflow extraction

The file browser's project open/save, Save As, project-copy and export setup
methods now live in `file_browser_workflow.rs`; browser key dispatch is in
`file_browser_key.rs`; and print-scope capture and printer submission setup are
in `print_workflow.rs`. The printer process remains behind the existing
`external_process` service. This keeps filesystem dialogue interaction and
print orchestration out of the composition root without adding a second
persistence or process layer.

The extracted handlers still operate on shared `AppState`; this is an
incremental responsibility boundary, not a claim that file-browser policy is
fully independent of terminal state. The largest new module is the key handler
at 1,615 lines and remains a candidate for smaller purpose-specific handlers
once their state transitions can be separated without changing behavior.

At this checkpoint `main.rs` is 56,250 lines; the three modules are 390, 1,615
and 180 lines. `rustfmt --check --edition 2024` over those four files passed in
about 1.2 seconds with 162,440 KiB peak RSS. Serial terminal `cargo check
--locked --offline -p writers-ide-terminal` passed. Production PTY workflows
for creating/saving an external text document and cancelling/retrying Save As
into a new folder passed 1/1 each (7.96 s and 14.45 s). No full T4 run or UAT
package was started. The formatting measurement is a current bounded sample;
it does not establish the cause of the historical rustfmt OOM.

### Series management workflow extraction

Series root/book projection, the multi-step series action form, event/entity
selection handling, and applying the completed series actions now live in
`series_workflow.rs`. The module delegates project membership and series data
to the existing `story-series` store; no new persistence representation was
introduced. Other series navigation and removal dispatch remains in `main.rs`,
so the series UI boundary is not yet complete.

The new module is 703 lines and `main.rs` is 55,569 lines. Terminal
`cargo check --locked --offline -p writers-ide-terminal` passed. The existing
`story-series` unit suite passed 8/8 with one test thread. There is no existing
production terminal PTY test for the series management workflow; service
coverage therefore does not establish author-facing acceptance. The focused
terminal unit filter `cargo test --locked --offline -p
writers-ide-terminal --bin writers-ide-terminal series_ --
--test-threads=1` passed 11/11, covering registered commands, series menu
creation/opening, per-pane series browsing and Scrivener series import. No
full T4 run was started.

### Project transition and Scrivener import workflow extraction

Project switch preparation/completion and the terminal Scrivener import wizard
(inventory selection, mapping/inclusion review, import, report creation and
destination project opening) now live in `project_transition_workflow.rs`.
The existing `WriterApp` project/import services remain responsible for
persistence and importing; the moved module owns UI sequencing and state
transitions. Several staging and session helpers remain root-level utilities,
which is a dependency seam to revisit if later extraction demonstrates a
stable home for them.

The module is 521 lines; `main.rs` is 55,075 lines. Serial terminal
`cargo check --locked --offline -p writers-ide-terminal` passed. The modern
Scrivener import/edit/reopen/compile production PTY passed 1/1 in 36.04 s, and
the legacy `Files/Docs` prose/synopsis import PTY passed 1/1 in 27.79 s. These
tests exercise the author-facing import routes after the move; they do not
cover all Scrivener front-matter mapping cases. No full T4 run was started.

### Project close and quit lifecycle extraction

Quit prompts, explicit scratch resolution, close preflight, pending close
polling/cancellation, start-screen transition and staged-project cleanup now
live in `project_lifecycle_workflow.rs`. The worker-backed preflight and close
transitions retain their existing cancellation and backup tracing behavior;
the module still orchestrates through `AppState` and the existing `WriterApp`
services rather than owning new persistence logic.

The module is 618 lines and `main.rs` is 54,483 lines. Terminal
`cargo check --locked --offline -p writers-ide-terminal` passed. Production PTY
tests for quitting without saving after an external conflict and resolving a
modified scratch buffer through Save/Discard/Cancel both passed (1/1 each,
4.22 s and 4.93 s). No full T4 run was started.

### Publication workflow extraction

Book metadata navigation, Quick Compile setup/output tracking, publication
profile and replacement management, item presentation settings and compile
configuration dialogue methods now live in `publication_workflow.rs`. The
module retains the existing `WriterApp` compiler and recipe operations; it
owns only terminal interaction and workflow sequencing. `main.rs` is 53,908
lines and the publication module is 588 lines. A normalized comparison found
the moved method bodies identical to the immediately preceding source.

Terminal check passed. The focused Quick Compile unit test and the publication
heading/TOC/endnote unit test passed 1/1 each. The production heading/TOC PTY
failed 0/1 at its assertion that the initial “Imported group headings” value
is Hide. Current `EditionRecipe` defaults `include_group_titles` to true;
Sections default hidden separately. The extraction did not change the method
bodies, so this is recorded as an existing expectation/default mismatch for
product-scope triage, not an extraction regression. No correction was made in
this decomposition increment. No full T4 run was started.

### Background grammar worker extraction

Background grammar job capture, generation-based supersession, worker queue
execution and revision-safe result routing now live in
`background_grammar_workflow.rs`. Provider computation remains delegated to
`story-analysis`; the extraction retains source-hash and project-identity
checks before opening a review activity. The new module is 261 lines and
`main.rs` is 53,664 lines.

Serial terminal `cargo check --locked --offline -p writers-ide-terminal`
passed. The focused background-grammar unit group passed 3/3, covering
off-thread checks, stale generation rejection and dirty-buffer rejection. The
production PTY for a grammar activity preserving an unfocused Outline
selection passed 1/1 in 29.50 s. No full T4 run was started.

### Character dossier editing workflow extraction

Character profile field editing, multiline dossier saves, structured role/
plotline/gender choices and persistence now live in
`character_detail_workflow.rs`. Character identity and custom-field values
continue through the existing character projection and `WriterApp` APIs; the
module adds no parallel dossier model. The module is 358 lines and `main.rs`
is 53,322 lines.

Serial terminal check passed. The focused shared custom-metadata editor unit
test passed 1/1. The production PTY authoring workflow for creating, editing
and persisting a character profile passed 1/1 in 60.61 s. This is targeted
workflow evidence, not human acceptance. No full T4 run was started.

### Outline movement workflow extraction

Outline movement destination resolution, mixed structural sibling movement,
selection-preserving movement and outline depth actions now live alongside
creation, duplication and conversion operations in `outline_operations.rs`.
The existing `WriterApp` structural services remain authoritative for stored
hierarchy changes; this module owns terminal selection and reveal behavior.
`main.rs` is 53,022 lines and `outline_operations.rs` is 1,243 lines. The
outline module is above the preferred size, but its methods share the same
selection/movement policy and are not split into arbitrary files yet.

Serial terminal check passed. The focused outline creation/movement unit test
passed 1/1. The production PTY for moving a selected Chapter block across a
Section boundary with Undo/Redo passed 1/1 in 7.68 s. No full T4 run was
started.

### Conflict recovery workflow extraction

Project-managed recovery text writing, “Keep My Changes” conflict resolution
and conflict context description now live in `session_recovery.rs` beside the
existing recovery-session extraction. The methods still invoke the current
`WriterApp` external-change acceptance and optimistic-save operations; they do
not weaken conflict checks or introduce an alternate recovery store. The
recovery module is 225 lines and `main.rs` is 52,896 lines.

Serial terminal check passed. The focused production-state test for saving
other buffers while retaining the conflicted in-memory document passed 1/1.
The earlier production PTY for explicit exit after an external conflict also
passed during the project-lifecycle extraction. No full T4 run was started.

### Semantic table editing extraction

Markdown table parsing, cursor-to-cell/table context resolution, table-row
recognition, insertion, deletion, alignment and replacement/undo now live in
`editor_ops/table.rs`. The command dispatcher retains only the mapping from
registered table actions to `TableEdit` operations. Shared buffer replacement
and pane remapping still use the established `AppState` services; table
operations do not introduce a second document or undo implementation. The
table module imports only its required root state/types and is independently
compilable as part of the terminal crate, though the stateful editing methods
remain coupled to `AppState`.

Verification: terminal `cargo check --locked --offline -p
writers-ide-terminal` passed in 9.96 s. The focused `table_` run passed 30/30
terminal unit tests and the production PTY `table_is_inserted_and_edited_through_the_real_insert_menu`;
the PTY subset ran for 338.10 s with 8 passes and one unrelated existing
Find/Replace zero-match workflow failure. Its captured screen showed the
no-match diagnostic and editable Find/Replace fields, but its Rust wrapper
still reported the acceptance assertion as failed. The failure was not caused
by table extraction, and the modified PTY wrapper was left untouched. The
failure remains unclassified pending a focused investigation. No full T4 run
was started.

### Manuscript notes and semantic index workflows

Footnote insertion and the document-scoped note manager now live in
`editor_ops/notes.rs`. Semantic index passage marking, field progression,
manager navigation and safe removal now live in
`editor_ops/semantic_index.rs`. The latter imports the pending index record,
selection/cursor projection and terminal panel types explicitly. Both modules
preserve the existing command IDs, buffer/revision checks, shared undo path and
root event routing. The pending-dialogue record still belongs to `AppState`,
and both workflows still use the terminal's shared mutable state; extracting
them has not yet created standalone domain services.

Verification: terminal `cargo check --locked --offline -p
writers-ide-terminal` passed after extraction. The manuscript-note manager's
atomic removal unit workflow passed 1/1, footnote insert/edit/save/reopen
passed 1/1, and the production PTY workflow marking an index entry and
compiling the generated index passed 1/1 (13.18 s). Initial compilation
identified missing explicit imports for `Workspace` and
`UnicodeSegmentation`; those were added without changing behavior. No full T4
run was started.

### Custom metadata interaction extraction

Custom-field action selection, value editing, definition/configuration dialogues,
owner applicability, reference-kind selection and long-text editing now live
in `custom_metadata.rs`. This module imports the specific root data types and
conversion helpers it uses. It preserves the existing application-service
persistence routes and all-level owner model; metadata storage and domain
validation were not duplicated. The dialogue's transient state remains in
`AppState`, and inspector rendering and command routing remain in the
composition module, so this is a workflow boundary rather than a claim of
complete metadata subsystem independence.

Verification: terminal `cargo check --locked --offline -p
writers-ide-terminal` passed. The focused custom-metadata unit group passed
5/5, including book-level definition/value persistence, character inspector
reuse and analytics owner-denominator coverage. The production PTY workflow
creating/editing Section and Chapter metadata passed 1/1 (13.96 s). No full T4
run was started.

### Buffer choice and focused-view transitions

`buffer_workflow.rs` now owns the loaded-buffer chooser, stable-identity choice
projection and filtering, per-pane buffer switching/cycling, and switching the
focused pane between workspaces. Its imports name the state, pane/workspace
models and projection functions it depends on. The command palette remains in
the command/interaction layer; persistence, pane registration and document
ownership remain in existing services/modules. The workflow still coordinates
several `AppState` fields directly, which is an explicit remaining ownership
boundary to improve after the move.

Verification: terminal `cargo check --locked --offline -p
writers-ide-terminal` passed. The dirty-hidden-buffer chooser unit workflow
passed 1/1, and the production PTY workflow switching between editor, Scratch
and a named document while preserving their identities/history passed 1/1
(13.58 s). No full T4 run was started.

### External plugin proposal review extraction

The terminal review handlers for manuscript insertion/replacement, Character
creation/update/association/relationships, custom metadata, Outline creation,
movement/conversion/duplication and local AI requests now live in
`plugin_proposals.rs`. The module explicitly imports proposal validation and
identity helpers. Proposal state remains owned by `AppState`; approved changes
continue through `story-app` services and existing undo paths. Plugin execution,
permission grants, configuration and command registration remain in their
existing components and are not duplicated here.

Verification: terminal `cargo check --locked --offline -p
writers-ide-terminal` passed. Focused plugin unit coverage passed 14/14,
including stale revision rejection and undoable replacement. The production
PTY plugin insertion test did not reach proposal review: its setup failed while
opening the Characters menu (`pty_smoke.py` assertion at line 2603). This is a
workflow/precondition failure requiring separate investigation; it is not
counted as plugin acceptance or attributed to this extraction. No full T4 run
was started.

### Registered command execution extraction

The main `dispatch_registered_with_args` action-effect match now lives in
`command_dispatch.rs`. Menu/key event routing remains in `main.rs`; the
extracted module owns the effect selected by the stable `CommandAction`,
including project lifecycle, editing, outline, publication, pane and review
commands. It imports the action vocabulary and shared helpers explicitly.
This remains a broad dispatcher and still coordinates many `AppState` use
cases, but it is now separable from event decoding and menu rendering; further
splitting should follow coherent action families and use-case boundaries.

Verification: terminal `cargo check --locked --offline -p
writers-ide-terminal` passed. Command-palette selection/dispatch unit coverage
passed 1/1, and the production PTY date/time insertion through the menu with
persistence passed 1/1 (7.55 s). No full T4 run was started.

### Plugin configuration and shortcut dialogues

Plugin configuration schema editing, per-plugin shortcut assignment/conflict
checks, parameter collection and the final parameter-dialog confirmation now
live in `plugin_configuration.rs`. The module imports plugin-dialog state,
keyboard parsing and reserved-shortcut policy explicitly. Persisted settings
still go through `story-plugin-host`; this extraction does not create a second
configuration store or shortcut registry. Plugin manager navigation and
permission panels remain in `main.rs`, while proposal application is owned by
`plugin_proposals.rs`.

Verification: terminal `cargo check --locked --offline -p
writers-ide-terminal` passed. The focused production-state unit workflow for
opening the plugin manager, editing plugin parameters and assigning a
non-reserved shortcut passed 1/1. No full T4 run was started.

### Plugin command discovery and execution setup

Contextual plugin command projection, menu placement, shortcut resolution,
parameter collection, and invocation setup now live in `plugin_commands.rs`.
Actual process execution still goes through the permission-aware host and
existing external-process supervision; this module does not create another
plugin runtime. Plugin settings are owned by `plugin_configuration.rs`, and
proposal review/application is owned by `plugin_proposals.rs`.

Verification: terminal `cargo check --locked --offline -p
writers-ide-terminal` passed. The 14 focused plugin unit tests passed, including
command permissions, local AI consent, and stale-buffer rejection. The
production PTY workflow running an external plugin and restoring the authoring
terminal passed 1/1 (34.28 s). No full T4 run was started.

### Plugin manager and permission review extraction

Plugin manager opening, inventory/permission navigation, enable/disable,
install/trust prompts, revocation, configuration/shortcut entry points and
permission-panel refresh now live in `plugin_manager.rs`. This owns the
terminal interaction while discovery, user preferences and process execution
remain in the plugin host and their dedicated terminal modules. At this
checkpoint the local AI model preference prompt remained in the root; it was
subsequently moved into `plugin_configuration.rs` in the menu/keybinding
extraction below.

Verification: terminal `cargo check --locked --offline -p
writers-ide-terminal` passed, and the focused plugin manager unit workflow
passed 1/1 after the move. The production external-plugin/terminal-restoration
PTY workflow passed in the preceding plugin command increment; it was not
rerun for this manager-only move. No full T4 run was started.

### Keybinding manager presentation boundary

Keybinding command grouping/filter projection and active input-context
classification now live with keybinding interaction in `keybinding_dialog.rs`.
The keybinding overlay and its menu-route presentation live in the separate
`keybinding_render.rs`; the controller no longer imports its renderer. Both
consume the existing keymap and command-registry data, and the root imports
only the presentation entry point and the context classifier needed by shared
shortcut dispatch.

The controller, render model and persistence code are now separate modules,
though `AppState` remains their shared orchestration boundary. The first
production PTY trace showed repeated 3.8–4.0 second render samples and no `/`
key event before timeout cleanup. Inspection found that every rendered command
route repeatedly reconstructed and searched the whole command registry. The
renderer now reuses the already projected registry for the current frame. The
same PTY workflow then passed, with 10 debug render samples and a maximum of
120.91 ms. This is a focused performance correction tied to the extraction;
test timeouts and assertions were unchanged.

Verification for this extraction: terminal `cargo check --locked --offline -p
writers-ide-terminal` passed; five focused keybinding-manager state tests
passed 5/5; targeted rustfmt check passed in 3.17 seconds at 163,884 KiB peak
RSS. After registry reuse, the production keybinding-assignment PTY passed
1/1 in 12.70 seconds. No full T4 run was started.

### Menu workflow and keybinding manager extraction

Top-level menu opening, contextual menu projection, disabled-command reasons,
visible entry generation and menu keyboard handling now live in
`menu_workflow.rs`. Shortcut capture, conflict checking, unbinding and
keybinding-manager navigation now live in `keybinding_dialog.rs`. The local AI
model preference dialogue moved to `plugin_configuration.rs`, beside related
plugin preference workflows. The existing command registry, keymap persistence,
and `AppState` ownership were reused; this change adds no alternate command or
shortcut store.

This is a cohesive UI workflow boundary, not yet full dependency inversion:
these modules still coordinate the terminal's `AppState`, and menu policy still
consults existing Outline, pane and command-registry projections. The next
structural step should extract independently testable command-context and menu
projection policy from those stateful handlers, not move the same methods into
another aggregate file.

Measured source size fell from 60,217 to 58,375 lines in `main.rs` (1,842
lines across these two increments), with 1,187 lines in `menu_workflow.rs`,
452 in `keybinding_dialog.rs` and 235 in `keybinding_render.rs`. A targeted
rustfmt check over the root and changed
modules completed in 2.37 seconds at 163,856 KiB peak RSS. This is evidence
that the current source formats at modest memory use; it does not establish the
cause of the historical ~42 GiB rustfmt OOM or prove that file splitting alone
fixed it.

Verification: serial terminal `cargo check --locked --offline -p
writers-ide-terminal` passed. The focused Keybinding Manager state test passed
1/1, five focused keybinding state tests passed in the follow-up render
extraction, and production PTYs for full-screen menu open/resize/exit and
Keybinding Manager shortcut assignment passed 1/1 each (24.73 s and 12.70 s).
Before the registry-reuse correction, two Keybinding Manager PTY runs failed
at their panel/search waits. A separate contextual Outline menu unit test also
failed:
its rendered assertion checks an item that was not selected for the rendered
viewport; after temporarily selecting it, a later assertion exposed a
scene-parent expectation mismatch. The test edit was reverted. The moved menu
and keybinding method bodies match their previous implementations (apart from
visibility/signature formatting), so these failures are recorded for focused
follow-up rather than attributed to the extraction. No full T4 run was
started.

### Workspace composition and overlay rendering extraction

`draw_workspace` and its multiline-editor context label now live in
`apps/terminal/src/workspace_rendering.rs`. The module owns the cohesive
composition step that calculates workspace geometry, renders registered
workspaces and overlays, and updates corresponding terminal view state. The
root imports this entry point and retains application initialization and the
event loop. The move preserves the function body and existing command paths.

This is a rendering responsibility boundary, not a fully independent
projection yet: the module still imports the parent module broadly and
mutates `AppState`. The next improvement should narrow render inputs and
state-update outputs so rendering can be tested without the whole application
aggregate. This does not mean the terminal composition root is already small
or all subsystems have independent ownership.

At this checkpoint `main.rs` is 51,536 lines and
`workspace_rendering.rs` is 1,202 lines. A targeted `rustfmt --check` for
those files passed in 2.37 seconds at 160,452 KiB maximum RSS, with no swaps.
The incremental terminal `cargo check` and real-PTY full-screen menu, resize
and exit workflow passed in this increment; the PTY took 24.72 seconds. No
full T4 run or UAT package was started. These measurements show the current
formatter path is bounded but do not establish the cause of every historical
OOM event.

### Copilot audit triage carried into the decomposition backlog

The supplied `docs/WIDE_Audit.md` is an untracked author-provided audit and was
read but not edited or staged. Current repository evidence and the existing
security/process implementation notes above show WIDE-02 (local HTTP redirects)
corrected and WIDE-03 (internal snapshot hooks and filters) mitigated. WIDE-05
has a shared bounded runner for production Git and selected conversion/print
paths; its documented non-Unix descendant cleanup and remaining external
command coverage are still limitations. These are implementation observations,
not human acceptance claims.

Remaining findings retain their audit priority for later work: WIDE-01
(loopback browser API caller authentication, medium; independent security
change), WIDE-04 (bounded browser connection concurrency and request limits,
medium; separate server work), WIDE-06 (plugin state parent-symlink and
sandbox executable validation, medium; plugin-host work), WIDE-07 (CI action
and toolchain pinning, medium; release provenance work), WIDE-08 (release
observability, medium; not a prerequisite for this decomposition increment),
and WIDE-10 (large-project performance benchmarks, medium; requires a
representative synthetic corpus and defined budgets). WIDE-09 is addressed by
the ongoing decomposition, but remains open until responsibilities and test
boundaries—not just line counts—are separated and integrated behavior is
qualified. No unrelated audit remediation is folded into this rendering move.

### Write or Die setup and recovery rendering extraction

The challenge setup, recovered-draft picker and recovered-draft save overlays
now live beside their existing lifecycle handlers in `writing_challenge.rs`.
Their production method bodies and command paths were moved without behavior
changes. Existing recovery, challenge timing, session storage and project
services remain the source of truth; no second challenge model was introduced.

`main.rs` is now 51,298 lines and `writing_challenge.rs` is 710 lines. Serial
terminal `cargo check --locked --offline -p writers-ide-terminal` passed; the
production PTY test `write_or_die_setup_is_discoverable_and_starts_from_the_production_pty`
passed 1/1 (14.68 seconds after a 28.95-second test binary build). Targeted
rustfmt and diff checks passed. This validates the setup/recovery route only;
it is not complete Write or Die qualification or human acceptance.

### Scene Cards rendering extraction

The Scene Cards collection renderer and workspace composition function now
live in `scene_cards_rendering.rs`. The row projection and its display helpers
moved into the existing `outline_projection.rs`, alongside canonical outline
and scene-card identity projections. Shared tutorial, pane-frame, search and
editor helpers were deliberately left in their current owners after the first
extraction boundary proved broader than the Scene Cards responsibility. Both
modules still depend on the terminal `AppState` projection; narrowing that
boundary remains future decomposition work.

`main.rs` is 50,916 lines, `outline_projection.rs` is 1,872 lines and
`scene_cards_rendering.rs` is 80 lines. Serial terminal `cargo check --locked
--offline -p writers-ide-terminal` passed after the row projection move. The
focused state/render test
`tests::outline::scene_cards_render_one_hierarchy_with_independent_inclusion_state`
passed 1/1, and the production PTY workflow
`scene_cards_can_change_a_chapter_type_through_the_production_pty` passed 1/1
in 12.95 seconds after a 1m00s test-binary build. Targeted rustfmt passed after
all moves. An initial overly broad extraction also captured shared helpers and
failed to compile; it was reverted before the successful narrow extraction.
No assertions were changed.

### Analysis browser projection and rendering extraction

The author-facing Analysis navigation projection, category/subsection
construction, expansion state transitions, result-to-entity navigation helpers,
CSV/TSV escaping, and `draw_analytics_browser` renderer now live in
`analytics_browser.rs`. Report calculations and export artifact creation remain
in their existing analytics services and `analytics_output.rs`; this change
does not create a second report implementation. `AppState` is still the
orchestration boundary, and this module currently uses the existing shared
terminal types.

`main.rs` is 50,006 lines and `analytics_browser.rs` is 922 lines. Serial
terminal `cargo check --locked --offline -p writers-ide-terminal` passed. The
focused unit test `tests::analytics::analytics_browser_groups_report_rows_without_losing_category_content`
passed 1/1. The production author-menu workflow
`production_pty_analysis_shows_plot_coverage_from_the_author_menu` passed
1/1, but took 213.55 seconds in test execution (excluding its binary build).
This slow case should be retained as a measured PTY case; it was not rerun.

### Chronology and Timeline projection extraction

Fictional-time parsing/formatting, chronological scene ordering, duration and
story-clock text, and Timeline workspace row construction now live in
`timeline_workspace.rs`. This keeps derived chronology and row presentation
near the Timeline workspace while preserving the existing `story_core` and
`story_app` chronology models and storage. Timeline pane identity, input
routing and lifecycle remain in the pane/application layer; this extraction
does not create an alternate timeline data source.

`main.rs` is 49,605 lines and `timeline_workspace.rs` is 413 lines. Serial terminal `cargo check
--locked --offline -p writers-ide-terminal` passed. The focused unit test
`tests::analytics::timeline_sorts_by_story_time_and_labels_uncertainty` passed
1/1. Production PTY `production_pty_story_clock_edits_calendar_chronology_and_reopens`
passed 1/1 in 110.98 seconds, excluding its 54.77-second test binary build.
No full T4 run or UAT package was started.

### Custom analytics report projection extraction

Custom report execution, denominator/overlap wording and scene drill-down row
projection now live in `analytics_workspace.rs` beside the standard report
assembly. The report definition, analysis service call and stable scene IDs
are unchanged; the terminal root no longer owns this report workflow.

`main.rs` is 41,854 lines and `analytics_workspace.rs` is 601 lines. Serial
terminal `cargo check` passed in 4.13 seconds. Saved report filtering and
scene-identity drill-down passed (0.99 seconds), and exported report label,
denominator and overlap assertions passed (0.00 seconds); test compilation
took 36.89 seconds. Formatting check passed. No full T4 run or UAT package
was started.

### Assembly buffer and test-module extraction

The assembly scene marker formatter/parser now lives in
`assembly_buffer.rs`; the original marker round-trip and damaged-marker test
was moved unchanged from an inline `main.rs` module to
`tests/assembly_buffer.rs` with the same test identifier. This removes both
the format contract and its test body from the composition/event-loop file.

`main.rs` is 42,668 lines and `assembly_buffer.rs` is 68 lines. Serial
terminal `cargo check` passed in 21.07 seconds. The moved assembly test passed
(0.00 seconds; test compilation 33.55 seconds). No full T4 run or UAT package
was started.

### Workspace preference persistence extraction

Validation and safe loading for named Outliner views and named pane layouts
now live in `workspace_preferences.rs`. This module owns the persisted JSON
validation boundary, including symlink/type, size, version, uniqueness,
column-width and pane-identity checks. Existing save/apply workflows and file
formats are unchanged.

`main.rs` is 42,544 lines and `workspace_preferences.rs` is 134 lines. Serial
terminal `cargo check` passed in 7.98 seconds. Named Outliner view
round-tripping and named layout identity reconnection passed (0.00 and 0.73
seconds); test compilation took 36.32 seconds. Formatting check passed. No
full T4 run or UAT package was started.

### Workspace selection and search projection extraction

Pane-aware scene selection, search result projection, selected-outline keys,
scene multi-selection toggling and list-selection bounds now live in
`workspace_selection.rs`. This groups stable identity and selection policy
used by outline, search, pane, buffer and command workflows instead of
leaving it as free functions beside the event loop.

`main.rs` is 42,304 lines and `workspace_selection.rs` is 175 lines. Serial
terminal `cargo check` passed in 11.13 seconds. Independent-search-pane
context and cross-parent scene-move selection regressions passed (0.67 and
0.72 seconds); test compilation took 55.40 seconds. No full T4 run or UAT
package was started.

### Custom metadata ownership extraction

Owner selection and custom-field picker setup now live in `custom_metadata.rs`
alongside metadata definition and value workflows. Shared display, prompt,
typed-input validation, numeric-filter parsing and linked-entity resolution
helpers moved into the same module. Other inspectors and report projections
consume the shared helpers through explicit module imports; persistence remains
in the existing application services.

Serial terminal cargo check passed in 7.89 seconds (an unused import was
removed before focused tests). The numeric-query parser, book metadata workflow
and metadata-picker unit regressions all passed (1/1 each; 0.00, 0.84 and 0.70
seconds). Production PTY
`production_pty_creates_and_edits_section_and_chapter_custom_metadata` passed
(1/1, 14.13 seconds; test target compilation 56.32 seconds). Formatting and
scoped diff checks passed. No full T4 run or UAT package was started.

### Outline insertion and conversion workflow extraction

The bulk insertion location calculation, conversion labels, selected-item
conversion selection, conversion dialogue lifecycle and bulk hierarchy
generation now reside in `outline_operations.rs`, beside the existing outline
dialog handlers and structural operations. Storage transactions, identity
preservation, selection reveal and error handling remain unchanged.

Serial terminal cargo check passed in 12.13 seconds. Focused unit workflows
`outline_conversion_dialog_converts_compatible_node_and_preserves_identity`
and `outline_bulk_insert_creates_sequential_chapters_and_rejects_invalid_count`
passed (1/1 each, 0.79 and 0.84 seconds). The production PTY
`bulk_outline_insertion_uses_the_production_menu_and_persists_through_reopen`
passed (1/1, 23.73 seconds). The broader author-added
`production_pty_structural_insert_preserves_unfocused_outline_selection`
failed at its later Move Item Earlier ordering assertion; that movement
implementation was not moved or edited here, and the failure remains
unclassified. The modified PTY source was not staged. No full T4 or UAT
package was started.

### Character and scene-participation workflow extraction

Character selection restoration and scene-character association editing now
live in `character_detail_workflow.rs` with dossier editing. The extracted
methods cover opening and restoring the participation picker, cycling roles,
toggling membership, and persisting assignments for one or several scenes.
All mutation still goes through `WriterApp`; stable character IDs and the
existing mixed-role semantics are preserved.

Serial terminal cargo check passed in 6.84 seconds. The production PTY journey
`production_pty_character_authoring_workflow_is_discoverable_and_persistent`
passed (1/1, 59.40 seconds), and formatting/scoped diff checks passed. Earlier
menu and Analysis PTY results remain recorded above; no full T4 run or UAT
package was started.

### Series book workflow extraction

Opening a selected series book, creating/registering a new series book, and
building the read-only cross-book reference list now live in the existing
`series_workflow.rs` subsystem alongside series selection and forms. Project
transition safeguards and reference identity/content construction moved with
the workflows unchanged; the root no longer owns these implementations.

Serial terminal cargo check passed in 7.79 seconds. Focused regressions
`series_menu_commands_create_select_and_open_a_new_book` (1/1, 1.59 seconds)
and `creating_series_book_saves_registered_documents_before_side_effects`
(1/1, 1.83 seconds) passed. Formatting and scoped diff checks passed. No full
T4 run or UAT package was started.

### Analytics export-picker rendering extraction

The Analytics export-format picker renderer now lives beside the report
dialog workflow in `analytics_report_dialog.rs`. `workspace_rendering.rs`
continues to compose it into the frame. The menu options and sizing behavior
were moved unchanged; export serialization remains in `analytics_output.rs`.

Serial terminal cargo check passed in 7.28 seconds; formatting and scoped diff
checks passed. The saved-report model regression was already passing at the
preceding checkpoint. An adjacent production PTY test,
`production_pty_analysis_shows_plot_coverage_from_the_author_menu`, produced
no completion output and remained active beyond its expected workflow window.
Only that test session was interrupted; a follow-up process check found no
remaining Cargo, Rust, Python or WIDE test processes. Its result is therefore
incomplete, not passed. No full T4 run or UAT package was started.

### Report-builder model extraction

Report-builder labels, filter and scope option construction, scope labels, and
dimension/measure cycling now live in `analytics_report_model.rs`. The module
is shared by command dispatch and the report dialog; widget rendering remains
in `analytics_report_dialog.rs`, while report evaluation/export stays in the
existing analysis and output modules. The terminal root now imports these
operations rather than defining their implementation.

Serial `cargo check -p writers-ide-terminal` passed in 13.46 seconds (one
unused-import warning was removed before the focused test compile). The
existing saved-report workflow regression
`saved_custom_report_supports_multiple_filters_and_drills_down_by_scene_identity`
passed (1/1, 0.76 seconds; test-binary compilation 1m02s). Formatting and
diff checks passed. The previously recorded menu and PTY failures remain
unresolved and are unrelated to this report-model extraction. No T4 run or UAT
package was started.

### Menu popup geometry extraction

Popup placement now resides in `menu_render.rs`, next to persistent menu-strip
rendering. The terminal root only builds the state-dependent menu model; the
rendering module receives that model and computes popup bounds without access
to application state. Existing menu geometry test helpers remain available
under `cfg(test)` and delegate to the extracted function.

Serial `cargo check -p writers-ide-terminal` passed in 3.28 seconds. The three
`menu_render::tests` passed; the existing compact dropdown regression also
passed. An existing persistent-menu regression failed because its fixture did
not display the `Plugins` root. That test exercises menu availability rather
than the extracted popup geometry; no cause has yet been established. The
earlier two PTY failures recorded above remain unresolved. No T4 run or UAT
package was started.

### Atomic JSON persistence boundary

The shared same-directory temporary-file, file-sync, atomic-persist and
parent-directory-sync implementation now lives in `atomic_json.rs`. Existing
keymap/session/command-history, staging-intent and workspace-preference
callers continue to use the same single helper and durability sequence.

`main.rs` is 40,394 lines and `atomic_json.rs` is 16 lines. Serial terminal
`cargo check` passed in 7.66 seconds. Command-history persistence and named
workspace-layout persistence regressions passed (0.79 and 0.76 seconds); test
compilation took 25.10 seconds. Formatting check passed. No full T4 run or
UAT package was started.

### Plot-grid projection extraction

The scene-by-plotline matrix row projection has moved to
`analytics_entity_reports.rs`, alongside character, location and plotline
coverage projections. It still consumes the application analytics dataset
and uses the same stable plotline/scene identities and ordering.

`main.rs` is 40,407 lines and `analytics_entity_reports.rs` is 861 lines.
Serial terminal `cargo check` passed in 6.90 seconds. The production-facing
dirty-buffer author workflow that also opens the plot grid passed (0.73
seconds), and plotline denominator/overlap analysis passed (0.00 seconds);
test compilation took 37.19 seconds. Formatting check passed. No full T4 run
or UAT package was started.

### Command history persistence extraction

Project-scoped command history path handling, validation and atomic save now
live in `command_palette.rs` beside palette ranking and invocation behavior.
The existing managed-directory checks, regular-file checks, version handling
and twelve-entry cap remain unchanged.

`main.rs` is 40,456 lines and `command_palette.rs` is 325 lines. Serial
terminal `cargo check` passed in 5.32 seconds without warnings. The
recent-command ordering and persistence workflow passed (0.79 seconds; test
compilation 25.74 seconds). A separate automatic-exit-snapshot workflow also
passed (0.86 seconds) as an adjacent application-state check. Formatting
check passed. No full T4 run or UAT package was started.

### Pane activity lifecycle and editor location extraction

Editor bookmark capture/restore, previous/next location navigation,
temporary activity-pane retirement and origin restoration now live in
`pane_management.rs`. This puts pane lifecycle policy next to pane identity
and layout operations instead of in the central state implementation.

`main.rs` is 40,514 lines and `pane_management.rs` is 2,616 lines. Serial
terminal `cargo check` passed in 15.51 seconds. Origin-specific temporary
pane cleanup, Escape return-to-author-pane, and character-alias navigation
back to an editor position passed (0.84, 0.83 and 0.90 seconds); test
compilation took 43.21 seconds. Formatting check passed. No full T4 run or
UAT package was started.

### Unicode inspection workflow extraction

Unicode scope selection, inspection-document assembly, finding navigation,
preview cancellation and safe normalization now live in
`unicode_workflow.rs`. The existing language/policy dialog remains separate;
inspection continues to use the same revision-bound buffer and undo paths.

`main.rs` is 40,952 lines and `unicode_workflow.rs` is 586 lines. Serial
terminal `cargo check` passed in 12.53 seconds. Unicode preview/navigation
and outline-scope tests passed (1.06 and 0.73 seconds); test compilation took
37.96 seconds. Formatting check passed. No full T4 run or UAT package was
started.

### Configurable narrative-coverage report extraction

Coverage configuration path, version/schema validation, durable save and
coverage row calculation now live in `analytics_coverage_reports.rs` beside
the issue and research coverage projections. Project data remains under the
existing `.writers-ide/coverage.toml` format and atomic write path.

`main.rs` is 41,531 lines and `analytics_coverage_reports.rs` is 248 lines.
Serial terminal `cargo check` passed in 8.33 seconds. Supported-dimension
configuration and plotline denominator/overlap report tests passed (0.01 and
0.00 seconds); test compilation took 41.33 seconds. Formatting check passed.
No full T4 run or UAT package was started.

### Reference library lifecycle extraction

Reference document identity, per-pane cursor/selection/scroll state, text
access, selected-document opening and remove/restore lifecycle methods now
reside in `reference_workflow.rs`. The pane renderer remains in
`reference_pane.rs`; all operations continue to use the existing reading and
storage application services.

`main.rs` is 41,641 lines and `reference_workflow.rs` is 221 lines. Serial
terminal `cargo check` passed in 8.01 seconds. Independent reading-pane
navigation restoration and menu-driven reference remove/restore passed (0.74
and 0.77 seconds); test compilation took 28.35 seconds. No full T4 run or UAT
package was started.

### Revision history projection extraction

Snapshot ordering and diff-line to navigable hunk projection now live in
`revision_history.rs`, separating the history model projection from the root
event handlers and pane rendering. Existing stable scene/snapshot identities
and hunk-range behavior are preserved.

`main.rs` is 41,918 lines and `revision_history.rs` is 49 lines. Serial
terminal `cargo check` passed in 7.92 seconds. Insertion/deletion hunk mapping
and inactive revision-pane rendering tests passed (0.00 and 0.72 seconds);
test compilation took 34.04 seconds. Formatting check passed. No full T4 run
or UAT package was started.

### Outline structural-dialog input extraction

Keyboard routing for bulk structural insertion and subtree type-conversion
dialogs now lives in `outline_operations.rs` with the structural operations
and validation it invokes. The event loop delegates to those typed handlers;
bulk dialog focus, input validation, conversion choice movement and Enter/Esc
behavior are unchanged.

`main.rs` is 41,964 lines and `outline_operations.rs` is 1,351 lines. Serial
terminal `cargo check` passed in 3.16 seconds. Bulk insertion, conversion
identity preservation and nested-section conversion tests passed (0.78, 0.72
and 0.70 seconds); test compilation took 27.23 seconds. Formatting check
passed. No full T4 run or UAT package was started.

### Reading annotations and reference navigation

Reading passage selection, annotation/bookmark listing, terminology listing
and jumps to saved annotations or bookmarks now reside in
`reference_workflow.rs`. These operations continue to use the pane-local
reading document and byte offset. The existing author workflow covering
annotation display, jump highlighting, bookmarks and bookmark navigation
passed (1/1; 0.63 s) after a serial test-target rebuild (1m48s); serial
`cargo check` passed in 5.43 s and formatting passed. No full T4 run or UAT
package was started.

### Write or Die dialogue routing extraction

Input handling for challenge setup, recovered-draft selection and recovered-
draft save dialogs now lives in `writing_challenge.rs` beside the challenge
state and lifecycle operations. The main event loop delegates only while one
of those challenge dialogs is active; keyboard behavior and challenge
semantics are unchanged.

`main.rs` is 42,052 lines; `writing_challenge.rs` is 1,136 lines. Serial
terminal `cargo check` passed in 3.02 seconds. Challenge completion/exit and
recovered-draft append tests passed (1.20 and 0.79 seconds); test compilation
took 27.44 seconds. Formatting check passed. No full T4 run or UAT package
was started.

### Reference annotation renderer extraction

The pure conversion from reference text and stored annotation byte ranges to
styled terminal `Text` now resides in `reference_pane.rs`, alongside the
reference rendering that consumes it. Range validation, stale annotation
handling, highlight precedence and visible styles are unchanged.

`main.rs` is 42,471 lines. Serial terminal `cargo check` passed in 7.09
seconds; `reading_render_styles_notes_and_ignores_stale_annotations` passed
(0.00 seconds; test compilation 24.15 seconds). A subsequent broad filter for
`reference` matched 40 tests: 37 passed, one ignored and two failed. The
failures were `keymap_proposal::proposal_and_reference_are_valid` (checked-in
generated proposal reference differs from current generated output) and
`tests::publication_import::ambiguous_cross_reference_target_phrase_creates_no_link_or_anchor`
(expected message substring missing). The latter also failed when rerun
alone. Neither failure touches the extracted renderer; both remain unresolved
and are recorded rather than hidden. This was not a T4 run. No UAT package
was started.

### Series storage adapter ownership

The series book-listing adapters and path-component validation have moved
from `main.rs` into `series_workflow.rs`. The series store remains the single
source of persisted membership and paths; pane rendering and project
transition use the subsystem boundary instead of local duplicate logic.

`main.rs` is 42,781 lines; `series_workflow.rs` is 851 lines. Serial terminal
`cargo check` passed in 5.34 seconds without warnings. Series create/select/
open and per-pane browsing regressions passed (1.45 and 0.71 seconds); test
compilation took 32.38 seconds. No full T4 run or UAT package was started.

### Continuous assembly buffer subsystem and test extraction

Stable scene-marker generation, assembly text formatting and parsing have
moved into `assembly_buffer.rs`. The previously inline assembly buffer test
now resides in `tests/assembly_buffer.rs`, preserving its identifier and
assertions. This separates the buffer-format contract from terminal event
handling and gives it an independently named test module.

`main.rs` is 42,668 lines; `assembly_buffer.rs` is 68 lines. Serial terminal
`cargo check` passed in 21.07 seconds. The moved
`continuous_assembly_buffer_round_trips_scene_text_and_rejects_marker_damage`
test passed (0.00 seconds); test compilation took 33.55 seconds. No full T4
run or UAT package was started.

### Series store adapters extraction

The terminal-specific adapters for listing series books and validating a new
book folder name now live in `series_workflow.rs` beside the series management
operations that consume them. Pane rendering and project transition code call
the series subsystem explicitly; the storage API and path validation rules
are unchanged.

`main.rs` is 42,781 lines and `series_workflow.rs` is 851 lines. Serial
terminal `cargo check` passed in 5.34 seconds without warnings. Series create,
select and open passed (1.45 seconds), as did independent series browsing
across panes (0.71 seconds); test compilation took 32.38 seconds. No full T4
run or UAT package was started.

### Per-pane rendering extraction

Search, Scene Cards, Outline preview, Scene Metadata, generic registered-list
and revision-difference pane rendering now live in `pane_rendering.rs`, which
already owned the non-focused pane layout and projections. The revision diff
presentation model was moved with its renderer. The workspace compositor
imports the revision renderer through the pane module, and the buffer workflow
uses the pane module's workspace-key helper. Terminal event routing and the
shared pane/buffer ownership model remain unchanged.

`main.rs` is 49,317 lines and `pane_rendering.rs` is 831 lines. Serial
`cargo check --locked --offline -p writers-ide-terminal` passed. The focused
TestBackend regression `tests::pane_identity::inactive_revision_pane_keeps_its_selected_snapshot_and_difference_visible`
passed 1/1. The production PTY workflow
`production_pty_independent_pane_buffers_external_reference_and_focus_workflow`
passed 1/1 in 209.49 seconds (test execution; binary build took 1m07s). This
slow production case is retained and recorded rather than rerun. No full T4
run or UAT package was started.

### Semantic manuscript rendering extraction

Terminal semantic-to-cell styling, editor row construction, wrapped-line/caret
measurement and inactive editor buffer projections now live in
`editor_workspace.rs` beside active editor rendering. Editor navigation code
imports the measured renderer directly; per-pane rendering imports only the
inactive-buffer projection. Test-only root imports preserve the existing
rendering test call sites. No formatting or document model semantics changed.

`main.rs` is 48,994 lines, `editor_workspace.rs` is 1,082 lines and
`pane_rendering.rs` is 832 lines. Serial terminal `cargo check --locked
--offline -p writers-ide-terminal` passed before adding test-only compatibility
imports; the targeted test build compiled the final state. The rendered-caret
unit test `tests::manuscript_editing::editor_wrap_metrics_match_the_rendered_caret_and_word_wrapping`
passed 1/1. The production PTY
`format_menu_unwraps_imported_prose_and_indents_visibly_in_a_real_pty` passed
1/1 in 10.17 seconds after a 25-second test-binary build. No T4 run or UAT
package was started.

### File dialogue rendering extraction

The shared file-browser overlay and its new-folder, new-project and text-import
preview dialogs now live in `file_dialog_rendering.rs`. The existing file
selection state, filesystem validation, destination mapping and import services
remain unchanged in their established owners. Workspace composition invokes
the same `draw_file_browser_overlay` entry point; this is a presentation
extraction only.

`main.rs` is 48,305 lines and `file_dialog_rendering.rs` is 694 lines. Serial
terminal `cargo check --locked --offline -p writers-ide-terminal` passed. The
production PTY `production_pty_creates_and_saves_a_new_external_text_document`
passed 1/1 in 10.97 seconds after a 1m02s test binary build; the Save As
folder workflow `save_as_new_folder_is_separate_cancellable_and_uses_the_project_title`
passed 1/1 in 26.25 seconds. No full T4 run or UAT package was started.

### Context help projection and overlay extraction

Contextual help content generation and its overlay renderer now live in
`help_rendering.rs`. The module reads the existing command registry, effective
shortcut resolver, current menu and pane/workspace state; it does not define a
parallel command/help catalogue. Existing application dispatch still creates
and closes the same `HelpPanel`, while the workspace compositor calls the
extracted renderer. This is a UI responsibility boundary, not a change to help
content or navigation behaviour.

`main.rs` is 47,951 lines and `help_rendering.rs` is 367 lines. Serial
`CARGO_BUILD_JOBS=1 cargo check --locked --offline -p writers-ide-terminal`
passed in 8.11 seconds. The existing author-visible rendering regression
`tests::interaction_and_commands::help_overlay_routes_to_menu_without_consuming_plain_slash`
passed 1/1; test-binary compilation took 58.97 seconds and execution took 0.71
seconds. Targeted rustfmt check took 2.32 seconds and peaked at 157,940 KiB RSS.
No full T4 run or UAT package was started.

### Writing progress and session statistics extraction

Writing-goal graph/week rows, challenge progress and Hall of Shame rows,
daily-writing totals, challenge/writing streaks, daily session rows, and
per-scene writing history now live in `writing_statistics.rs`. These are
projections over `WriterApp`/persisted session records; challenge execution,
configuration and recovery remain in `writing_challenge.rs`, and report
navigation/rendering remain in their current owners. No calculations or
acceptance assertions changed.

`main.rs` is 47,528 lines and `writing_statistics.rs` is 437 lines. Serial
terminal cargo check passed in 7.84 seconds. Existing regressions
`tests::analytics::scene_writing_analytics_report_focused_time_and_completed_productivity`
and `tests::interaction_and_commands::writing_challenge_graph_is_bounded_and_exposes_target_progress`
passed 1/1 each. The test suite recompiled in 2m01s after this source change;
the two test executions together took under one second. No full T4 run or UAT
package was started.

### Narrative entity analytics extraction

Plotline coverage/timeline/container progress, character coverage/timelines,
parallel character events/conflicts, and location coverage/transitions now live
in `analytics_entity_reports.rs`. The report browser and dispatch remain in
their existing owners, and report inputs still come from the existing
`story_app`/`story_analysis` models. Numerical formatting, denominators,
overlap semantics and drill-down row content are unchanged.

`main.rs` is 46,712 lines and `analytics_entity_reports.rs` is 812 lines.
Serial terminal cargo check passed in 11.15 seconds. Existing calculation
regressions `tests::analytics::plotline_coverage_reports_explicit_denominators_overlaps_and_absence`
and `tests::analytics::analytics_location_transitions_separate_scene_changes_and_unknown_boundaries`
passed 1/1 each; the test binary recompiled in 1m53s and the two tests
executed in under one second. No full T4 run or UAT package was started.

### Reference-pane content projections

The Reference Library's text projections now live in `reference_pane.rs` beside
its renderer. The extracted responsibilities include Outline, Scene Cards,
Timeline, search, manuscript, character, compile-diagnostic and compile-result
reference text; previewable compile-output lookup and validation; source-range
parsing; and reference-key helpers. Buffer ownership and annotations remain in
the existing pane/application state, while source data continues to come from
`story_app`, `story_document` and the existing Timeline/Character projections.

`main.rs` is 46,352 lines and `reference_pane.rs` is 501 lines. Serial
terminal cargo check passed in 8.22 seconds. Existing integration regressions
`tests::publication_import::compile_results_reference_shows_run_target_diagnostics_and_source`
and `tests::outline::empty_outline_reference_explains_first_structural_actions`
passed 1/1 each; test compilation took 1m43s and execution took 1.03s and
0.77s respectively. No full T4 run or UAT package was started.

### Project status, publication inclusion, and metadata analytics extraction

Scene status, manuscript/structural publication inclusion, structural custom
metadata completeness, stable metadata-owner resolution and owner drill-down
now live in `analytics_project_reports.rs`. The common percentage helper and
analytics navigation dispatcher remain shared at the application boundary;
this module has no duplicate data model or persistence path.

`main.rs` is 45,877 lines and `analytics_project_reports.rs` is 480 lines.
Serial terminal cargo check passed in 21.50 seconds during the first compile
of this increment. Existing metadata report tests
`tests::analytics::analytics_custom_metadata_reports_applicable_owner_denominators`
and `tests::analytics::analytics_required_metadata_reports_only_missing_applicable_owner_values`
passed 1/1 each; test compilation took 2m17s, and executions took 0.76s and
0.71s. No full T4 run or UAT package was started.

### POV and semantic content analytics extraction

POV distribution, manuscript-content composition, semantic prose-document
collection, figure/table and heading-hierarchy reports, and semantic image
alt-text/count helpers now live in `analytics_content_reports.rs`. Parsing uses
the existing `story_document::SemanticDocument`; publication and manuscript
models are not duplicated. The report dispatcher continues to assemble these
rows alongside other report families.

`main.rs` is 45,479 lines and `analytics_content_reports.rs` is 407 lines.
Serial terminal cargo check passed in 14.17 seconds after the final import
cleanup. Existing regressions `tests::analytics::analytics_semantic_media_counts_images_and_markdown_tables_without_inference`
and `tests::analytics::analytics_pov_distribution_reports_each_character_and_unassigned_scenes`
passed 1/1 each; test compilation took 2m08s and the executions took 0.00s and
1.23s. No full T4 run or UAT package was started.

### Structural progress and word-budget analytics extraction

Chapter progress, scene length and purpose, and hierarchical planned-vs-actual
word-budget projections now live in `analytics_structure_reports.rs`. These
functions reuse the current scene datasets, outline hierarchy and budget
allocation records. They remain report projections; the allocation engine and
persistence are unchanged.

`main.rs` is 45,085 lines and `analytics_structure_reports.rs` is 411 lines.
Serial terminal cargo check passed in 21.48 seconds. Existing regressions
`tests::analytics::analytics_hierarchical_word_budget_counts_descendants_and_modes`
and `tests::analytics::scene_length_report_uses_live_word_counts_and_handles_empty_manuscripts`
passed 1/1 each; test compilation took 1m35s and executions took 0.70s and
0.00s. No full T4 run or UAT package was started.

### Linguistic analytics adapter extraction

The terminal-specific readability projections for a single document, an active
selection and chapter descendants now live in `analytics_linguistic_reports.rs`.
They reuse `story_analysis` readability implementations and the existing
selection/document-language inputs; this extraction does not add or change
linguistic metrics.

`main.rs` is 44,989 lines and `analytics_linguistic_reports.rs` is 113 lines.
Serial terminal cargo check passed in 20.25 seconds. Existing regressions
`tests::analytics::analytics_readability_uses_unsaved_buffers_and_document_language_overrides`
and `tests::analytics::analytics_chapter_readability_aggregates_descendants_by_effective_language`
passed 1/1 each; test compilation took 1m59s and execution took 0.73s and
0.00s. No full T4 run or UAT package was started.

### Continuity report extraction

The terminal-facing continuity report projection now lives in
`analytics_continuity_report.rs`. It continues to call the existing continuity
and chronology analysis services and emits the same stable scene/event IDs used
by current report drill-down. Analysis logic, persistence and navigation state
were not changed.

`main.rs` is 44,861 lines and `analytics_continuity_report.rs` is 136 lines.
Serial terminal cargo check passed (0.36 seconds incremental). The existing
integration test `tests::analytics::analytics_continuity_exposes_explicit_results_and_stable_navigation_targets`
passed 1/1; test compilation took 2m23s and execution took 1.17s. No full T4
run or UAT package was started.

### Issue and research coverage analytics extraction

Issue status/scene association and research citation coverage rows now live in
`analytics_coverage_reports.rs`. The report source remains the existing
application API and the output retains explicit denominators and scene IDs for
drill-down.

`main.rs` is 44,739 lines and `analytics_coverage_reports.rs` is 130 lines.
Serial terminal cargo check passed in 19.48 seconds. Existing regressions
`tests::analytics::analytics_issue_report_counts_statuses_and_identifies_linked_scenes`
and `tests::analytics::analytics_research_coverage_counts_only_explicit_citations_and_lists_scenes`
passed 1/1 each; test compilation took 2m28s and executions took 0.62s each.
No full T4 run or UAT package was started.

### Analytics workspace assembly extraction

The manuscript analytics overview and per-pane report row assembly now live in
`analytics_workspace.rs`, with detailed calculations remaining in their
focused report modules. The existing Analytics pane's selection, expanded
categories, filters and scene/entity navigation are unchanged; this is an
application workspace projection boundary, not a new report implementation.

`main.rs` is 44,210 lines and `analytics_workspace.rs` is 537 lines. Serial
terminal cargo check passed in 13.10 seconds. Existing regressions
`tests::analytics::inactive_analytics_pane_uses_its_own_selection_snapshot_and_expansion`
and `tests::analytics::terminal_chronology_settings_and_scene_time_are_optional_and_persistent`
passed 1/1 each; test compilation took 2m09s and executions took 0.71s and
0.70s. No full T4 run or UAT package was started.

### Write or Die configuration and recovery persistence extraction

Challenge settings validation/save/load, isolated recovery-draft enumeration,
identity validation, safe removal and draft listing now live beside challenge
lifecycle in `writing_challenge.rs`. Existing project-managed-directory and
atomic persistence protections are reused. Runtime challenge state, UI flows,
recovery choices and record formats are unchanged.

`main.rs` is 44,058 lines and `writing_challenge.rs` is 874 lines. Serial
terminal cargo check passed in 7.60 seconds. Existing persistence regressions
`tests::project_lifecycle::isolated_challenge_draft_is_recoverable_after_project_reopen`
and `project_persistence_tests::save_key_checkpoints_active_challenge_without_saving_project`
passed 1/1 each; test compilation took 1m33s and executions took 0.75s and
1.61s. No full T4 run or UAT package was started.

### Command-palette interaction extraction

Palette alias/prefix parsing, argument-dialog setup, registered invocation,
view-target mapping and keyboard navigation now live in `command_palette.rs`.
Command definitions remain in `command_registry.rs`; actual command execution
continues through the existing `AppState` dispatch service. This preserves
IDs, aliases, shortcuts and plugin command routing.

`main.rs` is 43,806 lines and `command_palette.rs` is 264 lines. Serial
terminal cargo check passed in 26.61 seconds. Existing interaction regression
`tests::interaction_and_commands::command_palette_searches_aliases_and_preserves_argument_prompts`
passed 1/1; test compilation took 1m38s and execution took 0.69s. No full T4
run or UAT package was started.

### Window-prefix keyboard routing extraction

The global multi-pane prefix handler now lives in `pane_management.rs` with
focus, split, close, maximise and layout operations. The root key loop continues
to identify the prefix and delegate its next keystroke to the same handler;
shortcut IDs, actions, status text and cancellation paths are unchanged.

`main.rs` is 43,705 lines and `pane_management.rs` is 2,174 lines. Serial
terminal cargo check passed in 11.88 seconds. Existing key-routing regressions
`tests::pane_identity::window_prefix_activates_from_every_nonmodal_workspace`
and `tests::interaction_and_commands::window_prefix_p_opens_a_selectable_layout_dialog_and_enter_loads_it`
passed 1/1 each; test compilation took 2m00s and executions took 1.15s and
0.91s. No full T4 run or UAT package was started.

### Backup failure interaction extraction

The key-state handler for in-progress and failed required backups now lives in
`project_lifecycle_workflow.rs`, next to save/close/quit transitions. It
retains explicit retry, cancel and continue-without-backup choices and the
existing guard against starting concurrent backup writers. The handler still
feeds the same application lifecycle flags consumed by the root event loop.

`main.rs` is 43,623 lines and `project_lifecycle_workflow.rs` is 704 lines.
Serial terminal cargo check passed in 19.42 seconds. The existing regression
`tests::pane_identity::backup_failure_override_precedes_stale_focus_key_guard`
passed 1/1; test compilation took 2m03s and execution took 0.69s. No full T4
run or UAT package was started.

### Manuscript-status dialogue extraction

Manuscript-status settings open/save lifecycle, keyboard editing and overlay
rendering now live in `manuscript_status_dialog.rs`. `main.rs` routes to this
handler only while the dialogue is active, and the workspace compositor keeps
calling the same overlay. Status persistence still uses the existing
`WriterApp` API.

`main.rs` is 43,418 lines and `manuscript_status_dialog.rs` is 227 lines.
Serial terminal cargo check passed in 7.95 seconds. The production PTY
`manuscript_status_choices_are_configurable_through_the_production_pty` passed
1/1 in 23.85 seconds using the current working-tree PTY harness; that harness
file was already user-modified and was not staged or committed. No full T4 run
or UAT package was started.

### Story-link target and series helper extraction

Entity and scene target choices, searchable link/event filters, and terminal
link-kind parsing now live in `series_workflow.rs`, the subsystem that creates
and edits these links. Cross-reference and reading-link callers continue to
use the same helper results, and all mutations still pass through existing
application services.

`main.rs` is 43,315 lines and `series_workflow.rs` is 816 lines. Serial
terminal cargo check passed in 8.26 seconds. Existing regressions
`tests::interaction_and_commands::story_link_form_selects_existing_entities_from_a_searchable_list`
and `tests::narrative_entities::reading_entity_link_can_navigate_to_story_character`
passed 1/1 each; test compilation took 1m59s and executions took 0.71s and
0.62s. No full T4 run or UAT package was started.

### Narrative entity type adapters extraction

Text-to-domain conversion for story-bible entity kinds, stable entity
references, manuscript status, and character participation roles now lives in
`narrative_entity_types.rs`. These helpers remain thin adapters to existing
`story_core` types and do not define a parallel set of entity kinds or labels.

`main.rs` is 43,252 lines and `narrative_entity_types.rs` is 84 lines. Serial
terminal cargo check passed in 17.49 seconds. Existing workflow regressions
`tests::narrative_entities::character_cast_supports_role_custom_category_and_alias_search_groups`
and `tests::interaction_and_commands::story_link_form_selects_existing_entities_from_a_searchable_list`
passed 1/1 each; test compilation took 2m43s and executions took 1.01s and
0.72s. No full T4 run or UAT package was started.

### Workspace row projection extraction

The workspace-to-row projection match has moved to `workspace_projection.rs`.
This isolates the author-visible row model for outline, series, research,
characters, chronology, analytics and other workspaces from the event loop and
workspace compositor. Existing workspace functions and command routing remain
the call surface; the extraction changes module ownership, not row semantics.

`main.rs` is now 42,908 lines; `workspace_projection.rs` is 347 lines. The
serial terminal `cargo check` passed in 7.99 seconds. The representative
analytics workspace projection test and outline collapse/expand persistence
test passed (2/2; 0.00 and 0.79 seconds). The test binary compiled in 1m12s.
No full T4 run or UAT package was started.

### Selection picker input extraction

Keyboard handling for the character-choice, scene-status, Unicode-scope and
scene-open pickers now resides in `selection_dialogs.rs`. The application
event loop delegates those modal states and continues normal routing when no
picker is active. The existing picker state, completion operations and
messages are unchanged.

`main.rs` is 42,815 lines and `selection_dialogs.rs` is 106 lines. Serial
terminal `cargo check` passed in 7.86 seconds. Existing character-choice and
Unicode-scope author-workflow tests passed 1/1 each (0.96 and 1.08 seconds);
test compilation took 34.73 seconds. Formatting and scoped diff checks passed.
No full T4 run or UAT package was started.

### File browser and import-selection helpers extraction

File-browser entry enumeration and purpose-specific filtering, directory
selection state, ancestor calculation, safe filename/destination validation,
and text-preview-to-staging conversion now live in
`file_browser_workflow.rs`. The terminal continues to use the same helper
contracts for imports and file selection. Existing browser behavior and
Scrivener source-protection checks are unchanged; this extraction establishes
a clearer boundary beside the file-browser lifecycle and export workflows.

`main.rs` is 40,202 lines and `file_browser_workflow.rs` is 593 lines. Serial
`cargo check -p writers-ide-terminal` passed in 0.32 seconds incrementally.
Focused terminal tests passed: nine `file_browser` tests (4.96 seconds),
`tests::outline::scrivener_destination_validation_rejects_source_subtree_and_collisions`
(1/1), and
`tests::publication_import::normal_scrivener_browser_f5_imports_selected_project_without_review_confirmation`
(1/1, 1.43 seconds). Test compilation took 38.69 seconds. A first test-filter
attempt matched zero tests because Cargo's test filter is a literal substring;
the corrected commands above executed the intended cases. A repository-wide
diff check was not used as a gate because unrelated pre-existing user changes
contain trailing whitespace; only the changed Rust files were formatted and
checked. No full T4 run or UAT package was started.

### Write or Die timing, penalty and command helpers extraction

Challenge countdown/status formatting, Kamikaze warning calculation, semantic
whole-word deletion, challenge-boundary handling, taunt interpolation and
command parsing now live in `writing_challenge.rs` with the challenge lifecycle
and recovery code. The event loop, workspace renderer and existing tests call
the same functions; command syntax and challenge behavior are unchanged.

`main.rs` is 39,958 lines and `writing_challenge.rs` is 1,399 lines. Serial
terminal `cargo check` passed in 7.46 seconds. Focused challenge tests passed
11/11 in 7.10 seconds (test compilation 32.78 seconds). The production PTY
`write_or_die_setup_is_discoverable_and_starts_from_the_production_pty`
passed 1/1 in 14.79 seconds (PTY target compilation 51.41 seconds). Rustfmt
check passed for the two changed Rust files. No full T4 run or UAT package was
started.

### Plugin proposal presentation extraction

Plugin proposal and local-AI result/status rendering now resides in the
dedicated `plugin_proposal_rendering.rs` module. Proposal validation,
staleness checks and application remain in `plugin_proposals.rs`; the
terminal root imports the same presentation functions used by existing
dispatch paths. This separates review presentation from mutation logic without
changing plugin IDs, proposals, permissions, messages or Undo behavior.

`main.rs` is 39,445 lines, `plugin_proposals.rs` is 663 lines and the new
`plugin_proposal_rendering.rs` is 486 lines. Serial terminal `cargo check`
passed in 7.40 seconds. Focused plugin unit tests passed 14/14 in 6.34 seconds
(test compilation 29.58 seconds). The production PTY
`production_pty_runs_external_plugin_and_restores_authoring_terminal`
passed 1/1 in 48.40 seconds (target compilation 36.86 seconds).

A second attempted PTY,
`production_pty_previews_and_applies_undoable_plugin_buffer_insertion`,
failed before reaching plugin insertion, at the Characters-menu search
assertion in `apps/terminal/tests/pty_smoke.py` (160.63 seconds). The Rust PTY
test file has pre-existing user modifications and was neither changed nor
staged in this increment. The failure's cause remains unverified and is
recorded as an unresolved author-workflow regression; it is not evidence
against the extracted plugin rendering. No full T4 run or UAT package was
started.

### Plugin capture and permission helper ownership follow-up

The plugin proposal workflow now owns focused outline-parent capture,
approved child-type validation and selected metadata-owner identity. Plugin
command selection owns permission prompt wording. The shared sanitizer for
plugin-controlled status and preview text lives with plugin proposal
presentation. This removes root-level ownership of helpers that were only
supporting these plugin workflows.

After these ownership moves, `main.rs` is 39,331 lines;
`plugin_proposals.rs` is 743 lines; `plugin_proposal_rendering.rs` is 494
lines; and `plugin_commands.rs` is 349 lines. Serial terminal cargo check
passed in 7.40 seconds; all 14 focused `plugin_` unit tests passed in 6.14
seconds. The production plugin execution PTY recorded above passed before
these final helper-ownership moves; the PTY insertion test still fails at the
separate Characters-menu search assertion before plugin insertion. No T4 run
or UAT package was started.

### External plugin invocation/runtime decomposition

Plugin request capture and construction moved to `plugin_invocation.rs`;
external execution, terminal handoff, worker lifecycle and validated response
handling remain together in `plugin_runtime.rs`. The boundary preserves the
versioned host invocation, explicit project/buffer revision capture, permission
checks and proposal-review path. The configuration dialogue now refers to the
runtime-owned pending request type rather than a root-local struct.

`main.rs` is 37,950 lines; `plugin_invocation.rs` is 581 lines and
`plugin_runtime.rs` is 852 lines. Terminal cargo check passed in 37.57
seconds. Focused plugin tests passed 14/14 in 6.18 seconds (test compilation
36.77 seconds). The production PTY
`production_pty_runs_external_plugin_and_restores_authoring_terminal`
passed 1/1 in 34.81 seconds (PTY target compilation 31.42 seconds). Rustfmt
check passed for changed Rust modules. Existing plugin proposals, permission
prompts, command IDs and plugin API are unchanged. No full T4 run or UAT
package was started.

### Menu and command-palette overlay rendering extraction

The main-menu dropdown, command-palette overlay, command-row presentation,
dynamic shortcut display and display-cell truncation now live in
`menu_overlays.rs`. Menu selection and command dispatch remain in the
existing workflow/registry modules; the root still composes these renderers
when drawing the application frame.

`main.rs` is 37,546 lines and `menu_overlays.rs` is 429 lines.
Serial terminal cargo check passed in 7.52 seconds. Five focused command
palette unit tests passed (3.99 seconds), and the menu-row/shortcut/Unicode
truncation test passed (1/1, 0.70 seconds; test binary compilation 34.93
seconds).

Two production PTY checks failed after the menu extraction, with causes not
established. `full_screen_terminal_opens_menu_resizes_and_exits_in_a_real_pty`
failed at a later Reference-pane idle-Escape restoration assertion (18.63
seconds); `edit_menu_is_visible_and_selection_commands_dispatch_from_writing_mode_in_a_pty`
failed when its Select Paragraph action did not dispatch (22.41 seconds).
The latter test is an author-added, uncommitted case in the pre-existing
modified `pty_smoke.rs`; it was not changed or staged. Menu rendering and
dispatch code were moved without intended behavior changes, but these failures
remain open for focused diagnosis. No full T4 run or UAT package was started.

### Proofreading projection and suggestion rendering extraction

Project-level spelling collection, occurrence-to-pane text projections,
spelling review detail formatting, action cycling and the suggestion/scope
picker renderer now live in `proofreading_workflow.rs`. Existing provider
calls, pane-owned source identity, finding navigation and correction logic
remain in the same proofreading subsystem; no behavior or provider contract
was changed.

Serial terminal cargo check passed in 7.49 seconds. Focused unit regressions
`spelling_navigation_follows_each_finding_and_clears_highlight_on_escape` and
`terminal_spellcheck_uses_local_wordlist_without_changing_prose` passed (1/1
each, 0.73 and 0.71 seconds; test-binary compilation 39.03 seconds). The
production PTY `production_pty_grammar_activity_preserves_unfocused_outline_selection`
passed (1/1, 27.84 seconds; target compilation 1m14s). Formatting and scoped
diff checks passed.

The measured package formatting check `cargo fmt -p writers-ide-terminal --
--check` used 152,252 KiB peak RSS, 3.59 seconds elapsed, and exited 0. This is
the current post-extraction measurement; historical initial memory exhaustion
is recorded in the baseline section above. No full T4 run or UAT package was
started.

### Unicode review projection extraction

Unicode scope labels, policy choice mapping, finding generation and review text
projection now live in `unicode_workflow.rs` alongside scan and correction
lifecycle. Terminal menu/state handlers call these shared workflow helpers;
Unicode policy and normalization behavior remain unchanged.

Serial terminal cargo check passed in 7.37 seconds (the only subsequent change
was narrowing test-only imports). Focused unit regressions
`unicode_inspection_scopes_respect_the_selected_outline_branch` and
`unicode_policy_dialog_saves_language_override_and_applies_explicit_insertion_policy`
passed (1/1 each, 0.72 and 0.69 seconds; test-binary compilation 35.18
seconds). Production PTY
`inspect_unicode_normalises_only_the_explicit_occurrence_through_the_production_pty`
passed (1/1, 8.97 seconds; target compilation 1m09s). Formatting and scoped
diff checks passed. No full T4 or UAT package was started.

### Recent-project picker workflow extraction

The recent-project history reader and picker open/navigation transitions now
live in `project_transition_workflow.rs` with project-switch and import
workflows. The root and project lifecycle handlers use the same reader for
startup, open-anyway checks and history display; the file format, bounds,
deduplication and missing-project behavior are unchanged.

Serial terminal cargo check passed in 8.16 seconds. Focused unit regressions
`recent_project_history_is_deduplicated_bounded_and_most_recent_first` and
`recent_project_picker_opens_selected_project_and_updates_history` passed
(1/1 each, 8.54 and 2.09 seconds; test-binary compilation 30.75 seconds).
Production PTY `recent_projects_opens_the_selected_book_from_the_production_menu_pty`
passed (1/1, 6.53 seconds; target compilation 57.69 seconds). Formatting and
scoped diff checks passed. No full T4 or UAT package was started.

### Thesaurus data discovery extraction

Thesaurus locale normalization, configured-data override handling and system
MyThes file discovery now reside in `proofreading_workflow.rs` with the
existing spell and grammar workflow. Both the production dialogue and unit
test resolver use this implementation; fallback order and user-facing notes
are unchanged.

Serial terminal cargo check passed in 8.93 seconds. The focused unit
`thesaurus_lookup_is_review_menu_discoverable_and_uses_local_locale_fallbacks`
passed (1/1, 0.01 seconds; test-binary compilation 40.62 seconds). Production
PTY `selected_text_thesaurus_can_replace_and_reopen_manuscript_text_in_a_real_pty`
passed (1/1, 36.72 seconds; target compilation 1m05s). Formatting and scoped
diff checks passed. No full T4 or UAT package was started.

### Recent-project picker rendering extraction

The recent-project picker overlay now lives in
`project_transition_rendering.rs`, separated from project-switch/import
transitions and from the root composition module. The renderer consumes the
existing picker state and shared display truncation helper; its layout,
availability indication, keyboard guidance and selection behavior are
unchanged.

Serial `cargo check -p writers-ide-terminal` passed in 8.04 seconds. The
production PTY workflow
`recent_projects_opens_the_selected_book_from_the_production_menu_pty` passed
(1/1, 6.04 seconds; test-binary compilation 29.65 seconds). Formatting and
scoped diff checks passed. This extraction does not independently test every
project-transition path; no full T4 run or UAT package was started.

### Saved-layout picker rendering extraction

The saved workspace-layout picker renderer now resides in
`pane_layout_rendering.rs`; layout persistence and loading remain in the
existing pane-management workflow. The terminal crate test target compiled,
but the focused production PTY
`named_window_layouts_save_and_load_through_the_real_view_menu` failed before
the picker was opened: its View-menu journey could not find the expected “Save
Layout” item. The failure occurs before the extracted renderer executes, so it
does not establish a renderer regression; the menu/command-path discrepancy
remains unresolved and is recorded rather than hidden. The PTY test source has
pre-existing author modifications and was not changed or staged. No full T4
run or UAT package was started.

### Planning-board interaction extraction

Planning-board viewport bounds, canvas/world coordinate transforms, pan/zoom
updates and mouse selection/drag persistence now live together in
`planning_board_interaction.rs`. Rendering remains in `workspace_rendering.rs`
and board persistence continues through `WriterApp`; the extraction creates a
clear interaction boundary without a second storage path.

Serial focused unit tests `planning_board_mouse_click_and_drag_move_only_the_selected_card`
and `planning_board_mouse_wheel_pans_and_control_wheel_zooms` passed (2/2,
1.54 seconds; test-binary compilation 1m43s). Serial terminal crate check
passed in 17.80 seconds. Formatting and scoped diff checks passed. No
production PTY case currently exercises planning-board pointer operations, so
author-visible pointer handling has unit coverage but lacks an end-to-end PTY
journey. No full T4 run or UAT package was started.

### Unicode dialogue rendering extraction

The pasted-text review, Unicode inspection-scope picker and Unicode policy
dialog renderers now live in `unicode_dialog_rendering.rs`; scan, policy
selection and correction workflows remain in `unicode_workflow.rs`. The
dialogues use the existing policy labels and review state without changing
normalisation behavior.

Focused unit test
`unicode_policy_dialog_saves_language_override_and_applies_explicit_insertion_policy`
passed (1/1, 0.74 seconds; serial test-target compilation 2m21s). Production
PTY `inspect_unicode_normalises_only_the_explicit_occurrence_through_the_production_pty`
passed (1/1, 7.02 seconds). Formatting and scoped diff checks passed. No full
T4 run or UAT package was started.

### Tutorial content extraction

Static tutorial lesson text, action labels and per-lesson required-action
definitions now live in `tutorial_content.rs`; onboarding persistence remains
in `onboarding.rs`, while session transitions and input recognition remain
with their current workflow owners. This separates the lesson content model
from the terminal root without changing its content or progress format.

The focused tutorial unit group executed 18 tests: 17 passed and one,
`guided_tutorial_requires_real_actions_and_resumes_at_the_current_lesson_context`,
failed on the existing assertion that a successful search advances the stored
lesson from step 4 to step 5. Repeating that test alone reproduced the same
failure; the extraction did not alter search or tutorial progression logic.
That behavior remains unresolved. Production PTY
`first_run_tutorial_navigation_and_resume_work_through_a_real_pty` passed
(1/1, 37.72 seconds; target compilation 35.95 seconds). No full T4 run or UAT
package was started.

### Tutorial input and progress-query extraction

Tutorial progress queries, contextual hints, key recognition and expected-key
validation now live in `tutorial_interaction.rs`, separate from the static
lesson content module. The input dispatcher continues to call the same
helpers; the editor span coalescing helper remains owned by
`editor_workspace.rs` after the boundary review identified it as editor
rendering behavior.

Focused unit `tutorial_shows_one_actionable_task_and_only_offers_next_when_complete`
passed (1/1, 1.45 seconds; test-target compilation 1m11s). The production PTY
`first_run_tutorial_navigation_and_resume_work_through_a_real_pty` passed
(1/1, 37.77 seconds). The separately documented reproducible search-lesson
progression assertion remains unresolved. Formatting and scoped diff checks
passed; no full T4 run or UAT package was started.

### Series dialogue rendering extraction

Book-type selection, series-book removal confirmation and the series form
renderer now live in `series_dialog_rendering.rs`. Series command handling,
choice filtering and persistence remain in `series_workflow.rs`; this keeps
the extracted module on the presentation side of that boundary.

Focused unit `series_menu_commands_create_select_and_open_a_new_book` passed
(1/1, 1.42 seconds; test-target compilation 1m09s). Formatting and scoped diff
checks passed. No dedicated production PTY case currently covers series-form
entry; the existing production command path is covered by the unit journey.
No full T4 run or UAT package was started.

### Proofreading review projection extraction

The shared text projection for proofreading findings and review notes now lives
in `proofreading_workflow.rs` beside finding lifecycle and pane updates. The
grammar worker, workspace and existing tests use that same projection; no
diagnostic contents or navigation behavior changed.

Focused unit `grammar_report_acceptance_uses_the_editor_undo_stack_and_ignores_once`
passed (1/1, 8.95 seconds; test-target compilation 1m28s). Formatting and
scoped diff checks passed. No production PTY rerun was needed for this pure
projection move; no full T4 run or UAT package was started.

### Scrivener import projection extraction

Binder-path display, destination labels and the import-details projection now
live in `scrivener_import_projection.rs`. The mapping-error message is owned by
`project_transition_workflow.rs`, where import decisions are applied; the
workspace projection and import workflow share the same binder-path helper.

Production PTY `scrivener_import_to_edit_reopen_and_compile_works_through_the_production_pty`
passed (1/1, 33.67 seconds; test-binary compilation 27.55 seconds). Formatting
and scoped diff checks passed. No full T4 run or UAT package was started.

### Outline ordering helper extraction

Recursive manuscript ordering and structural-descendant checks now live in
`outline_operations.rs`, where bulk operations and hierarchy projections use
the same deterministic traversal and identity checks. The root and
`outline_projection.rs` consume these shared helpers; database ordering and
the approved hierarchy rules are unchanged.

Focused hierarchy regression
`outline_reordering_allows_sections_under_chapters_per_the_approved_matrix`
passed (1/1, 0.71 seconds; test-target compilation 1m29s). Formatting and
scoped diff checks passed. No full T4 run or UAT package was started.

### Shared workflow helper ownership

The reusable series-command field parser now belongs to `series_workflow.rs`,
plugin extraction proposal row formatting belongs to `plugin_proposals.rs`,
and the shared one-decimal analytics percentage formatter belongs to
`analytics_report_model.rs`. Their existing callers use the owner modules;
the analytics model now also has a focused rounding/zero-denominator test.

Focused tests passed: percentage formatting (1/1, 0.00 seconds), series menu
create/select/open (1/1, 1.42 seconds), and proposal status/evidence rows
(1/1, 0.61 seconds). The shared test target compiled serially in 1m13s.
Formatting and scoped diff checks passed. No full T4 run or UAT package was
started.

### Shared pane framing ownership

The focus-sensitive pane border/style builder now belongs to
`pane_rendering.rs`; file-browser region framing belongs to
`file_dialog_rendering.rs`. Workspace, editor, reference and character views
continue using the same double-border focus treatment through the pane
renderer.

Focused unit `pane_frames_follow_keyboard_focus_and_survive_narrow_viewports`
passed (1/1, 0.94 seconds; test-target compilation 1m17s). Production PTY
`production_pty_independent_pane_buffers_external_reference_and_focus_workflow`
passed (1/1, 179.71 seconds). The PTY is unusually slow and should not be
repeated for routine changes that do not affect pane focus behavior. Formatting
and scoped diff checks passed. No full T4 run or UAT package was started.

### Character and scene-card reference projections

Character dossier-to-reference text now lives with the character workspace
projection, and scene-card reference text lives with Scene Cards rendering.
Existing session lifecycle and pane-management callers use these owning
modules; the service lookups and displayed fields are unchanged. This moves
workspace presentation out of the composition root without creating another
shared presentation layer.

Focused test `scene_card_reference_follows_context_until_pinned_and_restores_mode`
passed (1/1, 0.76 seconds). The terminal test target compiled serially in 1m28s.
No production PTY or full T4 run was needed for this non-interactive projection
move; no UAT package was started.

### Project and buffer persistence boundary

The save-buffer, manuscript flush, project save, baseline validation, and
discard-transition methods now live in `project_persistence.rs` as an
`AppState` extension. File selection and command dispatch remain in their
existing owners; persistence decisions and dirty-buffer invariants are kept
together. No save semantics or command routing were changed.

All 43 tests in `project_persistence_tests` passed (56.92 seconds; terminal
test-target compilation 2m10s, serial Cargo build). This covers project save,
Save As, external conflicts, dirty documents, scratch, assemblies, recovery,
discard, close and quit paths. Formatting passed after the move. No full T4
run or UAT package was started.

### Onboarding and tutorial lifecycle

Welcome flow, tutorial progress recording, resume/context restoration, and
completion/exit transitions now live in `tutorial_workflow.rs`. The tutorial
content definitions and pure navigation projections remain in their existing
modules. The terminal root continues routing the same commands to these
`AppState` methods.

Focused tests `tutorial_welcome_offers_two_tracks_skip_and_resume` and
`help_menu_resumes_active_tutorial_without_losing_edits` passed (1/1 each;
second test 1.53 seconds). The terminal test target compiled serially in 1m43s.
Formatting and compilation are checked for the extracted module. No full T4
run or UAT package was started.

### Outliner preference workflows

Outliner column ordering, presets, widths, saved views, presentation sorting
and filter selection now live in `outline_preferences.rs`. The extracted
methods own display preference transitions; hierarchy mutations and row
projection remain in their existing modules. Existing command IDs and dialog
routes are unchanged.

Focused test `named_outliner_views_roundtrip_custom_column_and_sort_field_ids`
passed (1/1, 0.00 seconds; terminal test-target compilation 2m23s, serial
Cargo build). Formatting and non-test compilation are checked for the module.
No full T4 run or UAT package was started.

### Continuous editing workspace assembly

The terminal's selection-ordered continuous-view opening, source-buffer
preparation and container opening transitions now live in
`continuous_editing_workflow.rs`. This keeps continuous-session assembly
separate from per-keystroke editor operations and pane rendering while
preserving the existing live-buffer identities and source ordering.

Focused test `selected_scenes_open_as_ordered_live_continuous_documents`
passed (1/1, 0.98 seconds; serial test-target compilation 2m22s). Formatting
and non-test compilation are checked for the extraction. No full T4 run or UAT
package was started.

### Outline movement workflow

Move-destination discovery, hierarchy validation, insertion positions, and
post-move selection/reveal transitions now live in
`outline_movement_workflow.rs`. This groups the UI-facing move workflow while
delegating persistent subtree changes to the existing application/storage
services. Rename, creation and deletion workflows remain separate.

Focused tests `outline_scene_move_expands_destination_and_keeps_moved_scene_selected`
and `outline_move_to_reparents_a_chapter_branch_and_preserves_its_scene_content`
passed (1/1 each; 0.72 and 1.47 seconds). Serial test-target compilation took
2m04s. Formatting and non-test compilation are checked. No full T4 run or UAT
package was started.

### Pointer interaction boundary

Editor and external-reference pointer-to-document position mapping, plus
authoring mouse selection/cursor routing, now live in `pointer_interaction.rs`.
The implementation continues to resolve the focused pane's stable buffer and
uses its existing semantic projection before moving the cursor. The event loop
still owns terminal polling and invokes this handler.

Focused test `manuscript_mouse_position_is_resolved_for_any_focused_pane`
passed (1/1, 0.73 seconds; serial test-target compilation 2m06s). Formatting
and non-test compilation are checked. No full T4 run or UAT package was started.

### Destructive-action dialogue routing

The confirm/cancel key transitions for removing or restoring series books,
structural nodes, prose documents, scenes and references now live in
`destructive_action_dialogs.rs`. The central dispatcher retains event priority
and delegates only after applying its existing confirmation-key normalization.
Persistence and recovery remain in their established services.

Focused tests `chapter_removal_dialog_previews_compile_impact_and_actions_at_80x24`
and `empty_chapter_removal_and_restoration_are_visible_and_recoverable` passed
(1/1 each; 0.69 and 0.74 seconds; terminal test-target compilation 1m20s,
serial). Formatting and non-test compilation are checked. No full T4 run or UAT
package was started.

Removal confirmation rendering now lives in `destructive_action_rendering.rs`,
separate from the key-transition handler. The renderer consumes the existing
pending-dialog state and leaves all destructive operations with the previously
extracted handler and persistence/application services.

The rendered structural-removal acceptance test
`chapter_removal_dialog_previews_compile_impact_and_actions_at_80x24` passed
(1/1, 0.71 seconds; serial test-target compilation 1m57s). Formatting and
non-test compilation are checked. No full T4 run or UAT package was started.

### Outline structural edit workflows

Outline creation, rename, title-field editing, recoverable removal, selected
subtree grouping/ungrouping, clipboard-source selection and duplication now
live in `outline_structure_workflow.rs`. They share one ownership boundary for
structural edit initiation while calling the established application services
for persistent changes.

Focused tests `outline_commands_create_move_rename_and_preserve_scene_content`
and `populated_chapter_removal_rehomes_scenes_by_default_and_recovers_subtree`
passed (1/1 each; 0.70 and 0.76 seconds; serial test-target compilation
1m21s). Formatting and non-test compilation are checked. No full T4 run or UAT
package was started.

Tutorial-owned modal key policy now routes through `tutorial_workflow.rs` as
well. The extracted handler returns whether tutorial policy consumed the key;
keys that represent the lesson's expected author action continue through the
existing application dispatcher. This preserves key priority without copying
command behavior into the tutorial module.

Focused tests `active_tutorial_allows_arrow_navigation_to_help_resume_command`
and `tutorial_modal_uses_enter_for_progress_and_never_leaks_f6_to_workspace`
passed (1/1 each; 1.37 and 1.59 seconds; serial test-target compilation
2m16s). Formatting and non-test compilation are checked. No full T4 run or UAT
package was started.

### Analytics author workflows

Analysis export selection, saved-report creation/editing and report execution
coordination now live in `analytics_workflow.rs`. Report definitions,
calculations and rendering remain in the analysis/report modules; this module
owns dialogue completion and stable result selection through `WriterApp`.

Focused test `saved_custom_report_supports_multiple_filters_and_drills_down_by_scene_identity`
passed (1/1, 0.75 seconds; serial test-target compilation 1m31s). Formatting
and non-test compilation are checked. No full T4 run or UAT package was
started.

### Keybinding legacy command ownership

The compatibility command forms for keybinding manager/list, project and user
shortcut set/remove/reset, and keymap context changes now route through
`keybinding_dialog.rs`, beside the interactive keybinding manager and its
keymap service calls. Find-panel command routing remains in the central
dispatcher. This removes a keybinding-specific block from the legacy palette
handler while preserving the established command strings and IDs.

Focused tests `keybinding_manager_shows_author_facing_command_names` and
`command_shortcuts_load_from_registry_and_dispatch_without_replacing_slash_input`
passed (1/1 each; 0.80 and 0.74 seconds; serial test-target compilation
1m55s). Formatting and non-test compilation are checked. No full T4 run or UAT
package was started.

### Command macro workflow ownership

Command-macro recording, persistence, replay validation and legacy command
entry points now live in `editor_macro_workflow.rs`. Replay continues through
registered command IDs and the common dispatcher; macro state remains attached
to the project/editor tools state.

Focused tests `command_macros_record_registry_ids_persist_and_replay_via_dispatcher`
and `command_macro_rejects_a_stale_registry_invocation_before_running_steps`
passed (1/1 each; 0.79 and 0.71 seconds; serial test-target compilation
2m15s). Formatting and non-test compilation are checked. No full T4 run or UAT
package was started.

### Named pane-layout workflow

Named layout storage and selection now live in `pane_layout_workflow.rs`. The
module reads/writes the existing session representation and uses `pane_layout`
validation before applying a layout. It does not own pane rendering or alter
document buffer identities.

Focused tests `named_window_layouts_persist_split_tree_and_reconnect_views_by_source_key`
and `window_prefix_p_opens_a_selectable_layout_dialog_and_enter_loads_it`
passed (1/1 each; 0.70 and 0.75 seconds; serial test-target compilation
2m50s). Formatting and non-test compilation are checked. No full T4 run or UAT
package was started.

### Narrative-entity command workflow

The character, relationship, location, plotline-association and story-issue
branches of the legacy palette dispatcher now live in
`narrative_entity_command_workflow.rs`. The adapter returns whether it handled
the command, while retaining the existing `AppState` services and workspace
transitions. This shortens the compatibility dispatcher without creating a
second entity command implementation.

Focused test `character_cast_supports_role_custom_category_and_alias_search_groups`
passed (1/1; 0.93 s test execution; serial target build 55.45 s). The extraction
has not yet received a production PTY check; no full T4 run or UAT package was
started.

### Writing-session and goal command workflow

The legacy commands for local writing-session statistics and writing goals
now live in `writing_goal_workflow.rs`. The module orchestrates the existing
goal/session services and preserves prior command strings and time semantics;
it does not add a second persistence path. The compatibility dispatcher
delegates through a handled/not-handled result.

Focused test `custom_goal_commands_create_events_and_show_daily_progress`
passed (1/1; 0.68 s test execution; serial test-target compilation 1m59s).
Formatting, diff checks and a serial non-test terminal check passed. No full
T4 run or UAT package was started.

### Publication assembly and compiler command workflow

Assembly draft, assembly-item and Compile configuration command routing now
lives in `publication_command_workflow.rs`. It delegates to the existing
assembly and publication services; the terminal compatibility chain no longer
contains the parser/control flow for those command families. The adapter is
queried before the remaining outline and planning commands and returns
`false` for unrelated commands.

Focused test `compile_configuration_menu_dispatch_creates_lists_and_runs_profile`
passed (1/1; 0.81 s execution; serial test-target compilation 2m23s).
`assembly_workspace_lists_assemblies_and_enter_opens_editable_draft` retains
coverage of the shared assembly command path but was not rerun after this
extraction. Formatting, diff checks and serial non-test compilation passed.
No full T4 run or UAT package was started.

### Scene metadata and Outline-inspector editing

The AppState methods that open and edit Scene Metadata and selected Outline
inspector fields now live in `scene_metadata_workflow.rs` (956 lines). This
groups field selection, synopsis/metadata/word-target editing, chronology
editing and linked entity pickers behind the same pane and persistence state;
it does not introduce a parallel metadata service. Methods remain
`pub(super)` because the terminal event and command adapters call them.

Focused test `linked_scene_metadata_pane_is_metadata_only_interactive_and_follows_scene`
passed (1/1; 1.10 s execution; serial test-target compilation 1m16s).
Formatting, diff checks and serial terminal `cargo check` passed (11.67 s for
the check). No full T4 run or UAT package was started.

Immediately before the following Find/Replace extraction, `main.rs` was
26,674 lines / 1,124,015 bytes. The four workflows extracted in this sequence
contained 2,052 lines in total. This
is a file-size measurement, not evidence that remaining AppState coupling has
been eliminated.

### Find, navigation and replacement command workflow

The legacy `find`, return/next position, replace-next, scoped replacement
preview/apply/undo, Ex substitution and direct replacement routing now lives
with `find_replace_workflow.rs`. It uses the existing revision-aware find and
replace methods; no search or persistence implementation was duplicated.

Focused test `regex_replace_preview_uses_capture_groups_and_keeps_invalid_patterns_editable`
passed (1/1; 0.78 s execution; serial test-target compilation 1m17s).
Formatting, diff checks and serial non-test compilation passed. No full T4 run
or UAT package was started.

After this extraction, `main.rs` is 26,295 lines / 1,105,755 bytes and
`find_replace_workflow.rs` is 1,274 lines / 53,507 bytes.

### Chronology command workflow

Story-clock setup, named deadlines, chronology preferences, scene/event time
editing and event creation/link commands now live beside the existing parsing
and Timeline projection code in `timeline_workspace.rs`. The commands retain
the same AppState routing and call the same application services.

Focused test `story_clock_uses_fictional_calendar_and_timeline_edits_persist`
passed (1/1; 0.74 s execution; serial test-target compilation 1m50s). Its first
build emitted one stale `parse_interval_boundary` import warning; that import
was removed, and the subsequent serial terminal `cargo check` passed in 28.62
s. Formatting and diff checks passed. No full T4 run or UAT package was
started.

After this extraction, `main.rs` is 26,065 lines / 1,094,134 bytes and
`timeline_workspace.rs` is 657 lines / 26,537 bytes.

### Research and reference command workflow

Research-note creation, reference import/open, reading annotations and notes,
bookmarks, terminology links and reading-to-entity navigation now route
through `reference_workflow.rs`. The existing `story-reading` and app services
remain the owners of source extraction and persistence. One existing author
workflow test, `reading_entity_link_can_navigate_to_story_character`, passed
(1/1; 0.61 s execution; serial test-target compilation 1m53s). Formatting,
diff checks and serial terminal compilation passed (11.69 s). No full T4 run
or UAT package was started.

After this extraction, `main.rs` is 25,864 lines / 1,084,630 bytes and
`reference_workflow.rs` is 437 lines / 17,924 bytes.

### Project Git snapshot and recovery commands

Project Git snapshot policy, snapshot/history, remote setup, backup/retrieve,
diff and project/scene restoration command routing now lives in
`project_git_workflow.rs`. It continues to use the existing Git and recovery
services, including their safety checks.

Focused test `git_archived_scene_restore_command_reuses_original_identity`
passed (1/1; 1.31 s execution; serial test-target compilation 1m56s).
Formatting, diff checks and serial terminal compilation passed (25.18 s). No
full T4 run or UAT package was started. After this extraction, `main.rs` is
25,611 lines / 1,072,633 bytes and `project_git_workflow.rs` is 266 lines /
11,434 bytes.

### Editor bookmark, mark and kill-ring command workflow

Named manuscript bookmarks, temporary marks and kill-ring insertion/navigation
commands now route through `buffer_workflow.rs`, next to the existing
stable-buffer and pane navigation operations. The extracted handler retains
scene identity and byte/position validation from the prior implementation.

Focused test `bookmarks_and_temporary_marks_resolve_unopened_crlf_documents`
passed (1/1; 0.72 s execution; serial test-target compilation 1m56s).
Formatting, diff checks and serial terminal compilation passed (28.74 s).
No full T4 run or UAT package was started. After this extraction,
`main.rs` is 25,402 lines / 1,063,241 bytes and `buffer_workflow.rs` is 726
lines / 31,310 bytes.

### Outline creation and structural command routing

The legacy Section/Chapter/Scene creation, movement, rename and status
commands now route through `outline_structure_workflow.rs`, alongside the
existing structural creation and duplication flows. Narrative entity,
chronology and research/reference handlers remain separate adapters and are
invoked before the outline adapter; this keeps the command families from
being nested inside one another.

Focused test `outline_commands_create_move_rename_and_preserve_scene_content`
passed (1/1; 0.68 s execution; serial test-target compilation 1m17s).
Formatting, diff checks and serial terminal compilation passed (24.35 s).
No full T4 run or UAT package was started. At this checkpoint `main.rs` is
25,323 lines / 1,059,276 bytes and `outline_structure_workflow.rs` is 657
lines / 28,189 bytes.

### Plugin-proposal command routing

Provisional extraction, claim approval/dismissal, proposal review and approved
knowledge navigation commands now route through `plugin_proposals.rs`, beside
the preview and validated-application workflow. Project mutations continue to
use the existing application services.

Focused test `proposal_review_rows_show_provisional_status_and_source_evidence`
passed (1/1; 0.60 s execution; serial test-target compilation 1m54s).
Formatting and diff checks passed; a serial terminal compilation passed in
17.46 s after removing the now-unused root import. No full T4 run or UAT
package was started. At this checkpoint `main.rs` is 25,100 lines / 1,048,239
bytes and `plugin_proposals.rs` is 883 lines / 39,843 bytes.

### Outline clipboard key workflow

Outline Ctrl+C/Ctrl+V subtree copying and duplication now lives in
`outline_operations.rs`. The root key dispatcher delegates the focused
Outline event before global clipboard dispatch; manuscript clipboard routing
is unchanged. The extraction adds a production key-route regression that
creates a Section/Chapter/Scene tree, sends Ctrl+C and Ctrl+V, then verifies
the selected copy has fresh identities and the copied Scene prose is present.

Focused test `outline_ctrl_c_v_copies_a_subtree_through_the_terminal_key_route`
passed (1/1; 0.70 s execution; serial test-target compilation 46.88 s).
Formatting, diff checks and serial terminal compilation passed (19.24 s). No
full T4 run or UAT package was started. At this checkpoint `main.rs` is
24,986 lines / 1,043,491 bytes and
`outline_operations.rs` is 2,470 lines / 101,647 bytes.

### External editorial review commands

Review merge, conflict resolution, DOCX tracked-change inspection and review
application now route through `external_review_workflow.rs`, which delegates
to the existing editorial merge services and safe buffer refresh path.

Focused test `terminal_accepts_docx_tracked_changes_through_review_merge`
passed (1/1; 0.90 s execution; serial test-target compilation 1m26s).
Formatting, diff checks and serial terminal compilation passed (17.12 s).
No full T4 run or UAT package was started. At this checkpoint `main.rs` is
25,193 lines / 1,052,923 bytes and `external_review_workflow.rs` is 146 lines
/ 6,314 bytes.

### Editor preference dialogue lifecycle

Opening the Editor Preferences and Automatic Backup Preferences dialogues,
plus their keyboard-driven edit/save/cancel state machine, now lives in
`workspace_preferences.rs`. The module already owns preference validation
and persistence-facing helpers, so this places preference interaction beside
the preference model without changing persisted fields or key behavior.

Focused test `editor_display_preferences_preserve_peer_modes_and_migrate_legacy_sessions`
passed (1/1; 0.73 s execution; serial test-target compilation 1m58s).
Formatting, diff checks and serial terminal compilation passed (18.89 s).
No full T4 run or UAT package was started. At this checkpoint `main.rs` is
24,716 lines / 1,030,817 bytes and `workspace_preferences.rs` is 407 lines /
17,423 bytes.

### Unicode input-policy dialogue lifecycle

Opening and keyboard handling for the project/document Unicode input-policy
dialogue now lives in `unicode_workflow.rs`, alongside existing Unicode
inspection and input-policy logic. The persisted policy model and preference
service are unchanged.

Focused test `unicode_policy_dialog_saves_language_override_and_applies_explicit_insertion_policy`
passed (1/1; 0.70 s execution; serial test-target compilation 1m46s). The
first test build reported two now-unused root imports; those were removed.
Formatting, diff checks and serial terminal compilation then passed (22.95
s). No full T4 run or UAT package was started. At this checkpoint `main.rs`
is 24,588 lines / 1,025,154 bytes and `unicode_workflow.rs` is 824 lines /
33,970 bytes.

## Current measured checkpoint

The historical resource snapshot below was taken at pushed revision
`86dbc6a8`, before the subsequent command and inspector extractions. The
former 50,813-line embedded test module remains decomposed into subsystem test
files. Large remaining root regions include the `AppState` implementation,
key dispatcher and terminal event loop; they remain explicit architectural
work. Moving any of these wholesale into one replacement file is not the
objective.

Measured on the current host with the existing workspace state and serial
Cargo builds:

| Operation | Wall time | Peak RSS | Result |
| --- | ---: | ---: | --- |
| Terminal `cargo fmt -- --check` | 2.57 s | 150,324 KiB | Passed |
| Incremental `cargo check -p writers-ide-terminal` | 17.38 s | 537,552 KiB | Passed |

The original OOM attribution is still not proven by process evidence from the
event. These current measurements show no formatter memory blow-up at this
source size; they do not identify what consumed 42 GiB in the historical OOM.
Continue measuring builds and tests at coherent checkpoints rather than
assuming file length alone caused it.

### Backup status interaction

The Backup Status view's application-facing workflow now resides in
`backup_workflow.rs`; destination defaults and persisted-state interpretation
remain owned by `backup_policy.rs`. The focused test
`backup_status_view_reports_no_successful_backup_without_claiming_one`
passed (1/1; 0.68 s execution). Terminal formatting check passed, and serial
`cargo check -p writers-ide-terminal` passed in 17.18 s. The first test
invocation used an over-specific exact filter and ran zero tests; the corrected
filter was then used for the recorded pass. No full T4 run or UAT package was
started. Current source sizes are `main.rs` 24,512 lines and
`backup_workflow.rs` 84 lines.

### Snippet and special-character insertion dialogues

The keyboard-driven snippet chooser and special-character picker state
transitions and selection logic now reside in
`editor_insertion_dialogs.rs`. Existing snippet expansion, buffer editing,
Undo and preference persistence remain delegated to their established helpers.
The existing special-character unit test passed (1/1; 0.81 s), the real-menu
production PTY workflow passed (1/1; 6.51 s), and the existing snippet chooser
workflow test passed (1/1; 0.69 s). `cargo fmt -p writers-ide-terminal --
--check` passed; serial terminal `cargo check` passed in 23.68 s. No full T4
run or UAT package was started. `main.rs` is 24,258 lines and
`editor_insertion_dialogs.rs` is 261 lines.

### Compile-result and diagnostic navigation

`compile_diagnostics_workflow.rs` now owns opening the Compile Results
reference, navigating result rows, validating source ranges and stepping
through compile diagnostics. It continues to use the stable source identities
and source-range model supplied by the compile services. Focused test
`compile_diagnostic_reference_opens_source_scene_by_stable_id` passed (1/1;
0.73 s), and production PTY test
`compile_diagnostic_navigation_keeps_its_cursor_across_editor_focus_changes_in_a_real_pty`
passed (1/1; 11.22 s). The serial terminal test-target rebuild took 1m04s;
serial `cargo check` passed in 23.33 s and the formatter check passed. No full
T4 run or UAT package was started.

### Find-result navigation

`navigate_search_match` now resides in the existing
`find_replace_workflow.rs`, alongside search collection and replacement
review. The move keeps continuous-document fingerprint checks, UTF-8 range
validation and source-buffer switching within the search workflow. Focused
test `find_navigates_to_unopened_crlf_scene_at_the_correct_position` passed
(1/1; 1.40 s), and production PTY test
`find_enter_advances_through_matches_in_the_production_pty` passed (1/1; 4.71
s). The serial test-target rebuild took 2m16s, `cargo check` passed in 16.72 s,
and the formatter check passed. No full T4 run or UAT package was started.

### Outliner removal and recovery lifecycle

The Outliner removal, removed-item browsing and restore state transitions for
Scenes, structural nodes and prose Content Units now reside in
`outline_removal_workflow.rs`. Existing storage/recovery operations and
destructive-action rendering remain in their respective layers. The three
focused section removal tests passed (3/3; 2.47 s), the removed-outline view
and peer-pane test passed (1/1; 0.75 s), and the real PTY populated Chapter
deletion/recovery workflow passed (1/1; 8.01 s). The serial test-target
rebuild took 1m48s, serial `cargo check` passed in 15.41 s, and the formatter
check passed. No full T4 run or UAT package was started. `main.rs` is 23,165
lines and `outline_removal_workflow.rs` is 773 lines.

### Manuscript opening and scene selection

Opening selected Outline items, scenes reached from Timeline, chapter prose,
and assembly drafts now resides in `manuscript_open_workflow.rs`. The module
uses the existing pane/buffer registration and persistence services; it does
not create a second document-opening path. Focused test
`selected_structural_subtrees_open_once_in_manuscript_order` passed (1/1;
0.72 s), and production PTY test
`selected_scenes_open_as_continuous_view_through_outline_menu_in_a_real_pty`
passed (1/1; 10.05 s). The serial test-target rebuild took 2m24s, serial
`cargo check` passed in 22.54 s, and the formatter check passed. No full T4
run or UAT package was started. `main.rs` is 22,500 lines and
`manuscript_open_workflow.rs` is 675 lines.

### Scene split and merge workflow

Selection validation, dirty-buffer checks, confirmation and operation routing
for scene splitting and merging now live in
`manuscript_structure_edit_workflow.rs`. Existing structural services remain
responsible for the actual persisted mutations. Both real-menu production PTY
tests passed: scene split and persistence (1/1; 12.14 s), and selected
adjacent-scene merge and persistence (1/1; 17.61 s). The test-target rebuild
took 42.99 s; serial `cargo check` passed in 28.06 s, and the formatter check
passed. No full T4 run or UAT package was started. `main.rs` is 22,328 lines
and `manuscript_structure_edit_workflow.rs` is 180 lines.

### Outline branch navigation

Section, Chapter, Scene and Book branch expansion/collapse behavior and
left/right outline navigation now reside in the existing
`outline_movement_workflow.rs`. Unit tests for Chapter and Book-root collapse
and restoration passed (3/3; 2.35 s); the PTY test for moving a Scene into a
collapsed branch passed (1/1). A broader `collapse` filter also ran
`book_root_outline_workflow_inserts_moves_and_collapses_containers_through_the_pty`,
which failed twice at the persisted `Part Two` structural position assertion
(expected 2, observed 0), before that test sends collapse/expand keys. This is
recorded as a separate reproducible hierarchy-ordering failure; it is not
evidence of a collapse-navigation failure, and baseline status has not been
established. Serial test-target rebuild took 1m55s; terminal `cargo check`
passed in 11.06 s and the formatter check passed. No full T4 run or UAT
package was started. `main.rs` is 22,027 lines and
`outline_movement_workflow.rs` is 763 lines.

### Outline publication inclusion

Selected Scene, subtree and prose-document publication inclusion now lives in
`publication_workflow.rs` alongside profile-level content and heading
settings. It still delegates all mutations to the application's existing
inclusion service. Focused Scene and prose-document tests passed (2/2; 1.32
s), and the production PTY report-drill-down workflow passed (1/1; 8.46 s).
The test-target rebuild took 1m51s after correcting a missing module-local
`BTreeSet` import; serial `cargo check` passed in 10.65 s and formatting passed.
No full T4 run or UAT package was started. `main.rs` is 21,813 lines and
`publication_workflow.rs` is 803 lines.

### Series command routing

Legacy command routes for opening, creating, selecting, importing and managing
Series membership now live in `series_workflow.rs` with the existing Series
workspace operations. The terminal command adapter delegates to this handler
and retains the shared command IDs and aliases. Focused Series coverage passed
(11/11; 17.40 s), including create/select/open, removal/restore, pane
independence and Scrivener import entry points. That first targeted run found
one unused import after the move; it was removed, the helper visibility was
narrowed to the module, and the clean serial terminal `cargo check` passed in
24.08 s with formatter check passing. No full T4 run or UAT package was
started. `main.rs` is 21,687 lines and `series_workflow.rs` is 1,082 lines.

### External text reference opening

Opening a read-only external UTF-8 text file into the captured file-browser
pane now resides in `file_browser_workflow.rs`. It validates that pane identity
and layout registration still match before changing focus or registering the
read-only buffer. The focused buffer/reference unit test passed (1/1; 2.82 s),
and the real PTY first-pane read-only workflow passed (1/1; 19.18 s). The
serial test-target rebuild took 1m15s; serial `cargo check` passed in 18.24 s
and formatting passed. No full T4 run or UAT package was started. `main.rs` is
21,644 lines and `file_browser_workflow.rs` is 637 lines.

### Grammar settings command lifecycle

Grammar rule listing and provider/category configuration command handling now
reside in `proofreading_workflow.rs` beside the provider and review lifecycle.
The shared command registry and visible Review-menu route are unchanged. The
project-persistence settings test passed (1/1; 10.34 s), and the production
Review-menu grammar-settings PTY workflow passed (1/1; 12.12 s). The serial
test-target rebuild took 2m15s; serial `cargo check` passed in 21.38 s and the
formatter check passed. No full T4 run or UAT package was started. `main.rs`
is 21,508 lines and `proofreading_workflow.rs` is 1,752 lines.

### Planning-board command routing

The legacy planning-board command adapter for board creation, opening,
listing, card placement, movement, resizing, connectors and exports now lives
in `planning_board_interaction.rs`. The application dispatcher delegates to
the subsystem and preserves the existing command strings and application
service calls. The serial `cargo check -p writers-ide-terminal` passed in
5.81 s; all five focused planning-board tests passed, including command-driven
SVG export and its symlink safety check (19.86 s). The formatter check passed.
No full T4 run or UAT package was started. This extraction moves command
routing only; planning-board persistence and mutations remain in the existing
application services.

### Edit-macro execution

Edit-macro application, selection calculation, preview and operation recording
now reside in `editor_macro_workflow.rs` with command-macro recording and
replay. They continue to use the active registered document buffer and the
existing undo path. `cargo check -p writers-ide-terminal` passed in 5.80 s;
both focused identity and persistence tests passed (2/2, 1.48 s) after a
serial test-target rebuild (1m54s). Formatting passed. No full T4 run or UAT
package was started.

### Snapshot restoration workflow

Snapshot creation, history navigation, diff display, whole-document restore
and selected-line restore command routing now reside in `revision_history.rs`
alongside hunk mapping and restore confirmation. Existing application
services still own persisted mutations and snapshot safeguards. The focused
snapshot capture, buffer refresh and history-navigation tests passed (1/1
each; 0.77, 0.81 and 0.83 s); the production PTY whole-document restore
confirmation workflow passed (1/1; 8.95 s). Serial `cargo check` passed in
5.14 s and formatting passed. The broader `snapshot` filter also ran
`selected_passage_readability_is_a_labeled_snapshot_and_groups_in_linguistics`,
which fails reproducibly because the expected “Selection source · Return to
captured manuscript passage” row is absent. This assertion is outside the
snapshot command paths moved here; its baseline status is unknown and it
remains an outstanding regression investigation. No full T4 run or UAT
package was started.

### Semantic picture editing

Cursor-to-image targeting, alternative-text editing and replacement-target
resolution and the replacement-target type now reside in
`picture_edit_workflow.rs`; the file-browser state stores that subsystem-owned
type. All edits continue through the shared semantic editor replacement and
undo path. The initial serial `cargo check` passed in 6.96 s and the focused
alternative-text regression passed (1/1; 0.71 s). After moving type ownership,
serial `cargo check` passed in 21.60 s and the same test passed (1/1; 0.76 s)
after a 2m57s test-target rebuild. Formatting passed. No full T4 run or UAT
package was started.

### Snippet expansion

Project/personal snippet creation, removal, listing, parameter parsing,
preview generation and undoable insertion now reside in `snippet_workflow.rs`,
beside the snippet chooser and editor insertion commands. The legacy adapter
delegates directly to that subsystem; expansion still uses the shared
`story_core` implementation and captures the focused registered buffer
identity. Serial `cargo check` passed in 7.60 s; both focused pane-identity
and preview cancellation/stale-safety tests passed (2/2; 1.48 s) after a
2m26s serial test-target rebuild. Formatting passed. No full T4 run or UAT
package was started.

### Kill-ring clipboard workflow

Kill-ring recording, insertion and yank-pop replacement now reside in
`editor_clipboard_workflow.rs`. Buffer identity checks and shared undo behavior
are unchanged. Serial `cargo check` passed in 10.50 s;
`yank_pop_cannot_cross_document_buffer_identity` passed (1/1; 0.70 s). The
focused `kill_ring_persists_and_yank_pop_is_undoable` test failed at its final
undo assertion: the buffer remained `Before: first passage` rather than
returning to `Before: second passage`. The moved method body is unchanged from
the prior root implementation, so this extraction has no identified code-path
delta explaining the assertion; baseline status remains unverified and the
behavior needs a separate focused investigation. Formatting passed. No full T4
run or UAT package was started.

### Workspace refresh projection

Workspace data refresh and scene-catalog reconciliation now reside in
`workspace_refresh.rs`. The extraction keeps stable selection anchors across
changing workspace lists and still obtains domain records from the existing
application services. Serial `cargo check` passed in 8.83 s; eight focused
refresh-related unit regressions passed (8/8; 6.24 s) after a 2m24s serial
test-target rebuild. Formatting passed. No full T4 run or UAT package was
started.

### Live manuscript word-count policy

Current project/session word totals, scene and content-unit live counts, and
per-scene counting policy selection now reside in `writing_statistics.rs`.
These helpers continue to read registered buffer identities and delegate word
semantics to `story_core`. Serial `cargo check` passed in 8.70 s; the project
word-count policy workflow and focused pane identity/live-count tests passed
(1/1 each; 0.68 and 0.75 s) after a 2m23s serial test-target rebuild. The
first filter matched zero tests and is not counted as verification. Formatting
passed. No full T4 run or UAT package was started.

### Workspace switching

Workspace transitions, prior-view history, and Outline/Scene Cards selection
restoration now reside in `workspace_switching.rs`. The path retains the
existing challenge guard, per-pane analytics selection, and selected scene or
container identity behavior. Serial `cargo check` passed in 10.54 s; focused
per-pane workspace history and inactive registered-workspace rendering tests
passed (2/2; 0.68 and 0.72 s) after a 1m52s serial test-target rebuild.
Formatting passed. No full T4 run or UAT package was started.

### Workspace context projection

Author-visible manuscript breadcrumbs and publication-assembly titles now
reside in `workspace_projection.rs` alongside other workspace projections.
They continue to resolve temporary proofreading and originating-pane context
through stable pane ownership. Serial `cargo check` passed in 14.66 s; seven
focused unit tests passed (7/7; 5.06 s). A broad `selected_scene` filter ran
15 PTY tests: 14 passed and
`selected_scenes_share_purpose_goal_and_outcome_through_the_production_pty`
failed. That case failed again in isolation (27.53 s), reporting that
selected-scene Goal metadata was not saved. The moved
projection methods do not mutate scene metadata; this is recorded as an
outstanding reproduced author-workflow defect with baseline status unverified,
not attributed to the extraction. Formatting passed. No full T4 run or UAT
package was started.

### Menu and command workflow

Main-menu opening/closing, recent-command persistence, contextual key-sequence
matching, command-palette startup, parameter prompting and registered-command
dispatch now reside in `menu_workflow.rs`. Registry actions still route through
the existing application services and handlers; menu chord routing retains the
same configured binding and availability checks. `wordstar.rs` now imports its
key-sequence timeout from the owning subsystem rather than relying on a root
module re-export. Serial `cargo check` passed before test compilation, and the
focused command-palette dispatch and configurable menu-chord PTY/unit workflows
passed (1/1 each; 1.26 and 0.75 s). Formatting and `git diff --check` passed.
The test binary compiled serially. No full T4 run or UAT package was started.

### Editor preference policy

Editor preference defaults, serialized models, validation and durable load/save
operations, backup destination validation, and locale/date/time insertion
policy now reside in `editor_preferences.rs`. The terminal retains
preference-dialog interaction; formatting and persistence rules are separated
from that UI. The subsystem owns `EditorPreferences`, `TextExpansionConfig`
and `DateTimeInsertion` models while retaining the same serialized fields.
Serial `cargo check` passed in 5.68 s after the model move. Project preference
save/reopen and personal text-expansion precedence tests passed (1/1 each; 0.78
and 0.01 s) after a 2m06s serial test-target rebuild. The earlier deterministic
regional date-format test also passed (1/1). Formatting passed. No full T4 run
or UAT package was started.

### Terminal runtime lifecycle

Raw-mode ownership, terminal setup/restoration, redraw invalidation, and the
signal-aware event loop now reside in `terminal_runtime.rs`. The composition
root still prepares the project and `AppState`, then invokes the runtime
boundary; author event handling and rendering retain their existing behavior.
The runtime owns the raw-mode guard and exposes only the lifecycle operations
needed by startup and plugin execution. Serial `cargo check` passed in 9.29 s;
the production PTY workflow `full_screen_terminal_opens_menu_resizes_and_exits_in_a_real_pty`
passed (1/1; 19.88 s) after a 37.55 s test-target build. No full T4 run or UAT
package was started.

### Prompt command submission

The `AppState::command` prompt-submission state machine now resides in
`command_input_workflow.rs`; it owns confirmation, staged input, validation,
and dispatch for command-driven dialogs while retaining the existing app
services and command routes. Menu and key input still reach the same method.
Serial `cargo check` passed in 22.16 s; the existing command-palette alias and
argument-prompt workflow passed (1/1; 0.74 s) after a 2m33s serial test-target
rebuild. Formatting passed. No full T4 run or UAT package was started.

### Outline dialogue presentation

Structural conversion, bulk insertion, scene opening and scene status overlays
now reside in `outline_dialog_rendering.rs`, separate from the central render
orchestrator while using the existing outline dialog state. Serial `cargo
check` passed in 16.61 s; the 64-test `outline_` filter passed 62 cases,
including the conversion and bulk-insertion workflows. Two unrelated existing
assertions failed and also failed in isolation: `insert_new_chapter_from_outline_renders_and_selects_empty_sibling`
observed no selected chapter after insertion, and
`tab_preserves_view_context_and_scene_cards_remain_an_outline_presentation`
observed `view.analytics` in the shortcut list. Neither failure is in the
extracted drawing code; pre-extraction baseline is unknown. No assertion was
changed. Formatting passed. No full T4 run or UAT package was started.

### Session snapshot model and integrity helpers

The serialized `SessionSnapshot` model, legacy pane-identity normalization,
validation, read/parse and compare-before-publish helpers now reside in
`session_snapshot.rs`. Session lifecycle orchestration remains in
`session_lifecycle.rs`; project switching continues to consume the same
snapshot reader. Serial `cargo check` passed in 25.53 s. The `session_` filter
ran 36 tests (35 passed, 1 failed). The failure
`session_checkpoint_does_not_replace_damaged_or_foreign_session` reaches
`Group Selected Items… unavailable: Open Outline first` when its state-machine
fixture sets the legacy global workspace to Editor and then presses Ctrl+G;
the assertion expecting a session-save error does not reach that path. This
appears to be a stale fixture/shortcut expectation, but its pre-extraction
baseline is unknown. It was not changed. The production pane-restore PTY test
failed once while dispatching `window.split-top-bottom` from the command
palette, then passed unchanged on an isolated rerun (29.95 s); that timing
failure remains recorded rather than treated as a clean repeated result. No
full T4 run or UAT package was started.

### Current decomposition checkpoint

The terminal root was 16,502 lines before the subsequent menu-context and
editor-history extractions; it was 16,370 lines before the application-startup
extraction; it is now 16,014 lines. `terminal_runtime.rs`
(1,124 lines),
`command_input_workflow.rs` (1,113 lines), `menu_workflow.rs` (1,438 lines),
`editor_preferences.rs` (485 lines), `outline_dialog_rendering.rs` (211
lines), and `session_snapshot.rs` (350 lines) hold the extracted
responsibilities described above. `main.rs` is
substantially smaller than the initial 141,620
lines, but it remains an oversized composition and interaction module; the
architectural objective is not complete. On this checkpoint, package format
check passed in 2.54 s at 143,472 KiB peak RSS. The latest actual incremental
terminal checks passed in 9.29 s and 22.16 s; an additional cached no-op check
was 0.00 s / 1,664 KiB and is not a compile measurement. Focused PTY and unit
workflow evidence is recorded above. The serial test-target rebuild for the
prompt-workflow extraction took 2m33s; its peak RSS was not captured. No full
T4 run or UAT package was started.

### Menu context projection

Workspace-sensitive menu projection is now owned by `menu_workflow.rs`:
`menu_workspace`, menu availability and labels, and visible top-level menu
ordering. The root only imports the projection helpers required by rendering;
the workflow module no longer depends on copies in the root. Serial `cargo
check -p writers-ide-terminal` passed in 5.72 s. Focused menu workflow tests
passed for compact shortcut rendering (1/1, 0.69 s), Research menu context
(1/1), and flat curated menus (1/1, 2.09 s). The broader existing
`main_menu_uses_compact_writer_familiar_menu_roots_and_blank_dashboard_has_actions`
test failed on an exact curated File-command list assertion; that list is
unrelated to the moved context projection, and its pre-extraction baseline is
unknown. No menu behavior assertion was changed. `cargo fmt -p
writers-ide-terminal` completed; no full T4 run or UAT package was started.

### Editor history position mapping

The grapheme-boundary mapping algorithm and its editor-position adapter now
live in `editor_ops/history.rs`, alongside undo/redo and pane-local selection
rebasing. This separates a pure editor-history policy from the composition
root without changing document or view-state history semantics. Serial
`cargo check -p writers-ide-terminal` passed in 29.06 s; the existing
`text_revision_mapping_handles_replacement_boundaries_and_long_unmatched_regions`
test passed (1/1, 0.02 s), and the end-to-end state test
`passage_narrowing_edits_only_the_selection_and_survives_reopen` passed (1/1,
0.82 s). The test-only helper remains available under its original name.
Formatting passed. No full T4 run or UAT package was started.

### Application startup and project recovery orchestration

`application_startup.rs` now owns startup project selection, staged-project
recovery, session restoration, startup notices, terminal setup and handoff to
the event loop. `main.rs` retains the small diagnostics wrapper and delegates
to that startup boundary. This keeps the composition root from owning the
project-resumption workflow while leaving terminal lifecycle primitives in
`terminal_runtime.rs`. Serial `cargo check -p writers-ide-terminal` passed in
5.50 s; `full_screen_terminal_opens_menu_resizes_and_exits_in_a_real_pty`
passed (1/1, 20.23 s) after a 26.78 s PTY test-target build. Formatting passed.
No full T4 run or UAT package was started.

Startup project selection and disposable-project creation are also owned by
`application_startup.rs`; the extracted module now names its dependencies
explicitly rather than importing the whole crate. The existing startup recovery
test passed after that helper moved. Pane-navigation diagnostic key decoding,
prefix classification, focus identity projection, modal-state projection and
dispatch-route classification now reside in `diagnostics.rs`. Three small
tests exercise the terminal prefix encodings and labels without constructing
`AppState`. The focused startup test passed (1/1, 0.67 s), and all six
diagnostics tests passed.

### Pane-navigation state ownership

The chord-prefix flag and saved-layout picker were moved from unrelated flat
`AppState` fields into `PaneNavigationState`. The new owner exposes narrow
prefix, picker visibility, selection movement and selection-taking methods;
consumers cannot mutate the picker collection or owned fields directly.
Routing, rendering, diagnostic reporting and test fixtures now use that typed
boundary. This is intentionally a small ownership slice: pane
registry, layout geometry and buffer identity remain owned by their existing
types and were not mirrored into the new state. The terminal check passed
(9.28 s before removing a test-only accessor; cached check after that change
was 0.32 s). The layout picker workflow passed (1/1, 0.81 s) and verifies the
rendered overlay title and a saved layout name; all six diagnostics unit tests
passed (0.68 s). Prefix state tests passed (4/4), and the startup prefix PTY
case passed. The nested screen PTY case most recently failed before the WIDE
workflow because the sandbox denied binding its screen socket; an earlier run
of that case passed. This is recorded as an environment-limited test, not as a
clean repeated pass. The pane-prefix state tests and production diagnostic PTY
passed in the earlier run. No full T4 run or UAT package was started.

### AppState ownership boundary — active architectural work

`AppState` remains the largest coupling boundary. A source inventory at this
initial inventory found 145 fields and direct field access from 103 other terminal
modules. The highest access concentrations are pane management (281 accesses
across 14 fields), outline operations (242 across 17), command input (212
across 21), custom metadata (193 across 12), and project lifecycle (177 across
32). These are source-reference counts, not runtime ownership or a complete
read/write analysis. They identify the first candidates for field-level
ownership work; the counts also show why moving more functions alone would be
insufficient.
The pane-navigation extraction grouped its two fields behind one typed owner.
The next ownership slice moved five terminal-local writing activity fields
(active-session handle, enabled flag, and three counters) into
`WritingActivityState`, reducing the flat `AppState` field count from 144 to
140. `WriterApp` remains canonical owner of persisted writing-session records;
the terminal state owns only the active handle and counters needed for the
current interaction. Typing, paste and successful-save paths call focused
counter methods; the workflow reads a counter projection, resets counters, or
starts/finishes the active handle. Session snapshot serialization keeps its
existing field format and restores enablement only when an active session
exists. The state type has focused tests that do not construct `AppState`, and
existing writing-session lifecycle tests passed. This does not yet establish
an ownership boundary for the broader writing-goal/report subsystem.

Close, discard, quit and pending project-open coordination now reside in
`ProjectTransitionState`. Runtime, lifecycle, file-browser and persistence
workflows use explicit transition setters, getters and take operations rather
than storing five independent flags/path fields on `AppState`. Project buffers,
durable save baselines and recovery remain owned by their existing components;
this owner records only the current transition intent. The affected failed
open, explicit discard, close/cancel and recovery-failure lifecycle tests pass.

Before the current project-session ownership slice, the terminal root was
15,989 lines and `AppState` had 132 fields. The original 145-field access
concentrations above remain historical baseline data; the live inventory is
regenerated as ownership slices move.

`PaneStates::panes` is now private. Other terminal modules receive a read-only
slice for inspection or a mutable slice for pane-local updates; only registry
methods may add, retire, or replace registered panes. This removes direct
`Vec` access from callers and prevents them from bypassing focus/allocation
bookkeeping when changing collection membership. Pane-local fields remain
visible to those consumers, so stable identity itself is still a follow-up
boundary rather than a completed encapsulation claim. Workspace order changes
in tests go through a test-only registry operation, and malformed restored-pane
coverage now uses the same `replace_all`/`remove_id` paths as production. The
focused pane-identity allocation, temporary-pane retirement, and invalid named
layout tests passed after this boundary change.

The architectural guard now rejects both a publicly exposed pane vector and
direct `.pane_states.panes` accesses outside the registry. This is a
source-level ratchet for the collection boundary, not a substitute for future
typed operations on pane identity and pane-local state.

The same guard rejects reintroducing the five project close/open transition
flags directly into the `AppState` definition. Other owners such as editor
buffers, focus identity and pane-local state remain to be reduced behind
narrower operations; the current slices are not a complete AppState audit.

The next lifecycle slice moved temporary-project status, project persistence
failure status, the observed session-checkpoint revision, and ownership of the
temporary scratch directory into `ProjectSessionState`. The state is a single
AppState-owned value with typed queries and setters; scratch lifetime is not
copied elsewhere, and session conflict checks still compare the observed
revision against the durable checkpoint before save or discard. Callers no
longer read or write those four fields directly. The standalone state test
covers the distinction between an unobserved checkpoint, an observed missing
checkpoint, and a present revision. The architecture guard rejects all four
raw fields from returning to AppState. Targeted verification passed: terminal
`cargo check`, the standalone checkpoint-state test, and all 43
`project_persistence_tests` (including save conflict, temporary-project
retention/discard, recovery, and scratch handling). Human acceptance remains
separate. This reduces the current `AppState` field count from 132 to 129; other project
and editor state remains for subsequent ownership slices.

The outline movement slice then grouped the Scene and structural-node target
identities in `OutlineMovementState`. A typed target distinguishes a Scene move
from a subtree move and makes them mutually exclusive; the owner exposes
begin, query, take and clear operations. The movement workflow and production
key handler now use those operations, while tests assert through the same
identity queries. The state has an independent test for replacement, take and
clear behavior; the existing production chapter-branch move workflow passed.
The architecture ratchet rejects either former raw field in `AppState`. This
reduces the field count from 129 to 128 without changing the actual move or
persistence services. Human acceptance remains pending.

The first two fields now have an explicit owner record:

| AppState field | Owner and lifecycle | Readers | Writers | Cross-subsystem consumers |
| --- | --- | --- | --- | --- |
| `window_prefix_active` | `PaneNavigationState`; active only while a pane command chord is pending | event routing, status/footer rendering, diagnostics | pane prefix command dispatch and prefix handler completion/cancel | workspace routing and diagnostics query a boolean, never the stored field |
| `window_layout_picker` | `PaneNavigationState`; present only while saved-layout selection is open | layout overlay, key handler, diagnostic modal projection | pane layout workflow opens it; picker handler moves or closes selection through owner methods | renderer receives an immutable projection; handler receives next/take/close operations |

This is a narrow first slice, not the completed 145-field audit. The remaining
fields still need their actual owner/read/write/lifecycle classification as
they are migrated; source reference counts alone do not provide that evidence.
The layout overlay no longer accepts `AppState`; it receives the computed
workspace rectangle and immutable picker projection directly.

`docs/APP_STATE_ACCESS_INVENTORY.csv` now records every current field, an
owner hint, candidate read/assignment/mutator counts and the source modules
that mention it. Regenerate it with
`python3 tools/app_state_access_inventory.py --output docs/APP_STATE_ACCESS_INVENTORY.csv`.
The scan is deliberately labelled heuristic: receiver names and method names
do not prove Rust types, control flow or ownership. Human review of the listed
call sites remains part of each field's migration.

The migration will be incremental and behavior-preserving:

1. Establish a per-field owner inventory, including current readers, writers,
   lifecycle and persistence obligations, and cross-subsystem consumers.
2. Move related fields into cohesive subsystem state only where one subsystem
   actually owns their lifecycle. Keep shared durable facts canonical in their
   existing domain/application services; do not copy them into UI state.
3. Replace cross-subsystem field access with narrow typed operations or
   read-only projections. Keep terminal routing in the composition layer and
   business decisions in the owning subsystem.
4. Move pure policy and transformations behind APIs that can be tested without
   creating a complete terminal `AppState`; retain production-path tests for
   keyboard and rendered behavior.
5. Apply the same ownership review to `story-storage`, `story-app`, and other
   oversized crates after the terminal ownership inventory establishes their
   actual boundary problems.

The initial practical extraction was pane navigation state, paired with diagnostic
input rules: pure prefix parsing and label rules now have standalone tests. The remaining
diagnostic dispatch probe and snapshot still inspect broad `AppState`; they are
not claimed to be independent. No wholesale struct rewrite or duplicate state
is planned.

### Story-app chronology boundary

Chronology preferences, their versioned project-local serialization model,
scene interval use cases, deadline updates and the public
`ChronologyPreferences` / `StoryDeadline` types now live in
`crates/story-app/src/chronology.rs`. The existing `story_app::` public type
paths remain available through re-exports. `WriterApp` remains the application
façade and chronology persists through its existing project store; no second
storage or chronology model was introduced. This removed 165 lines from the
19,878-line app root into a 174-line cohesive module. The module still uses the
existing `WriterApp`/`ProjectStore` application boundary; this is not a claim
that the entire façade has been independently isolated. `cargo check -p
story-app` passed (7.42 s after the corrected explicit imports), and
`chronology_is_disabled_by_default_and_preferences_survive_reopen_and_relocation`
passed (1/1, 1.02 s), covering optional chronology, deadlines, date/time edits,
backup, relocation and reopen. No full T4 or UAT package was started.

### Story-app project policy boundary

Project-local Unicode input policy, language and word-count policy use cases
now reside in `crates/story-app/src/project_preferences.rs`. The policy file
format and validation flow moved with its operations; public `WriterApp`
method signatures are unchanged. This module uses the existing application
façade and storage service and does not duplicate durable project settings.
`cargo check -p story-app` passed (2.24 s), and the relocation/reopen/validation
test `unicode_hygiene_policy_is_project_local_validated_and_survives_relocation`
passed (1/1, 2.50 s). The app root is now 19,790 lines; the two extracted
modules were 174 and 98 lines at that checkpoint. No full T4 or UAT package
was started.

Project-local proofreading configuration and proofreading use cases now reside
in `crates/story-app/src/proofreading_preferences.rs`. The `WriterApp` API is
unchanged; validation, default creation, atomic persistence and configured
proofreading moved together. `cargo check -p story-app` passed (2.07 s), and
`diagnostics_config_is_project_local_typed_and_used_by_application` passed
(1/1, 1.23 s). The root is now 19,709 lines with the new 89-line module. This
extracts a cohesive use-case boundary, but the façade still owns many unrelated
operations and remains a major decomposition target.

The generated field inventory is checked in at
`docs/APP_STATE_ACCESS_INVENTORY.csv` (128 AppState rows plus header). It is a static
reader/writer candidate map, not a reason to change every listed field
independently. The ongoing migration groups fields by lifecycle owner and
reduces cross-subsystem access at those seams.

### Architecture guardrails

`AGENTS.md` now requires explicit subsystem state ownership, narrow typed
interfaces, standalone tests where practical, and architecture justification
for large modules. `tools/check_terminal_architecture.py` runs in fast CI and
checks root-size ratchets for the terminal, story-app and story-storage, a
per-module size ceiling, `include!` use, and new crate-wide wildcard imports.
The storage root limit is temporarily 34,700 lines because the working tree
contains 24 lines of uncommitted author P0 storage work; the committed baseline
is 34,599 and should become the ratchet after that work lands separately. The
guard applies an 8,000-line ceiling to existing integration-test modules and
6,000 lines to other modules. Six pre-existing editor operation wildcard
imports are temporarily allowlisted as migration debt; new broad imports fail
CI. The guard is a first boundary, not proof of state ownership.
It should become stricter as AppState fields move behind owner APIs, rather
than freezing today's broad access pattern as acceptable.

### Story-app plugin transaction ownership

The five plugin-originated character, relationship, association and custom
metadata Undo/Redo records no longer live as independent `WriterApp` fields.
They are owned by `PluginTransactionState` in
`crates/story-app/src/plugin_transactions.rs`, alongside the existing validated
plugin use cases that create, update, associate or change relationships. The
owner centralizes replacement of the previous plugin transaction so one
operation cannot leave several unrelated Undo records active. `WriterApp` keeps
its existing public service methods and still routes every mutation through
`ProjectStore`; no direct database access or second persistence path was added.
The owner has a focused state test, and existing atomic character batch,
conflict-checked external character/relationship and custom-metadata tests
passed (8 tests total). `cargo check -p story-app` passed. The root fell from
19,709 to 18,931 lines; the new cohesive module is 939 lines. This is an
application-service extraction, not completion of the broader WriterApp
facade decomposition.

### Story-app narrative service boundaries

The `WriterApp` façade now delegates narrative entity and scene-association
use cases to `narrative_entities.rs`: Character profiles and aliases, locations,
plotlines, participation, and Scene associations. Story-event chronology,
dependencies and location continuity policy are in `story_events.rs`. These
modules use the existing `WriterApp`/`ProjectStore` application boundary and
retain the same public `WriterApp` method signatures; no alternate storage
model was introduced. The two modules have explicit domain imports and no
terminal/UI dependency. Focused checks passed for Character profile validation,
atomic Scene participation, event dependency review and persisted/read-only
location incompatibility rules (4 tests), as well as `cargo check -p
story-app`. The root is 18,555 lines; the extracted modules are 252 and 191
lines. This is further subsystem separation, while the remaining WriterApp
operations still require inventory-driven decomposition.

### Story-app scene merge ownership

Scene merge planning, atomic mutation/rollback, and conflict-checked Undo/Redo
now live in `scene_merge.rs`. `SceneMergeHistory` owns the single pending merge
checkpoint; `WriterApp` no longer keeps an unstructured history field. The
existing public use cases remain on the façade, while the test-only failure
injection hook is crate-internal. The module uses the existing `ProjectStore`
and `WriterApp` services, preserving identity, content and metadata semantics.
`cargo check -p story-app` and all three `scene_merge_` tests passed, including
rollback and stale-edit protection. The root is 17,742 lines and the merge
subsystem is 831 lines. The rest of the large facade still requires similar
cohesive boundary work; this extraction is not a completion claim.

### File-browser location ownership

The shared last-used directory now lives in `FileBrowserLocationState`,
separate from the active file-browser modal. It retains its previous behavior
across file-dialog uses, project transitions and session save/reopen, while the
session snapshot format remains unchanged. Callers use `last_directory()` and
`remember()` rather than a raw AppState path. The state has a standalone test;
the existing external-reference open/session persistence workflow passed, and
`cargo check -p writers-ide-terminal` passed. The inventory now records the
new owner and the architecture guard prevents the old raw field returning.
Human acceptance remains pending.

### Story-app writing progress services

Writing challenge records, writing goals, goal reconciliation/progress and
writing-session records now live in `writing_progress.rs`. The public
`WriterApp` methods and the existing `ProjectStore` persistence boundary are
unchanged. `cargo check -p story-app` passed, as did terminal lifecycle checks
for an active writing session over unsaved non-fiction prose and a completed
challenge with early-quit handling. The root is now 17,594 lines and the
service module is 173 lines. No full regression cycle or UAT package was run.

### Recent-project catalogue ownership

The user-level recent-project catalogue path is now owned by
`RecentProjectsState`, rather than a path field on terminal `AppState`.
Project transitions copy the path through the owner while constructing the
next session state. Tutorial transitions no longer temporarily take the path
and restore it after a switch; focused inspection showed that the common
project-switch operation already preserves it. The owner has a standalone
state test. `cargo test -p writers-ide-terminal recent_project --
--test-threads=1` passed five unit cases and three production PTY cases;
`cargo test -p writers-ide-terminal
first_run_tutorial_navigation_and_resume_work_through_a_real_pty --
--test-threads=1` passed. Seventeen of eighteen tests in the
tutorial-filtered unit run passed. The remaining guided-tour/search progress
assertion also failed by itself (expected step 5, remained at step 4 with
`Match 2/7`); it fails before Recent Projects state is involved and is
recorded as an unrelated outstanding defect, not waived. The architecture
guard rejects a raw `recent_projects_path` field, and the AppState access
inventory records the new owner.

### Kill-ring and yank-pop ownership

The kill-ring collection, current ring position and last-yank source range are
now cohesive private state in `KillRingState`. Clipboard workflows use typed
operations for remembering/selecting entries, cycling, and clearing or
recording the identity-bound yank. The existing `.writers-ide/editor-tools`
serialization still stores only the ring entries; transient document identity
and source range remain session-only. Unit coverage checks bounded
deduplication, cycling and grouped yank identity. The terminal filter
`cargo test -p writers-ide-terminal kill_ring -- --test-threads=1` passed all
three tests, and `cargo test -p writers-ide-terminal yank_pop --
--test-threads=1` passed both yank-pop and cross-buffer identity tests.
`KillRingState` now replaces three raw AppState fields; the generated access
inventory and architecture guard record and protect that boundary.

### Outliner clipboard ownership

`OutlineClipboardState` now owns the copied Scene/structural item identities;
the `OutlineClipboardItem` enum and its owner are in
`outline_clipboard_state.rs`. The Outliner workflow can store, inspect or
clear the copied identities through owner methods. Manuscript clipboard and
kill-ring state remain separate. `cargo test -p writers-ide-terminal
outline_clipboard -- --test-threads=1` passed two unit tests;
`cargo test -p writers-ide-terminal outline_ctrl_c_ctrl_v --
--test-threads=1` passed both production PTY workflows for multi-Scene and
structural-subtree Ctrl+C/Ctrl+V. The architecture guard prevents the prior
raw `outline_clipboard` field from returning to AppState.

### Story-app project history subsystem

Git snapshot, history inspection, remote backup/retrieval and restore/recovery
use cases have moved from the `WriterApp` façade root to
`crates/story-app/src/project_history.rs`. The public `WriterApp` methods and
existing `ProjectStore` safety boundary remain unchanged; no Git or database
access path was duplicated. `cargo check -p story-app` passed, and
`cargo test -p story-app git_ -- --test-threads=1` passed all ten snapshot,
restore, scene/content recovery and remote-branch tests. The architecture
guard now checks that the central snapshot/restore operations stay in this
subsystem. No full workspace regression or package was run.

### Story-app project recovery subsystem

Project validation, pending-write recovery, conflict inspection/resolution,
and project backup/archive restore APIs now live in
`crates/story-app/src/project_recovery.rs`. The `WriterApp` API remains
unchanged and all persistence still passes through `ProjectStore`. `cargo
check -p story-app` passed, as did
`cargo test -p story-app
git_snapshot_restores_complete_project_to_new_relocatable_directory --
--test-threads=1`, which exercises archive backup and restore. The architecture
guard now prevents the service methods from moving back into `lib.rs`.

### Story-app reading library and links

Research document, annotation, bookmark, checkpoint, glossary and entity-link
use cases now live in `reading_library.rs`; link navigation and inclusion
expansion live in `story_links.rs`. These remain application services over the
existing `ProjectStore` API, with unchanged public `WriterApp` signatures. A
focused Scrivener integration test passed after extraction, exercising
research import, listing and provenance alongside manuscript hierarchy. The
architecture guard protects the reading and link boundaries against root
regrowth.

### Story-app planning and Story Bible services

Planning-board creation, card/connector mutation, listing and escaped SVG
export now live in `planning_boards.rs`. Story Bible template/profile storage
is in `story_bible.rs`. These modules retain the existing WriterApp API and
ProjectStore boundary. `cargo check -p story-app` passed, and
`cargo test -p story-app
planning_board_svg_exports_cards_connectors_and_escaped_text --
--test-threads=1` passed. The architecture guard protects the domain module
boundaries from reaccumulating in the facade root.

### Story-app publication assemblies

Assembly lifecycle, draft edits, ordered scene/content-unit selection and
Compile IR/Markdown generation now live in `publication_assemblies.rs`. The
public WriterApp API and ProjectStore persistence path are unchanged.
`cargo check -p story-app` passed, and
`cargo test -p story-app
assembly_compile_uses_alternate_order_and_exclusion_without_mutating_canonical_order
-- --test-threads=1` passed, confirming alternate publication ordering and
inclusion do not mutate canonical manuscript structure. The architecture
guard checks this boundary.

### Story-app custom metadata services

Custom-field definition and owner-scoped value operations, standard Book
publication fields, standard Character dossier/Gender fields, and scene
custom-field queries now live in `custom_metadata.rs`. The existing public
`WriterApp` method surface and the canonical `ProjectStore` persistence path
are unchanged; this separates metadata use cases without creating a second
metadata model or database access route. `cargo check -p story-app` and focused
tests for standard Book fields, Character Gender and custom-field rename/value
preservation passed. The architecture guard checks representative metadata
API anchors remain out of `lib.rs`.

### Story-app Scrivener compile boundary

Scrivener compile-layout translation, warning construction, edition-profile
validation and publication recipe adaptation now live in
`scrivener_compile.rs`. The profile and compile-presentation API remain
re-exported so terminal and CLI callers keep the same public path. Import
inventory construction remains in the import use case; this module owns the
conversion from a selected source layout to WIDE publication presentation.
`cargo check -p story-app` and focused layout-translation and compiled-heading
tests passed. The architecture guard protects the conversion and profile types
from moving back into the façade root.

The story-app root line guard is ratcheted from 20,040 to 16,200 after the
metadata and Scrivener compile extractions, then to 15,450 after the Ranperen
import use case moved. This is an architectural growth check, not a target to
meet by splitting unrelated code into arbitrary files.

### Story-app Ranperen import boundary

Ranperen workbook mapping, name/association normalization, approximate and
exact story-time conversion, and the application import use case now live in
`ranperen_import.rs`. Persistence still uses the existing `WriterApp` and
`ProjectStore` services, and the public import method remains on `WriterApp`.
The existing synthetic tests passed for source-read-only import mapping and
whole-name character matching. `cargo check -p story-app` passed, and the
architecture guard keeps the importer out of `lib.rs`.

### Story-app test-suite decomposition

The nine Scrivener import and publication workflow tests now live in
`src/tests/scrivener.rs`, as a child of the existing test module so the shared
fixtures and private test helpers remain available. Test names and bodies were
preserved. All nine ran and passed after extraction. This starts logical test
separation without changing test behavior or moving unrelated test fixtures;
other domain test groups remain to be decomposed at their next suitable
workstream boundaries.

The seven snapshot, remote-history, recovery and opt-in automatic snapshot
workflow tests are now in `src/tests/project_history.rs`. Their names and
assertions were retained, and all seven passed serially after extraction.
Together, the two child test modules provide stable starting boundaries for
continued domain-oriented separation of the remaining story-app tests.

### AppState pane-layout ownership

The viewport rectangle and the horizontal/vertical split preferences now live
together in `PaneLayoutState`. `AppState` retains one owner value; rendering,
pointer interaction, pane management and session persistence use typed
`bounds`, `set_bounds`, `ratio_for`, `ratios`, `adjust_ratio` and `set_ratios`
operations. The session snapshot continues to serialize its existing
horizontal and vertical ratio fields, so the persisted compatibility format is
unchanged. The pane-layout unit test exercises the owner without constructing
the terminal application. The architecture guard rejects the old independent
`pane_bounds` and `pane_layout_ratios` fields and requires both values to stay
behind `PaneLayoutState`.

The current source-reference inventory was regenerated after this change. It
is a static reader/writer candidate report, not proof that each owner is
exclusive; the ownership assignment was checked against the rendering,
interaction, pane-management, session save/restore and test call sites. This
slice intentionally leaves the active `PaneLayout` tree and pending restore
tree as separate runtime/session concerns for a later ownership decision.

### Current AppState field and dependency audit

The regenerated inventory records all 121 live `AppState` fields, declared
type hints, current ownership classifications, candidate read/write counts and
the modules containing those accesses. At this point, 23 fields have an
explicit ownership classification or subsystem hint; 98 remain explicitly
`AppState-local` pending a call-site and ownership decision. These are not
completion percentages: counts include lexical false positives and tests.
The reader/writer module lists are the cross-subsystem dependency map to use
for subsequent extractions.

The broadest remaining couplings are `message` (431 candidate reads and 2,159
direct-assignment candidates across 97 modules), `prompt` (142 reads, 244
assignments and 87 mutator candidates across 40), `help_panel` (209 reads and
257 assignments across 35), `mode` (145 reads and 302 assignments across 43),
and `menu` (172 reads and 99 assignments across 32). `WriterApp` is referenced
in 99 terminal modules and `DocumentBuffers` in 68; these are shared service
and editing dependencies rather than scalar-state ownership candidates. This
evidence points next to user-notice routing,
command input/modal lifecycle and the application-service façade. Pane layout
is now an owner but still coordinates with `PaneStates`; the active `PaneLayout`
and pending restore tree remain separate because they have different
lifecycles.

The CSV includes broad reader/writer modules, so architecture changes should
start with high-value cross-subsystem flows and narrow interfaces at their
boundaries. The generated inventory does not itself claim that an `AppState`
field has been fully encapsulated.

### Story-app import test boundaries

Six synthetic import application tests were inline in `story-app`'s large
crate root. The two Ranperen tests now live in `src/tests/ranperen.rs`; the
staged manuscript and Org tests live in `src/tests/document_import.rs`. Their
identifiers, fixtures and assertions are retained. Targeted serial runs passed
2/2 Ranperen tests and 4/4 document-import tests. The architecture guard
requires both modules and rejects their representative integration tests
returning to `lib.rs`. This is test-suite separation only; importer
implementations and production behavior are unchanged.

### Find and Replace activity ownership

Find/Replace had five independent fields on `AppState`: the query panel,
staged replacement targets, the multi-replacement preview, and the current
target/match indices. These values share one activity lifecycle: opening a
query, collecting revision-bound targets, navigating the preview, applying or
cancelling, and clearing transient state on project transition. They now live
in `FindReplaceState`, which exposes typed panel, staged-target and preview
position operations. Rendering and input handlers consume this owner rather
than independent root fields. Existing replacement validation and document
revision checks remain in their workflows.

The static field inventory now contains 121 `AppState` fields (24 with an
explicit owner hint and 97 awaiting review). `FindReplaceState` is referenced
from 17 modules including tests; this identifies coordination call sites and
is not a claim of exclusive subsystem ownership. A focused standalone owner
test covers activity defaults and preview-position transitions. The terminal
architecture guard rejects the former raw fields and requires the owner.
Follow-up work should narrow the high fan-out interactions through small
immutable projections or focused operations when doing so preserves the
existing keyboard and render workflows. It should not expose additional
`AppState` access as a substitute.

Verification for this slice: `cargo check -p writers-ide-terminal` and the
focused Find/Replace unit filter passed (5/5). Its matching PTY filter first
reported 10/12; the two failures exposed separate existing author-facing
issues: a no-match message incorrectly described a formatting filter when no
filter was set, and the 80-column Find status truncated “Bold” to “B”. The
no-filter message and status-line compactness were corrected, then both exact
production PTY cases passed individually. The other ten PTY cases had passed
in the filtered run. This is focused verification, not a complete PTY or T4
qualification. Human acceptance remains outstanding.

### Write-or-Die challenge ownership

The active challenge is now owned by `WritingChallengeState`. It contains the
isolated buffer identity, origin pane and manuscript identities, workspace and
cursor restoration values, challenge target and timing, inactivity state,
grace pauses, penalty counters and optional destination. `AppState` no longer
stores a raw active-challenge option; workflows query active/idle state or use
the owner to start and finish the lifecycle. Challenge policy and terminal
effects remain in the writing-challenge workflow, and persisted challenge
records remain owned by `WriterApp`.

The regenerated field/access inventory records 121 root fields: 24 with an
explicit subsystem owner hint and 97 still requiring field-by-field review.
`WritingChallengeState` is accessed by 27 modules because many operations
must reject project, pane or buffer transitions while the isolated session is
active. That fan-out is visible and remains a candidate for narrower
capability-level checks, but it no longer permits creating a second active
challenge by assigning a root `Option`. An owner-level lifecycle test covers
start, timer-state mutation and finish; the focused production PTY challenge
filter passed 6/6, including timeout and repeated Kamikaze penalties. These
are targeted results, not full T4 qualification or human acceptance.

### Top-level menu interaction ownership

The transient menu root and highlighted command are now held by
`MenuInteractionState`, rather than an `Option<MenuState>` field on
`AppState`. The owner exposes lifecycle operations, a copied read projection,
and focused selection/root updates. Rendering, help, tutorials, command
dispatch and other workflows can inspect or close menu state without owning
its storage representation. The authoritative menu interaction remains in
`menu_workflow`; persisted command bindings and menu command definitions are
unchanged. `AppState` still coordinates when other activities close the menu,
so the 32-module access fan-out is recorded for future capability-boundary
work rather than hidden by moving code alone.

The inventory identifies 121 root fields, 24 with named owner hints and 97
still awaiting field-by-field review. `menu_state` has 274 lexical read or
uncertain-access candidates across the menu workflow and its consumers; the
inventory is not a Rust dataflow proof. The architecture guard now rejects a
raw `menu` field on `AppState` and checks the menu owner interface.

Verification: terminal `cargo check` passed. The owner lifecycle unit test
passed. The 68-test menu-filter run produced 65 passes and three failures:
the expected File-menu command list differs from current registered commands,
the Plugins-root test expects a root unavailable in its fixture, and a scene
menu rendering assertion did not find its inclusion row. These assertions
were not weakened. The extraction preserves the former `Option<MenuState>`
copy/read, mutation and assignment semantics; the failures are recorded as
unresolved menu-suite results, not as a verified pass. The run is focused and
does not constitute complete PTY/T4 qualification or human acceptance. A
focused production PTY invocation also failed when the harness expected the
Reference Library text after an idle Escape and observed an empty snapshot;
the harness source was already author-modified and was not changed. This is
an unresolved production workflow failure, with cause not established by this
state extraction.

### Unified outline destination identity

The active prose-document destination was a second `AppState` target beside
`OutlineMovementState`, although Scene, structural-node and prose-document
relocation are mutually exclusive while the destination chooser is active.
`OutlineMovementState` now represents all three identities with one typed
target and exposes a content-unit projection to the existing prose movement
workflow. Cancellation and failed movement clear that owner; starting another
move replaces the previous target atomically. This removes the duplicate
`prose_move_target` root field without changing move validation or persistence.

The regenerated inventory now contains 120 root fields, with 24 named owner
hints and 96 fields still awaiting review. The focused owner test covers
exclusive Scene, structural and content-unit target projections; two existing
Scene movement tests passed. The production PTY test
`structural_move_to_reparents_a_chapter_branch_through_the_production_pty`
passed. Terminal compilation and the architecture guard passed; human
acceptance is outstanding.

### Custom metadata definition lifecycle

The pending custom-field definition/edit object and its stage enum now live in
`CustomMetadataState`. This groups field identity, owner applicability, type,
name, enum choices, reference kind and edit stage behind one lifecycle owner.
The terminal root and application handlers use the pending/set/clear
interface; project persistence and field validation remain in the existing
custom metadata workflow and application services. The formerly separate
`pending_custom_field_definition` root option is removed.

The regenerated inventory contains 120 root fields: 25 with named owner hints
and 95 still awaiting review. The focused owner lifecycle test and the
existing book custom-metadata workflow unit test passed. The production PTY
workflow for creating/editing Section and Chapter metadata first failed at
its clean-exit wait, then passed on one traced retry. The trace showed its
Ctrl+Q and required-backup preparation path, but does not establish the cause
of the first failure; treat it as a timing-sensitive unresolved observation,
not proof of a product fix. Human acceptance remains outstanding.

### Command palette session ownership

`CommandPaletteState` and its buffer-choice model now reside with the command
palette workflow. `CommandPaletteSession` owns whether a palette is open and
provides current/set/close operations. Menu, buffer, project and plugin flows
request closure through that owner; render and diagnostic projections query
its active state. Command definitions, alias ranking, shortcuts and dispatch
remain unchanged. The state inventory now reports 120 root fields, 26 with
named owner hints and 94 awaiting review; command-palette access has 75
lexical candidates across 21 modules, including tests.

Verification: terminal compile and the architecture guard passed. The owner
lifecycle test and four existing command-palette workflow tests passed (5/5
for the palette-filtered unit run). Full PTY/T4 qualification and human
acceptance remain outstanding.

### Saved scene-query construction ownership

The transient saved-query builder now owns its in-progress name, optional
custom metadata field, and ordered filter list as one `SceneQueryBuilderState`
in `scene_query_state`. Its typed operations set or clear the name and field,
append a filter, and clear the active filter list. This replaces three
independent root fields in `AppState`; saved query persistence, filtering
semantics, and project data ownership remain in the existing application and
storage services. The state is still coordinated by `AppState`, so this is a
bounded state-ownership improvement, not a claim that all query workflow
coupling has been removed.

At this checkpoint, the regenerated static inventory contained 118 `AppState`
fields: 27 with explicit owner hints and 91 awaiting field-level review. The inventory counts
lexical candidates, not proven Rust dataflow. The architecture guard rejects
the former query fields and checks for the typed owner. Terminal compilation,
the query-owner lifecycle unit test, and the guard passed. The production PTY
journey `saved_scene_status_query_is_created_and_applied_through_production_menus`
did not complete within the observed run window and was interrupted; its
result is incomplete, not a pass or a confirmed application failure. No
complete PTY/T4 qualification or human acceptance is claimed.

### Write or Die setup and session state

The optional challenge-setup dialogue moved into the existing
`WritingChallengeState` beside the active session. The challenge workflow
uses setup open/read/edit/take/close operations, and rendering receives a
read-only setup projection. This removes the second, independently managed
Write or Die root field and makes setup cancellation and validation recovery
part of the challenge state lifecycle. It does not change challenge defaults,
timing, persistence, or input behavior.

`cargo check -p writers-ide-terminal` passed after the migration. A focused
setup-owner unit test was added, but two serial test attempts lost their
process output after reporting test-binary compilation; no conclusive test
result is available, so that test remains unverified. The
production challenge workflow was not rerun for this state-only migration.
The architecture guard now rejects a direct `challenge_setup` field on
`AppState` and checks that `WritingChallengeState` owns setup operations; the
guard passed after the migration. The current static inventory contains 117
root fields, 27 with explicit owner hints and 90 awaiting field-level review.
Full integrated regression and human acceptance remain outstanding.

### Story application structural outline use cases

The contiguous structural-outline use cases were extracted from
`story-app/src/lib.rs` into `story-app/src/outline_operations.rs`. The module
owns the `WriterApp` implementations for structural creation and batch
generation, promotion/removal and restoration, ordered movement and history,
grouping, and subtree duplication. The public façade remains available and
storage access continues through the existing `WriterApp`/`ProjectStore`
boundary. Project creation/opening and scene/document operations were left in
the root because they are separate lifecycle and prose concerns. Explicit
imports are used; no wildcard import or `include!` boundary was added.

The application root fell from 13,319 to 12,855 lines. The focused
`story-app` test `outline_batch_duplication_archives_earlier_copies_if_a_later_copy_fails`
passed, and `cargo check -p story-app` passed. The architecture guard now
checks that representative outline use cases remain in the new module. The
storage root is still approximately 34,623 lines and currently has separate
author changes in the worktree; its decomposition remains an open task and
those changes were not touched. These results do not constitute workspace or
T4 qualification.

### Story application project lifecycle

Project preferences seeding, creation from existing definitions and templates,
open, save-state checks, project metadata/settings, discard, and compile
publication recovery now reside in `story-app/src/project_lifecycle.rs`. This
keeps the externally used `WriterApp` methods stable while grouping their
application-level lifecycle behavior. It reuses the existing `ProjectStore`,
project-template services, and compile recovery helper; no second persistence
path was introduced. Explicit imports document its dependencies.

The `story-app` root is now 12,539 lines (from the guard's previous 12,855
measurement). `cargo check -p story-app` passed. Focused tests
`user_writing_language_is_independent_and_seeds_new_projects` and
`template_with_required_field_without_default_does_not_publish_a_project`
passed, as did `outline_batch_duplication_archives_earlier_copies_if_a_later_copy_fails`
after the preceding outline extraction. The architecture guard enforces the
module placement. Storage decomposition is still pending because
`story-storage/src/lib.rs` contains concurrent author-owned changes; the
current storage root remains near the guard's 34,700-line ceiling. No full
workspace/T4 verification is claimed.

### Saved queries and author-defined analysis reports

Scene query CRUD, expression configuration, query execution/evidence,
character-absence assertions and project search now live in
`story-app/src/scene_queries.rs`. Saved report definitions now live in
`story-app/src/saved_analysis_reports.rs`, together with their filename
normalisation, symlink/non-file rejection and directory validation. The
cross-cutting atomic file writer and directory-sync primitive remain shared at
the crate root because other project services use them. This keeps query
execution and report-file lifecycle as separate cohesive capabilities while
preserving the public `WriterApp` API.

`cargo check -p story-app` passed, and
`portable_analysis_report_definitions_save_list_and_reopen_with_project`
passed. The architecture guard now checks representative methods and report
path validation remain in their subsystem modules. No full workspace/T4 run
or human acceptance is claimed. The `story-app` root is now 12,277 lines.

### Compilation and publication boundary

Pipeline input preparation, publication metadata projection, artifact creation,
source-ID and selection compilation, compile diagnostics, and atomic artifact
publication/recovery now live in `story-app/src/compilation.rs`. The public
`WriterApp` methods remain compatible, while the crate root no longer owns the
large compile/publish implementation block. Shared atomic file-set helpers
remain at the root because other project use cases consume them. This is a
cohesive use-case boundary rather than a second application façade.

`CARGO_BUILD_JOBS=1 cargo check -p story-app`,
`cargo test -p story-app compile_artifact_exposes_portable_markdown_and_source_map`,
and `cargo test -p story-app compile_publication_journal_rolls_back_after_crash_and_project_relocation`
passed after extraction. The root now has 11,689 lines and compilation module
605 lines. The architecture guard checks that representative compile and
publish entry points remain outside the root. No full workspace/T4 run or human
acceptance is claimed.

### AppState custom-metadata lifecycle ownership

The pending custom-field definition, pending scene-value edit, selected-scene
targets, pending owner-value edit, and owner field-management identity now share
`CustomMetadataState`. AppState no longer stores the four latter values as
independent fields. Callers use typed pending/set/take/clear operations; the
owner exposes target IDs read-only and clears them explicitly. The field
inventory now has 113 AppState fields, down from 117 at the preceding recorded
checkpoint. Syntax-based accesses to `custom_metadata_state` occur in the
custom-metadata workflow, command input, rendering, and relevant tests; the
underlying pending values are no longer separately writable by those modules.

`CARGO_BUILD_JOBS=1 cargo check -p writers-ide-terminal` passed. The focused
owner lifecycle unit test passed, and four related metadata production PTY
tests passed. The adjacent `scene_custom_metadata_is_visible_in_the_production_outline_pty`
journey failed twice at its Scene Goal save confirmation before reaching its
custom-field workflow; its relationship to this ownership change is
unconfirmed and it remains an unresolved author-facing failure. The
architecture guard checks that the pending metadata fields stay behind
`CustomMetadataState`.
No full regression or human acceptance is claimed.

### AppState scene-association dialog ownership

In-progress plotline edits, character-participation edits, bulk scene
association selection, and create-and-associate prompts now live in
`SceneAssociationState`. Their staged values and lifecycle are exposed through
typed read, mutable edit, set, and take operations. The plotline and character
editors remain in their existing presentation workflows, but their pending
dialog payloads are owned in one state boundary shared with Scene Metadata.
The current static AppState inventory is regenerated with this change and
records 109 fields, four fewer than the previous 113-field checkpoint.

`CARGO_BUILD_JOBS=1 cargo check -p writers-ide-terminal` passed. The owner
lifecycle unit test and production PTY journeys
`selected_scenes_receive_character_participation_through_the_production_pty`
and `selected_scenes_share_plotline_membership_through_the_production_pty`
passed. The architecture guard checks the owner and rejects the old pending
fields on `AppState`. No full PTY/T4 run or human acceptance is claimed.

### Managed compilation profiles and run records

Named compile-profile storage, built-in profile seeding, compilation execution
with diagnostic overrides, managed-output manifests, compile-run records and
cleaning of managed artifacts now live in `story-app/src/compilation_profiles.rs`.
This is kept separate from input projection/artifact publication in
`compilation.rs`; both use the same existing storage and publication helpers.
The only cross-module operation opened to the sibling module is the narrow
compile-run record persistence method.

`CARGO_BUILD_JOBS=1 cargo check -p story-app` passed. The focused tests
`compile_configuration_paths_cannot_escape_managed_output_or_follow_symlinks`
and `named_compile_configuration_tracks_only_managed_outputs_and_preserves_sources`
passed. The architecture guard now checks the module placement and removal of
representative operations from the root. This extraction does not establish
full workspace/T4 qualification or human acceptance.

### Compile preflight diagnostics boundary

Diagnostic generation from the canonical compile IR, language-aware hygiene
and grammar findings, source-mapped diagnostic construction, author-managed
suppressions, and compile-source fingerprints now live in
`story-app/src/compile_diagnostics.rs`. Named profile execution and artifact
rendering consume these operations through the same `WriterApp` facade. Only
the internal IR-policy and fingerprint calls are visible to sibling modules.

`CARGO_BUILD_JOBS=1 cargo check -p story-app` passed. The focused tests
`compile_diagnostics_include_revision_mapped_proofreading_and_werror_blocks_output`
and `finding_suppressions_are_audited_expiring_and_revalidated_against_current_findings`
passed. The architecture guard checks representative diagnostic methods are
outside `lib.rs`. No full workspace/T4 verification or human acceptance is
claimed.

### Derived processing and extraction boundary

Derived `PipelineInput` construction (including optional transclusion and
publication overrides), processing recipe execution, extraction-proposal file
operations, approved knowledge-claim changes, and Ollama-backed extraction
now live in `story-app/src/processing.rs`. This keeps the optional extraction
service and processing projection out of the crate façade while reusing the
existing storage and pipeline services. The compile subsystem uses the two
processing-input projection methods through crate-visible interfaces.

`CARGO_BUILD_JOBS=1 cargo check -p story-app` and
`cargo test -p story-app optional_processing_transclusion_expands_a_derived_compile_view`
passed. The architecture guard checks that representative processing and
extraction operations stay out of `lib.rs`. No full regression qualification
or human acceptance is claimed.

### Story-app compilation test boundary

The compile/artifact/profile/diagnostic regression cases were moved unchanged
from the embedded `story-app` crate-root test module to
`story-app/src/tests/compilation.rs`. Test names and assertions are preserved;
the shared fixture and imports remain available through the existing parent
test module. The architecture guard prevents the representative publication
test from returning to the root test block.

The focused tests `compile_artifact_exposes_portable_markdown_and_source_map`
and `compile_configuration_paths_cannot_escape_managed_output_or_follow_symlinks`
passed under their new `tests::compilation` module path. This is test
organization only and does not claim broader regression qualification.

The six structural split/merge tests were also moved unchanged to
`story-app/src/tests/scene_merge.rs`, retaining their original names and
assertions. The focused `scene_merge_undo_and_redo_restore_source_identity_content_and_metadata`
test passed after the move. The architecture guard now keeps this regression
group outside the crate-root test block.

Four remaining project snapshot/recovery tests covering archived-scene
reactivation, content-unit restoration, relocatable project restore and
read-only/in-place restore were moved unchanged into the existing
`story-app/src/tests/project_history.rs`. The focused archived-scene and
restore-preview journeys passed under `tests::project_history`; the guard now
checks that the restore-preview case stays outside `lib.rs`.

The contiguous chronology, project-language and template persistence tests,
plus continuous-manuscript source-order tests, now live in
`story-app/src/tests/project_model.rs`. The focused chronology-preference and
continuous-source-order tests passed under `tests::project_model`. Test names
and assertions were retained; the architecture guard checks that the
representative chronology test stays out of the crate-root test block.

The two remaining inline Scrivener acceptance tests for source status mapping
and available Book metadata now sit in `story-app/src/tests/scrivener.rs`.
Both named tests passed after relocation; the architecture guard keeps them in
the import-focused test group.

### Scrivener import/publication workflow boundary

The `WriterApp` workflows that materialize embedded Scrivener assets and
translate imported compile settings into saved edition profiles, plus profile
listing and compilation, now live in `story-app/src/scrivener_compile.rs`.
They continue to use the existing assembly and safe project-file services;
this is a responsibility boundary, not a parallel persistence path. The
`story-app` root now measures 5,910 lines, and the architecture guard ratchets
it to 6,200 while checking that the Scrivener operations remain in their
domain module.

`CARGO_BUILD_JOBS=1 cargo check -p story-app`, the three
`cargo test -p story-app scrivener_profile` tests, the architecture guard and
`git diff --check` passed. This does not claim full regression qualification
or human acceptance.

### Story-app processing regression module

The six embedded tests for revision-checked suggestion application, optional
processing transclusion and extraction-proposal review were moved unchanged
to `story-app/src/tests/processing.rs`. Their names and assertion bodies are
preserved, and the architecture guard requires this group to remain outside
the crate-root test block. All six `cargo test -p story-app processing::`
tests passed. This changes test organization only; it does not claim broader
regression qualification.

### Background print worker ownership

`AppState` previously stored the pending printer worker's channel receiver
directly. `PrintExecutionState` in `apps/terminal/src/print_workflow.rs` now
owns worker start, pending status and completion/disconnect polling; the app
workflow only turns the typed completion into user-facing status. The
AppState access inventory and architecture guard were updated so the receiver
cannot quietly return as an unowned root field.

The two print-state lifecycle tests and the existing File → Print workflow
test passed with `CARGO_BUILD_JOBS=1 cargo test -p writers-ide-terminal
print_state_` and `cargo test -p writers-ide-terminal
file_menu_print_opens_the_shared_print_pdf_workflow`. This is focused
verification, not full terminal or T4 qualification.

### Outline-to-manuscript return context ownership

The one-shot context captured when opening prose from an Outliner is now
owned by `OutlineReturnState` in `manuscript_open_workflow.rs`. The context
records the originating pane identity and selection/viewport, exposes
remember/clear/take transitions, and is consumed once by Escape handling.
Workspace switching clears it through the owner. The AppState inventory and
architecture guard now track this lifecycle boundary.

The owner lifecycle test and existing
`escape_from_outline_open_returns_to_origin_and_idle_escape_stays_there`
workflow test passed. The full production PTY and T4 suites were not run.

### Scene-split confirmation state ownership

The source identity, saved-content hash, split byte boundary, and captured
prefix/suffix for a pending scene split now live in `SceneSplitState` beside
the split workflow. Input confirmation consumes the pending snapshot; an
application refusal restores it for correction, and Escape clears it. This
removes another transient document operation from the AppState field list
without changing split semantics. The production PTY test
`production_pty_splits_a_scene_through_the_edit_menu_and_persists_both_documents`
passed after the state move.

### Destructive confirmation state ownership

Pending removal confirmations for Scenes, prose documents, structural
nodes, Reference Library entries and series membership now live behind
`DestructiveActionState` in `destructive_action_dialogs.rs`. Rendering reads
typed state projections, the command workflow updates structural choices
through typed mutable access, and subsystem workflows use explicit set/clear
methods. The raw pending dialog fields have been removed from AppState.

`CARGO_BUILD_JOBS=1 cargo test -p writers-ide-terminal removal` passed 14
focused unit tests and 7 production PTY tests, including cancellation,
rehome, restore and source-preservation paths. This is a targeted gate, not
full regression qualification. The separate
`removing_a_series_book_keeps_project_and_can_be_restored_from_file_menu`
workflow also passed after series membership removal joined the same owner.

### Story-app analysis regression module

Five analytics and saved-report tests were moved unchanged into
`story-app/src/tests/analysis.rs`, preserving their names and assertions. The
architecture guard keeps this group outside the crate-root test block. All
five `cargo test -p story-app tests::analysis::` cases passed; full regression
qualification remains outstanding.

### Story-app narrative-entity regression module

Eleven character, association, relationship, and custom-field persistence
tests were moved unchanged to `story-app/src/tests/narrative_entities.rs`.
The module preserves names and assertions and is enforced by the architecture
guard. All eleven `cargo test -p story-app tests::narrative_entities::` cases
passed; this is focused verification, not full regression qualification.

### Story-app publication regression module

Six tests for compile output protection, publication-journal recovery,
assembly inclusion/order, and Scrivener layout interpretation were moved
unchanged to `story-app/src/tests/publication.rs`. The architecture guard
keeps this group independently selectable. All six
`cargo test -p story-app tests::publication::` tests passed; full regression
qualification remains outstanding.

### Scene projection ownership

The active and archived Scene-row caches are now owned by `SceneProjectionState`
in `apps/terminal/src/scene_projection_state.rs`. AppState coordinates its
refresh lifecycle, while consumers receive read-only slices and saved manuscript
word counts are applied through an identity-based owner operation. This keeps
projection bookkeeping out of the composition root and prevents individual
workflows from mutating cached row details. The architecture guard rejects raw
`scenes` and `removed_scene_rows` fields on AppState, and the access inventory
records the new owner. Focused terminal verification is recorded with the
implementation commit; this extraction is not a full regression qualification.


### Passage bookmark and temporary-mark ownership

Named persistent passage bookmarks and session-only marks now live in
`PassageMarkState`. It provides read-only access for listing/jumping and
separate insert/remove operations for the two lifetimes. `EditorToolsFile`
remains the serialization DTO: only persistent bookmarks are written to the
existing project-local JSON format, while temporary marks are recreated empty
for each terminal session. The AppState inventory and guard enforce this
boundary. Existing persistence, scene-move and CRLF workflow tests are retained.

Focused passage-mark verification on this checkpoint:
`CARGO_BUILD_JOBS=1 cargo test -p writers-ide-terminal bookmarks`,
`CARGO_BUILD_JOBS=1 cargo test -p writers-ide-terminal named_manuscript_bookmark`,
and `CARGO_BUILD_JOBS=1 cargo test -p writers-ide-terminal temporary_marks` all
passed. These confirm CRLF/unopened-document resolution, persistent bookmark
survival across restart and scene movement, and non-persistence of temporary
marks. They are focused workflow tests, not T4 qualification.


### Tutorial session ownership

The tutorial preference path and cached progress label now belong to
`TutorialSessionState`. Workflow code uses the typed path and label operations;
the existing onboarding persistence format and preference files are unchanged.
Temporary project transitions copy the preference path through the owner. The
architecture guard prevents the two raw fields from returning to AppState.

Tutorial-session verification for this increment: terminal `cargo check` passed,
and the focused `tutorial_` group completed 17 tests successfully with one
failure. `tests::interaction_and_commands::guided_tutorial_requires_real_actions_and_resumes_at_the_current_lesson_context`
reproduced the existing search-lesson assertion (expected step 5, observed
step 4 after the search reported `Match 2/7`). The extraction leaves the
find/search implementation unchanged; this failure is recorded as unresolved
and no assertion was changed. This focused run is not a full regression gate.


### Scrivener application import boundary

The 490-line inventory-to-project mapping now resides in
`crates/story-app/src/scrivener_import.rs`; `WriterApp::import_scrivener_inventory`
retains the public application API and delegates to the subsystem method. The
mapper still uses the existing `WriterApp` services for hierarchy, documents,
metadata, research, inclusion, provenance and import-run persistence. This is
an extraction, not a new importer or storage path. `cargo check -p story-app`
and all 11 `tests::scrivener::` application tests passed. The architecture guard
now keeps the mapping out of the crate-root façade.


### Scene split/merge application boundary

The author-facing `WriterApp::split_scene_document` operation now resides in
`scene_merge.rs` with the related merge, rollback and Undo/Redo use cases. Its
public method signature and behavior are unchanged. Focused verification ran
all six `story-app` scene-merge tests; all passed, including split snapshots,
format-preserving passage checks, stale-source rejection and merge recovery.
The architecture guard prevents the split operation from returning to the
crate-root façade.


### Staged manuscript import boundary

The generic `ManuscriptStaging` application workflow now resides in
`story-app/src/manuscript_import.rs` and is called through the unchanged public
`WriterApp::import_staged_manuscript` method. It continues to use the existing
project service, import provenance, Unicode policy and persistence operations.
The four `tests::document_import::` regressions passed, covering source
preservation, provenance, Unicode feedback and Org hierarchy mapping. The
architecture guard keeps the implementation out of the root façade.


### Project-template capture boundary

The logic that captures a project structure as a declarative reusable template
now lives in `project_lifecycle.rs`, beside template creation and lifecycle
operations. It still omits manuscript prose and validates project-specific
field defaults as before. The targeted
`tests::project_model::saving_project_as_template_preserves_structure_but_never_copies_prose`
test passed, as did `cargo check -p story-app`; the architecture guard keeps
this workflow out of the crate root.


### Pending manuscript insertion state boundary

`AppState` now delegates the pending semantic-index entry, publication
replacement edit and Book publication-field edit lifecycles to
`DocumentInsertionState`. The owner exposes typed set/take/clear/query
operations, while preserving the existing edit validation, document revision
checks, publication persistence and Escape behavior in the established
workflows. `cargo check --locked --offline -p writers-ide-terminal` passed;
the new owner lifecycle test and semantic-index production PTY workflow passed.
This is an ownership boundary, not a new manuscript editing path.


### Stable symbol export application boundary

The `WriterApp` methods that collect project symbols and emit the safe Markdown
symbol index plus Emacs TAGS file now live in `story-app/src/symbol_export.rs`.
The public façade and project-safe atomic writes are unchanged. The focused
`emacs_tags_export_points_to_stable_symbol_index_entries_and_keeps_utf8_offsets`
application regression passed. The broader workspace and T4 suites were not
run for this bounded extraction.


### Snippet state ownership boundary

Project and personal snippet definitions, the personal snippet path, and the
temporary insertion chooser/preview now share `SnippetState`. `AppState` no
longer stores these five related concerns as independent fields. Insertion,
preview freshness checks, cancellation, project switching, and the existing
editor-tools persistence format remain on their original workflow paths. The
focused snippet tests passed (3/3), including chooser access and pane-targeted
preview invalidation.


### Analysis dataset application boundary

The `WriterApp::analytics_dataset` projection now lives in
`story-app/src/analytics_dataset.rs`, separating canonical project reads and
identity-safe hierarchy projection from the crate-root service façade. The
public method remains the same and still assembles records from the one
`ProjectStore`. `cargo check -p story-app` and all five application analysis
tests passed.


### Structural conversion storage boundary

Structural Section/Chapter/Scene conversion and the associated transactional
Undo/Redo/history operations now live in
`story-storage/src/structural_conversion.rs`. The implementation retains the
existing immediate transactions, validation helpers, content/metadata
preservation and operation journal. `cargo check -p story-storage` and all five
matching conversion tests passed. This extraction did not stage or alter the
separate author-owned latest-schema compatibility change in `lib.rs`.


### Passage and semantic-index storage boundary

Passage anchor creation/listing, semantic index entry persistence, language
tags and hash-guarded passage reanchoring now live in
`story-storage/src/passage_index.rs`. They share the stable anchor identity and
source-revision contract, and use the existing connection and transaction
helpers. The focused passage filter passed 3/3 and the semantic-index
persistence/reanchoring regression passed 1/1; no schema or on-disk
representation changed.


### Backup and restore storage boundary

Project directory backup, ZIP archive creation, hash-manifest verification and
non-overwriting restore now live in `story-storage/src/backup_archive.rs`.
Staging, SQLite online-backup consistency, source verification, sync and
publication safeguards remain intact. Focused backup tests passed 10/10 and
archive-restore path/symlink tests passed 2/2. No backup format or API changed.


### Remaining storage boundary constraint

The storage crate root remains oversized and requires a staged extraction
across schema/migrations, project lifecycle, outline operations, documents,
metadata, history and reporting. At this checkpoint
`crates/story-storage/src/lib.rs` still contains protected author-owned
uncommitted P0 save/schema work. The extraction commits use partial staging so
those schema/test hunks remain unstaged and untouched; subsequent root
extractions must continue to preserve that boundary. Existing extracted
storage boundaries also include `project_save.rs` and
`diagnostic_transaction.rs`.


### Clipboard ownership boundary

The terminal's local manuscript clipboard text, format-only clipboard and
one-shot terminal clipboard output now belong to `ClipboardState` in
`apps/terminal/src/clipboard_state.rs`. UI workflows obtain narrow text access
for existing single-line editors and use typed operations for formatting and
terminal delivery. The delivery payload is consumed once and remains distinct
from the application's clipboard contents. `cargo check -p
writers-ide-terminal` and the multiline copy/cut/paste regression passed; all
four format-only clipboard unit tests passed; and the production PTY
cross-document clipboard journey passed (26.56 s). The terminal architecture
guard passed over 217 Rust files. Human acceptance remains open.


### Continuous manuscript projection boundary

`WriterApp::list_manuscript_documents` now lives in
`story-app/src/manuscript_documents.rs`. The implementation keeps structural
parent validation, deterministic sibling ordering, structural-container prose
precedence and scene traversal together as an authoring projection. It still
returns stable document identities without loading body text and does not
filter author-visible documents by publication inclusion. The existing two
`continuous_manuscript_*` regression tests passed after extraction. The
`story-app` root retains the public projection type and service facade; no
storage schema or public call signature changed.


### Proofreading suppression storage boundary

Diagnostic suppression validation and persistence now live in
`story-storage/src/diagnostic_suppression.rs`. The service validates rule,
scene and finding scopes, required reasons, timestamps, expiry and lifecycle
states before writing. Its existing focused storage regression passed after
the move. This extraction changes no schema, record format or public method
signature, and does not touch the separate author-owned schema update in
`story-storage/src/lib.rs`.


### Outline creation storage boundary

Single and bulk structural creation, mixed sibling insertion and nested
chapter/scene generation now live in `story-storage/src/outline_creation.rs`.
The storage root continues to own the shared mixed-order primitives used by
other operations; the extracted application services retain explicit imports
and existing project-store transactions. Structural batch insertion and
generated chapter/scene undo-redo-after-reopen regressions both passed. Scene
file staging, metadata defaults, persistent batch history, and cleanup on
transaction failure were preserved without changing public APIs or schema.


### Focused scene-open chooser ownership

The temporary scene chooser used by “Open Scene in Focused Pane” now belongs to
`SceneOpenPickerState`. Keyboard selection, Escape, opening, rendering and
diagnostic modal reporting all use the state owner; project and pane identities
remain unchanged. Terminal compilation and the production-state regression
that switches scenes while retaining an unsaved first-pane buffer passed.


### Interactive Scrivener wizard ownership

The optional interactive Scrivener import wizard now lives behind
`ScrivenerImportState`; browser selection, preview editing, series transitions,
rendering and project-transition completion use typed `current`, `start`,
`is_open` and `clear` operations. The existing current-project import
regression passed, including preservation of pre-existing scene and prose
content. This keeps source project handling and import semantics unchanged.


### Structural and manuscript storage projections

`ProjectStore::list_structural_nodes` and
`list_manuscript_text_document_summaries` now live in
`story-storage/src/outline_projection.rs`. The module returns stable hierarchy
and prose-document identities without opening prose files, and preserves the
existing rule that authoring views include documents regardless of publication
exclusion. Both continuous-manuscript application regressions passed after
the move; no storage schema or public method signature changed.


### Structural metadata and hierarchical budgets

Structural title/synopsis updates and manual/calc word-budget operations now
live in `story-storage/src/outline_budgets.rs`. They continue to use the
existing recursive allocation helpers and one immediate transaction for target
changes. The recursive manual-override and deterministic-remainder tests both
passed after extraction; schema and public method signatures are unchanged.


### Special-character picker ownership

The temporary Unicode insertion picker now lives behind
`SpecialCharacterPickerState`, which owns its open/closed lifecycle and
query/selection value. The editor workflow uses take/restore transitions;
rendering, contextual help, diagnostics and input routing use typed read
operations. Existing insertion, undo, recents and invalid-codepoint handling
are unchanged, with a state-owner lifecycle test protecting the boundary.


### Character persistence boundary

Character creation, batch validation, dossier reads/updates, custom-metadata
snapshots, relationship persistence and guarded deletion now live in
`story-storage/src/characters.rs`. The module retains the existing
`ProjectStore` API and transaction helpers; no schema or record changes were
made. Focused verification covers character profile/alias search, atomic
plugin batch creation and independent directional relationships across reopen.


### Publication-profile inclusion boundary

The application-level resolution of scene IDs for analytics under a named
publication profile now resides with publication assemblies. It continues to
use an explicit assembly's included items when configured and otherwise the
canonical per-scene inclusion flags, matching compilation behavior. The public
`WriterApp` method signature and result format are unchanged.


### Destructive macro preview ownership

The pending macro preview now belongs to `MacroPreviewState`, retaining the
macro name, repetition count, source buffer identity, original text and
proposed text as one document-bound value. Project transition cleanup,
rendering, review and confirmation route through the owner; the existing
stale-buffer refusal and confirmation workflow remain intact.

The targeted storage run selected with `cargo test -p story-storage reading_`
reported three passes and one failure. The failing existing migration test,
`version_eight_story_links_migrate_to_reading_document_endpoints`, errors while
SQLite drops a legacy column because the `story_link_source_exists_update`
trigger still references `archived`. The failure is recorded, not attributed to
the extraction; it needs a separate migration-focused investigation. The two
reading-library behavior tests in that run passed.


### Scene snapshot history boundary

`ProjectStore` snapshot creation, integrity checking, diffing, and full or
line-range restoration now live in `story-storage/src/scene_history.rs`.
`WriterApp`'s stable snapshot façade lives in `story-app/src/project_history.rs`
alongside project history and recovery use cases. The move retains optimistic
hash checks, a snapshot before every restore, and the existing journal-backed
scene save path.


### Unicode interaction-state ownership

Unicode inspection scope, language-policy dialogue and safe-paste review now
share `UnicodeDialogState`. The owner provides lifecycle operations for each
modal, while selection/input workflows, rendering, help and diagnostics use
those operations. Paste review continues to retain its source buffer identity,
text and cursor together for stale-location refusal. Existing Unicode workflow
regressions remain the verification target for this state-only move.


### Outline operation dialogue ownership

Structural conversion and bulk outline insertion now share an
`OutlineDialogState` owner. The owner encapsulates both optional dialogues and
provides typed lifecycle/access operations; `AppState` no longer exposes
separate dialog slots. Keyboard handling, rendering, modal diagnostics and
existing tests use that interface. Focused production-terminal regressions
passed for compatible structural conversion, nested-section conversion and
sequential bulk chapter creation with invalid-count rejection. The change
does not alter outline persistence or command behaviour.


### Recent-project selection ownership

The recent-project picker now lives in `RecentProjectPickerState`, with
explicit open, current, clear and is-open operations. Project transitions,
session cleanup, contextual help, modal routing, rendering and diagnostics no
longer read or assign a top-level `AppState` option. Missing recent projects
remain visible and the picker retains its existing selection behavior.


### Write-or-Die recovery dialogue ownership

Recovered-draft selection and save-as-Scene dialogues now belong to the
existing `WritingChallengeState`, alongside challenge setup and active-session
state. The owner controls both modal lifecycles and keeps the serialized draft
record type with the challenge subsystem. Recovery-file operations and
author-visible actions are unchanged; the production project-reopen draft
recovery workflow passed after the move.


### Passage anchors, semantic index entries and story links

The `WriterApp` façade operations for passage anchors, semantic index entries
and direct story-link creation/removal now live in `story_links.rs` alongside
backlink, outgoing-link and inclusion-expansion use cases. Their signatures
and storage calls are unchanged. Focused compilation diagnostics tests for
excluded and stale index anchors passed after the move.


### Structural batch history storage

The large transactional implementations for reading, combining, undoing and
redoing generated structural batch history now live in
`story-storage/src/outline_creation.rs` with the creation operations they
guard. Their transaction ordering, occupancy checks, content-hash checks and
word-budget recalculation are unchanged. Focused regressions passed for
ordered/persistent batch insertion and atomic Chapter/Scene Undo/Redo across
project reopen.


### Research document storage

Research-document creation, source-text loading and ordered summary queries now
live in `story-storage/src/research.rs`. The `ProjectStore` API and query
ordering are unchanged. The existing project search regression, which creates
and indexes a research document alongside manuscript and character content,
passed after the move.


### Writing-goal persistence and calculations

Goal creation, updates, date-scoped activity recording, event reconciliation,
progress calculation and their row/time-zone/snapshot helpers now live in
`story-storage/src/writing_progress.rs`. The project-store methods remain the
same API; challenge and session flows reuse the same shared goal helpers.
Focused ledger/projection and session/recovery regressions both passed.

### Story-event and continuity storage

Story-event CRUD, time-interval boundaries, scene links, character/location
participation, event dependencies, and location incompatibility rules now live
in `story-storage/src/story_events.rs`. The `ProjectStore` methods and existing
transaction and validation semantics are preserved. Focused tests passed for
interval-boundary migration/persistence, typed event associations, dependency
cycle protection, and continuity-rule persistence. This is a storage
responsibility extraction; event/query coordination remains in `story-app`.

### Story links and anchored comments storage

Story-link validation, identity decoding, backlink/outgoing/broken-link queries,
and transclusion expansion now live in `story-storage/src/story_links.rs`.
Passage-anchored personal comment creation and state/list operations live in
`story-storage/src/personal_comments.rs`. Existing passage-anchor storage
remains in its anchor subsystem. Focused integrity tests passed for link cycles,
reanchoring, transclusion, and comment-orphan reporting.

### Story Bible persistence

Narrative-object listing/creation and Story Bible template/profile persistence,
validation, identity checks and reference validation now live in
`story-storage/src/story_bible.rs`. Atomic file writes continue to use the
existing shared durability helpers and profile references still validate
against the project database. The typed template/profile persistence test
passed after extraction.

### Spatial planning-board storage

Planning-board creation, item placement/geometry and connector persistence now
live in `story-storage/src/planning_boards.rs`. Board coordinates remain separate
from manuscript ordering, and the existing storage transaction/constraint
behavior is unchanged. `spatial_planning_board_keeps_positions_separate_from_manuscript_order`
passed after the extraction.

### Manuscript assembly storage

Assembly definitions/items and the durable draft lifecycle (snapshot creation,
validation, conflict-aware commit and reopen) now live in
`story-storage/src/manuscript_assemblies.rs`. The module keeps the existing
`ProjectStore` API and shared text-hash/durable-write helpers. Mixed-scene
assembly draft persistence and external-conflict preservation passed focused
regression after extraction.

### Story-app publication file transactions

Compile output hashing, path safety, atomic project-file writes, multi-file
publication journaling, rollback and recovery now live in
`story-app/src/publication_files.rs`. Compilation, profile, report, chronology,
and export services reuse this shared transaction implementation through
explicit crate-local exports. Journal rollback/cleanup and artifact source-map
regressions passed after extraction. The `WriterApp` compile service remains a
caller; file publication mechanics no longer reside in the crate root.

### Story-app generated publication validation and source helpers

Generated-text extraction for HTML, EPUB, DOCX, ODT, PDF and Kindle output,
including Unicode validation and actionable import feedback, now lives in
`story-app/src/generated_text_validation.rs`. Scrivener source-status mapping
and safe source-tree snapshot copying live in `story-app/src/scrivener_source.rs`.
Global UI/writing-language preference serialization and validation are owned by
`story-app/src/project_preferences.rs`, separate from Scrivener source handling.
The crate root exposes only the crate-local functions needed by existing use
cases and tests. Focused preference persistence, Scrivener status mapping,
generated-PDF text validation and `cargo check -p story-app` passed after the
extraction. Synthetic converter tests that initially hit OS `ETXTBSY` were
rerun serially and passed; this was test-process contention, not a product
failure.

### Analytics dialogue state ownership

Analysis export and report-builder/saved-report modal lifecycles now share an
`AnalyticsDialogState` owner. `AppState` contains one typed owner instead of
two independent optional dialogue fields; callers use explicit open, take,
inspect, edit, set and clear operations. Rendering, command dispatch, modal
input handling, analytics workflows and test setup all use the owner. The
saved-report build/edit/filter/drill-down regression passed after the move.

### Character and scene-status picker ownership

The Character role/plotline/gender picker and manuscript-status/query picker
now live under `SelectionPickerState`. `AppState` no longer owns separate
unrelated optional picker fields. Its owner provides typed inspect, mutate,
set, take and clear operations; the picker records and their selection data
are housed with that lifecycle. Character profile selection, Outliner status
editing, saved-query setup, modal input, rendering and diagnostics use the
owner. Existing character-gender and scene-status/query tests are the focused
regression targets for this move.

### Story-storage custom metadata

The custom-field definition lifecycle, owner applicability, typed values for
Book/Section/Chapter/Scene/Character owners, enum and entity-reference
validation, archival/restoration, bulk writes, and scene filtering now live in
`story-storage/src/custom_metadata.rs`. `ProjectStore` keeps the same public
methods and storage semantics; its SQLite connection and shared typed-value
helpers remain crate-owned. Existing focused regressions passed for batch
atomicity, default updates, owner-scope persistence, character enum metadata,
and validated entity references. The architecture guard prevents these methods
from being reintroduced in `story-storage/src/lib.rs`.

### Plugin proposal ownership

Pending plugin proposals now share `PluginProposalState`: manuscript insert or
replace previews, character create/update proposals, metadata and association
changes, outline create/move proposals, relationships, and explicit AI request
consent. The state exposes typed take/set/read operations, so the composition
root no longer stores a parallel list of proposal slots. Plugin runtime,
proposal approval, return-to-terminal handoff and author-facing tests all use
the owner. Fourteen focused plugin unit tests passed. The filtered package test
also started production PTY plugin workflows; one missing-runtime journey
reported `FAILED` before that run stopped producing output, so the production
PTY subset is not claimed as passed and remains for focused diagnosis.

### Plugin command and configuration dialogue ownership

Plugin host failure details, permission review, command selection, parameter
configuration, and shortcut assignment now share `PluginCommandUiState`.
`AppState` retains the plugin host service but no longer owns five separate
plugin UI lifecycle fields. Call sites use explicit typed state operations,
and the architecture guard prevents those raw slots from returning to the
composition state. The terminal crate compiled and all fourteen filtered
plugin unit tests passed; no production PTY pass is claimed by that filtered
unit-test run.


### Story-storage structural conversion helpers

The transaction-local metadata transfer, subtree conversion, ordering,
conversion history and validation helpers now live beside the public
`ProjectStore` conversion operations in `structural_conversion.rs`. The root
module no longer contains this 729-line conversion helper block. No schema or
storage behavior changed. `cargo check -p story-storage` passed and all five
structural-conversion storage regressions passed serially.

### Editor automation state ownership

Named registers, edit-macro definitions and recording, command-macro
definitions and recording, and project/user text-expansion settings now live
under `EditorAutomationState`. The persisted `editor-tools.json` schema is
unchanged; `AppState` constructs the owner from its existing persisted values.
Focused verification passed for recorded and destructive macro workflows and
for project/user text expansion. One text-expansion test previously exercised
Undo without opening a registered manuscript buffer; its setup now opens a
synthetic Scene before asserting author-facing Undo behavior.

### Story-storage hierarchical word-budget helpers

The deterministic allocation tree, parent-owner resolution, integer remainder
distribution, and owner-row access helpers now live in the existing
`outline_budgets.rs` subsystem alongside its public budget operations. Outline
creation imports only the two storage operations it needs, and other existing
storage methods import the shared allocation helpers from the subsystem. The
root module no longer defines this helper family. `cargo check -p story-storage`
and four focused `word_budget` regressions passed serially.

### Story-storage mixed outline order

Shared sibling ordering across structural nodes and Scenes, parent-key
resolution, subtree enumeration, removal-membership validation and dense
position rewriting now live in `outline_order.rs`. Outline creation and the
root's existing structural operations share these helpers; budget allocation
continues through `outline_budgets`. The existing tables and persisted order
remain unchanged.

### Plugin invocation handoff ownership

The pending validated external-plugin run now belongs to
`PluginInvocationState`. Parameter configuration sets the request and the
terminal event loop takes it once for runtime execution; `AppState` no longer
owns an untyped optional request slot. The pending invocation record remains
defined in the plugin runtime module.

### Project action dialogue state ownership

Series management, story relationships, cross-references, fictional chronology,
writing goals, timed story events, and the project book-type chooser now share
`ProjectActionDialogState`. `AppState` no longer stores the form and book-type
slots directly. Callers use typed set/take/clear/read operations, and the
architecture guard protects the boundary. The terminal crate compiled and the
serial series workflow tests passed (11 tests). The focused cross-reference
tests exposed one existing failure in the ambiguous-target test: it expected
the duplicate-passage diagnostic but did not receive it. The distinct
cross-reference workflow passed; the diagnostic mismatch is recorded as an
outstanding behavior to investigate separately.

### Story-storage mixed outline movement

Public structural movement, explicit mixed-item movement, and atomic one-step
movement with ordering-history recording now live in `outline_movement.rs`.
The existing `ProjectStore` API, SQLite transaction boundaries, order helper
usage, and word-budget recalculation behavior are unchanged. The storage root
lost the 545-line movement block; `cargo check -p story-storage` and focused
serial tests for collective movement, section-boundary movement, cycle
rejection, and cross-parent undo/redo passed.

### Story-storage outline grouping

Group, ungroup, history lookup, and guarded Undo/Redo of a grouped selection
now live in `outline_grouping.rs`. They retain the existing transaction and
history tables and invoke the same mixed-order and word-budget helpers. The
storage root shed the 516-line lifecycle block; `cargo check -p story-storage`
and the mixed outline group/ungroup persistence regression passed.

### Story-storage structural duplication

The structural subtree duplication transaction now lives in
`outline_duplication.rs`, alongside the mixed-ordering operations it uses.
This keeps file staging/cleanup, fresh identity assignment, descendant copy,
metadata transfer, and batch history in one operation module. `ProjectStore`
method signatures and persisted representation are unchanged. Storage check
passed, along with focused structural-subtree and Scene duplication tests.

### Story-app test ownership

The remaining ten broad application integration tests have been moved from the
bottom of `story-app/src/lib.rs` into the existing analysis, compilation,
narrative-entity, processing, and project-model test modules. Production
`WriterApp` public methods remain in `lib.rs` as the intentional application
facade; use-case implementations and projections remain in their existing
domain modules. The story-app library test target passed all 123 tests serially.

### Terminal keybinding interaction ownership

Pending multi-chord context commands and the keyboard-shortcut manager's
capture/filter/confirmation lifecycle now live under
`KeybindingInteractionState`. Input routing and shortcut-dialog workflows use
typed take/set/clear operations, while renderers receive a read-only manager
view. `AppState` no longer owns these two independent optional lifecycles.

### Settings dialogue ownership

Editor preferences, grammar-provider/rule, and manuscript-status editor
lifecycle slots now belong to `SettingsDialogState`. Their existing workflow
modules continue to handle validation and persistence, while rendering and
diagnostics read through the typed owner. Test setup no longer initializes
three unrelated `AppState` options independently.

### Story-storage Scene duplication

Scene duplication and its copied mixed-descendant hierarchy, manuscript files,
associations, metadata and inclusion state now live in `scene_duplication.rs`.
The operation retains the existing transaction and cleanup behavior. The
storage root no longer owns the 470-line implementation; `cargo check` and all
three `duplicate_scene` storage regressions passed serially, including the
existing recursive descendant case.


### Story-storage scene batch creation

Batch insertion of scenes under Book, structural, and Scene outline parents
now lives in `scene_batch_creation.rs`. It retains staged sibling ordering,
validation, transaction boundaries, default metadata insertion, file rollback,
and the legacy unplaced-scene path. `cargo check -p story-storage` passed; focused
batch-creation regressions are being run for this increment.


### Story-storage scene batch creation

Batch insertion of scenes under Book, structural, and Scene outline parents
now lives in `scene_batch_creation.rs`. It retains staged sibling ordering,
validation, transaction boundaries, default metadata insertion, file rollback,
and the legacy unplaced-scene path. `cargo check -p story-storage` passed; all
three focused scene-batch regressions passed serially.


### Terminal command-input substate ownership

Prompt-field Undo/Redo history and the protected hidden prefix for registered
command prompts now belong to `CommandInputState`. The owner provides begin,
record, undo, redo, finish, visibility and backspace-boundary operations;
terminal handlers and rendering no longer directly manage those two AppState
slots. The prompt text, cursor, selection and input mode remain at AppState for
now because they are used by multiple command and editor workflows. Focused
state tests cover edit history reset and protected-prefix display/deletion;
the registered-command prompt and multiline-field authoring regressions passed.
The checked-in access inventory was regenerated from the current AppState and
labels the new owner.


### Story-storage scene and outline item creation

Single Scene creation (placed under Book, Structure or Scene, or left unplaced)
and its shared `create_scene_record` transaction now live in `scene_creation.rs`.
The structural-item-under-Scene operation now lives with the existing outline
creation service. Both continue using the canonical mixed-order helpers and
custom-field default insertion path. `cargo check -p story-storage` passed. Three focused regressions passed: Book
Scene ordering/compile inclusion, placement under every structural container,
and nested-parent schema validation. A broader `scene_`-filtered run passed 52
of 53 tests; the remaining migration fixture fails during setup because a
trigger references a removed `archived` column after its test drops that column.
The current working tree contains separate uncommitted schema/migration edits,
so this is recorded as an unresolved migration-test interaction rather than
attributed to the extracted creation methods.
