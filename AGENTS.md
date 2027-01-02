# Repository development instructions

## Architectural decomposition requirements

- New functionality belongs in the appropriate subsystem; business logic must
  not accumulate in the terminal frontend.
- Keep presentation, domain behavior, persistence and external-process work
  behind cohesive boundaries with explicit interfaces.
- Components must be independently testable wherever practical.
- Do not replace a large module with another catch-all module, or disguise
  coupling with `include!` or arbitrary file splits.
- Large modules require architectural justification. Refactoring and
  maintainability are part of the definition of done for functional changes.
- During decomposition, preserve commands, shortcuts, persisted formats,
  plugin contracts and author-visible behavior; use focused verification and
  record exact tested revisions.

Preserve the approved v1.0 scope, private manuscript fixtures, user-owned UAT
projects and existing acceptance gates. Keep implementation, automated
verification and human acceptance as separate status claims.

## Tiered regression policy

Choose the smallest tier that covers the changed behavior; do not rerun the
entire workspace or production PTY suite after each bounded correction.

- **T0:** formatting, compilation and diff checks for implementation changes.
- **T1:** relevant unit and integration tests for every functional change.
- **T2:** relevant production PTY author journeys for terminal behavior.
- **T3:** complete regression for affected crates at coherent workstream
  checkpoints.
- **T4:** full workspace and production PTY regression is reserved for Beta
  release preparation. Do not initiate another full T4 during routine Alpha
  development. Reopen a focused investigation only when failures reproduce as
  an application defect or indicate a credible manuscript-integrity risk.
- **T5:** human acceptance against an immutable UAT package. Automated tests do
  not close a human acceptance gate.

When a full regression finds a defect, rerun the failing test and related
regressions after correction. Repeat the full suite when needed to establish a
T4 integration or release checkpoint. Select tests using changed behavior and
architectural dependencies, not issue count.

Production PTY execution is expensive. Record individual durations and slow
cases when investigating suite cost. Before increasing concurrency, establish
that processes, project directories, configuration, terminal sessions and
external resources are isolated. Compare serial, 2-, 4- and 8-worker runs where
safe, repeat parallel cases to check stability, and investigate failures or
resource leakage. Never gain speed by removing cases, assertions, diagnostics,
or coverage. Do not migrate frameworks during v1.0; framework evaluation is
tracked by issue #104 for v1.1.

The measured non-PTY workspace unit/binary suite may use four test threads in
CI. Keep the complete workspace/production-PTY release gate serial unless a
full-suite concurrency run establishes safe parallel behavior; the bounded
PTY benchmark found a load-sensitive failure at eight workers.

Keep verification commands, measured limitations and exact tested revisions in
the development docs and handover. Avoid unnecessary generated artifacts and
do not stage private or user-owned files.

## Architectural decomposition rules

- New functionality belongs in the subsystem responsible for that behavior;
  do not accumulate business logic in the terminal frontend.
- Keep presentation, domain rules, persistence and external-process concerns
  behind explicit interfaces. Components should be independently testable
  wherever practical.
- Large modules require an architectural justification and a documented
  decomposition path. Splitting tightly coupled code into arbitrarily named
  files, adding a second monolith, or using `include!` to disguise a large
  source file does not satisfy this rule.
- Refactoring and maintainability are part of the definition of done. A
  behavior-preserving extraction must retain existing command IDs, shortcuts,
  menu routes, plugin contracts, persisted formats and regression assertions.
- Record the boundary and focused verification for each extraction. Do not
  claim a subsystem is independent merely because its code is in another file.

## UAT packaging cadence and safety

During autonomous development, check the durable last-package timestamp and
revision at coherent pushed checkpoints. About every two hours, package the
latest pushed revision with ./tools/build_latest_uat.sh unless that exact
revision already has a verified package. Do not interrupt an active
implementation change to meet the interval; package at the next coherent
committed and pushed checkpoint, then resume development without waiting for
human feedback.

