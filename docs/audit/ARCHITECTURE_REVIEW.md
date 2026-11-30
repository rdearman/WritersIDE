# Architecture review

**Audited revision:** `33cd407c97c74f1b9c494fefcc5a6c2c9009191f`

## Summary

The domain/persistence/application/presentation split exists at the crate level, and the stable-ID/Markdown/Compile IR design is sound in principle. In practice the terminal UI and several foundational crates are large single-file implementations, the terminal depends directly on storage and feature crates, and the pane feature is not yet a pane-owned buffer system. These are not cosmetic concerns: the global editor cache and compatibility routes are directly involved in recurring focus, buffer identity and contextual-dispatch defects.

## Findings

### ARCH-01 — P0: Pane state is not the authoritative owner of editor state

**Evidence:** `apps/terminal/src/main.rs:424-560` gives `AppState` one `editor`, `editing_scene`, `editing_content_unit`, `cursor`, selection, undo/redo stacks and clipboard. `PaneState` at `:735-766` separately stores content, source key, cursor, scroll, selection and review state. `PaneStates` at `:799-860` is homogeneous only at the container level: it defines `pane_one()`/`pane_one_mut()` and `additional()`/`additional_mut()`; pane one is constructed specially. `focus_manual_pane` at `:16402` checkpoints the active cache and reopens/loads a target; `cycle_reference` at `:16696` routes through this synchronization path. `focus_window_next`/number at `:14940-14995` also promote legacy reference views into the layout.

**Assessment:** Layout geometry and pane records are separate, but editor ownership is not. Pane 1 is privileged; secondary panes use compatibility accessors; all text entry is still applied to one live editor. Focus changes checkpoint, save and reload state rather than selecting a buffer-owned editor. A second view of a scene shares the cache, but document state/undo/dirty ownership is not represented by a robust shared-document buffer. Cursor/selection and text can diverge if any path misses a checkpoint or selects the wrong source identity. The docs accurately call this an intermediate compatibility state (`KNOWN_ISSUES.md` lines 8–16), despite v2.46 wording that panes are equal.

**Impact:** P0 blocker for #79 and the foundational workspace model; creates a structural root cause for content/focus mismatches and makes adding new panes risky.

**Reproduction/evidence:** Source-trace `focus_manual_pane` from one editor pane to another, then follow `self.editor`/`self.cursor` versus `PaneState.content`/`PaneState.cursor`. Human UAT 57/58 reports prefix focus failure, failed return from Spell Check, and an unregistered Scenes area; author corrected that Tab editing itself was expected after prefix failure. Linux PTYs exercise some paths, not the failing Windows/SSH event.

**Correction:** Make pane records reference explicit buffer identities and put document text/revision/undo/dirty/save ownership in a shared buffer store keyed by stable document ID. Make view-local cursor/selection/scroll state independent. Remove primary/secondary branches only after the same application service and render/input path handles every pane. Add exact pane-lifecycle and real-host validation before further UI expansion.

### ARCH-02 — P0: Focus and command dispatch rely on terminal protocol assumptions

**Evidence:** `parse_shortcut` maps Ctrl+Backslash to Ctrl+4 because legacy terminals encode byte `0x1C` (`main.rs:8230-8240`); the prefix handler accepts Tab/Shift+Tab and numbered panes (`:42553-42622`). Synthetic tests call `handle(KeyEvent)` directly (`:53427-53480`). Linux PTYs cover prefix workflows, but the newest #79 author comment says the chord fails from Windows Terminal over SSH and is followed by ordinary Tab editing. The author expressly rejects calling this a destructive mutation.

**Assessment:** The implementation has a Linux-compatible path and tests, but no demonstrated end-to-end input protocol for the reported host. The issue is not resolved by more `KeyEvent` unit tests. Exact cause—terminal encoding, SSH/tmux transformation, configured keymap precedence or delivery path—was not established.

**Impact:** P0 usability/release blocker; keyboard focus is an essential operation and ordinary Tab remains editing input.

**Correction:** Instrument received key events in an opt-in diagnostic view, verify the full event stream on Windows Terminal/SSH and tmux, resolve keymap precedence, and keep ordinary Tab semantics. Add a PTY/human test using actual emitted bytes and a release checklist for every supported host.

### ARCH-03 — P2: The terminal frontend is a 68,990-line monolith

`apps/terminal/src/main.rs` contains state models, registry, dispatch, command workflows, import and compile flows, rendering, editor operations, event loop and roughly 400 unit tests. `story-storage/src/lib.rs` is 19,847 lines; `story-app/src/lib.rs` is 12,363. Their tests are colocated in the same large files. The size impedes reviewability, independent ownership and focused refactoring; it increases the risk that a fix to a menu, pane, or importer changes unrelated behavior.

