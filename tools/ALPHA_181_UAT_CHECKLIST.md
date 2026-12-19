# Alpha UAT 181 — focused author retest

## 167-35 — remove an inserted image through normal editing

1. Open an illustrated manuscript and insert a PNG or JPEG using Insert Picture.
2. Confirm the image appears as a rendered `[Image: …]` placeholder.
3. Place the caret before the placeholder and press Delete.
4. Undo and verify the image returns.
5. Select the rendered placeholder and press Delete; verify the image is removed.
6. Undo, save, close and reopen. Verify the image reference and managed
   attachment remain intact.
7. Compile to EPUB and DOCX and verify that the restored image is present.

Expected: Delete and Backspace at either image boundary, and selection + Delete,
remove the complete semantic image reference rather than an invisible
zero-width formatting marker or a single Markdown delimiter. Undo restores the
reference. Deleting an in-manuscript image does not delete the managed source
attachment.

## Grammar stale finding and pane visibility follow-up

Retest the Alpha 180 checklist: delete and save a line above a pending Grammar
finding, apply the suggestion, save/reopen, and verify the intended scene and
unchanged neighboring scene. Also verify the unfocused Grammar pane remains
visible while focus moves to the manuscript pane in side-by-side and nested
top-to-bottom layouts.

## Verification and limits

- Image unit test: both Backspace and Delete atomically remove one semantic
  image node.
- Production PTY: insert/import image, selection deletion, boundary Delete,
  undo, save/reopen and EPUB/DOCX compilation pass on the synthetic project.
- Grammar targeted unit and production PTY evidence is in the handover.
- Full T4 was not run. Human acceptance remains pending. Other Alpha 167
  findings remain open; see the Beta 1 completion register.
