# Selection word count example

This is a read-only external Python plugin for WIDE API v1. It demonstrates
manifest discovery, contextual command registration, a default-deny
`selection.read` permission and one-request/one-response JSON IPC. It also
shows a separate `manuscript.replace` grant returning a stable-ID/revision-
bound typed proposal for an uppercase replacement. WIDE remains responsible
for showing the diff and applying an accepted edit through its editor service.
The plugin does not open a project or access SQLite.

To try it in a disposable project, copy this directory into that project's
`.writers-ide/plugins/` directory. Open **Tools → Plugin Manager**, select the
example, review and grant only `selection.read`, then enable it. Select some
manuscript text and use the **Plugins** menu or Search All Commands to run
**Count Selected Words**. Remove the copied example directory manually when
finished; WIDE does not delete plugin files or data. The second command,
**Propose Uppercase Selection**, should display a WIDE preview; cancel it to
leave the manuscript unchanged or accept it and verify ordinary Undo/Redo.

The example uses only Python's standard library. Its stdout is the protocol
channel and diagnostics go to stderr. It is synthetic and contains no
manuscript fixture.