Manual latest-revision packaging uses the same command and does not require
AI assistance. It fetches origin/master, uses the packaging tools from that
revision in a detached worktree, and leaves the development worktree intact.
Packages are staged, smoke-tested and checksum-verified before atomic
publication. Only then may retention keep the three newest managed successful
packages. Before removing an older package, copy and verify its writable data
and preferences. Reject unsafe paths and symlinks, preserve packages in use,
and report deferred cleanup. Never delete UAT/, current-test/, source fixtures
or arbitrary paths as part of package retention.

The durable Alpha counter and last-package timestamp/revision live in the
output root but outside numbered bundles. A failed build must not advance the counter. Package
manifests must distinguish targeted package smoke evidence from a complete T4
regression and must not imply human acceptance.

Exploratory Alpha packages may be built from the latest coherent pushed
revision after successful compilation, package integrity checks and basic
launch/sample-open/clean-exit smoke tests. Every package must record the exact
revision, timestamp, targeted verification performed, full-suite status
(including failures and ignored tests), known defects, unverified
functionality and pending human acceptance. Continue functional development
while UAT is pending. At a coherent pushed checkpoint approximately every two
hours, package the latest revision unless that exact revision already has a
verified bundle. Preserve safe staging, atomic publication, monotonic
numbering, three-package retention, data-preservation, symlink and in-use
safeguards.

Reserve full T4 regression, intermittent harness stabilization and final
automated acceptance for Beta release preparation. During ordinary Alpha
work, prioritize visible author functionality; run formatting, compilation,
relevant Clippy, focused unit/integration tests and production PTY journeys
for terminal changes. Preserve exact commands, diagnostics and classifications
for historical failures. Do not spend disproportionate effort investigating
intermittent PTY failures unless they reproduce as an application defect or
indicate a credible data-integrity risk. Do not weaken tests.

## Architectural decomposition policy

- New author-facing functionality belongs in the appropriate domain or
  application subsystem; the terminal frontend should own input routing,
  presentation and application composition, not accumulate business rules.
- Keep persistence, domain policy and external-process behavior behind existing
  service/module boundaries. Prefer explicit, narrow interfaces and avoid
  shared mutable state where a request/result boundary is practical.
- Components should be independently testable wherever practical. Keep tests
  with the subsystem they verify, preserve all assertions and fixtures, and
  retain production-path tests for author-visible behavior.
- Do not replace `main.rs` with another oversized application module, split
  files cosmetically, or use `include!` to disguise a monolith. Extract
  cohesive responsibilities with their ownership and dependencies made clear.
- Review unusually large modules during implementation. Keep them manageable;
  record a concrete cohesion or data-ownership reason when a module must remain
  large. Refactoring and maintainability are part of definition of done.

## Application state ownership

- Moving methods to another file is not sufficient when the new module still
  has unrestricted access to the terminal `AppState`.
- For each AppState field changed by an increment, identify its lifecycle
  owner, readers, writers, persistence obligations and cross-subsystem
  consumers. Migrate related fields into cohesive owner state when ownership
  is real; do not add mirrored or duplicate state.
- Regenerate `docs/APP_STATE_ACCESS_INVENTORY.csv` after ownership changes.
  It records declared type hints and candidate reader/writer modules; counts
  are lexical evidence, not proof of dataflow or exclusive ownership.
- Keep subsystem-owned collections and lifecycle state behind typed owner
  APIs; callers may inspect immutable projections or request focused mutations,
  but must not take over the owner's collection bookkeeping or invariants.
- Replace cross-subsystem direct field access progressively with narrow typed
  operations or immutable projections. The composition root coordinates these
  owners; it does not make their business decisions.
- Keep domain and application policy testable without constructing the full
  terminal application wherever practical. A small pure helper test does not
  replace a production workflow test when visible behavior is affected.
- Apply the same ownership review to `story-storage`, `story-app` and other
  oversized components. Do not create artificial layers or public APIs solely
  to satisfy a file-size target.
- Add architecture checks as ratchets against root/module regrowth and new
  broad coupling. Establish and review a baseline; do not disguise large code
  with `include!`, and do not grandfather newly extracted modules into
  unrestricted crate-wide access.
- Keep the `PaneStates` backing vector private; use its read-only or mutable
  pane slice for pane-local work and registry methods for membership changes.
  The terminal architecture check guards this boundary against regression.
