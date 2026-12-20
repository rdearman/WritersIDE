# Alpha UAT 190 — P0 discard, clipboard and import retest

Use a disposable project. Do not point these steps at the only copy of an
author manuscript. Automated evidence is not human acceptance.

## P0 — Save, discard, backup failure and exit

1. Create a project, write a short passage, save it, then continue editing
   until WIDE has written a newer working version. Choose **Quit Without
   Saving**, reopen the project and confirm the last explicitly saved passage
   is present and the later draft is absent.
2. Repeat with an unsafe/unavailable automatic-backup destination. Confirm the
   explicit discard exits without a backup loop and restores the saved
   baseline when no external conflict exists.
3. Open a disposable project and modify a managed manuscript file externally
   while WIDE is open. Make a local edit, choose **Quit Without Saving**, and
   confirm WIDE exits, the external file remains unchanged, and discarded
   local text is not restored from session recovery on reopen.
4. Repeat the external-conflict case with a dirty Scratch buffer. Exercise
   Cancel, Save Scratch, and Discard Scratch choices. Confirm the project
   conflict remains protected and Scratch follows the selected decision.
5. Trigger a failed backup during **File → Close Project**. Confirm Cancel
   keeps the project open and explicit Close Anyway closes it while preserving
   the existing project files.

## Clipboard and field editing

1. In a multiline Synopsis, select text and use Ctrl+C/Ctrl+V, then save,
   close and reopen. Confirm the field-local copied text and paragraph breaks
   persist.
2. In the manuscript editor, distinguish WIDE's internal Ctrl+C/Ctrl+V from
   desktop clipboard paste. Test the terminal's paste command (commonly
   Shift+Insert) and confirm multiline host text arrives intact. Terminal
   emulators can translate clipboard shortcuts differently.

## Open Text and Import Document

1. In **File → Open Text File**, confirm the picker filters to UTF-8 text,
   Markdown and Org reference files (directories remain navigable).
2. In **Import Document**, confirm selectable supported types are TXT/text,
   Markdown, Org, DOCX, RTF, ODT, HTML/HTM and EPUB. Import disposable examples
   from the formats available to you and check the preview and resulting
   project.
3. Confirm HTML/HTM is reported as plain-prose extraction with fidelity
   warnings. Legacy binary `.doc` is currently unsupported and should not be
   offered by the picker.

## Verification status

- Source commit: see `BUILD-MANIFEST.md` in this package.
- Focused P0 unit and production PTY tests pass, including safe baseline
  restoration and external-conflict refusal.
- Clipboard PTYs cover field-local Ctrl+C/V and bracketed terminal paste.
- File-dialog format filtering has a targeted unit test.
- Full T4 regression was not run. Human acceptance remains pending.
- Remaining limitations include legacy `.doc` import and format fidelity
  differences, including HTML structure/style loss.
