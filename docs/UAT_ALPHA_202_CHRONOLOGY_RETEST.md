# Alpha UAT 202 — focused chronology retest

Package: `test-builds/alpha-uat-202-3916b89`  
Source: `3916b89604af87efe1aa83a916ae745054d37aaf`  
Launch: `./test-builds/current-test/run.sh`

The package contains its broad consolidated checklist in `UAT-CHECKLIST.md`.
Use these additional steps for the Scene Metadata chronology dispatch fix:

1. Open a project with chronology enabled and select a dated Scene.
2. Open the linked Scene Metadata pane, Tab to Chronology and press Enter.
   Use Ctrl+A to replace the existing interval. Confirm the field accepts the
   edit and reports that chronology was saved. Press Esc on a second edit and
   confirm the existing value remains unchanged.
3. Open Timeline and verify the edited calendar interval, calculated duration
   and story-clock/deadline result for the selected Scene.
4. Set fictional origin to Monday 11 July 1960 at 09:00 and a named deadline
   to Friday 15 July 1960 at 09:00. Add a flashback in 1958, a Wednesday
   13 July 18:00 Scene, an overnight Scene, a post-deadline Scene and an
   undated Scene. Verify Wednesday shows 39 hours remaining and the later
   Scene is marked expired.
5. Change Wednesday's end time from 02:00 to 03:00 in Scene Metadata. Return
   to its Timeline entry and verify nine hours' duration and 39 hours
   remaining. Confirm chronological Timeline order is independent of
   manuscript order.
6. Keep unsaved prose in one pane while Timeline is open in another. Verify
   both panes keep rendering their own content, Save All persists the prose,
   and chronology/deadline values survive quit and reopen.
7. Disable chronology and reopen the project. Confirm disabling it does not
   delete recorded dates, times or deadlines.
8. Separately retest the open P0 backup/close failure path: failed automatic
   backup must not trap the author, and Cancel or explicit Exit Anyway must
   produce the documented safe result.

Automated evidence on this exact source: story-app chronology persistence and
reopen 1/1; terminal chronology settings/persistence 1/1; production chronology
PTY 1/1 (32.0 seconds). Package checksum, release build, synthetic sample
integrity, startup/sample-open/clean-exit and diagnostic/pane/prefix smokes
passed. The 34-workflow critical gate failed in the project-close backup
workflow; inspect `CRITICAL-REGRESSION-LOG.txt`. No full T4 or human acceptance
is claimed. The backup/close P0 remains open.
