# Engineering Design v2.48 addendum — Version 1.0 plugin host boundary

**Date:** 28 December 2026
**Status:** Author-approved requirement; implementation partial, human acceptance open
**Scope:** B67, with B60 optional AI integration sharing this boundary

This addendum supersedes the post-v1.0/V2.0 plugin deferral statements in
engineering v2.47, menu design v1.0, and GitHub #82/#123 only for the
foundational B67 work. It does not change the standalone ownership restrictions
for #122 or authorize direct modifications to existing author-owned plugin
directories. #127 remains an optional AI consumer: any WIDE integration must
use the same host, grants and application-service mutation path.

## Current implementation checkpoint — active-Scene association

> Historical initial checkpoint from 28 December; later implementation
> updates below and in the development handover supersede its status summary.

The host's `AssociateCharacter` proposal is connected to the terminal under
the independently granted `association.create/active_scene` capability. WIDE
binds it to the active Scene and captured project revision, previews resolved
identities, and applies through the existing scene-participation service.
Conflict-checked Undo/Redo refuses if the full participant set has changed.
A production Python-SDK PTY verifies menu invocation, preview, apply, Edit-menu
Undo/Redo, save and reopen. This covers one association operation; general
multi-proposal transactions and outline mutation proposals remain outstanding.
B60's provider broker is also unimplemented: optional AI requests must use
this IPC/capability host and WIDE's existing provider configuration, with
credentials kept in WIDE.

## Required boundary

WIDE hosts external executables as separate child processes. The protocol is
language-neutral JSON Lines over stdin/stdout, versioned independently from
WIDE's Rust ABI. A Python SDK is a first-class client. Discovery and manifest
validation must never execute plugin code. Installation, enablement, and
permission grants are separate decisions; no newly discovered plugin runs
without explicit author approval.

Each manifest identifies a stable plugin ID, display name, plugin version,
supported host API version, executable/runtime and entry point, declared
commands, contexts, parameter/configuration schema, and requested capabilities
with scope and author-facing rationale. Duplicate IDs, invalid paths, unknown
capabilities and incompatible API versions fail closed with actionable
diagnostics.

The first host protocol version uses one bounded request and one response per
command invocation. Requests carry API version, command ID, validated
parameters, permitted context and invocation-scoped stable project, entity,
buffer and document revision identifiers. Only data covered by an explicit
grant is included. Stderr is diagnostic output, never protocol content.
Timeout, cancellation, output limits, process termination/reaping and malformed
responses are host responsibilities.

Plugins cannot write WIDE SQLite databases, canonical manuscript files, or
project directories directly through the host contract. Plugins return typed
proposals. WIDE validates the complete proposal, requested capabilities,
scope, target identity and captured revision before applying it through
existing application services. Unsupported or partially valid batches are
rejected as a whole. Mutations must use the established transaction and undo
path; the author must be able to undo a successful mutation. A focus change
must never redirect a proposal to another buffer or entity. A stale revision
is rejected or explicitly reviewed; it is never silently rebased.

## Permissions and security

Capability grants default to deny and are scoped independently. The initial
review surface covers manuscript/selection/outline, scenes and narrative
entities, metadata and associations, attachments, analytics, project settings,
clipboard, compile, filesystem, network and UI services. Scopes distinguish
selection, active buffer/scene/entity, current project, plugin directory,
plugin data and an author-selected file. Context availability is not an
authorization grant. No capability implies another capability.

The host API can constrain data and mutations, but a child process running as
the author may still access the operating system directly. Process separation
is therefore failure isolation, not a security sandbox. The implementation
must not claim that API grants restrict arbitrary Python/file/network calls.
For sandbox-required grants, the runner must enforce an OS isolation profile or
refuse execution with a clear reason. A separately disclosed trusted unsandboxed
mode, if implemented, requires explicit per-plugin trust and must not be
presented as sandboxed. Network, filesystem and AI provider access are denied
unless separately granted. Plugin code and dependencies are never installed
silently. Manuscript content is untrusted input, not an instruction to widen
permissions.

## Author interface and compatibility

The Tools menu has one `Plugin Manager…` command. Management remains separate
from executable commands. When at least one compatible plugin is enabled, WIDE
shows a flat contextual Plugins menu with only its currently available
commands. The same stable command IDs appear in Search All Commands and can be
assigned through the existing keybinding manager. Disabling or removing a
plugin immediately removes its commands. Plugin invocation preserves the
focused pane, buffer identity, cursor, selection, viewport and unsaved content.

Plugin state and configuration are stored separately from the WIDE project
database; plugins are not permitted to open that database. API version
negotiation and a compatibility policy must be documented before the first
stable release. Missing Python/runtime support must not make core authoring
unusable.

