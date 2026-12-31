# WIDE External Plugin API v1

**Status:** API v1 contract and partial terminal integration. Plugins can be
discovered, permission-reviewed, enabled, disabled, removed from WIDE, or have
all grants revoked from Tools → Plugin Manager. `V` atomically clears reviewed
capabilities and unsandboxed trust and disables the selected plugin. `U` also
marks it removed, making its commands unavailable until a new permission review
installs it again. Both operations persist before success is reported. They do
not delete plugin files, configuration, or private plugin data. The flat Plugins menu appears only while an enabled plugin has
commands and exposes each context-compatible manifest command as an individual
row with its effective configured/default shortcut;
parameter and manifest-schema-backed configuration editors are available.
The repository also provides a zero-dependency Python client at
`plugins/sdk/python/wide_plugin_api.py`; it parses the versioned request,
keeps diagnostics on stderr, and emits one validated response line. Plugin
authors can vendor this helper into an independently installed executable.
The complete `selection.read` and previewable `manuscript.replace` example is in
`plugins/examples/selection-word-count/`; its integration test executes the
example through the WIDE host with explicit grants and validates the bound
replacement proposal. `plugins/examples/character-dossier-proposal/` shows
typed command parameters and a revision-bound Character creation proposal;
`documented_character_dossier_example_runs_through_host` copies and invokes
the executable through the host with a reviewed `character.create` grant.
Commands without project capabilities run through the bounded IPC host. The
`manuscript.insert` / `active_buffer` capability is also supported: WIDE sends
only captured project/buffer identity, revisions and cursor byte offset,
previews one matching insertion proposal, rechecks its target, and applies it
through the ordinary undoable editor insertion path. Other capability-scoped
context and transactional proposals remain incomplete. The
`manuscript.replace` / `active_selection` capability is also supported when
paired with a separate `selection.read` grant. Its proposal must exactly
match the captured non-empty selection byte range; WIDE previews it, rechecks
the document and selection, and applies the change as one undoable editor
edit. Cross-buffer continuous selections are rejected. Per-command
configurable shortcuts are available through Plugin Manager → Shortcuts and
are dispatched after existing WIDE bindings, with conflict checks against
static and contextual commands. A production PTY journey exercises menu launch,
then the configured Alt+G dispatch through real terminal input and verifies
that WIDE is restored after each external process. Enabled, context-compatible
plugin commands also appear individually in Search All Commands. The menu,
palette and shortcut routes share the permission and parameter workflow. A
focused production PTY launches an individual command directly from the
Plugins menu. Broader scoped project/entity reads and validated transactional
the active Scene, selected outline parent and sparse directional relationships
are available only under their separately reviewed grants. Project mutations
are accepted as typed proposals and applied by WIDE's application services;
generic multi-capability proposal transactions remain incomplete.

Plugin commands may declare one of WIDE's existing flat menus with the
optional `menu` manifest field. The command then appears in that menu when its
declared workspace context is active and remains in Plugins and Search All
Commands; the palette row shows the declared menu location and effective
shortcut. Commands without `menu` continue to appear in the central Plugins
menu. `menu = "characters"` places a character-context command in the
contextual Characters menu; `menu = "outline"` places an outline command in
Outline. No submenu is created.

## Process boundary

Plugins are separate processes. They receive one UTF-8 JSON request on stdin
and return one UTF-8 JSON response on stdout. Diagnostics belong on stderr.
The host applies request/response size limits, a deadline, cancellation and
process cleanup. API version 1 is explicit in both messages. A manifest's
`api_version` is its primary protocol version; optional
`compatible_api_versions` lists additional versions the executable supports.
WIDE runs the host's current supported version when either declaration
matches, and rejects a plugin with no supported version before invocation.
Existing manifests with only `api_version = 1` remain valid. A compatible
version must mean the plugin truly implements that version's request,
response, permission and proposal contract. Plugins must not open, inspect or
modify WIDE project databases.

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

WIDE discovers plugins from two locations:

- Per user: `$XDG_DATA_HOME/writers-ide/plugins/` (or
  `$HOME/.local/share/writers-ide/plugins/` when `XDG_DATA_HOME` is unset).
- Per project: `<project>/.writers-ide/plugins/`.

