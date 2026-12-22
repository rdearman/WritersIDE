# Alpha UAT 201 — focused chronology retest

Use a disposable fiction project. Keep the manuscript order different from
fictional chronology.

1. Set the story origin to 11 July 1960 at 09:00 and add an active deadline
   for 15 July 1960 at 09:00.
2. Date scenes for a 1958 flashback, Wednesday 13 July at 18:00, an overnight
   interval, a scene after the deadline, and leave one scene undated.
3. In Timeline, confirm chronological ordering is separate from manuscript
   order. Select Wednesday and verify `remaining 39h`; select the later scene
   and verify the deadline is expired. Confirm date-only and undated entries
   do not imply midnight.
4. Open the Wednesday scene in pane 1, type unsaved prose, and split the
   workspace. Focus pane 2 and open Timeline. Confirm both panes continue to
   render their actual contents, the clock remains visible as `remaining 39h`,
   and pane 1 still shows the unsaved prose and retains its insertion point.
5. Edit the scene date through Scene Metadata; verify the Timeline order and
   deadline status update. Save All, quit, reopen, and verify both chronology
   and manuscript prose.
6. Disable chronology, save, reopen and verify disabling did not delete dates
   or deadlines; re-enable it and confirm they return.

Automated evidence in Alpha 201: production PTY
`production_pty_story_clock_edits_calendar_chronology_and_reopens` passed
1/1; focused chronology unit passed 1/1. This is not human acceptance.
