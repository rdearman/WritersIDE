# Engineering Design v2.46 addendum — unified pane state and ownership lifecycle

**Date:** 30 November 2026  
**Status:** Implemented with focused automated verification; author UAT pending

This addendum records the #79 pane refactor and the author-approved UAT 55
temporary-pane amendment. It preserves the existing project, editor, import,
clipboard and recovery services.

## State ownership

`PaneStates` now stores pane records in one homogeneous collection. Each
`PaneState` carries its stable layout identity, buffer/source identity, view,
selection, cursor, scroll position and interaction state. One focused pane ID
routes input; layout geometry remains in the recursive `PaneLayout`. Session
serialization persists pane ownership alongside pane-specific state, with
legacy sessions receiving safe ownership defaults. Existing render paths use
temporary accessors over this common collection while their presentation code
is migrated; these accessors do not define separate pane categories.

The active editor fields remain the runtime cache for the focused editable
buffer. Switching focus checkpoints the current pane state and activates the
buffer belonging to the target pane; it does not swap pane contents or invoke
pane cleanup. Document-level persistence and conflict handling remain shared
for multiple views of the same manuscript document.

Session checkpointing writes the live editor cache only to a manuscript-backed
focused pane. Read-only external text and application tool panes retain their
own cursor and scroll state. This avoids letting an inactive manuscript
cursor overwrite the visible location in another equal pane.

Direct prose documents use the same identity path as scenes: each pane records
`content-unit:<stable-id>`, and switching focus reloads that document before
restoring its pane-owned cursor, selection and scroll. The primary pane's
content-unit identity is included in the session snapshot, matching the
secondary pane source identities. This keeps non-fiction chapter prose
independent across panes and application restarts.

When pane 1 is not focused, its renderer resolves the pane's own scene or
content-unit identity (or its own workspace/scratch buffer) instead of falling
through to the focused editor widget. This prevents a visible buffer/input
target mismatch. Focus cycling remains available through the configured
Ctrl+Backslash prefix followed by Tab/Shift+Tab, with F6/Shift+F6 alternatives;
the terminal-host-intercepted simultaneous Ctrl+Tab chords are not advertised.

## Ownership and lifecycle

Each pane is either `Author` owned or `ApplicationTemporary` with an activity
identity. Splits and author-opened external text files are author-owned.
Application-generated result/reference views use the temporary owner. The
shared lifecycle retires obsolete application-owned panes when another
activity opens and retires all temporary activity panes when switching back to
Outline. The owner tag—not tool name, focus, or pane number—controls eligibility.

Before removal, dirty manuscript state is saved; if save does not clear the
dirty state, cleanup is deferred and reported. Author-owned panes are never
eligible for automatic cleanup. Pane geometry is updated with the pane-state
collection, and the surviving focus is restored through the ordinary focus
path. The four-pane limit and explicit close behaviour continue to apply.

## Verification

Focused tests cover independent buffers and pane routing, the production PTY
journey for read-only external text plus internal clipboard transfer, and the
activity sequence Spell Check → Grammar Check → Thesaurus → Outline. The
lifecycle test verifies that focus changes do not clean up, obsolete temporary
panes are removed, author panes and contents remain, and ownership is
serializable. Human acceptance under #79 remains open.

Issue #33's updated requirements are recorded for follow-up after pane
verification: spelling and thesaurus results should use an adjacent,
navigable results pane; thesaurus lookup should prefer selected text, then the
cursor word, and retain a manual query path; replacement must be explicit,
undoable and guarded against stale source text. The proposed terminal layouts
and these proofreading enhancements are deferred until the pane architecture
is working and verified.