**Correction:** Refactor by cohesive boundaries after P0 stabilization: pane/buffer store, editor, navigation/dispatch, menus/dialogs, project lifecycle, import workflow, compile/publication presentation. Keep domain logic in app services and add module-level contract tests; do not split solely by arbitrary line count.

### ARCH-04 — P2: Presentation directly depends on persistence/feature crates

`apps/terminal/Cargo.toml` directly includes `story-storage`, `story-import`, `story-analysis`, `story-pipeline`, `story-series`, `story-reading`, `story-document`, and `story-ollama` in addition to `story-app`. This allows the terminal to bypass application-service boundaries, making it harder to preserve common validation, transactions, error semantics and future frontend parity. `story-app` itself depends on most of these crates, compounding the directionality.

**Correction:** Make `story-app` the ordinary use-case boundary. Keep direct crate access only for types or deliberately read-only adapters; route all mutations and workflows through typed application services, and test that terminal commands have no direct persistence mutations.

### ARCH-05 — P2: Legacy window/reference state remains duplicated

`AppState` still has `reference_layout`, `secondary_panes_hidden`, `reference_swapped`, legacy secondary index, `pane_layout`, `restore_pane_layout`, and a separate `PaneStates` collection. `focus_window_next` explicitly converts reference panes into a pane layout on demand. This means not every view starts from a single workspace model, despite the v2.46/2.47 goal.

**Correction:** Migrate all view construction, persistence, rendering, hit testing and close/reuse lifecycle to one pane API; remove compatibility state after migration tests prove no lost view or buffer.

### ARCH-06 — P2: Contextual dispatch is difficult to reason about

The command registry is substantial and selected commands route through it, but the terminal retains many direct key handlers and legacy command parser branches. The 384-command inventory in `docs/COMMAND_WORKFLOW_AUDIT.md` labels most entries “registered; not individually exercised.” A single registry is not yet evidence that menus, palette, keymap, focused view and disabled-state behavior all invoke exactly one typed command path.

**Correction:** Generate an executable command/context matrix from registry metadata, assert every author-facing command has one user-visible entry and one typed use case, and test side effects and target identity through the production TUI.

## Architecture strengths and boundaries

- `story-core` owns typed IDs/domain validation.
- `story-storage` owns SQLite, canonical content files, migration and recovery.
- `story-app` composes use cases; `story-document` owns semantic Markdown/Compile IR; `story-pipeline` composes processing; importer and analysis crates are separate.
- Stable IDs and immutable source fingerprints are the correct basis for structural moves and annotations.
- The chosen canonical Markdown + rebuildable semantic projection avoids forcing TeX or a LyX format into author files.

These are architectural foundations, not proof that all boundaries are consistently followed or all future GUI requirements are met.

## Data/storage architecture

The model uses SQLite for structured project facts and separate UTF-8 Markdown files for prose, with journal rows pairing file writes and DB metadata. Migrations are explicit through schema 55 (`story-storage/src/lib.rs:17-75`), structural transactions use `BEGIN IMMEDIATE`, and older-schema opening first creates a verified pre-upgrade copy (`:476-557`, `:1697-1710`). This is a stronger-than-minimal safety foundation.

Remaining architectural risk is multi-file coordination: every structural move/remove/restore and compile publication must maintain both file and database state. Tests cover many failpoints, but full failure matrix, old-project rollback, all host locking, and real long-running author sessions remain open. See `DATA_SAFETY_REVIEW.md`.

## Maintainability and future frontend

The domain/storage separation is suitable for a later graphical frontend only if the GUI can consume `story-app` services rather than depend on the terminal’s `AppState` behavior. `AppState` currently combines application selection, project state, editor buffer, session persistence, menus, keymaps, clipboard, import wizards, compile results and presentation flags. The terminal is therefore a second application layer rather than a thin adapter in important paths. A future frontend should not reuse the TUI state model.

## Recommended architectural sequence

1. Define `BufferId`/document identity and shared buffer state; each pane references a buffer and view state.
2. Move key dispatch to typed, focused-pane-aware use cases with deterministic precedence.
3. Make all pane lifecycle and layout state project/session serializable through the common model.
4. Reduce terminal direct storage mutations and isolate presentation modules.
5. Add invariants at app/storage boundaries: same buffer identity, hash, dirty/save state, cursor mapping, and recovery outcome.
6. Only then complete editor semantic operations and broad menu migration.
