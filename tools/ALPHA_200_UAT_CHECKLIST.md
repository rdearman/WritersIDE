# Alpha UAT 200 — chronology and deadline regression

## Retest the historical-novel workflow

Use a disposable fiction project. Keep manuscript order deliberately different
from fictional chronology.

1. Set the story start to Monday 11 July 1960 at 09:00. Add and activate a
   deadline for Friday 15 July 1960 at 09:00.
2. Add scenes for a 1958 flashback, Wednesday 13 July at 18:00, an overnight
   interval, a scene after the deadline, and an undated scene.
3. In Timeline, verify chronological order is separate from manuscript order.
   The undated scene should be shown without an invented date or time.
4. Select Wednesday 18:00 and verify **39 hours remaining**. Select the
   post-deadline scene and verify the deadline is reported as expired.
5. Edit a date/time using the Scene Metadata inspector. Verify Timeline order,
   duration and deadline status recalculate.
6. Keep Timeline visible in another pane while writing unsaved prose. Switch
   between Timeline, metadata and manuscript panes and confirm the scene,
   buffer contents, cursor and unsaved text remain correct.
7. Save, quit and reopen. Verify the story origin, named deadline, scene
   intervals, date-only precision, undated state and manuscript order.
8. Disable chronology and confirm existing dates/deadlines remain stored;
   re-enable it and check they return.

## Automated verification in this candidate

The production PTY `production_pty_story_clock_edits_calendar_chronology_and_reopens`
uses the real terminal UI to configure the origin/deadline and Wednesday
scene, checks rendered chronological order including a flashback, overnight,
post-deadline and undated scene, checks 39 hours remaining and an expired
deadline, and reopens the project to verify chronology and manuscript order.
The package manifest records the exact commit and package-gate result.

## Other retest

Please continue the Alpha 199 chronology steps for the Outliner Story time,
Duration and Deadline remaining columns and Scene Metadata editing.

The failed-backup project-close workflow remains a P0 human acceptance gate.
The focused production PTY passed four consecutive isolated runs after an
intermittent failure in the package critical gate. This does not establish
that the package gate is green; inspect `CRITICAL-REGRESSION-LOG.txt` and
`VERIFICATION.md` for exact candidate evidence.

Human acceptance is pending. Automated verification is not acceptance.
