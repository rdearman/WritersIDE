# Alpha UAT 121 — Outliner retest addendum

This addendum applies to immutable Alpha UAT 121 at source revision
`15ef061c475a775b5457b21bf79bac8267a23872`. It supplements the checklist in
the package without modifying the frozen distribution.

- Open an existing novel project and the Outline. Select the Book root and
  confirm the inspector explains that Left collapses and Right expands it.
  Verify collapse hides all root children and expansion restores them.
- Select a Section and a Chapter in turn. Confirm each inspector shows the
  same Left/Right instruction. Collapse and expand each; verify descendants
  hide and return without changing the selected item's identity.
- Select a Section or Chapter with a multiline synopsis containing a blank
  paragraph. Tab to the Selected Outline Item fields, move from Synopsis to
  Custom Metadata, and confirm the focus highlight stays on Custom Metadata.
  Open it, edit a value, save, close and reopen the project.
- Repeat field navigation on a Scene with a multiline synopsis. Move to
  Purpose, Goal and later fields; confirm the highlight follows the displayed
  field and the synopsis paragraph separation remains visible.
- Verify the structural and scene synopsis text and metadata remain intact
  after reopening.

Current-source automated evidence: the production Book-root workflow passes
direct Scene insertion, moving a Chapter to Book root, visible Book/Section
collapse instructions, and Book/Section collapse and expansion. The
Section/Chapter custom-metadata PTY passes after multiline synopsis navigation,
value editing and save/reopen. Scene field alignment and synopsis rendering
have focused terminal renderer tests. These checks do not constitute full T4
regression or human acceptance.
