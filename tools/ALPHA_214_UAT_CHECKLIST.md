# Alpha 214 — focused human UAT checklist

**Purpose:** retest the latest usable authoring checkpoint after Alpha 213.
This is an Alpha snapshot, not a Beta 1 release candidate and not human
accepted. The full serial T4 command completed but failed; see the package
manifest and development handover for exact counts and all five failed PTYs.

## Changes and evidence

- Search All Commands now uses the unique whole-book export alias
  **Export Complete Book**, avoiding the previous collision with Compile.
- The expanded File menu's backup action remains keyboard reachable by moving
  to its visible row; no action was removed.
- A full serial T4 run on the package's unchanged application/test baseline
  (`8a29ec0ef856dd242f69a2bd66f9066326809f17`) reported workspace 1,424
  passed / 0 failed / 4 ignored and production PTY 265 passed / 5 failed /
  1 ignored. Three failures are explicitly deferred B34 recursive-Scene
  tests. Two retained-scope PTYs passed exact individual reruns; their
  suite-position timing remains under observation. The post-correction
  critical production gate passes 38/38, 0 failed, 0 ignored.
- The correction changed only command discoverability/test synchronization;
  whole-book Markdown export still uses the existing compile service.

## Author retest

1. Open a disposable project containing several chapters and scenes. Use
   **File → Export Manuscript as Markdown…**. Confirm the resulting file
   includes prose from the complete Book, the resolved destination is
   reported, and the authoring pane remains in place.
2. Open Search All Commands and search for **Export Complete Book**. Confirm
   it runs the whole-book Markdown export workflow. Search **Compile** and
   confirm it remains a distinct publication workflow.
3. Save, close, and reopen the project. Verify the source manuscript is
   unchanged by export and the project resumes with the same content.
4. Exercise a normal verified backup on exit. If the pending indicator is
   visible, allow it to complete; confirm the application exits normally.
   Separately verify Cancel and explicit exit behavior when backup fails.
5. Recheck a two-pane authoring session: use independent documents and an
   external read-only reference, copy/paste between panes, save, close, and
   reopen. Verify the correct document receives each edit.
6. Recheck Spell Check source following, next-finding navigation, dismissal,
   and character dossier editing. These remain human acceptance items even
   though automated coverage passes.
7. On Windows Terminal over SSH/tmux, test host clipboard copy/paste. WIDE
   emits tmux OSC 52 passthrough, but tmux must permit it with
   `set -g allow-passthrough on` and the outer terminal must permit OSC 52.

## Known limitations and acceptance status

- Full T4 remains **failed**: see `test-builds/alpha-uat-214-*/BUILD-MANIFEST.md`
  for the exact test revision and diagnostics path. Do not treat the critical
  gate or two passing isolated reruns as a full-suite pass.
- Deferred B34 recursive Scene coverage remains failed and outside Beta 1
  acceptance per #120. Scenes remain leaf items for Beta 1.
- The two retained PTYs that failed only in full-suite position are
  `last_scene_cards_pane_can_return_to_interactive_outline_in_a_real_pty`
  and `rendered_empty_lines_and_caret_survive_production_edit_and_reopen`.
  Both exact isolated tests pass; test synchronization was made bounded and
  observable without changing assertions.
- Human acceptance remains pending for the backup/exit correction, exact
  discard/resume sequence, Windows Terminal SSH clipboard, Spell Check
  lifecycle and the Alpha 208 findings.
- The package is exploratory UAT. Automated verification is not author
  acceptance.
