# Alpha 136 — Write or Die checkpoint

This is an exploratory Alpha package. It is not a Beta release candidate.
Full T4 regression and human acceptance remain outstanding.

## Write or Die setup and session behaviour

- [ ] Open Tools > Write or Die… and confirm the setup dialogue labels the
  target in words, duration in minutes, Pressure/Kamikaze mode, inactivity
  threshold in seconds, grace-pause count, deletion words per tick, optional
  destination scene, Start and Cancel.
- [ ] Open the command palette and search “Write or Die”; confirm the same
  setup dialogue opens without requiring internal command syntax.
- [ ] Change the numeric defaults using Ctrl+A and type new values. Use Tab to
  change mode and destination. Cancel once and confirm no challenge started.
- [ ] Start a Pressure challenge, type in its isolated draft, finish early and
  save the draft as a new scene. Confirm the original manuscript scene was not
  overwritten.
- [ ] Start a Kamikaze session. Confirm each configured idle interval consumes
  one grace pause, then removes exactly the configured number of whole words
  from the end of the isolated draft on each penalty tick.
- [ ] Resume typing after a penalty. Confirm deletion stops immediately and
  the inactivity countdown resets. Stop again and confirm later penalty ticks
  are re-armed without increasing the per-tick deletion amount.
- [ ] Start a second challenge after finishing the first. Confirm its timer,
  grace pauses, deletion count and draft are fresh.
- [ ] Confirm resize, menu/dialog use and pane focus changes do not trigger
  deletion; confirm the challenge deadline ends the session and offers draft
  preservation.
- [ ] Quit early and exercise Save and Discard. Restart WIDE and verify any
  retained recovery draft is clearly discoverable and the source manuscript
  remains unchanged.
- [ ] Review challenge statistics and Hall of Shame after success, timeout and
  early quit.

## Verification evidence and limitations

- Focused unit test covers two configured grace pauses, fixed one-word penalty
  ticks, resumed typing, re-armed later inactivity, and fresh state for a
  consecutive challenge.
- Production PTY test opens the command from the palette, checks visible setup
  fields, starts a challenge through the dialogue and verifies original scene
  text after exit. Existing isolated-challenge PTY also passes.
- No complete T4 regression was run for this Alpha; consult the manifest and
  source handover for the exact tested commit and commands.
- Human acceptance is pending. Automated tests do not establish the usability
  of long challenge sessions.
- Other retained Beta 1 defects remain open; consult
  `docs/BETA1_COMPLETION_REGISTER.md` in the source repository.
