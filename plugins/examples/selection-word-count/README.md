# Selection word count example

This is a read-only external Python plugin for WIDE API v1. It demonstrates
manifest discovery, contextual command registration, a default-deny
`selection.read` permission and one-request/one-response JSON IPC. It does not
open a project, access SQLite, or return a mutation proposal.

To try it in a disposable project, copy this directory into that project's
`.writers-ide/plugins/` directory. Open **Tools → Plugin Manager**, select the
example, review and grant only `selection.read`, then enable it. Select some
manuscript text and use the **Plugins** menu or Search All Commands to run
**Count Selected Words**. Remove the copied example directory manually when
finished; WIDE does not delete plugin files or data.

The example uses only Python's standard library. Its stdout is the protocol
channel and diagnostics go to stderr. It is synthetic and contains no
manuscript fixture.
