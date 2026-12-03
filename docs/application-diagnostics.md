# Application diagnostics

Run the terminal application with `--debug`. In a UAT bundle:

```sh
./run.sh --debug
```

Diagnostics are off by default. The right-hand sidebar belongs to the shell,
not the workspace: it cannot receive focus, take a pane number or consume a
pane slot. It replaces the temporary Key Debug overlay and remains visible
over menus and dialogues. It uses terminal foreground/background defaults.
A larger terminal exposes more diagnostic fields.

The sidebar and JSONL logger receive one sequenced metadata event stream.
The sidebar retains recent events; session files retain successfully queued
events. Events cover control-key decoding and normalisation, dispatch and
handler decisions, pane/buffer state changes, save/checkpoint/restoration
operations, explicit SQLite transaction entry/commit/rollback outcomes,
actual operation durations, sampled render durations, delays, errors, startup
and shutdown. Operation completion
records identify their entry sequence; transaction records have transaction
IDs and inherit the current application-operation correlation.

Each launch creates a timestamped, UUID-qualified session. The sidebar shows
its initial segment path; rotated segments share the session filename stem.
Default storage is
`$XDG_STATE_HOME/writers-ide/diagnostics`, or
`$HOME/.local/state/writers-ide/diagnostics`.
UAT bundles use `preferences/state/writers-ide/diagnostics`, outside their
projects. Project directories are rejected as log destinations.

| Environment variable | Default |
| --- | --- |
| `WIDE_DEBUG_LOG_DIR` | State directory above |
| `WIDE_DEBUG_SEGMENT_BYTES` | 52428800 (50 MiB) |
| `WIDE_DEBUG_BUDGET_BYTES` | 1073741824 (1 GiB) |
| `WIDE_DEBUG_RETENTION_DAYS` | 30 |
| `WIDE_DEBUG_FLUSH_MS` | 200 |

These are configurable engineering defaults, not measured acceptance limits.
The asynchronous writer has a 256-event queue, periodically flushes and syncs,
and counts dropped events in subsequent records and the closing summary.
Rotation occurs at record boundaries; one record can exceed a segment limit.
Completed segments are gzip-compressed when the session closes. Retention
removes expired sessions, then older normal sessions before abnormal ones to
meet the budget. Locked active sessions are never deleted; their storage can
temporarily exceed the budget and produces a budget-pressure event.

Normal exit produces a `.complete` marker; failed exit produces `.abnormal`.
A killed process leaves an unlocked `.active` marker. Subsequent maintenance
recognises and compresses that interrupted session. Panic/fatal metadata goes
to an emergency JSONL file; panic handling attempts a bounded queue flush and
captures an available backtrace without the panic payload. `SIGKILL` cannot
run a hook: its most recent unflushed interval may be lost. Emergency and
ordinary segments can be correlated by session ID and sequence.

No manuscript text, plain printable typing, paste/clipboard contents, SQL,
SQL parameters, titles or external document paths are recorded. Document
identities are UUIDs or opaque identifiers. Error payloads are withheld;
controlled rejection reasons and SQLite numeric error codes are retained.
Revisions are conservative in-memory mutation generations, not content diffs.
The log is significant-event instrumentation, not full function tracing.

The focused buffer's dirty state is separate from project-wide dirty/failure
state and the list of dirty opaque buffer identities. Persistence records
include controlled failure categories, filesystem error kinds/OS codes and
SQLite extended codes when available, never the private error payload.
Individual manuscript, named-file and assembly writes identify the affected
opaque buffer/document at entry and completion on the same event stream.
Resources are sampled once per second: RSS/peak RSS (Linux; unavailable on
other hosts), loaded buffer capacity, cached source bytes/count/hit statistics,
Outline presentation-cache size/hits, and coalesced input count. Queue pressure
is a readiness observation, not an OS queue-depth measurement. Cached source
bytes are not a total heap-size estimate; RSS includes undo and projections.
Render samples describe the rendering operation actually sampled, not copied
dispatch/persistence timings. Shutdown checkpoints and Git snapshot operations
have entry/completion records. Periodic checkpoints do not advance explicit
Save, and successful checkpoints do not mean that unnamed scratch files were
explicitly saved.

Direct `--debug` captures Crossterm-decoded events; Crossterm does not expose
wire bytes. The UAT launcher reuses the existing PTY relay to supply
allowlisted raw navigation control bytes to the same application event stream.
Printable followups are classified only by the production dispatcher.

`--diagnose-input` is now an alias for `--debug`, not a separate non-project
keyboard interface. The UAT launcher also retains
`--diagnose-pane-navigation=/path/compatibility.jsonl`: the parent directory
is honoured, but the actual session filename is always unique.

The accepted Ctrl+Backslash correction and its tests are unchanged. This
facility does not complete the wider pane architecture work in issue #79.