To install, copy the complete plugin directory, including its manifest and
entry point, beneath one of those roots, then open Tools → Plugin Manager and
rescan. Discovery does not enable or execute new code. Review the manifest,
grant only the declared capabilities the author intends to permit, and enable
the plugin explicitly. To remove a plugin from WIDE, select it in Plugin Manager and press `U`.
This revokes grants and trust and removes its commands while preserving the
source directory, saved configuration and plugin data. Press Enter on the
removed plugin to begin a fresh permission review and install it again. Moving
a directory out of a discovered root also makes it unavailable; WIDE does not
delete plugin code or plugin data. Per-user settings are stored under
`$XDG_CONFIG_HOME/writers-ide/plugins.toml` (default
`$HOME/.config/writers-ide/plugins.toml`); plugin-owned local data is under
`$XDG_DATA_HOME/writers-ide/plugin-data/<plugin-id>/`. A trusted unsandboxed
plugin has the user's normal OS authority, so its declared WIDE grants are not
an OS sandbox.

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
menu = "insert"
requires = ["selection.read"]

[[permissions]]
capability = "selection.read"
scope = "selection"
reason = "Count the selected passage"
```

Supported `menu` values are `file`, `edit`, `insert`, `format`, `navigate`,
`view`, `review`, `publish`, `tools`, `help`, `outline`, `characters`,
`research`, `buffer`, `analysis`, `plugins`, and `table`. Values are
lowercase. Unknown locations reject the manifest. Menu placement does not
grant a capability or change context checks, permissions, shortcut handling,
parameter validation, proposal review, or Undo/Redo behavior.

The host owns plugin enablement, reviewed permissions, command shortcut
settings, configuration and per-plugin writable data. Project access is not implied by
installation. Requests contain stable identities and captured document
revisions only when their permission scope permits it. They never contain a
database path or database handle. WIDE sends the author's persisted,
schema-validated plugin configuration in `invocation.configuration`; plugin
authors must not use that general configuration channel for provider
credentials. B60 provider access uses the separate WIDE broker capability.

The terminal currently implements `selection.read` with the `selection`
scope. After explicit grant, WIDE sends only the selected manuscript text in
`context.values.selected_text`; it does not send project ID, buffer ID,
revision, cursor or surrounding manuscript content for this capability. Empty
or oversized selections are refused. This is a read-only capability and does
not itself authorize proposals or writes.

The terminal also supports `manuscript.replace` with `active_selection`, but
only when the command separately requests and is granted `selection.read`.
WIDE captures the selected byte range and the project, buffer and document
revision. A `replace_text` proposal must match that exact non-empty range;
the host rejects a different or stale range, and WIDE previews the replacement
before applying it through the ordinary undoable editor path. Replacement is
currently limited to one selection within one manuscript buffer; continuous
manuscript selections spanning buffers are rejected.

The terminal also implements `character.read` with the `current_project`
scope. After explicit grant, `context.values.characters` contains the
project's serialized Character records. Each record has stable IDs,
canonical/preferred names, aliases, dossier text, role/status and primary
plotline ID, plus that Character's applicable custom field definitions and
values. The data does not include manuscript buffers, scene prose or
relationships. The host rejects a cast payload above
192 KiB before invocation. This enables scoped
cast inspection such as duplicate-name detection; it does not grant any create,
update, association or manuscript capability.

The terminal also supports a separately granted `character.create` capability
with `current_project` scope. A `create_character` proposal carries the
captured project ID/revision, a name and a bounded allow-list of dossier
fields. WIDE validates the proposal, displays an author-facing Character
summary, and on confirmation creates the Character in one
application-service/storage transaction. The plugin receives no database path
or handle. The operation participates in Edit → Undo/Redo; undo checks the
Character record, narrative references and custom metadata against the
creation baseline and refuses if later author changes would be lost. Creation
defaults are recognised as part of that baseline. The focused production PTY
exercises the Python SDK plugin, review, create, save and reopen path.

API v1 also accepts up to 100 `create_character` proposals together when all
names are distinct and every proposal carries the same captured project ID
and revision. WIDE renders the complete cast for review, then applies the
records inside one storage transaction and records one guarded Undo/Redo
operation. A late storage conflict rolls back the whole batch; Undo checks
every Character, relationship/association reference and custom metadata
baseline before deleting any member. The Python SDK's
`create_character_batch` helper preserves the shared project revision. The
production PTY uses a synthetic two-Character cast, verifies the complete
preview, undoes and confirms neither imported Character remains, redoes and
confirms both return, then saves and reopens the project.

The separately granted `character.update/current_project` capability accepts one
`update_character` proposal containing a stable captured Character ID and a
bounded partial patch of allow-listed dossier fields. WIDE rejects updates to a
Character other than the one selected when the command was invoked, and rejects
stale project revisions. It shows current and proposed values before the author
confirms. Accepted changes pass through the canonical Character application
service; no plugin receives a database path or handle. Edit Undo/Redo restores
only fields in the patch and refuses when one of those fields has subsequently
changed, preserving unrelated dossier edits. The production PTY verifies the
selected Character preview, acceptance, Undo/Redo and save/reopen persistence.
A null `primary_plotline_id` explicitly clears that optional association.
The Python SDK exposes `update_character(...)` to construct this revision-bound
proposal shape. It does not perform the update or bypass WIDE's permission,
preview, validation or Undo/Redo path.
The separately granted `association.create/active_scene` capability accepts
`associate_character` or `associate_characters` proposals naming the captured
project revision, the active Scene and existing Character IDs. The batch form
accepts 1–100 unique IDs. WIDE presents the resolved Character and Scene names
for confirmation, rechecks the project revision and every identity, then uses
the existing scene-participation application service. Associations use the
`mentioned` participation role because API v1 does not silently choose POV or
a stronger role. Edit Undo/Redo compares the complete participant set before
restoring it; if later author changes would be lost, the inverse is refused.
The Python SDK's `associate_characters_with_scene` helper builds a bounded
batch. A plugin may request `character.read/current_project` separately when
it needs stable Character IDs for selection.

The separately granted `outline.create/selected_outline_parent` capability
accepts one or more `create_outline_item` proposals for Sections or Chapters,
up to 100 items per response. All items must share the captured project
revision and selected parent; each item's kind is validated independently
against the approved hierarchy. WIDE previews the ordered, typed items, then
rechecks project revision and parent identity before using the existing
structural transaction service. A mixed Section/Chapter sibling sequence is
one persistent structural Undo/Redo unit. This writes no plugin-visible
database surface. The Python SDK's `create_outline_batch(...)` helper remains
available for homogeneous groups; `create_outline_items(...)` constructs a
mixed revision-bound group and rejects unsupported fields. Other structural
mutations and Scene creation remain unsupported by this proposal capability.

The separately granted `outline.move/selected_outline_item` capability accepts
one `move_outline_selection` proposal for the exact selected Section, Chapter
or Scene and a direction of `earlier` or `later`. WIDE captures the stable item
identity and project revision, previews the operation, then rechecks both
selection and revision before calling the existing cross-parent Outline
movement service. The move is recorded by that service's guarded Undo/Redo
history, and WIDE reveals the destination branch and restores selection. The
Python SDK's `move_outline_item(...)` helper builds this revision-bound
proposal. It does not expose storage or permit a plugin to name an arbitrary
target item.

The separately granted `outline.duplicate/selected_outline_item` capability
accepts one `duplicate_outline_selection` proposal for the exact selected
Section or Chapter. Scenes are rejected by this proposal type. WIDE binds the
proposal to the captured project revision and selected stable identity,
previews it, then calls the existing recursive Outline duplication service.
The copied subtree receives fresh identities while preserving its managed
content, metadata and descendant structure. WIDE saves dirty editor buffers
before snapshotting the proposal revision because the established duplication
service copies persisted project documents. The operation is represented in
the existing grouped structural creation history, so normal guarded Undo/Redo
applies to the complete copy. Plugins receive neither SQLite access nor a
filesystem path. The Python SDK's `duplicate_outline_subtree(...)` helper
constructs this proposal and rejects non-structural targets.

The separately granted `outline.convert/selected_outline_item` capability
accepts one `convert_outline_selection` proposal for the captured Section or
Chapter and a different target kind (Section or Chapter). Scenes, unsupported
kinds, same-kind conversions, stale revisions and changed selections are
rejected. WIDE previews the target, then calls the existing
`WriterApp::convert_structural_node` service, which validates and converts the
complete subtree transactionally with the established structural Undo/Redo
history. The selected stable identity is retained under its new kind. The
Python SDK's `convert_outline_subtree(...)` helper constructs this
revision-bound proposal; plugins cannot access SQLite or project files.
The runnable `plugins/examples/outline-subtree-conversion/` example declares
both conversion directions in its manifest and delegates to that SDK helper.

The separately granted `character.relationship.write/current_project`
capability accepts one or up to 100 `set_character_relationship` proposals
with stable source and target Character IDs. A batch must use one captured
project revision and unique directed pairs; reciprocal edges are distinct and
are never inferred. WIDE resolves and previews every source, target and
relationship field before consent, then applies the complete group in one
storage transaction through the application service. A late invalid identity
or conflict rolls back the group. Undo/Redo checks every edge before changing
any edge, and refuses the entire inverse if an author has subsequently changed
one of them. The Python SDK's `set_character_relationship_batch` helper builds
the shared-revision proposal list.

`character.relationship.read/current_project` is a separate opt-in capability
for sparse directed relationship records. It returns only relationships that
are stored for the current project, including source/target character IDs and
the author's relationship fields; no dense matrix is allocated and it does not
implicitly grant character dossier or manuscript access. WIDE limits the
serialized relationship payload to 192 KiB and refuses an oversized request.

`scene.read/active_scene` is separately granted and returns the currently
focused Scene's core planning record, structural placement, word count,
character/plotline/event associations, and that Scene's custom field
definitions and values. It does not include manuscript prose or a buffer ID.
WIDE refuses invocation without an active Scene and caps the serialized
payload at 192 KiB.

`metadata.read/active_entity` is a separate, narrowly scoped read of the
currently selected Book, Section, Chapter, Scene or Character. It adds
`context.values.metadata_owner_kind`, `metadata_owner_id`, and
`custom_metadata`, a list of `[definition, value]` pairs using the existing
`CustomFieldDefinition` and `FieldValue` JSON representations. This does not
include prose or metadata for other project items. The serialized payload is
limited to 192 KiB.

`metadata.write/active_entity` accepts one `set_custom_metadata` proposal with
the captured owner kind/ID, a WIDE field-definition ID, and either a typed
`FieldValue` or `null` to clear an optional field. WIDE matches the target to
the invocation's selected entity, checks project revision and stable IDs,
validates the value against the existing field definition and owner
applicability, and presents an author-facing before/after preview. Confirmation
uses the canonical custom-field service. Undo/Redo is guarded against changes
to that field and never rewrites unrelated metadata. Required fields cannot be
cleared. The Python SDK's `set_custom_metadata(...)` helper builds this typed
proposal and rejects unsupported owner kinds and non-JSON values; the host
remains authoritative for field-type and applicability checks. A command that
needs to discover typed definitions should request
`metadata.read` separately; write permission does not imply read permission.

`outline.read/current_project` is a separate permission for the active
project's structural outline. `context.values.outline` has schema version 1
and a flat `items` array. Each item has a stable WIDE identity, type, parent
identity and sibling position; structural items include title, synopsis and
planned words, while Scene items include planning fields and actual/planned
word counts. Items are not a rendered row sequence: plugins reconstruct the
hierarchy from parent references and order siblings by position. The payload
excludes manuscript prose, buffer identities, custom metadata and archived
items, and is capped at 192 KiB. The invocation also captures project ID and
revision. This capability is read-only and does not authorize proposals.

`plotline.read/current_project` is a separate, opt-in read of the project's
plotline catalogue for integrations that need to resolve stable plotline IDs
(for example, a Character dossier tool presenting an existing primary
plotline). `context.values.plotlines` contains `{schema_version: 1,
plotlines: [...]}`; each item contains only the stable plotline `id`, display
`name` and current `scene_count`. It does not include manuscript prose,
character dossiers, plot descriptions or editor/buffer identity. The
serialized payload is capped at 192 KiB. Plugins must request this grant
separately from `character.read`, and a plotline read does not authorize any
write. The Python helper `project_plotlines(request)` validates and returns
these rows; it does not grant or widen access.

The zero-dependency Python SDK also provides `project_characters(request)`,
`project_relationships(request)`, `active_scene(request)`,
`project_outline(request)` and `selected_custom_metadata(request)` for the
individually granted context projections described above. Each validates the
outer shape and stable identities it relies on. The outline helper additionally
checks structural kind, title, optional synopsis, optional planned-word target,
position and Scene actual-word count types before exposing records to plugin
code; malformed planning data fails with
`ProtocolError` when that context was not supplied or has an unsupported
shape. These helpers never request or widen a grant. The Character dossier
example uses the Character reader to prevent proposing an already-existing
canonical name, and the plotline reader to resolve a display name to a WIDE
identity before returning its proposal.

```toml
[[commands]]
id = "choose-primary-plotline"
label = "Choose Primary Plotline"
contexts = ["characters"]
requires = ["character.read", "plotline.read"]

