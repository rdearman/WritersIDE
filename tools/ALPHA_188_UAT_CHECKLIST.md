## Alpha 188 focused retest — #124 clipboard, import and P0 discard/recovery

This checklist supplements the general authoring checklist above. Use a copied
or freshly generated synthetic project; do not test destructive choices on a
real manuscript.

- [ ] In a multiline Scene Synopsis, paste two paragraphs from the desktop
  clipboard, select them, use Ctrl+C, move to the end and use Ctrl+V. Save,
  close and reopen; verify the exact duplicated paragraph text. Repeat
  Ctrl+X/Undo if desired.
- [ ] In manuscript prose, distinguish WIDE's internal clipboard from host
  paste: copy in WIDE and use Ctrl+V; for desktop paste use the terminal's
  paste command, commonly Shift+Insert. Verify paragraph breaks and exact
  saved text. Report the terminal/SSH/tmux environment if key delivery differs.
- [ ] In a synthetic project, externally change a saved Scene file while
  WIDE has a local unsaved edit. Attempt Save, then Cancel the quit dialogue;
  verify WIDE remains open with the local draft and the external file is
  unchanged.
- [ ] Choose Quit Without Saving, reopen the same project, and verify the
  external version is present and the discarded local draft is not restored
  from session recovery.
- [ ] Repeat through File → Close Project → Close Without Saving, including
  with an invalid/unsafe automatic-backup destination. Verify close completes,
  the external manuscript is unchanged, and the discarded draft is absent from
  session recovery after reopening.
- [ ] In a disposable project with a dirty separate Scratch buffer, use the
  quit flow's explicit Scratch Save/Discard/Cancel decision. Verify a retained
  Scratch recovery is not removed when manuscript changes are discarded.
- [ ] Cause a required exit or close backup to fail. Verify Cancel retains the
  project, Retry reports the failure again, and only an explicit override
  proceeds. Do not infer that this overrides human acceptance of the ordinary
  successful backup workflow.
- [ ] In File → Open Text File, confirm the list excludes entries the text
  handler cannot open. In Import Document, preview/import DOCX, RTF, ODT, HTML,
  HTM, TXT and Markdown; verify HTML/HTM shows plain-prose fidelity warnings.
  Legacy binary DOC is unsupported and should not be offered as handled.

Automated evidence on this exact source: synopsis-field unit and production
PTY copy/paste/save/reopen; importer crate 48/48; terminal HTML and DOCX
preview/import and file-filter tests; explicit conflict/backup-failure quit
and close PTYs with persisted-session assertions; Scratch recovery unit and
Scratch Save/Discard/Cancel PTY; failed-backup close/exit choice PTYs; format,
diff and strict terminal Clippy checks. These are focused tests, not full T4.
Human acceptance is pending.
