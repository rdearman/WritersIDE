# Alpha 145 — Write or Die menu access retest

This is an exploratory Alpha package, not a Beta release candidate. Full T4
and human acceptance remain outstanding.

## Retest

- [ ] Open the Tools menu and confirm `Write or Die…` is listed alongside the
  other author-facing tools. It must not require command-palette search.
- [ ] Activate `Tools → Write or Die…`; verify the labelled challenge setup
  opens and Start/Cancel work.
- [ ] Start a short Kamikaze challenge from the setup dialogue. Verify grace
  pauses, one configured deletion per penalty tick, stopping and resetting the
  timer when typing resumes, and re-arming during a later idle episode.
- [ ] Verify the challenge draft remains isolated from the source manuscript;
  save or discard it, then reopen the project and confirm the source is intact.
- [ ] Confirm command-palette access still opens the same setup dialogue.

## Verification

- Commit `aed5ae8d` adds the missing command to the explicit Tools menu and
  updates the production PTY journey to enter through that menu.
- `write_or_die_setup_is_discoverable_and_starts_from_the_production_pty`
  passed. The focused terminal Clippy, formatting, Python harness compilation
  and diff checks passed. The palette-driven Kamikaze PTY remains covered.
- This package does not claim full T4 regression or human acceptance.