- Keep Find/Replace query state, staged replacement targets and preview
  selection/position together in `FindReplaceState`. Do not restore the old
  loose `find_panel`, `pending_replace`, `multi_replace_preview`, or preview
  index fields to `AppState`. Add focused owner-state tests and use its typed
  operations when crossing into rendering, key dispatch or replacement logic.
- Keep the isolated Write-or-Die challenge and its origin pane/buffer,
  restoration state and challenge timers in `WritingChallengeState`. Use its
  active/idle and lifecycle operations; do not add the former raw
  `active_challenge` option back to `AppState` or mirror challenge state in
  another activity owner.
- Keep the active top-level menu root and selected command in
  `MenuInteractionState`. Workflows may query a copied menu state or use
  lifecycle/selection operations, but must not reintroduce an optional menu
  field directly on `AppState`.
- Keep custom-field definition/edit stages and their pending owner, type,
  choices and identity in `CustomMetadataState`; other workflows use its
  typed pending/clear lifecycle instead of loose `AppState` fields.
- Keep pending scene-value edits, their selected-scene target set, pending
  owner-value edits and owner-field management identity in `CustomMetadataState`.
  Callers use typed state operations instead of adding independent metadata
  lifecycle fields to `AppState`.
- Keep scene plotline, character, bulk-association and create-and-associate
  dialogue lifecycles in `SceneAssociationState`; dialog workflows use typed
  read/mutate/take operations rather than loose `AppState` pending fields.
- Keep command search, selection, buffer choices and recent-command context in
  `CommandPaletteSession`. Other workflows may close the session or use its
  typed current-state interface; do not restore a raw optional palette field.
- Keep the saved Scene Query builder name, custom-field selection and
  accumulated conditions together in `SceneQueryBuilderState`. Clear or mutate
  them through its focused builder operations rather than unrelated root fields.
- Keep Write or Die setup-dialog state with the active challenge lifecycle in
  `WritingChallengeState`; the challenge setup and runtime are one subsystem,
  not independent `AppState` fields. UI rendering may use a read-only setup
  projection and the challenge workflow may use its typed setup operations.
- Keep `story-app/src/lib.rs` as the application façade and shared domain types.
  New or extracted project use cases belong in a cohesive child module such as
  `outline_operations` or `project_lifecycle`, with the public `WriterApp` API
  preserved where callers depend on it. Do not move persistence or domain rules
  back into the terminal frontend, and do not replace the root with another
  all-purpose module.
- Keep `story-storage/src/lib.rs` as a storage façade. Extract persistence
  responsibilities only into cohesive modules with explicit repository or
  transaction boundaries; preserve schema, transaction and recovery behavior.
  Avoid editing a concurrently author-modified storage root without first
  reconciling those changes.
- Keep compile input/artifact publication in `story-app/src/compilation.rs`
  and named profiles, managed outputs and compile-run records in
  `story-app/src/compilation_profiles.rs`; keep preflight findings, diagnostic
  suppressions and source fingerprints in `story-app/src/compile_diagnostics.rs`.
  Keep derived processing inputs and extraction-proposal/knowledge-claim
  workflows in `story-app/src/processing.rs`.
  Keep story-app regression cases grouped by subsystem under `src/tests/`; do
  not grow another embedded test monolith in `lib.rs`.
  Keep structural scene split/merge persistence cases together in
  `src/tests/scene_merge.rs` so conflict, rollback and history guarantees can
  be run as one affected regression group.
  Retain shared atomic primitives at the crate root only when multiple
  subsystems use them.
- Keep saved scene-query/search workflows and author-saved analysis report
  persistence in separate `story-app` modules. Report path validation and
  atomic file handling belong with saved-report operations, not the façade.
- Treat `PaneState` identity as registry-owned. Read a live identity through
  `PaneState::id()` and change a registered identity only through
  `PaneStates::reassign_identity()`, which updates focus, preferred-peer,
  maximized-scroll and allocation bookkeeping together. Persisted session DTO
  identity normalization is a separate boundary and must not mutate live panes.
