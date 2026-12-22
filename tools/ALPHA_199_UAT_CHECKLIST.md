# Alpha UAT 199 — basic chronology and story clock

## Candidate status

Exploratory author UAT build from the exact revision recorded in the package
manifest. Focused chronology tests and production terminal journey pass. The
full T4 suite was not run for this increment. Alpha 198's critical gate had
two unclassified intermittent failures (Character Reference navigation and
bulk-generation clean exit); neither is represented as passed here. Human
acceptance is pending.

## Retest

1. Open a disposable fiction project and set a story origin of
   `1960-07-11 09:00`; add a named deadline `Opening deadline` at
   `1960-07-15 09:00` and make it active.
2. Give scenes chronology values that differ from manuscript order: a 1958
   flashback, an overnight interval, Wednesday 13 July 1960 at 18:00, a scene
   after the deadline, and a scene with no date. Confirm chronology remains
   optional and the undated scene stays explicitly undated.
3. Open Timeline while retaining a separate manuscript pane. Confirm scenes
   sort chronologically without changing the Outliner/manuscript order, and
   that Timeline navigation opens the intended scene. Type unsaved prose in
   the manuscript pane and confirm Timeline/metadata navigation does not
   replace it or move its cursor.
4. Confirm the Wednesday 18:00 scene reports exactly 39 hours remaining to
   the Friday 09:00 deadline. Confirm a later scene is labelled expired. Do
   not expect a precise countdown for unknown/date-only chronology.
5. Edit a scene's date/time in Scene Metadata and confirm Timeline order,
   duration and deadline status update. Inspect Story time, Duration and
   Deadline remaining Outliner columns.
6. Save, quit and reopen. Confirm origin, deadline, all scene intervals,
   precision and manuscript order persist. Repeat with a project backup and
   restore if practical.
7. Disable chronology and verify that doing so hides/disables its use without
   deleting stored chronology values; re-enable and confirm the values return.

## Automated evidence in the candidate

The package's verification manifest and attached test output identify exact
source revision and results. The targeted evidence for this change includes
story-core calendar conversion tests (2), story-app preference persistence,
relocation and backup/restore test (1), terminal story-clock/columns test (1),
Timeline ordering test (1), existing optional chronology test (1), and
production terminal UI/PTY workflow (`production_pty_story_clock_edits_calendar_chronology_and_reopens`, 1).

## Known limitations

- The larger multi-pane historical-novel scenario, including flashbacks,
  undated/post-deadline items and unsaved prose during Timeline use, requires
  this human retest; the PTY covers the 39-hour case and save/reopen path.
- Date-only values are bounded to the whole calendar day. The display does not
  invent midnight as an event time.
- No full T4 qualification is claimed for this candidate.
- Alpha 198's critical-gate failures remain unclassified and outstanding.
