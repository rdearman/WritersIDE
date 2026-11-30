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
