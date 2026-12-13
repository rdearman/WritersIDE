# Alpha UAT 120 — Book metadata retest addendum

Alpha 120 is frozen at `be338649f9f4138557a36f79e52035393a6b9074` in
`test-builds/alpha-uat-120-be33864`; launch it with
`./test-builds/current-test/run.sh`. This addendum supplements the immutable
package checklist with the Book metadata workflow added to that exact source
revision.

- [ ] Open **Tools > Book Metadata…** and confirm the Book root inspector shows
  editable Title, Author and Genre, as well as Planned words and Custom
  metadata.
- [ ] Replace the Title using Ctrl+A, then set Author and Genre. Confirm each
  save returns to the same Book inspector field without changing pane focus.
- [ ] Create a Book custom text field named `cover-artist` with value
  `Alfred Artist`.
- [ ] Compile a manuscript containing `<$project-title>`, `<$authorname>`,
  `<$genre>` and `<$cover-artist>`. Confirm they resolve to the saved project
  values in output and no variable token remains unresolved.
- [ ] Reopen the project. Confirm Title, Author, Genre, custom metadata and the
  original canonical manuscript source are preserved.

The production Linux PTY journey for these controls and compiler variables
passed 1/1 (35.50 s); the focused resolver and application tests passed. The
isolated release build, sample database validation, checksum/relocation,
startup/open/clean-exit, diagnostics and pane-prefix smoke checks passed for
Alpha 120. No full T4 or human acceptance is claimed. Windows Terminal/SSH
behavior and all acceptance remain author retests.
