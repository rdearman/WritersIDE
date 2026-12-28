# WIDE External Plugin API v1

**Status:** foundational API contract under implementation. This document is
not a claim that plugin management or mutation application is available in the
current terminal application yet.

## Process boundary

Plugins are separate processes. They receive one UTF-8 JSON request on stdin
and return one UTF-8 JSON response on stdout. Diagnostics belong on stderr.
The host applies request/response size limits, a deadline, cancellation and
process cleanup. API version 1 is explicit in both messages. Plugins must not
open, inspect or modify WIDE project databases.

The host may run a plugin in an OS sandbox. If required isolation cannot be
established, invocation fails closed. An explicitly trusted unsandboxed mode
gives the plugin the user's normal operating-system authority; protocol grants
do not sandbox that process. The application must obtain and persist an
explicit author trust decision before using this mode.

## Discovery and manifest

Installed plugin roots are regular directories containing `plugin.toml` and
the declared regular-file entry point. Symlink roots, symlink manifests,
symlink entry points and path traversal are rejected. Discovery reads metadata
only; it never executes plugin code. Plugin IDs and command IDs are stable,
lowercase identifiers. A changed manifest requires permission review again.

```toml
[plugin]
id = "example.word-count"
name = "Example Word Count"
version = "1.0.0"
api_version = 1
runtime = "python3"
entrypoint = "main.py"

[[commands]]
id = "count-selection"
label = "Count Selected Words"
contexts = ["manuscript"]
requires = ["selection.read"]

[[permissions]]
capability = "selection.read"
scope = "selection"
reason = "Count the selected passage"
```

The host owns plugin enablement, reviewed permissions, command shortcuts,
configuration and per-plugin writable data. Project access is not implied by
installation. Requests contain stable identities and captured document
revisions only when their permission scope permits it. They never contain a
database path or database handle.

## IPC shape

The Rust types in `story-plugin-host` are the canonical v1 serde contract. A
request has `api_version`, `invocation_id`, `command_id`, typed `parameters`
and a scoped `context`. A response has `api_version`, `status`, an optional
author-visible message and zero or more typed proposals. `cancelled` and
`error` responses cannot include proposals. Unknown fields may be ignored for
forward-compatible additions, but unsupported API major versions must fail.

Manuscript insert/replace proposals name the captured buffer ID and document
revision. The host rejects a proposal that changes target identity or revision.
Before mutation, WIDE must re-resolve the buffer, validate byte boundaries and
UTF-8 boundaries, recheck project and document revisions, show applicable
changes to the author, and route the accepted batch through canonical
application services. The database is never an IPC surface. A batch must be
atomic and have one Undo/Redo unit; if a service cannot guarantee that, the
host must reject the batch rather than partially apply it.

## Configuration, commands and failures

Command labels, parameters and configuration schemas are declared in the
manifest. WIDE owns author-facing parameter/configuration dialogues, menu and
command-palette presentation, configurable shortcuts, focus restoration and
terminal mode restoration. Plugin output is data, never terminal control
sequences. A failed, timed-out or cancelled invocation must leave project
state unchanged, restore the terminal, return to the originating pane and
report a concise diagnostic. Standard output is reserved for the protocol.

## B60 optional AI integration

Optional AI providers must use this same process/IPC and capability model. A
provider plugin can request network access explicitly and can propose
content, but cannot write manuscript data directly. WIDE validates and applies
accepted AI proposals through the same application services and undo model.
No competing AI-specific project mutation or host protocol is permitted.

## Current implementation boundary

The `story-plugin-host` crate currently implements manifest discovery and
validation, a lifecycle manager API for review/enable/disable/configuration,
persisted host settings, process execution limits, permission checks,
parameter validation and typed project/buffer-revision-bound proposal
validation. Terminal plugin management, dynamic menu/palette and keybinding
registration, author approval dialogues, canonical proposal application and
Undo/Redo, configuration UI, and end-to-end terminal restoration tests remain
outstanding. Those are mandatory B67 work, not optional follow-up.
