# Alpha UAT 179 — pane/document context selection

This exploratory package includes the pane context correction from source
`5c0a596e69de63e4872fe8bd5a6b793025eaeaf6`. Human acceptance remains open;
the full T4 regression was not run.

## Focused retest

1. Open a project with at least two scenes. Open Scene One in the manuscript
   pane, then split and change the other pane to Outline.
2. In the Outline pane, select Scene Two without opening it. Choose **View →
   Open Scene Metadata Pane**. Confirm the inspector shows Scene Two and its
   synopsis, while the first pane remains on Scene One with its prose and
   unsaved state intact.
3. Pin the Scene Metadata pane. Change the manuscript pane to another scene.
   Confirm the pinned metadata retains its selected scene. Unpin and verify
   normal linked-follow behavior.
4. Repeat from a workspace with an empty Editor pane and a different pane
   displaying a manuscript. Confirm Scene Metadata and Character Reference
   choose a pane with a valid manuscript document identity, not the empty
   Editor or an unrelated pane number.
5. Open Character Reference from a manuscript pane and verify its characters
   and directional relationships. Navigate to another scene and verify the
   linked reference follows the documented context. Save and reopen.
6. Open Grammar Check from a manuscript in side-by-side Pane 2, then from a
   manuscript in nested top-to-bottom Pane 3. Confirm the activity returns to
   the originating pane, edits that same document, synchronizes shared views,
   and preserves other pane contents.

## Verification evidence and limits

- Selected Outline scene → Scene Metadata production PTY: 1/1; project prose
  and synopsis verified after save/quit/reopen.
- Existing linked Scene Metadata pin production PTY: 1/1.
- Grammar shared-origin side-by-side and nested top-to-bottom PTYs: 2/2.
- Character Reference production PTY: 1/1; resolver unit test: 1/1.
- Strict terminal Clippy, formatting, PTY Python syntax and diff checks pass.
- These are targeted Linux automated checks only. They do not establish
  Windows Terminal/SSH compatibility, full T4 regression, or human acceptance.
- Retest applicable unresolved Alpha 167 pane/activity findings from the
  package's `KNOWN-LIMITATIONS.md`, especially 167-38/41/43/45. Do not
  interpret this focused correction as closing those broader findings.
