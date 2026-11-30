# Data safety, durability and security review

**Audited revision:** `33cd407c97c74f1b9c494fefcc5a6c2c9009191f`

## Conclusion

No silent manuscript loss or corruption was reproduced. The storage design has substantial defensive mechanisms and broad failpoint tests. **Beta remains blocked** because there is no independent sustained-authoring/recovery acceptance, no Windows project-lock implementation, the complete older-project rollback workflow is not accepted, and dependency advisories could not be refreshed in this environment.

## Confirmed protections

- **Canonical source and DB metadata:** prose is UTF-8 Markdown in files; stable IDs, hashes, ordering and other typed data live in SQLite. `story-storage` checks file hashes before loading/saving and reports external changes rather than silently accepting them (`lib.rs:5335-5367`, `:5480-5600`).
- **Journaled file writes:** content-unit writes use a synced temp file and recovery candidate, persist a prepared intent in a SQLite transaction, rename and sync directories, and reconcile pending writes on reopen (`:5576-5753`, `:7205-7350`). Scene writes have parallel machinery. Conflict recovery preserves both candidate and external versions.
- **Atomic config writes:** helper writes a new file, syncs, renames and syncs the parent (`:13020-13028`).
- **External file changes:** explicit review/accept APIs recheck both project and source hashes; mismatch is an error. This prevents a stale editor buffer from silently replacing a changed source in ordinary paths.
- **Project locking:** Unix `flock(LOCK_EX|LOCK_NB)` is held for the `ProjectStore` lifetime, with an in-process weak-reference registry (`:572-610`).
- **Migration safety:** schema migrations are transactional; before upgrading an older project, the code creates and verifies a sibling pre-upgrade copy (`:476-557`, `:1697-1710`). Schema scripts are embedded and migration history is recorded.
- **Archives and restore:** `backup_archive_to`/`restore_archive_to` validate managed paths, hashes and database integrity. Project output paths reject traversal/symlinks in application/pipeline functions.
- **Publication staging:** output sets have recovery journals, explicit overwrite checks and symlink validation in `story-app`; project source remains separate.
- **Privacy:** source manifests describe private corpus tests as opt-in and excluded from public reports. No private manuscript or generated publication was accessed for this audit.

## Findings

### DATA-01 — P1: Non-Unix project open fails by design

`acquire_project_lock` contains a `#[cfg(not(unix))]` branch returning “exclusive project editing is currently supported on Unix systems only” (`crates/story-storage/src/lib.rs:572-610`). This is a confirmed product limitation, not an advisory: on Windows, a project cannot be opened for normal editing at this revision. The approved scope/issues include cross-platform support (#23).

**Impact:** P1 release blocker for Windows support.  
**Remediation:** implement and test a portable exclusive lock with stale-process behavior on Windows, or explicitly narrow supported-platform scope with author approval before release. Validate concurrent processes and crash release.

### DATA-02 — P1: Project migration rollback is not fully release-verified

Before migration, a verified copy is created; however, `KNOWN_ISSUES.md` still calls for restoring an older-schema project from that copy and testing the older application. No old real project was migrated during this audit.

**Impact:** Unexpected older-project conversion may still strand a project despite a backup.  
**Remediation:** synthetic versioned fixtures for each supported upgrade path, injected failures at each migration boundary, restore with prior release, integrity/hash checks and explicit user recovery instructions.

### DATA-03 — P2 suspected: ZIP member reads have no visible decompressed-size budget

`story-import/src/lib.rs:2763-2788` opens DOCX/ZIP members by name and reads each XML/text member fully into a `String`. In the inspected helper there is no bound on uncompressed bytes, aggregate member count, compression ratio or parse depth. This is not a reproduced exploit and no crafted archive was opened. It is a resource-exhaustion risk when users import untrusted document files.

**Impact:** A hostile or malformed import could consume excessive memory/time and make the application unavailable. No claim of code execution or confirmed security vulnerability is made.  
**Remediation:** enforce compressed and decompressed size limits, entry-count/total-byte budgets and parser limits; fail with a visible import diagnostic; test synthetic over-limit archives safely.

### DATA-04 — P2 suspected: path validation has a check/use interval

`ProjectStore::safe_path` checks components and symlinks before returning a path (`story-storage/src/lib.rs:5335-5364`); later file operations happen separately. A same-user process able to mutate the project directory concurrently could potentially replace a checked component before the subsequent open/rename. No exploit was demonstrated, and the project lock protects WIDE writers, not arbitrary local filesystem actors.

**Impact:** local adversarial race risk for project-managed files.  
**Remediation:** use directory-handle-relative operations with no-follow semantics where supported, or document the trusted local-directory boundary and add adversarial race tests.

### DATA-05 — P1: Rolling whole-project backup/recovery acceptance remains incomplete

Whole-project archive and manual backup support exist, and #70 has a SIGHUP recovery PTY. #70 remains open for rolling backup/retention and close/open policies; #69 remains open for author-managed snapshot/revision ergonomics. Autosave/journal is not an independent whole-project backup.

**Impact:** user mistakes, filesystem failure or corruption can remove both active data and recovery state without an independent retained copy.  
**Remediation:** define and implement an author-configurable, retention-safe whole-project backup schedule using SQLite online backup/consistent snapshots; test restore to a new location and source non-mutation.

### DATA-06 — P2: Dependency advisory status is unknown for this audit revision

`cargo audit --no-fetch` failed because the local advisory DB is absent. `docs/DEVELOPMENT.md` records an older scan with ZIP 0.6.6/7.4.0/8.6.0, SQLite and URL advisories, plus unmaintained crates. Those are historical advisory records, not confirmed exploitable call paths; this audit could not refresh them.

**Impact:** release cannot claim current dependency security review.  
**Remediation:** fetch a current RustSec advisory DB in an approved networked environment; triage reachable code paths, update or mitigate dependencies, and add repeatable release automation.

## Operations reviewed

| Operation | Evidence and conclusion |
|---|---|
| Autosave under continuous typing | 500 ms idle debounce, 2 s maximum deadline (`apps/terminal/src/main.rs:31570-31738`) plus journaled save path. If save fails, in-memory text is retained and user informed. Not independently sustained for hours. |
| Crash/interrupted writes | Write journal and failpoint tests exist; issue #70 covers SIGHUP. Full power-loss/filesystem failure behavior not measured. |
| Concurrent writers | Unix nonblocking OS lock; same-process lock registry. Windows unsupported as above; cross-process lifecycle tests exist but wider host matrix absent. |
| External modification | Hash mismatch leads to conflict; explicit resolution rechecks hashes. Good design, still needs multi-process and race acceptance. |
| Save As/project relocation | App tests cover project promotion/relocation; verify entire asset/session/recovery set on all platforms. |
| Destructive structural changes | Recoverable removal and structural undo/snapshot paths exist. Test all nested mixed-content descendants and recovery after interruption; #63 remains open. |
| Unicode/normalization | Unicode grapheme editing, word-count policies and import hygiene exist. Exact byte-preserving canonical source is the contract; no blanket Unicode normalization should occur. |
| Archive traversal/symlinks | App/storage has path checks and source-tree symlink rejection. Add the unbounded expansion limits above. |
| Private manuscript privacy | No private source, excerpt or generated file was read or included. Protected test was not run. |

## Severity interpretation

There is **no confirmed P0 manuscript data-loss defect** in the evidence reviewed. #79 is a P0 interaction/architecture gate, not a confirmed data mutation. The corrected report from the author says the editor correctly handled ordinary Tab after prefix recognition failed.
