# Prioritised remediation plan

All work below is corrective scope already required by the approved v1.0 documents/issues. It is not permission to reduce scope or to add features. Dependencies are explicit; no GitHub issue was changed by this audit.

## P0 — Release blockers

| ID / dependency | Work | Acceptance criteria |
|---|---|---|
| R0-1 — #79; prerequisite to #33 and author UAT | Reproduce the failed Ctrl+Backslash + Tab focus path and inaccessible Scenes/Outline pane on the actual Windows Terminal over SSH host. Add an opt-in event diagnostic that records decoded key, active prefix, keymap match, focused pane and view without logging manuscript content. Trace source from terminal event through dispatch and layout hit-testing. | Actual host emits expected events; prefix then Tab/Shift+Tab/number changes focus only; it never edits manuscript, swaps buffers or changes layout. Ordinary Tab still indents/dialog-navigates. Test Outline/Editor, Spell Check/Editor and external reference paths; assert rendered numbering/focus, buffer bytes, selection, cursor and dirty state. Author retests and explicitly accepts #79. |
| R0-2 — R0-1; architecture | Remove pane-1 and primary/secondary compatibility paths. Establish a common pane-to-buffer model, shared document buffer and undo/save state keyed by stable document identity, with per-pane navigation/cursor/selection/scroll. | Any supported view can be focused/rendered/input-dispatched in any pane; duplicate same-document views share text/undo/dirty state while view cursors remain independent. Session restore, close/reuse, ownership cleanup and app-temporary lifecycle preserve unsaved text. No pane-special branching remains in user-critical paths. |
| R0-3 — R0-1; author acceptance | Run fresh production UAT after fixes; no further feature expansion while release gate is failing. | User completes #79 scenario end to end from startup through split, focus, external read-only source, copy/paste, pane close, duplicate outline, restore, and startup tutorial behavior; checklist records exact build and actual outcome. |

## P1 — Serious authoring and release risks

| ID / dependency | Work | Acceptance criteria |
|---|---|---|
| R1-1 — R0-1 | Complete #33 spell/grammar/thesaurus review through equal panes. | Error context, reason, suggestions/count, next/previous, explicit Replace/Ignore/Add, selected-text/cursor-word/manual thesaurus precedence, correct language and undoable replacement. Production PTY plus author acceptance; source stays unchanged until explicit action. |
| R1-2 — parallel with R0 | Make `package_uat.sh` safe and independent. | No automatic deletion; pristine deterministic fixtures; unique staging and atomic final rename; safe concurrent invocations; separate build target; checksum/DB validation; exact production binary PTY startup/quit before publication; failure leaves no final bundle. |
| R1-3 — R1-2 | Reproducible build/release automation. | Clean checkout and offline package build commands pass from documented source; CI runs fmt, Clippy, workspace tests, production PTY and artifact checks; manifest records exact SHA/toolchain/target. |
| R1-4 — R0-1 | Complete import scope and selected-text structural operations (#53/#57/#60/#80). | Synthetic DOCX/EPUB/Markdown/Org/plain-text/Scrivener fixtures verify structure, Unicode, images/tables/notes where in scope, source immutability, warnings, stable IDs, selected text creation and reopen. Human confirms discovered workflows; no mandatory unnecessary review/destination. |
| R1-5 — R1-4 | Resolve publication fidelity (#7/#53/#67/#71/#73). | Format-by-format matrix for all approved formats; preserve supported structures/assets/notes/semantic styles; report unsupported content; assert included/excluded bodies and front/back matter against source; EPUBCheck plus semantic comparison plus visual human approval. |
| R1-6 — app/storage portability | Implement cross-platform writer locks. | Windows/macOS/Linux/BSD supported matrix; second process receives actionable lock error; crash releases lock; same-process open behavior verified; Save As and recovery do not deadlock. |
| R1-7 — DATA-02 | Verify migration rollback with prior versions. | Every supported old schema fixture is backed up, migrated with integrity check, interrupted at each migration phase, restored with old binary and verified byte/hash-wise. |
| R1-8 — DB-06 | Current dependency audit. | Refresh RustSec DB; triage reachable advisories and maintenance/license notices; document mitigations/upgrades; rerun clean scan before release. |
| R1-9 — R0-1 | Complete #70 durable backup. | Configurable rolling whole-project backups and Manual Backup Now use consistent SQLite snapshot + assets/manuscript, retention never deletes outside explicit policy, restore verified to new location after SIGHUP/crash/forced exit. |

## P2 — Requirements, test quality and maintainability

| ID / dependency | Work | Acceptance criteria |
|---|---|---|
| R2-1 — owner decision | Restore/approve SRS v0.1 baseline and consolidate current addenda. | Single versioned requirements baseline links every functional/NFR requirement to issue, code, tests, production route, human acceptance and deferral. Record supersessions. No silent scope loss. |
| R2-2 — R0-2 | Refactor terminal monolith and enforce app-service boundary. | Split into cohesive modules; user mutations flow through typed app use cases; no menu/dispatch duplicate behavior. Architecture tests prevent direct storage writes from terminal where prohibited. |
| R2-3 — R1-3 | Add performance/reliability suite. | Measure key-to-render latency and keystroke throughput at multiple project sizes and panes; bound autosave/checkpoint overhead; include memory, outline traversal, search, open, import and compile; define thresholds and run in CI. Keep event-handler unit stress separate from real PTY latency. |
| R2-4 — R2-3 | Investigate sustained-typing >60s test. | Profile the 135.45s isolated path per key; assert no continuous save loop, repeated full-project traversal or redundant rendering. Do not omit test from standard regression without explicit justified slow-test tier and release gate. |
| R2-5 — R1-2 | Improve ZIP/document import resource limits. | Bound entries/decompressed bytes/total archive size and XML depth; safe failure for malformed/oversize archives; tests use synthetic, non-content-bearing fixtures. |
| R2-6 — R0-2 | Finish navigation/menu/keyboard contract. | Production context matrix verifies menu, palette, shortcut, mouse, Enter/Esc/Tab/Shift+Tab, availability, error, target and persistence; required actions never only F-key; host-specific shortcut status explicit. |
| R2-7 — R1-5 | Complete semantic editor/Reveal Codes (#61). | Author can apply supported styles without Markdown syntax, preserve source and Unicode, edit supported objects, inspect semantic codes and undo/reopen/compile without loss. |

## P3 — Documentation and polish

| ID / dependency | Work | Acceptance criteria |
|---|---|---|
| R3-1 — R2-1 | Align `DEVELOPMENT.md`, status, known issues and addenda pointers. | Latest addendum references and current candidate/release state are accurate; stale claims are marked historical; every open gate has owner, issue and acceptance condition. |
| R3-2 — R2-6 | Finish help and concise author terminology. | Effective shortcuts and context-help match actual dispatch; no UUID/registry jargon in ordinary flows; monochrome/ASCII and narrow terminal verified. |

## Sequencing constraints

- Do not close #79 or #44/#76 from automated tests alone.
- Do not begin broad feature expansion while R0-1/R0-2 fail.
- Do not treat packaging as safe until R1-2 fixes automatic pruning and partial publication.
- Do not claim publication readiness until fidelity and human visual review pass, regardless of format-validator result.
- Any intentional deferral requires explicit author approval and must be recorded in the trace matrix; the only explicit current vNext deferral evidenced here is #75.
