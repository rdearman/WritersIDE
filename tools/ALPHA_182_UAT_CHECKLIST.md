# Alpha UAT 182 — focused author retest

Build source: latest committed revision listed in `BUILD-MANIFEST.md`. Use the
isolated `./run.sh`; the test project is synthetic and configuration is local
to the package.

## Alpha 167-37 — repeated Enter in Find

1. Open a manuscript containing the same term at least three times.
2. Press Ctrl+F and type that term. Confirm the first match is highlighted.
3. Press Enter repeatedly. Confirm the current match advances each time,
   reaches the final occurrence, then wraps to the first.
4. Change the query and press Enter. Confirm the changed query starts from its
   first match. Repeat after changing scope or a matching option if practical.
5. Close Find, save, quit and reopen. Confirm search did not alter the prose.

## Alpha 167-35 — semantic image deletion

In a synthetic illustrated document, test Delete and Backspace at both image
boundaries, selection + Delete, Undo, save/reopen and EPUB/DOCX compilation.
Confirm the reference is removed/restored as one object and the managed
attachment remains intact.

## Retests carried forward

- Alpha 180: delete and save a line above a pending Grammar finding, apply its
  suggestion, save/reopen, and verify the intended scene and unchanged
  neighboring scene. Confirm the unfocused Grammar pane remains visible in
  side-by-side and nested top-to-bottom layouts.
- Alpha 181: confirm inactive Grammar results remain displayed when focus
  moves to the source pane; verify image deletion, Undo, save and output.

## Verification and limits

- Find signature/navigation unit: pass.
- Production Find Enter navigation PTY: pass (1/1).
- Related Find navigation unit: pass.
- Formatting and strict terminal Clippy: pass.
- Full T4: not run. Human acceptance: pending. Other Alpha 167 findings remain
  open; see `docs/BETA1_COMPLETION_REGISTER.md`.