- Keep close, discard, quit and pending-open state transitions behind their
  owning transition state; do not add parallel lifecycle flags to `AppState`.
  Pending replacement browsers, asynchronous close checks and close-start
  preparation tasks belong there as well. Keep temporary-project lifetime,
  scratch-directory ownership, session checkpoint revision and persistence
  failure status together in `ProjectSessionState`; do not expose those raw
  fields to other subsystems. The architecture guard checks these ownership
  boundaries.
- Keep viewport bounds and pane split-ratio values together behind
  `PaneLayoutState` operations and projections. Session snapshots may retain
  serialized horizontal/vertical fields for compatibility, but raw geometry
  and ratio state belongs to the layout owner. Do not add independent bounds
  or ratio fields to `AppState`.
- Keep the active Scene/structural/prose destination-move identity in
  `OutlineMovementState`. The typed owner permits one destination move target
  at a time; do not reintroduce parallel raw target fields on `AppState`.
- Keep the shared remembered file-dialog directory in
  `FileBrowserLocationState`. The active browser modal and remembered location
  have different lifetimes; do not put the remembered path back on `AppState`.
- Keep the user-level Recent Projects catalogue path in `RecentProjectsState`.
  Project switches and tutorial transitions must carry it through the state
  owner; do not temporarily remove the raw path from `AppState` or reintroduce
  a field there.
- Keep retained kill-ring entries, selected entry and identity-checked last-yank
  record together in `KillRingState`. Persist entries through the existing
  editor-tools format; transient yank coordinates must stay in the owner.
- Keep copied Outliner scene/structural identities in `OutlineClipboardState`.
  Manuscript clipboard operations and structural outline copy/paste have
  separate ownership and must not be conflated.
- Keep external-plugin transaction Undo/Redo records inside the story-app
  `PluginTransactionState` owner. `WriterApp` coordinates plugin use cases but
  must not regain separate raw transaction-history fields.
- Keep story-app use cases in cohesive domain modules (for example narrative
  entities, story events/continuity, and writing progress), using the existing
  `WriterApp` and `ProjectStore` boundary. Preserve the public façade where
  useful, but do not reaccumulate unrelated business rules in
  `story-app/src/lib.rs` or add a parallel persistence path.
- Keep scene merge checkpoints and guarded Undo/Redo history in the
  `story-app` scene-merge subsystem, not as a raw `WriterApp` history field.
- Keep project Git history, snapshot, restore and recovery use cases in
  `story-app/src/project_history.rs`; preserve the existing public `WriterApp`
  API while preventing this subsystem from returning to the façade root.
- Keep project validation, durable-write recovery, project backup/archive
  restore and conflict resolution in `story-app/src/project_recovery.rs`.
- Keep research-document, annotation, bookmark and glossary use cases in
  `story-app/src/reading_library.rs`, and cross-document link/inclusion
  traversal in `story-app/src/story_links.rs`. Maintain the WriterApp façade
  without returning these service bodies to its root.
- Keep planning-board layout/export operations in
  `story-app/src/planning_boards.rs` and Story Bible template/profile
  persistence in `story-app/src/story_bible.rs`.
- Keep publication assembly drafts, ordered assembly contents and assembly
  compile-IR generation in `story-app/src/publication_assemblies.rs`.
- Keep custom metadata definitions, owner-scoped values, standard Book and
  Character fields, and scene custom-field queries in
  `story-app/src/custom_metadata.rs`. Keep the public `WriterApp` façade, but
  route persistence through its existing `ProjectStore` service.
- Keep Scrivener compile-layout interpretation, warnings and edition-profile
  types, imported profile persistence, edition compilation and embedded-asset
  materialization in `story-app/src/scrivener_compile.rs`; preserve their
  existing re-exported API for the terminal and CLI.
- Keep Ranperen workbook mapping, temporal conversions and the import use case
  in `story-app/src/ranperen_import.rs`; persist through the existing
  `WriterApp`/`ProjectStore` services and preserve the public method surface.
- Keep large cohesive application regression groups in named child modules
  under `story-app/src/tests/`, with shared helpers in the parent test module;
  extracting tests must preserve their bodies, assertions and names.
