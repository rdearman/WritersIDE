# Alpha 146 — Application clipboard over SSH

This is an exploratory Alpha package. Full T4 and human acceptance remain
outstanding.

## Retest

- [ ] Select manuscript text in WIDE and invoke application Copy. In Windows
  Terminal over SSH, paste into a local desktop application; confirm the
  selected multiline/Unicode text is present.
- [ ] Repeat using application Cut. Confirm the local clipboard receives the
  text and Undo restores the manuscript selection.
- [ ] Verify WIDE's internal copy/paste between panes continues to work when
  the terminal does not support OSC 52.
- [ ] Test native terminal mouse selection separately. If the application
  captures the mouse, try the terminal's documented modifier for selecting
  screen text; report the actual Windows Terminal/SSH settings and result.

## Verification and limits

- Commit `aed5ae8d` exposes Write or Die from the Tools menu; Alpha 145 includes
  its focused checklist and passed its package build/smoke/integrity checks.
- The application clipboard fix is verified by production PTY test
  `full_screen_terminal_pastes_project_title_and_application_copy_emits_osc52`,
  which asserts the exact OSC 52 write after selecting manuscript text and
  pressing Ctrl+C. The test failed before the fix because the editor Copy path
  never queued a terminal clipboard write.
- Linux PTY confirms WIDE emits OSC 52; it cannot confirm the author's SSH
  terminal accepts the sequence or controls native mouse selection. Full T4
  and human acceptance remain outstanding.