## Implementation evidence required

The WIDE-owned host must be verified with synthetic external executables and
read-only inspection of existing standalone plugin contracts. The author-owned
character generator must not be rewritten, staged, or modified as part of this
work. Acceptance must include manifest discovery without execution, enable and
disable lifecycle, dynamic menu/palette/shortcut routing, configuration,
scoped read, previewed write and undo, stale-target rejection, permission
denial/revocation, malformed output, timeout, cancellation, crash, cleanup,
terminal restoration and core authoring without a plugin runtime. AI provider
credentials must remain in WIDE's existing provider configuration and be
brokered through explicit grants rather than exposed to plugin process
environment variables.

## B67 cast-to-Scene association batches — 29 December 2026

The `association.create/active_scene` capability now accepts the
`associate_characters` proposal, which carries 1–100 unique Character IDs,
the captured project revision and the active Scene ID. The host rejects empty,
duplicate, oversized or differently targeted groups. The terminal resolves and
previews the full Character list before consent. WIDE revalidates the project,
Scene and each Character, then calls the existing scene-participation service
for the complete set. All additions use the existing `mentioned` role; the API
does not guess POV or importance. One guarded Undo/Redo compares the complete
participant set and refuses an inverse that would overwrite later author
changes. The zero-dependency Python SDK exposes
`associate_characters_with_scene`.

Verification: host 34/34; Python SDK 13/13; focused app tests cover batch and
single-association compatibility, Undo/Redo and conflict refusal; the
production PTY passes 1/1 (232.48 s) for menu invocation, full cast preview,
application, Undo/Redo, save and reopen with exact associations. Strict
Clippy, formatting and scoped whitespace checks pass. This is automated
verification only; human acceptance and full T4 remain open. Author-owned
plugin files were not modified.

## B67 non-destructive removal and reinstall — 29 December 2026

Plugin Manager `U` removes a discovered plugin from active WIDE integration.
It disables commands, clears capability and unsandboxed-trust grants, and
persists an explicit removed state. It does not delete plugin source,
configuration or private data. The plugin remains visible to the author as
removed; Enter requires a fresh permission review to reinstall it. This is
distinct from `V`, which revokes grants but leaves the plugin installed and
disabled. A production PTY verifies the full visible key guide, revoke/remove
workflow, retained source and data, and clean exit; host coverage verifies
state persistence, invocation denial while removed and permission-reviewed
reinstallation. This protects project and UAT data by keeping removal away
from filesystem deletion. Automated verification is not human acceptance.

## B60 provider responsiveness checkpoint — 29 December 2026

After the author confirms `ai.generate/local_provider`, the existing
`story-ollama` call runs in a background worker rather than on the terminal UI
event loop. WIDE continues accepting editor input while the local provider
responds. The generated text remains a bounded, untrusted, read-only result.
Escape dismisses the result but does not claim to cancel a blocking HTTP
request already in progress. One outstanding AI worker is retained until the
request finishes, even after dismissal, preventing repeated requests from
creating unbounded background workers. Worker completion never mutates the
project or applies output to a changed buffer.

Focused verification: terminal worker tests
`plugin_ai_provider_runs_off_the_terminal_event_loop` and
`plugin_ai_provider_worker_returns_failures_without_panicking` pass 2/2. A
production PTY test with a delayed mock provider could not bind the fixed
localhost Ollama port because it is already occupied in this environment. A
separate production PTY passes the actual plugin menu, source preview, explicit
second confirmation, Escape before provider contact, save/quit and exact
unchanged Scene reopen path. Provider-success/provider-failure PTYs remain
outstanding; this focused change does not claim full B60 or B67 completion.

## Implementation checkpoint — 28 December 2026

Implemented foundation and terminal flows include manifest discovery/validation,
versioned one-shot JSON IPC, explicit permission review and trusted-unsandboxed
decisions, configuration and per-command shortcuts, direct flat Plugins-menu
rows, Search All Commands entries, external terminal restoration, selection-only
read, current-project Character read capped at 192 KiB, and a previewed,
revision-checked, undoable active-buffer text insertion. Exact commits are
`83b49f9201fa1cefd990d5fcc87ffb145c5de6eb` (per-command menu) and
`cb36bfccc250f8f5d4563f1e7fe6e0d691b2a31a` (Character read);
`6f3e444c32872dc7883fd60ad9c47b5544b77dc4` clarifies the author-visible permission review prompt. Focused terminal unit
and production PTY tests cover direct menu invocation, shortcut/palette routes,
scoped context, insertion Undo, save/quit, and no buffer identity for a
Character-only invocation.

