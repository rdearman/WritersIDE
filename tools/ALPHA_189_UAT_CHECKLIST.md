# Alpha 189 focused retest — 20 December

This package includes commits `04129e8d`, `9d3446d2`, and `ecd13163` after
Alpha 188. The work targets the P0 project conflict/backup/discard/quit path
and the 20 December 14:41 file-dialog and clipboard findings.

## P0 — project conflict, backup, discard and exit

- [ ] Use a disposable synthetic project. Create and save a manuscript, then
  modify the manuscript file externally while WIDE is open and edit it in WIDE.
- [ ] Attempt Save and confirm the conflict is explained without overwriting
  the external version. Cancel Quit once and verify the local edit remains.
- [ ] Retry Quit → **Quit Without Saving**. Confirm WIDE exits without an
  additional backup or storage restore. Reopen the project and verify the
  external manuscript version remains intact and the discarded local draft is
  not silently restored from session recovery.
- [ ] Repeat with a modified Scratch buffer. Choose project discard, then
  explicitly **Discard Scratch**. Confirm clean exit, unchanged external
  manuscript, and absence of both discarded drafts after reopening.
- [ ] With a deliberately invalid backup destination, verify Cancel leaves the
  project open, Retry reports failure, and explicit override/quit choices are
  clear. Do not use author manuscript data for this test.
- [ ] Separately test Save and Close Without Saving with backup-on-close
  enabled. Verify the external file is untouched and the project can be
  reopened.

## Clipboard routes

- [ ] In a synopsis or multiline custom field, select text and test WIDE's
  Ctrl+C/Ctrl+X/Ctrl+V route; save and reopen to confirm exact paragraphs.
- [ ] In manuscript editing, copy/cut within WIDE and confirm Ctrl+V pastes
  WIDE's internal clipboard.
- [ ] Paste text from the desktop clipboard with the terminal's paste command
  (commonly Shift+Insert). Test multiline prose and synopsis separately.
- [ ] Confirm Shift+Insert remains available when Ctrl+V is interpreted as
  WIDE's internal clipboard. Terminal-emulator behavior may differ; record
  the OS, terminal and whether WIDE is local or remote.

## File dialogue filtering and imports

- [ ] Open **File → Open Text File**. Confirm only supported UTF-8 text,
  Markdown and Org files plus folders are listed; open a source as a read-only
  reference.
- [ ] Open **File → Import Document**. Confirm TXT/text, Markdown, Org, DOCX,
  RTF, ODT, HTML/HTM, and EPUB files are listed; unrelated files are hidden.
- [ ] Preview and import synthetic TXT, Markdown, DOCX, RTF, ODT, HTML and HTM
  fixtures. Confirm prose, Unicode and available structure survive. HTML is
  imported as plain prose and reports styling/link/media limitations.
- [ ] Confirm legacy binary `.doc` is not offered as supported: this parser is
  absent. Do not interpret this filter exclusion as successful `.doc` import.

## Evidence and limitations

- Focused unit tests, production PTYs, formatting, Python syntax, diff checks,
  and strict terminal Clippy passed for the listed changes.
- The full T4 suite was not run. Automated checks do not establish human
  acceptance. The P0 remains open until the author completes these retests.
- Legacy binary DOC import and full HTML fidelity remain unsupported.
