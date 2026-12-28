# Engineering Design v2.47 addendum — focused pane buffer replacement

**Date:** 30 November 2026
**Status:** Implementation and automated regression verified; author UAT pending

## Pane-local buffer changes

Opening a read-only external text file from an already focused author pane now
reuses that pane when it is safe to replace the current view. The pane keeps
its stable pane/layout identity and receives the external source identity,
content, title and read-only interaction behaviour. Other panes retain their
own buffer and state. If no secondary pane is focused, the existing reference
pane creation path remains available.

A focused scratch pane is reused only when its stored and live buffer are
empty. Populated or actively edited scratch buffers are retained, and opening
the external file allocates another pane instead. On every focus transition,
the active scratch editor text, cursor, scroll and selection are checkpointed
to its owning `PaneState`. This prevents a view change from losing unsaved
scratch text.

Spell Check uses a concise pane title and identifies its source document and
language in the result content. The finding list and manuscript are unchanged
by this display correction. The first-run chooser remains part of startup; the
staging-recovery PTY now explicitly dismisses it before verifying recovered
content.

## Verification

Focused tests pass for external-file reuse in the selected pane, populated
scratch preservation, actual PTY external-file/clipboard/manuscript-save
workflow, spelling correction and dictionary updates, Unicode result
navigation, and staged-project abrupt-exit/SIGHUP recovery. The complete
offline workspace run passed at `f66fae5`: 416 terminal unit tests, all 3
author workflows, 93 production PTYs and all other workspace tests passed; one
private ArrowMaking PTY was skipped because its local fixture variable was not
set. The Screen/tmux PTY passed. Workspace warnings-denied Clippy, formatting
and diff checks passed. Human UAT remains pending.

## Future extension compatibility — 4 December 2026

**Superseded for B67 on 28 December 2026:** the author's Version 1.0 scope
reinstatement now requires foundational external plugin architecture. See the
normative [v2.48 addendum](engineering-design-v2.48-addendum.md). This section
remains historical context, not the current release classification.

[#82](https://github.com/rdearman/WritersIDE/issues/82) is an approved
post-v1.0 requirement, targeting v1.1 (or v2 if warranted), not a Beta 1 or
v1.0 gate. Its proposed initial language-neutral JSON-RPC external-process
protocol and Python SDK remain subject to future engineering and security
review. This note does not introduce a plugin host, protocol commitment,
dependency or refactoring into the current release.

For current work, retain stable command identities and explicit dispatch
outcomes; avoid making terminal input or presentation the only possible route
to application operations where an existing service is appropriate. Keep
document and project operations, import/export, and automation interfaces
separable from terminal widgets. Preserve document identities, revision
checks, validated transactions, undo and recovery across editing paths rather
than allowing external actors to bypass them through direct database or file
mutation. External process execution must retain bounded lifetime, cancellation,
error isolation and privacy-aware diagnostics where applicable.

These are decision constraints, not claims that today's code already exposes
a complete external API: command registration/dispatch and editor undo still
have terminal-owned implementation, and #79's migration remains incomplete.
Future plugin work must define versioned scoped APIs, permissions and explicit
consent, revision conflict behaviour and isolation; a child process alone is
not a security sandbox. Core authoring must remain usable without plugins or
Python. Record any later significant deviations or decisions that affect
these boundaries when they arise, rather than adding speculative abstractions.
