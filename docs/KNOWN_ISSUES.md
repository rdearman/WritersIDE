# Current known defects and incomplete v1.0 requirements

Updated 30 November 2026. This is an implementation handover, not a change to
the approved v1.0 scope. Human acceptance remains distinct from test results.

## Current priority blockers

- **Pane architecture (#79):** The UAT 58 unregistered Scenes sidebar is now
  migrated into a numbered, mouse-focusable Outline pane. Spell review now
  retains focus while the manuscript follows/highlights the finding. However,
  `AppState` still owns a live editor cache alongside `PaneState`; pane 1 is
  still privileged by compatibility helpers, and focus transitions still
  synchronize editor state. The architecture is improved at the reported
  surface but is not yet the fully buffer-owned/equal-pane target. Windows
  Terminal over SSH prefix delivery still needs author-side verification.
- **Spell-check (#33):** Finding navigation/correction and focus retention have
  production PTY coverage; the complete approved Word-style interactive review
  pane, suggestions/actions/count and language behaviour remain incomplete.
- **Project migrations:** older schema upgrades now create and verify a
  timestamped sibling rollback copy before applying migrations. Test recovery
  from that copy with older application versions.
- **Concurrent writers:** Unix project writer locking is implemented in
  `ProjectStore`; a production PTY now verifies that launching an already
  locked project exits with plain recovery guidance rather than a Rust debug
  error. Continue validating lock behavior through terminal/CLI lifecycles,
  recovery, and process termination.
- **Authoring latency:** session snapshots no longer read/count every scene;
  a lightweight identity/placement query is used and session writes are
  bounded. A production PTY test verifies manuscript autosave during sustained
  typing. Representative large-project latency still needs measurement. The
  120-paragraph key-event stress unit test exceeded 60 seconds during the
  latest broad terminal run and was excluded from its rerun; investigate its
  runtime separately rather than treating that run as fully passing.
- **Test stability:** the latest full production PTY run reported one
  previous-position boundary feedback failure which passed in isolation. The
  PTY now waits for the command palette and types each command before
  confirmation; its targeted regression passes. A full-suite rerun is still
  needed to establish load-safe reliability.
  The other PTY failure was a test retaining its own project lock while
  launching a second WIDE process; the test now drops that verification handle
  and passes independently.

## Remaining v1.0 work

- Verify all approved pane/buffer invariants across actual registered views and
  eliminate incompatible primary/secondary routing without losing functionality.
- Prove bounded autosave under continuous typing through the production event
  loop and verify crash/reopen recovery.
- Backup and restore an older-schema project before migration; verify rollback.
- Exercise project creation/import, editing, structural changes, search/replace,
  clipboard, independent panes, spell review, compile/export and recovery as
  complete production terminal journeys.
- Resolve current Scrivener import, profile and publication-fidelity findings;
  human visual publication acceptance remains open.
- Verify the exclusive writer lock on all supported runtime platforms and
  provide a plain actionable message when a project is already open.
- Update issue statuses only with tested evidence; retain #44/#79 and all
  other human acceptance gates until the author accepts them.
