# Local AI Selection Summary example

This API v1 Python plugin demonstrates B60 using the shared B67 host. It reads
only the selected passage under `selection.read`, then returns one
`ai_generate` proposal. The plugin does not contact a model, choose an endpoint,
receive credentials or mutate WIDE data. WIDE previews the exact source and
destination, asks the author before sending it to the configured local
provider, and presents the result as untrusted read-only text.

Install this directory beneath the per-user or per-project WIDE plugin root,
review its two declared permissions in Plugin Manager, enable it, select text
in a manuscript and run **Summarise Selected Passage (Local AI)** from the
Plugins menu or command palette. A WIDE-level local model preference overrides
the plugin's `local-default` suggestion.

The example does not implement the broader assistant, streaming, conversation
history, remote providers or automatic manuscript edits. It requires the WIDE
local AI broker and a configured local model to be available.