[[permissions]]
capability = "plotline.read"
scope = "current_project"
reason = "Resolve existing WIDE plotline IDs for Character dossiers"
```

Set `terminal_access = true` only for a command that must use the controlling
terminal (for example, a Python curses application). WIDE temporarily restores
the terminal and gives that plugin process group foreground ownership, then
restores WIDE's terminal and prior process group. Interactive terminal access
requires explicit unsandboxed trust because the current Linux sandbox runs in a
separate session. Protocol-only commands do not receive terminal access.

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
application services. Character creation follows the same captured-project,
preview and service boundary. The database is never an IPC surface. A batch
must be atomic and have one Undo/Redo unit; if a service cannot guarantee
that, the host must reject the batch rather than partially apply it.

### API v1 compatibility policy

`api_version = 1` identifies the v1 wire contract, not the WIDE application
release. Within v1, WIDE may add optional request/context fields and new
capabilities or proposal types. A plugin must ignore fields it does not use;
the v1 Python SDK intentionally preserves unknown request fields for this
reason. Existing required field meanings, established capability scopes and
the validation semantics of existing proposal types remain stable for v1.
Changes that remove or rename required fields, reinterpret an existing field,
broaden an existing grant, or change a proposal's meaning require a new API
version. New APIs must not silently grant access to older plugins.

The manifest's primary `api_version` identifies the plugin's preferred
contract. `compatible_api_versions` is an explicit promise that the plugin
also implements each listed contract; it is not a request for WIDE to guess,
translate or downgrade a request. WIDE selects its host contract only from a
declared supported version and rejects invocation before launching an
incompatible executable. The response version must match the negotiated
request version. A version declaration is therefore a compatibility claim by
the plugin author and must be covered by that plugin's own contract tests.

One process handles one invocation. The first UTF-8 JSON line on stdout is the
only protocol response; logs go to stderr. A malformed response, timeout,
non-zero exit or unsupported version is an invocation failure. It must not
change project state, grant additional access, or prevent WIDE from restoring
its terminal and returning input to the authoring workspace.

### Python client

The first-party standard-library helper is deliberately small and does not
install plugin code or dependencies. An entry point imports `serve`, defines a
handler receiving the decoded request mapping, and returns a mapping with an
optional `message`, `status`, and `proposals` list. `serve` reads one request,
validates API version 1 and the top-level parameter/context objects, and writes
one compact JSON response line. Exceptions and tracebacks go to stderr; the
helper never prints diagnostics to protocol stdout. The contract tests run
with `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s
plugins/sdk/python/tests -v`. The production PTY plugin journey also vendors
this exact helper into a synthetic temporary plugin and exercises read,
proposal, save, and quit paths through it.

The SDK also supplies proposal constructors for revision-bound text
insertion/replacement, Character creation and selected-parent Section/Chapter
creation. They validate basic value shapes and preserve captured IDs and
revisions. They do not grant capabilities or replace WIDE's authoritative
validation; WIDE rechecks identity, revisions, hierarchy, permissions and
transaction semantics before it presents or applies a proposal. Plugins may
construct documented proposals directly when their language or model does not
use this Python helper.

## Configuration, commands and failures

Command labels, parameters and configuration schemas are declared in the
manifest. WIDE owns author-facing parameter/configuration dialogues, menu and
command-palette presentation, configurable shortcuts, focus restoration and
terminal mode restoration. Shortcut overrides are persisted per plugin and
command; Backspace removes an override and restores the manifest default.
Plugin output is data, never terminal control sequences. A failed, timed-out
or cancelled invocation must leave project
state unchanged, restore the terminal, return to the originating pane and
report a concise diagnostic. Standard output is reserved for the protocol.

## B60 optional AI integration

Optional AI commands and providers use this same process/IPC and capability
model. API v1 now recognizes a separate `ai.generate/local_provider` grant and
the typed `ai_generate` proposal. WIDE validates the model identifier,
instruction and source bounds, then shows the source and destination in a
confirmation panel. On confirmation, WIDE uses the existing `story-ollama`
client against the fixed localhost endpoint `127.0.0.1:11434`; the plugin
cannot select an endpoint, receive a credential, or obtain network access.
Generated text is bounded for display, treated as untrusted, and shown as a
read-only result. It cannot directly change project data. This is the initial
common broker path for optional local AI through B67, not completion of every
B60 workflow. The author can set a persisted WIDE-level default model through
Tools → Plugin Manager → `A local AI model`; that preference overrides a
plugin's model suggestion. Leaving the value empty clears the preference and
returns to the request's suggested model. WIDE stores only the provider's
opaque model label, not an endpoint or credential. A generic network grant
does not authorize provider access. The existing provisional-claim review
integration and end-to-end interactive accepted-generation/provider-failure
tests remain outstanding. A production PTY verifies the visible source preview,
second confirmation, Escape cancellation before provider contact, and exact
unchanged persisted source. No competing AI-specific project mutation protocol
is permitted.

The confirmed provider call runs off the terminal event loop, so manuscript
editing remains available while Ollama responds. Escape dismisses the pending
result; it does not interrupt an HTTP request already in progress. WIDE keeps
that worker tracked until it finishes and permits only one outstanding local
AI request, including after dismissal. Provider output is discarded after
dismissal and never applied to a project or buffer.

The API v1 permission declaration is:

```toml
[[permissions]]
capability = "ai.generate"
scope = "local_provider"
reason = "Prepare an optional local-model suggestion for author review"
```

The sole AI proposal in a response has this shape:

```json
{
  "type": "ai_generate",
  "model": "author-selected-local-model",
  "instruction": "Summarise the source for the author",
  "source_text": "..."
}
```

WIDE rejects mixed or repeated AI proposals, empty/oversized instructions,
oversized source and invalid model labels. The model receives the source only
after the author confirms the preview. Generated output is displayed as
untrusted text and never applied to project data automatically.

The Python SDK helper mirrors these bounds:

```python
from wide_plugin_api import ai_generate, response

