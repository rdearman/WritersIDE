## Focused human retest — Grammar finding after manuscript edit

This revision adds a production PTY regression for the previously implemented
exact-context Grammar re-anchor behavior. It does not contain a new Grammar
application-code change.

1. Open a saved project with at least two scenes; in the first, put a line of
   prose before a sentence Grammar flags (for example `They is ready.`).
2. Open Grammar Check, return to the source pane, remove the preceding line,
   and save.
3. Return to Grammar and apply the pending suggestion.
4. Save, close and reopen the project.

Expected: the correction applies to the original finding after its byte
position shifted, the intended scene contains the corrected sentence, and
other scenes remain unchanged. The automated fixture verifies this exact
workflow and persisted content.

## Status and limits

- Verified automatically: saved line-shift Grammar re-anchor production PTY,
  re-anchor unit test and four Grammar source/origin production PTYs.
- Human acceptance: pending.
- Full T4: not run.
- Ambiguous source edits, multi-finding Undo/Redo and other Alpha 167 findings
  remain outstanding; see the development handover and Beta 1 completion
  register.