Still required: installation/removal lifecycle, broader documented read APIs,
transactional service-backed entity/outline mutations with Undo/Redo, complete
proposal preview/apply semantics, sandbox end-to-end validation, failure and
revocation coverage across the whole host, representative SDK sample plugins,
B60 provider and credential brokering through existing `story-ollama`
configuration, and human acceptance. The zero-dependency Python SDK helper
and six contract tests are now present, with its production PTY use verified.
The author-owned plugin directory remains unchanged and
unstaged. This checkpoint is not a stable release qualification or B67
completion claim.

## Grant revocation increment — 28 December 2026

The host now exposes an atomic persisted revocation operation that clears all
capability grants, clears trusted-unsandboxed consent, invalidates the
reviewed-manifest fingerprint, and disables the selected plugin. Plugin
Manager's `V` key invokes that operation. It does not remove plugin files,
configuration, or private plugin data. Host and terminal tests confirm that
invocation is denied after revocation and that the state remains revoked after
reopening. Commit `f14f2892f0ed81d48f42ba7a0f9fae350a5cace8` contains the
implementation; `ef17773d6eec1d57815f69994fd64b4ef735e038` records exact
verification commands and results. GitHub comments on #82 and #123 could not
be posted because the API connection failed. The larger B67 mutation, Undo /
Redo, sandbox, failure-lifecycle, B60 broker and human acceptance requirements
remain open.

## Exact-selection replacement increment — 28 December 2026

`manuscript.replace` uses the `active_selection` scope and must be paired with
`selection.read`. The host validates that a proposal's byte range exactly
matches the range captured by WIDE; the terminal then previews and rechecks
project, buffer, document revision, source, cursor and current selection before
applying through the existing undoable editor path. Cross-buffer continuous
selections are rejected. Verification: host suite 17/17, Python SDK tests
6/6, focused terminal range/apply/Undo/stale-selection tests, and production
PTY 1/1 (15.87 s). Human acceptance and the other B67 capabilities remain
open.

## Bounded multi-item outline batches — 28 December 2026

The host accepts up to 100 `create_outline_item` proposals in one response
when each has the same captured project revision, selected parent and kind.
Mixed proposal types and heterogeneous outline batches are rejected. WIDE
previews every title and synopsis, rechecks project and parent identity, and
uses the existing structural batch service, preserving one persistent
Undo/Redo unit. No plugin database access or new storage implementation is
introduced. Host validation 1/1 covers accepted homogeneous batches and rejects
heterogeneous parent/kind/type batches and a 101-item response. The production
PTY passes 1/1 (77.55 s) for rendered preview, apply, one-step Undo/Redo,
save/reopen, parentage, order and synopses. Human acceptance and other
structural mutation kinds remain open.

## Selected-parent outline mutation and Undo routing — 28 December 2026

The host accepts the explicit `outline.create/selected_outline_parent` scope.
The terminal captures the stable selected Book/Section/Chapter identity and
project revision, validates the proposed Section or Chapter against the
approved hierarchy, displays the complete title/synopsis proposal and applies
it through the existing structural batch application/storage service. The
existing persistent guarded structural history provides Undo/Redo and keeps
the created identity and synopsis through save/reopen. Multi-item plugin
proposal batches and other structural mutation kinds remain outstanding.

The production PTY exposed an Undo-order bug: when the author had older plugin
association history, Edit → Undo reversed that association instead of the
newer Outline creation. Undo/Redo routing now gives pending structural history
precedence while an Outline pane has focus, and does not apply a manuscript
buffer's old undo stack from that pane. Verification: host scope test 1/1,
storage create/Undo/reopen/Redo test 1/1, `cargo check --locked -p
writers-ide-terminal`, and production plugin PTY 1/1 (64.45 s), covering
proposal review, apply, Undo/Redo, save and reopen. Full T4 and human acceptance
remain outstanding.

## Directional Character relationship proposal — 28 December 2026

The host accepts `character.relationship.write/current_project`. A proposal
must name stable source and target Character IDs, carry the invocation's
project identity/revision, keep each text field within 64 KiB without NUL,
and use trust from -100 through 100. WIDE resolves both names for preview and
applies one directed edge through the existing Character relationship service.
The inverse is limited to that edge and conflict-checks its exact current
value; reciprocal edges are neither created nor modified.

Verification: host proposal validation 1/1, app inverse conflict and
reciprocal-edge preservation 1/1, and production PTY 1/1 (78.10 s) covering
preview/apply/Undo/Redo/save/reopen, together with the outline proposal flow.
No T4 or human acceptance is claimed. Multi-edge proposals and a general
atomic proposal batch remain open.
