# Alpha UAT 152 — Find and Replace occurrence review

## Purpose

This exploratory package includes the Alpha 151 baseline plus a targeted
correction to Find and Replace review. It is not a Beta release candidate.

## Focused author retest — #105 UAT 128-007/008

Use a disposable project. Create a manuscript passage with at least three
matches on separate lines, for example:

```text
first cat
second cat
third cat
```

1. Open **Edit → Find and Replace**.
2. Find `cat`, set replacement to `fox`, and preview the replacements.
3. Confirm the current occurrence is visibly highlighted in the original and
   proposed text.
4. Press **Alt+N**. Confirm the second occurrence is selected and scrolled into
   view, even though Alt+N also opens the Navigate menu elsewhere.
5. Press **Alt+I** to skip that occurrence. Confirm it is marked skipped.
6. Apply the remaining replacements. Expected prose is `first fox`,
   `second cat`, `third fox`.
7. Save, quit and reopen; verify the exact prose remains.
8. Toggle case sensitivity with **Alt+C** and verify `cat` does not match
   `CAT` when enabled but does match when disabled.
9. Verify Escape before Apply returns to the Find and Replace fields without
   changing manuscript text.

## Regression evidence in source revision

- Unit tests: `find_replace_*` and
  `replacement_review_highlights_and_scrolls_each_occurrence_before_apply`.
- Production PTY: `find_replace_review_navigates_highlights_skips_and_applies_individual_matches_in_a_real_pty`.
- PTY confirms actual menu entry, visible selected occurrence, Alt+N navigation,
  Alt+I skip, exact application of only included replacements, clean exit and
  persisted text after reopening.

## Known limitations

- Automated Linux PTY evidence does not establish Windows Terminal-over-SSH
  keyboard behavior; author retest remains required.
- Full T4 workspace and production PTY regression was not run for this
  correction. This package must not be described as fully regression-verified.
- Human acceptance remains pending. Other open Beta 1 findings remain open;
  see the repository's Beta 1 completion register and GitHub issue #105.

## Diagnostic support

To launch diagnostic mode from this package, use `./run.sh --debug`.