- Keep processing, suggestion-application, and extraction-proposal regression
  coverage in `story-app/src/tests/processing.rs` so those workflows can be
  selected independently from compilation and project lifecycle tests.
- Keep analytics and saved-report regression coverage in
  `story-app/src/tests/analysis.rs`; keep report semantics testable without
  compiling the crate-root test block.
- Keep character, association, relationship, and entity-metadata use-case
  regression coverage in `story-app/src/tests/narrative_entities.rs`.
- Keep compile publication, crash journaling, assembly ordering and imported
  Scrivener layout regression coverage in `story-app/src/tests/publication.rs`.
- Keep the pending background system-print worker and its completion polling
  behind `PrintExecutionState` in `apps/terminal/src/print_workflow.rs`; do
  not expose the receiver as an `AppState` field.
- Keep the one-shot origin captured when opening a manuscript from an outline
  behind `OutlineReturnState` in `apps/terminal/src/manuscript_open_workflow.rs`;
  callers use remember/clear/take rather than storing its optional context in
  `AppState` directly.
- Keep the pending split's source hash, boundary and captured text behind
  `SceneSplitState` in `apps/terminal/src/manuscript_structure_edit_workflow.rs`;
  its lifecycle is started, consumed or cancelled through typed operations.
- Keep Scene, prose-document, structural-node, Reference Library and series
  book-removal
  confirmations behind `DestructiveActionState` in
  `apps/terminal/src/destructive_action_dialogs.rs`. Rendering reads typed
  projections and workflows use its set/clear methods instead of root fields.
- Keep snapshot, restore, and remote-history regression workflows in
  `story-app/src/tests/project_history.rs`.
- Keep AppState collection caches behind cohesive owners. Consumers should use
  read-only projections; cache mutations should be semantic owner operations
  keyed by stable identity, not direct row edits from unrelated workflows.
- Keep persistent manuscript passage bookmarks separate from session-only
  marks behind `PassageMarkState`; preserve the existing editor-tools file
  format and never serialize temporary marks.
- Keep the tutorial preference path and cached progress label inside
  `TutorialSessionState`; project transitions transfer the path through its
  setter, and tutorial progress remains persisted by the existing onboarding
  service.
- Keep Scrivener binder inventory mapping in `story-app/src/scrivener_import.rs`
  behind the stable `WriterApp::import_scrivener_inventory` service API; do
  not duplicate mapping or persistence logic in frontends.
- Keep document splitting, scene merging, source snapshots and structural
  rollback/recovery use cases together in `story-app/src/scene_merge.rs`; the
  crate root should retain only stable service facades where needed.
- Keep application-level staged manuscript import orchestration in
  `story-app/src/manuscript_import.rs`, retaining `WriterApp` as its stable
  service facade and preserving source/provenance safeguards.
- Keep project-template capture and instantiation with the project lifecycle
  use cases, preserving the rule that template capture excludes canonical
  manuscript prose and project-specific data.
- Keep pending manuscript insertion workflows (semantic index entries and
  publication text/field edits) behind `DocumentInsertionState` in
  `apps/terminal/src/document_insertion_state.rs`. Consumers must use its
  lifecycle methods so cancellation, retry and continuation do not own
  unrelated pending-input fields directly in `AppState`.
- Keep project/personal snippet definitions and the preview/chooser lifecycle
  behind `SnippetState` in `apps/terminal/src/snippet_state.rs`. Persisted
  editor-tool JSON stays format-compatible; consumers use state projections
  and lifecycle operations instead of duplicating snippet/session fields in
  `AppState`.
- Keep WIDE clipboard text, copied inline formatting and pending terminal
  clipboard delivery behind `ClipboardState` in
  `apps/terminal/src/clipboard_state.rs`. Clipboard integrations must consume
  pending terminal delivery once and must not couple it to WIDE's persistent
  in-app clipboard contents.
- Keep the pending focused-pane scene chooser in `SceneOpenPickerState` in
  `apps/terminal/src/scene_open_picker_state.rs`. Selection, Escape dismissal,
  rendering and project diagnostics must read its lifecycle through typed
  operations instead of an independently mutable `Option` on `AppState`.