return response(proposals=[ai_generate(
    model="author-selected-local-model",
    instruction="Summarise the source for the author",
    source_text=source_text,
)])
```

`plugins/examples/local-ai-selection-summary/` is a runnable API v1 example.
It requires both `selection.read` and `ai.generate`, takes the selected passage
from the scoped invocation, and emits one `ai_generate` proposal through the
Python SDK. It contains no provider client, endpoint, credential or project
mutation code. `story-plugin-host` executes the example contract in a test and
checks the exact source and proposal shape; this does not verify a live model
or replace human acceptance of the consent and result workflow.

## Current implementation boundary

The `story-plugin-host` crate implements manifest discovery and validation, a
lifecycle manager API for review/enable/disable/configuration, persisted host
settings, bounded process execution, permission checks, parameter and
configuration validation, and typed project/buffer-revision-bound proposal
validation. The terminal provides Plugin Manager, permission review,
individual context-filtered Plugins menu rows and Search All Commands entries,
typed parameter and configuration editing, and external process execution
with terminal restoration. Production PTY journeys cover a trusted Python
terminal command with direct terminal access, individual menu launch,
configured shortcut dispatch, individual command-palette launch, scoped reads,
manuscript proposals, and Character creation followed by save and reopen.
Character creation and active-Scene Character association are previewed,
project-revision checked, service mediated and guarded by conflict-checked
Undo/Redo. A single Section or Chapter proposal can be scoped to the selected
Book, Section or Chapter. WIDE validates the hierarchy, previews the item,
rechecks project revision and parent identity, then creates it through the
existing structural batch service. Mixed Section/Chapter proposal batches and
selected Section/Chapter/Scene movement are supported, with structural Undo/Redo.
Scene creation and broader heterogeneous outline transactions are not yet
supported. Remaining B67 lifecycle/security cases and B60 provider
brokering are mandatory work. Commands which ask for unsupported project data
or return unsupported proposal types are rejected.
