# Alpha UAT 155 — Write or Die recovery workflow

This package is an exploratory Alpha snapshot. It has targeted terminal verification; it has not passed the full T4 release suite or human acceptance.

## Retest recovered challenge drafts

1. Start a Write or Die challenge from **Tools → Write or Die…**. Enter some draft text, then quit the challenge and choose to preserve its recovery draft.
2. Quit and reopen the project. Confirm WIDE reports that a recoverable draft exists and identifies **Tools → Review Challenge Drafts…** as the recovery route. The notice and list should not expose UUID command syntax.
3. Open **Tools → Review Challenge Drafts…**. Confirm the draft row shows its date, mode, word count, deleted words and pauses.
4. Select the draft and press **S**. Choose a Chapter, press Tab to edit the default Scene title, then Enter to save.
5. Confirm the new Scene appears in the outline with the entered title and contains the exact recovered draft text. Save, quit and reopen; verify the text remains and the recovery draft is no longer listed.
6. Repeat with a challenge configured with a destination Scene. From the recovery picker, press **A** only when you intend to append; verify it appends after existing prose, preserves existing text, and removes the recovery record after a successful save.
7. Repeat with another draft, press **D**, then confirm with **Y**. Verify the draft is removed only after confirmation. Press **N** or Escape on another attempt and verify it remains.

## Existing Write or Die checks to retain

- Tools menu and command-palette setup, labelled settings, Start and Cancel.
- Isolated draft buffer; original manuscript text remains unchanged during Kamikaze penalties.
- Grace pauses, repeated exact whole-word penalties, typing reset and re-armed inactivity.
- Early Save/Discard/Cancel and quit behavior; success, timeout, session recovery, statistics and Hall of Shame.

## Verification and limitations

- Targeted `challenge` unit tests: 10 passed.
- Production `write_or_die` PTY tests: 3 passed, including draft recovery through the visible Tools menu and exact save/reopen verification.
- Strict affected-terminal Clippy, formatting and diff checks passed.
- Full T4 regression and human acceptance were not performed. Timeout/success review, SSH terminal input, recovery append conflict, and sustained daily use still require author acceptance.
