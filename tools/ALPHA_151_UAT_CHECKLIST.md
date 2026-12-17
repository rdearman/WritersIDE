## Pane viewport preservation — new Alpha 151 retest

1. Open a manuscript in two panes and scroll each pane to a different passage.
2. Maximise Pane 1 with Ctrl+Backslash, M. Confirm the focused document and
   visible passage remain usable.
3. Restore with Ctrl+Backslash, M. Confirm both panes return to the same
   visible passages and retain their document identities.
4. Repeat while a read-only reference file is focused; resize the terminal and
   confirm its scroll position is not reset or applied to the manuscript.
5. Continue typing and moving the caret in the manuscript to confirm normal
   caret visibility resumes after restoration.

The corresponding Linux production PTY checks exact rendered pane positions
through independent scrolling, maximise/restore, focus cycling and a subsequent
split. Human acceptance remains pending, especially in the author's Windows
Terminal/SSH environment.
