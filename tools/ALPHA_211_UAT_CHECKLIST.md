# Alpha UAT 211 — focused acceptance checklist

## Direct manuscript export

1. Open a project containing prose in more than one Scene.
2. Choose **File → Export Manuscript as Markdown…** (or find “export
   manuscript” in Search All Commands).
3. Choose an output filename and destination, then confirm.
4. Verify the generated Markdown includes the manuscript passages in Book
   order. Confirm the editor/Outline remains open and the source project is
   unchanged after reopening it.
5. Repeat with an existing destination. WIDE must request explicit overwrite
   confirmation and preserve the file until confirmed.

This command uses the existing Markdown publication/compile service. It does
not introduce a separate manuscript renderer. Export Current Scene remains a
separate direct copy workflow.

## P0 close/backup regression retest

Use a disposable synthetic project with dirty manuscript content and a
backup destination that can be made unavailable. Confirm close preflight
stays interactive, Escape cancels the close request, and Ctrl+Q offers a
no-save exit while a slow preflight is pending. Confirm explicit close
choices remain visible after a backup failure. Do not use an author project
for failure injection.

## Qualification status

- Automated production PTYs: whole-Book Markdown export and current-Scene
  export passed on the packaged source revision.
- This package's critical gate passed 37/37 with zero failures or ignored
  cases. This is not T4.
- Full T4 workspace and production PTY qualification is outstanding.
- Human acceptance is pending. In particular, retest the historical Alpha
  208 project-resume, Spell Check lifecycle, SSH clipboard and Character
  dossier findings recorded in #126, plus the Alpha 210 P0 close path.