- Keep the interactive Scrivener import wizard lifecycle in
  `ScrivenerImportState` in `apps/terminal/src/scrivener_import_state.rs`.
  Source/destination selection and project-transition workflows must use
  typed current/start/clear operations so wizard cancellation and completion
  stay distinct from unrelated session state.
- Keep special-character picker open/query/selection lifecycle in
  `SpecialCharacterPickerState` in
  `apps/terminal/src/special_character_picker_state.rs`. Rendering, help,
  diagnostics and input routing must query or transition this owner rather
  than adding a raw picker `Option` back to `AppState`.
- Keep character record validation, dossier persistence, custom-metadata
  snapshots and directional relationship storage together in
  `crates/story-storage/src/characters.rs`. Callers use the existing
  `ProjectStore` methods; do not expose SQL or the connection to app/UI code.
- Keep a pending destructive editor-macro preview, including its source buffer
  identity, source text and proposed result, behind `MacroPreviewState` in
  `apps/terminal/src/macro_preview_state.rs`. Project transitions clear the
  preview through the owner; review and confirmation must retain the existing
  buffer-identity validation.
- Keep Unicode inspection, language-policy and safe-paste modal state in
  `UnicodeDialogState` in `apps/terminal/src/unicode_dialog_state.rs`.
  Selection/input workflows use owner transitions; renderers and diagnostics
  use typed reads. Paste-review source buffer, cursor and source text remain
  bound together until the author accepts or cancels the insertion.
- Keep publication-profile scene inclusion resolution beside publication
  assembly services in `crates/story-app/src/publication_assemblies.rs` so
  analytics and compilation use the same inclusion sources.
- Keep scene snapshot creation, integrity-checked reads/diffs and guarded
  full/line-range restoration together in
  `crates/story-storage/src/scene_history.rs`. Restore must continue using
  optimistic hashes, pre-restore snapshots and the canonical manuscript write
  journal.
- Keep stable project-symbol inventory and Emacs TAGS export in
  `story-app/src/symbol_export.rs`; `WriterApp` remains the façade and the
  export must continue to use its existing project-safe atomic file writer.
- Keep continuous manuscript source ordering and hierarchy validation in
  `story-app/src/manuscript_documents.rs`. This projection must remain
  metadata-only, include author-visible prose independently of publication
  exclusion, and preserve structural sibling order without loading document
  bodies.
- Keep structural subtree conversion and its transactional undo/redo history
  in `story-storage/src/structural_conversion.rs`. It must use the existing
  storage transaction and history helpers, not an alternate persistence path.
- Keep passage anchors, semantic index entries, passage language tags and
  guarded reanchoring in `story-storage/src/passage_index.rs`. Reanchoring
  must preserve source hashes and refuse stale or ambiguous passage matches.
- Keep proofreading diagnostic suppression validation and persistence in
  `story-storage/src/diagnostic_suppression.rs`; retain scope validation,
  lifecycle-state validation and existing database constraints together.
- Keep single, mixed and bulk outline creation—including chapter/scene
  generation and its atomic file/database rollback—in
  `story-storage/src/outline_creation.rs`. Preserve one transaction/history
  unit for each author-visible bulk operation and collision-free position
  staging through shared outline-ordering helpers.
- Keep structural summary and manuscript text-document identity projections
  in `story-storage/src/outline_projection.rs`. These queries must remain
  metadata-only and include author-visible prose regardless of publication
  inclusion, leaving text loading and publication filtering to their callers.
- Keep structural title/synopsis edits and hierarchical planned-word
  allocation operations in `story-storage/src/outline_budgets.rs`. Manual
  targets remain distinct from calculated allocations; transaction and
  deterministic remainder behavior must stay covered by budget regressions.
- Keep project directory/ZIP backup creation, manifest verification and
  non-overwriting restore in `story-storage/src/backup_archive.rs`. Preserve
  staging, file/directory sync, SHA-256 verification and destination refusal.
- Keep scene-to-analysis row projection in `story-app/src/analytics_dataset.rs`;
  storage owns canonical data and `story-analysis` owns report algorithms.
