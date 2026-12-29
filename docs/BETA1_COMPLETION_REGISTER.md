# Beta 1 completion register

## B29 increment — optional local LanguageTool provider

The grammar configuration now selects embedded Harper (default) or an
author-managed LanguageTool HTTP server restricted to explicit loopback HTTP
endpoints. The existing grammar finding model receives UTF-8 ranges translated
from LanguageTool's UTF-16 offsets; spelling matches remain with Spell Check.
No server or Java runtime is bundled. Focused evidence: story-analysis
proofreading tests 16 passed / 0 failed / 1 ignored, terminal Grammar Settings
save/reopen test 1/1, formatting and strict affected-crate Clippy passed. A
live server request was not executed because sandbox socket binding is denied.
Human acceptance remains pending. Rich semantic-markup source mapping,
installed-language discovery and asynchronous continuous-view requests remain
outstanding; B29 is still partial.

## Version 1.0 B30 increment — continuous-view Grammar Check

Grammar Check from an open continuous Chapter/Section now analyzes each
ordered source, including direct container prose. Findings carry stable Scene
or Content Unit identity; corrections validate source hash, passage and UTF-8
range before saving and update the corresponding shared buffer/undo history.
The status line keeps the container-prose breadcrumb visible. Focused app and
terminal unit tests, a production PTY correction-and-reopen journey, existing
single-Scene Grammar PTY, formatting, Python syntax and targeted Clippy are the
verification scope. Human acceptance is pending and B30 remains partial.

The single row-per-requirement B01–B67 status matrix is maintained in
[`V1_COMPLETION_MATRIX.md`](V1_COMPLETION_MATRIX.md). This register retains
the detailed implementation and verification evidence.

## B25 explicit continuity Analysis — 29 December 2026

The existing deterministic `WriterApp` event-precedence and location-rule
inspection services and character-interval analysis are now surfaced in a flat
Analysis → Continuity report. The report distinguishes PASS, FAIL, POSSIBLE
and UNKNOWN, states that unknown data is not a pass, and suppresses timing
checks when project chronology is disabled. Stable event IDs open the exact
Story Bible event; stable scene IDs open contributing manuscript scenes. No
inferred or AI-generated findings were added.

Focused verification: terminal unit test
`analytics_continuity_exposes_explicit_results_and_stable_navigation_targets`
passes 1/1; production terminal journey
`production_pty_analysis_exposes_and_drills_into_continuity_failures` passes
1/1 (7.61 s), asserting the rendered explicit event-order failure and opening
the exact event. The first PTY attempt exposed that its mode was absent from
the harness's Analysis dispatcher; that harness routing was corrected, and
the product workflow then passed. Formatting, Python syntax, and scoped diff
checks pass. No T4 or human acceptance is claimed. B25 remains partial: this
increment does not complete all retained continuity rules or the parallel
Timeline workspace requirements under B24.

## B30 continuous-view proofreading scope — 29 December 2026

When Spell Check or Unicode inspection is invoked with Current Document scope
from a continuous Chapter/Section manuscript view, it now collects all
ordered, stable source documents in that view, including direct container
prose and descendant Scenes. The inspection uses live shared buffer contents
when loaded, so unsaved edits are included. The UI labels the scope “Current
continuous view”; review navigation retains each document's identity and
restores the composite editor when Escape closes the activity.

Focused verification: AppState test
`current_proofreading_scope_covers_every_source_in_the_continuous_view` passes
1/1 and verifies a dirty Chapter buffer plus its Scene source are returned in
order. Production PTY
`spell_check_current_scope_covers_all_documents_in_a_continuous_view` passes
1/1 (6.24 s), navigating from Chapter prose to a descendant Scene and back to
the composite editor. Strict terminal Clippy, formatting, Python syntax and
scoped diff checks pass. Two earlier PTY attempts exposed harness sequencing
and a substring false-positive on the synthetic project name; the final test
waits for the visible activity-close status and checks the pane title. No T4
or human acceptance is claimed. B30 remains partial: cross-document edit
selection, recovery, other proofreaders and sustained authoring combinations
remain open.

## B23 saved report management — 29 December 2026

Saved Analysis report definitions can now be edited, renamed and deleted from
the Saved Reports dialog. Delete requires a second Enter and Escape cancels.
Rename writes the replacement atomically before removing the old definition;
the app service rejects destination collisions and symlink/non-file targets.
The Report Builder retains each selected filter when an existing definition
is loaded for editing. The current application-level test verifies the two
filters survive that transition; an end-to-end PTY retest of editing a saved
multi-filter definition remains outstanding.

Verification: story-app saved-report rename/delete tests pass 2/2, including
collision and symlink refusal. Production PTY
`report_builder_saves_runs_and_reopens_a_definition_in_a_real_pty` passes
1/1, exercising create/run, edit/rename, deletion cancellation, confirmed
deletion and project reopen through the actual Analysis menu. Strict Clippy
for `story-app` and terminal and formatting pass. No full T4 or human
acceptance is claimed. B23 still needs independent calculation-reference
comparison and human workflow acceptance.

## Current packaging-gate status — 29 December 2026

The initial package attempt for `7326eca1` stopped at the critical gate after
10 passing workflows. The character authoring workflow had waited for cast
names but checked persisted dossier text before its profile projection was
visible. After changing only that readiness wait to include the exact values
already asserted, the targeted production PTY passed 1/1 (57.08 s). This
classifies the first failure as test synchronization, not as proven data loss.
The complete critical gate remains unpassed before publishing a package.

The next run at pushed source `148d421b` again stopped before publication, this
time after 10 workflows at
`character_reference_follows_scene_and_shows_directional_relationships_through_pty`:
the PTY reported that Down had not advanced from `Reference (F13)` to
`Open Scene in Focused Pane…`. The exact test then passed four isolated
serial attempts (the immediate rerun plus three stability checks; each
14–15 seconds). This is currently classified as a load-sensitive terminal
test synchronization failure, not a reproduced application defect. Do not
claim that the 39-workflow gate passed; no package was published and retention
did not run. Re-run the gate only at a later coherent packaging checkpoint.

## B27 Harper grammar provider checkpoint — 29 December 2026

Harper `harper-core 3.2.0` was already the sole embedded English grammar
engine; the prior WIDE checker only offered deterministic spacing and
repeated-word checks, so there was no equivalent grammar engine to replace.
The new `GrammarProvider` / `HarperGrammarProvider` contract keeps provider
identity and capabilities separate from the existing revision-bound finding
and review workflow. WIDE's existing Harper findings, highlight/navigation,
explicit correction and Undo/Redo path remain in use. Harper's spelling
category is off by default to avoid duplicating the distinct Aspell/Hunspell
Spell Check workflow; the author can opt it back on.

Project grammar settings now also persist per-Harper-rule overrides, exposed
through the existing Grammar Settings view/command (`grammar-settings rule
RULE_ID on|off`). `story-analysis::grammar_check_with_weirpacks` accepts bytes
after caller-side path checks, then validates the archive/manifest, compiles
rules, runs their embedded tests, rejects rule-name collisions, and maps
findings into the same WIDE result format. This is an API foundation, not a
managed end-user Weirpack/profile workflow.

Verification: focused story-analysis provider, individual-rule, synthetic
British fiction/non-fiction, and Weirpack tests pass; terminal project grammar
settings persistence test passes; production PTY
`grammar_review_can_correct_and_reopen_a_scene_through_the_production_pty`
passes. The ignored synthetic benchmark is available under
`docs/B27_HARPER_EVALUATION.md`; only preliminary 500/5,000-word fiction
measurements completed, and the 80,000-word case did not finish in the bounded
run. No complete performance claim, full T4, or human acceptance is made.

Remaining: performance-qualified scene/chapter/book measurements, global and
project dictionary/entity vocabulary integration, named global/project
profiles, author-facing managed Weirpack installation and compatibility policy,
broader semantic-markup span coverage, and human review of false positives in
creative prose. B29 still needs non-English providers; B67 has no proofreading
provider capability yet. See [`B27_HARPER_EVALUATION.md`](B27_HARPER_EVALUATION.md).

## Version 1.0 scope reinstatement and B67 — 28 December 2026

The author has reinstated the original B01–B66 catalogue as the Version 1.0
objective. The Beta 1 deferrals in #120 are no longer restrictions on v1.0
work; they remain historical Beta 1 classifications and do not mean that the
corresponding features are removed. Finish the outstanding retained Beta 1
work first, then resume the reinstated B22–B66 requirements. Existing grouped
evidence rows below remain the current implementation evidence. Each row must
continue to distinguish implementation, automated verification and human
acceptance.

**B67 — Stable external plugin architecture (mandatory v1.0).** #82's
post-v1.0 classification and #123's V2.0 host deferral are superseded for the
foundational architecture by the author's 28 December decision. #127's
optional AI capabilities must use this same host and capability mechanism;
this does not authorize a second integration path or make every advanced AI
feature mandatory. The existing `plugins/character-generator/` worktree is
author-owned and remains untouched. Its standalone manifest, command, data,
configuration, relationship and proposed WIDE integration needs are evidence
for compatibility testing, not permission to stage or alter that plugin.

| Requirement | Implementation status | Automated verification | Human acceptance | Outstanding work |
|---|---|---|---|---|
| B67: discoverable external executables with compatible versioned manifests and IPC; scoped project reads; validated transactional writes through application services; Undo/Redo; command/menu/palette/keybinding integration; terminal lifecycle restoration; persisted configuration; failure isolation; common optional-AI integration | **Partial.** Host validates manifests/paths and API compatibility, permissions, parameter/configuration schemas, reviewed manifest fingerprints and typed project/buffer-revision-bound proposals; it persists settings and provides discovery, permission review, enable/disable, non-destructive remove/reinstall, revoke/configuration, bounded IPC, cancellation and timeout. Terminal provides Plugin Manager, flat per-command Plugins menu, typed parameter/configuration editors, protocol/interactive launch, configurable shortcuts, Search All Commands and scoped selection/Character/relationship/Scene/outline/plotline reads. `plotline.read/current_project` provides only stable IDs, names and scene counts, separately granted and capped at 192 KiB, so external Character tools can resolve primary plotline identities without receiving manuscript/buffer content. Insert and exact-selection replacement proposals are previewed, target/revision checked and applied as one undoable editor edit. Single Character create/update and atomic batches of up to 100 new Characters or active-Scene Character associations, plus up to 100 distinct directed relationship updates, typed custom metadata, homogeneous and mixed Section/Chapter sibling batches, one-step selected Section/Chapter/Scene movements, selected Section/Chapter subtree duplication, and selected Section↔Chapter subtree conversion are previewed, revalidated and applied through existing services with conflict-checked Undo/Redo. Protocol-only plugin commands run off the UI event loop and have production failure/cancellation/stale-target coverage. Both Python and non-Python executable protocol paths have automated coverage. The Python SDK provides revision-bound create/update, custom metadata, relationship, association, plotline-read, homogeneous/mixed outline, selected-outline movement, subtree duplication and conversion helpers, plus validated readers for individually granted Character, relationship, Scene, outline and custom-metadata contexts. Required OS isolation fails closed where Linux namespace setup is denied; interactive terminal use requires explicit persisted unsandboxed trust. | Plugin Host 38/38; Python SDK 20/20; terminal permission-summary regression passes 1/1; focused production PTY `production_pty_previews_and_applies_selected_plugin_outline_movement` 1/1 (20.82 s), verifying actual external Python IPC, movement, duplicate and conversion previews, visible type, Undo/Redo, save, clean exit and persisted Section identity. Existing targeted service/storage conversion tests and checks remain documented below. Full T4 was not run. | Pending; no human UAT of the integration. | Other justified outline mutations/import proposal types; heterogeneous cross-service transactions; demonstrated additional scoped-read needs; cross-platform and sandbox qualification; lifecycle acceptance; B60 provisional-claim and provider success/failure production journeys. |

**B60/B67 runnable broker example — 29 December 2026:**
`plugins/examples/local-ai-selection-summary/` demonstrates one external Python
command using scoped `selection.read` and the shared `ai.generate` proposal.
The plugin emits only a versioned request for WIDE's local provider; it has no
model endpoint or credentials and cannot mutate project data. The
`documented_local_ai_selection_example_uses_only_the_shared_broker` host
contract test executes its manifest and entry point, and verifies that exact
selected source is passed to one broker proposal. Host crate suite: 38/38;
Python syntax parse and formatting checks pass. Production PTY
`production_pty_plugin_ai_requires_consent_and_can_be_cancelled` passes 1/1
(7.01 s), installing this example, selecting synthetic manuscript text,
confirming WIDE's exact-source preview, cancelling before provider contact,
and saving/reopening unchanged manuscript text. Live provider success/failure,
human acceptance and full T4 remain outstanding. B67 remains partial.

**B67 Windows host compile check — 29 December 2026:** the Linux-only
`bwrap` executable lookup is now cfg-gated to Linux, removing an unused-code
warning from Windows targets. `cargo check --locked -p story-plugin-host
--target x86_64-pc-windows-gnu` passes without warnings; Linux Plugin Host
strict Clippy and serial suite pass (38/38). This establishes host-crate
compile coverage only, not Windows process execution, terminal restoration,
installation behavior, sandboxing or human acceptance.

**B67 selected Outline movement extension — in progress:** the external API
now has a separately granted `outline.move/selected_outline_item` capability
and Python SDK constructor for one-step earlier/later movement of the captured
Section, Chapter or Scene. WIDE binds the proposal to the invocation's stable
selection and project revision, previews it, rechecks both, applies through
the existing cross-parent move service, reveals the destination and retains
guarded Undo/Redo. Host suite passed 35/35 and Python SDK suite passed 17/17.
Focused movement PTY passed 1/1 (8.59 s), and expanded production plugin
journey passed 1/1 (257.27 s). Human acceptance remains pending. This does not
expand to bulk or arbitrary-target movement.

**Alpha UAT 216 package and critical-gate status — 29 December 2026:** the
immutable package `test-builds/alpha-uat-216-4bbcb19` contains exact source
`4bbcb193f4df557a5c8912886410978e03f93f51` and is selected by
`test-builds/current-test`. Its 39-workflow critical gate is **failed and
incomplete**: the backup-failure explicit-choice case passed, then the
stalled-backup exit case failed before the project finished opening. The child
was observed in Linux `D (disk sleep)` state. A separate targeted run of that
exact case passed 1/1 (9.11 s); the preceding package attempt also had an
isolated pass of the other backup-close case (11.42 s). These targeted passes
do not erase the integrated failure or qualify T4. The other 37 cases were not
run by the final gate attempt. Exploratory package smoke and integrity checks
passed; human acceptance and the gate remain open. Further investigation must
distinguish application behavior from host/kernel I/O conditions without
weakening the P0 exit safeguards.

**B67 Python SDK outline-contract validation — 29 December 2026:** the
vendored `project_outline(request)` reader now rejects malformed structural
kinds, titles, synopsis values, planned-word targets, sibling positions and
Scene actual-word counts rather than passing invalid planning data to a plugin.
The SDK suite passes 18/18, including malformed-field cases and preservation
of valid synopsis/word-count values. This protects the versioned scoped-read
contract; it does not authorize access, change the host grant or close B67.

**B67 external Outline read through API v1 — 29 December 2026:** the
production external-plugin PTY now grants both `outline.read/current_project`
and `plotline.read/current_project`, invokes the copied Python SDK through the
real Plugins menu, and verifies that the executable receives a synthetic
Book-level Scene's stable identity, synopsis and position plus the plotline
catalogue. It also checks interactive terminal output, WIDE terminal
restoration and non-destructive plugin removal. Production PTY passes 1/1
(13.38 s); SDK passes 18/18. This is a read-contract integration check, not
human acceptance or broad sandbox qualification.

**B60/B67 dependency:** retained optional AI authoring capabilities use the
B67 plugin boundary and existing `story-ollama` provider service. The current
broker is restricted to localhost and stores no endpoint or credential in
plugin configuration. It is not a multi-provider credential broker; that
broader service is not established by this checkpoint.

**B60 responsive provider-call checkpoint — 29 December 2026:** after the
author confirms a request, WIDE now calls `story-ollama` on a background worker
and continues accepting manuscript input. The result remains read-only and
bounded. Escape dismisses the pending result without claiming that an
in-flight HTTP request was cancelled; WIDE allows only one outstanding local
AI worker, including after dismissal, until that request finishes. The
focused terminal worker regressions
`plugin_ai_provider_runs_off_the_terminal_event_loop` and
`plugin_ai_provider_worker_returns_failures_without_panicking` pass 2/2. A
production PTY attempt could not start its localhost mock because
the fixed Ollama port is already occupied in this environment; no provider
request was sent by that failed attempt. A separate production PTY now verifies
the source preview, explicit second confirmation, Escape cancellation before
contacting the provider, normal save/quit, and exact unchanged Scene text after
reopen. Provider-success/provider-failure PTY coverage and integration with
provisional-claim review remain open.

**B60/B67 local broker checkpoint — 29 December 2026:** API v1 now supports
`ai.generate/local_provider` and one bounded `ai_generate` proposal per
invocation. WIDE previews the source/destination, requires author confirmation,
uses the existing localhost-only `story-ollama` client, and displays the
untrusted result read-only. The host's persisted plugin configuration delivery
is covered through the full invocation path. Latest recorded host crate run
is 28/28 and Python SDK contract run is 8/8; earlier focused terminal
Plugin Manager/model-precedence tests passed 3/3, and a production plugin PTY
configures and reloads the model preference through Plugin Manager. The author
can persist a WIDE-level model default, overriding proposal suggestions. This
remains partial: the
provisional extraction/review flow and confirmed-generation/provider-failure
PTY journey are not yet routed through or covered by the broker. No human
acceptance or T4 qualification is claimed.

### B67 implementation backlog

| Order | Remaining requirement | Status / next evidence |
|---:|---|---|
| 1 | Canonical service-mediated project changes for Character, association, relationship, metadata and outline proposals; validate captured project revision and target IDs, preview proposed changes, apply through existing services, and provide correct Undo/Redo. | **Partial.** Character create/update, atomic create batches of up to 100 distinct-name Characters, active-Scene association batches of up to 100 unique IDs, up to 100 distinct directed relationship updates, selected-entity typed custom metadata read/write, homogeneous or mixed Section/Chapter sibling creation, selection-bound one-step movement of the selected Section, Chapter or Scene, selection-bound Section/Chapter subtree duplication, and Section↔Chapter subtree conversion are implemented. Character creation, association and relationship batch persistence and inverse operations use canonical application services and reject stale/changed identities or references as a group. All proposals bind to captured project revision and stable target, preview before application, use canonical services and provide conflict-checked Undo/Redo. Metadata supports Book, Section, Chapter, Scene and Character, typed validation and optional clear. Outline batches are up to 100 items at one parent/revision, with each type independently checked against the hierarchy and atomic persistent Undo/Redo. Plugin Host tests pass 37/37 and Python SDK tests pass 20/20; focused app/storage tests verify relationship rollback, association batch Undo/Redo and conflict refusal. Mixed-outline storage/host tests pass; the selected-outline production PTY passes 1/1 (20.82 s), including movement, subtree duplication and conversion previews, rendered results, Undo/Redo, save, exit and persistence. Other outline mutation types and cross-proposal atomic transactions remain. Human acceptance pending. |
| 2 | Scoped read contracts for approved project data (outline/scene metadata and narrative entities), with minimal payloads and explicit per-capability grants. | **Partial.** Selection, Character (including custom fields), sparse directed relationship, active Scene (including custom fields), current-project outline and plotline catalogue, and selected-entity typed custom metadata reads exist. Each requires an independent grant. The plotline catalogue exposes only stable ID/name/scene count, is capped at 192 KiB and has unit, SDK-contract and production external-plugin PTY coverage. The outline is a flat stable-ID projection capped at 192 KiB and excludes prose, editor identity, custom metadata and archived entries. Additional scopes require a demonstrated plugin use case and tests for denial, size limits and data isolation. |
| 3 | Installation/removal lifecycle and plugin directory/configuration cleanup rules. | **Implemented; human acceptance pending.** Discovery plus explicit permission review installs a plugin. Plugin Manager `U` removes it from WIDE, revokes grants/trust, disables commands, persists the removal and preserves source/configuration/private data; Enter begins a fresh install review. Production Plugin Manager PTY passes 1/1 (12.96 s); host suite 35/35 verifies removal persistence, denial while removed, retained data/configuration and reinstall. WIDE never deletes plugin source or project/UAT data during uninstall. |
| 4 | Failure isolation and terminal/workspace restoration for malformed output, timeout, cancellation, crash, permission revocation and unavailable runtime. | **Partially implemented.** Protocol-only invocations now run off the UI event loop; the editor accepts input while a plugin runs, Escape cancels the child and returns control, and the host revalidates response grants before preview/application. Production Linux PTYs verify process exit, malformed protocol output, timeout, live editing during timeout, Escape cancellation, a missing executable interpreter, stale-proposal rejection after an author edit, and an interactive controlling-terminal plugin crash; recovery is followed by save and exact-text reopen checks. The host suite passes 35/35, including rejection of a completed response after grant revocation. Other operating systems and enforced OS sandbox isolation remain unverified; interactive terminal-access commands remain foreground by design and require explicit trust. |
| 5 | Enforced sandbox operation for requested restricted capabilities, with an explicit fail-closed result where the platform cannot provide isolation. | **Environment-limited / not end-to-end verified.** Current Linux namespace restriction blocks the available `bwrap` setup. Verify supported platforms and retain a clear failure; trusted unsandboxed mode must never be described as sandboxed. |
| 6 | B60 optional AI through B67, reusing `story-ollama` provider configuration and credential brokering; no direct plugin credential access or competing project mutation route. | **Partially implemented.** API v1 `ai.generate/local_provider` is a separately granted typed proposal. WIDE enforces model/instruction/source bounds, previews the local-only destination and source, asks before sending, calls the existing localhost-only `story-ollama` client on a worker thread, and displays a read-only result. The author can persist a WIDE-level default model in Tools → Plugin Manager (`A local AI model`); it overrides a plugin's model suggestion and stores no endpoint or credential. Plugins cannot provide endpoints, obtain credentials or modify the project through this capability. Escape dismisses the result but does not cancel the in-flight HTTP request; only one request can be outstanding. Remaining: reuse of the existing provisional-claim review workflow and production PTY coverage of confirmed generation and provider failure. |
| 7 | External compatibility and author acceptance: API version policy, SDK examples, standalone plugin contract checks, and representative real author workflows. | **Partial.** API v1 docs, Python SDK, a read-only selection example, a service-bound replacement proposal, and a typed-parameter Character dossier example are validated through `PluginHost::invoke`. A standalone Outline conversion example manifest and Python command use the SDK helper for both Section/Chapter directions; its API v1 response shape is verified with a synthetic executable invocation. The Python SDK validates separately granted Character, sparse relationship, active Scene, flat outline, plotline and selected custom-metadata context projections. The Character example uses Character and plotline reads to reject a duplicate canonical name and resolve a display name to a stable plotline ID; the host contract test exercises accepted proposal and duplicate refusal. The SDK batch helper and host enforce homogeneous cast proposals at one captured project revision; a production PTY previews a synthetic two-Character import, accepts it, checks full-group Undo/Redo and save/reopen persistence. A synthetic executable-runtime test and production terminal menu invocation prove non-Python external programs use the same versioned JSON request/response contract. Human acceptance remains open; author-owned plugin trees must stay untouched. |

**B67 practical Character/plotline integration checkpoint — 29 December 2026:**
`plotline.read/current_project` was added for external Character tooling that
must map a WIDE plotline display name to the stable ID accepted by the existing
Character application service. The documented Character dossier example now
uses this scoped read and emits `primary_plotline_id` in its existing
revision-bound Character creation proposal; it does not change the author's
standalone Character Generator. The example is executed by the Plugin Host
contract test, and a production PTY verifies that a real external Python
terminal plugin receives exactly the granted synthetic plotline catalogue.
Terminal focused test and production PTY each pass 1/1; SDK passes 14/14;
`story-plugin-host` example test passes 1/1. This is automated evidence only.

**Python SDK checkpoint — 29 December 2026:** `update_character(...)`,
`set_custom_metadata(...)` and `create_outline_batch(...)` now build typed,
revision-bound proposals for the corresponding existing host capabilities.
These helpers do not apply changes or authorize access. SDK contract tests pass
13/13; focused host target-binding and metadata-owner/value tests pass 1/1
each. The host remains authoritative for permissions, target and type
validation, preview, mutation services and Undo/Redo. This extends the API
surface but does not close the remaining B67 mutation and compatibility work.

**Alpha UAT 215 checkpoint:** exact pushed source `c7e4be3358005f6ec91355acbd1fe5a2f5d912ac`; package manifest and the incomplete critical-gate log are in the immutable bundle. The critical gate stopped early in backup/close PTY cases while terminal processes waited in Linux journal I/O (`D`, `jbd2_log_wait_commit`). Both affected workflows passed isolated follow-up against the same source: failed-backup close choice 1/1 (10.93 s) and explicit exit with a stalled backup worker 1/1 (2.58 s). This makes the integrated failure environment/load-sensitive, but does not prove it harmless or qualify the package gate: its 39-workflow run remains incomplete and failed. Package smoke and focused plugin/character tests passed; human acceptance is pending.

**Additional scoped-read checkpoint:** `character.relationship.read/current_project`
is now a separate grant from `character.read`. It returns only persisted,
sparse directional relationship records, carries no manuscript buffer identity,
and rejects serialized payloads above 192 KiB. The production PTY verifies the
synthetic relationship read alongside character read and plugin manuscript
operations. This is not human acceptance.

`scene.read/active_scene` is now separately permission-reviewed and exposes a
focused Scene's core planning fields, placement, word count and existing
character/plotline/event associations. It excludes prose and buffer identity,
requires an active Scene, and has the same 192 KiB cap. The
production PTY exercises Scene read after switching through the Plugins menu;
human acceptance remains pending.

**Active-Scene metadata extension:** `scene.read/active_scene` now includes
the selected Scene's applicable custom field definitions and values through
the existing metadata application service. The synthetic PTY creates a typed
Scene field, confirms its value reaches the SDK-backed plugin, and confirms no
buffer identity is present. This is an additive API v1 context field; it does
not grant metadata access for other owners or project items.

**Character metadata extension:** `character.read/current_project` now adds
each Character's applicable custom field definitions and values to that
record, preserving its existing top-level dossier fields. A synthetic PTY
verifies a Character-specific field/value through the direct Plugins menu.
Payload size remains bounded and fails closed above 192 KiB.

**Active-Scene metadata extension:** `scene.read/active_scene` now includes
the selected Scene's applicable custom field definitions and values through
the existing metadata application service. The synthetic PTY creates a typed
Scene field, confirms its value reaches the SDK-backed plugin, and confirms no
buffer identity is present. This is an additive API v1 context field; it does
not grant metadata access for other owners or project items.

Keep each row's implementation evidence, automated results and human acceptance
separate. Completing the SDK or any single row does not close B67.

**Plugins menu checkpoint — 28 December 2026:** the flat Plugins menu now
registers each enabled, context-compatible manifest command as its own row,
shows the manifest label and effective configured/default shortcut, and routes
activation through the existing shared permission, parameter, IPC and terminal
restoration path. Search All Commands remains a parallel discovery route.
Focused unit coverage verifies multiple commands, labels and an override
shortcut; a production PTY launches an individual command directly from the
Plugins menu. Broader project/entity reads and mutations, remaining proposal
types, B60 provider brokering and human acceptance remain open; B67 is not
complete.

## Ranperen source-context preservation — 28 December 2026

The read-only XLSX/ODS inventory now retains non-empty rows above detected
table headers as source-context records and retains every row from sheets
without usable headings using positional column labels. These records flow
through the existing import provenance and readable source-workbook reference;
they are excluded from Arc/General entity mapping, so group labels no longer
become phantom Scenes or Characters. This closes an observed source-row
omission without introducing a parallel importer. The supplied workbook
directory remains user-owned and untracked.

Verification: story-import library 59/59; Ranperen story-app tests 2/2;
production CLI ODS import/no-overwrite/source-integrity workflow 1/1; strict
Clippy for story-import/story-app/CLI and formatting pass. Read-only imports of
the three supplied workbooks preserve source fingerprints and still correctly
report incomplete status: XLSX 21 Scenes / 15 Characters / 5 Plotlines / 14
Locations; ODS v2 61 / 21 / 5 / 19; ODS v20 62 / 20 / 4 / 20. Remaining
diagnostics include name-only dossiers, merged-layout warnings and embedded
ODS chart content. No private workbook content or imported project was staged.
Human import-fidelity acceptance and T4 remain open.

## Character dossier expansion and field-editor context — 28 December 2026

The existing typed Character metadata service now provides standard optional
Age/age range, Pronunciation, Initials, Pronouns, Occupation/function,
Personality, Birthplace/origin, Family situation, Education and Formative
experience fields. Character workspace initialization is idempotent and
rejects incompatible name/type conflicts before applying missing definitions;
existing custom values are not replaced. These values remain editable through
the existing dossier Custom Metadata workflow. The shared multiline editor's
paste/copy/cut feedback now identifies character details, metadata or synopsis
according to its active context.

Verification: app persistence/idempotence unit 1/1; Character inspector
metadata unit 1/1; production empty-cast Character workflow 1/1 (53.46 s),
including profile editing, field-local cut/undo/redo, replacement and
save/reopen; strict affected-crate Clippy and formatting pass. Human
acceptance remains pending; this is not a full regression qualification.
Private Ranperen workbooks and all author-owned plugin changes remain
unstaged.

The Alpha 202 report that moved Chapters were not visually indented beneath
their destination Section (#126) is now asserted in the production
cross-Section movement PTY. It checks the moved Chapter's displayed column
against its destination sibling after a real Shift+Down move, while retaining
subtree order and Undo/Redo checks. Current-source PTY passes 1/1 (8.51 s).
The original report remains awaiting human retest; automated current-source
rendering does not close that acceptance gate.

## Latest T4 and critical regression status — 28 December 2026

Full serial T4 ran on exact pushed source `3f21f6ebde1720e9d32422838d67440f7f502c0c`
in detached worktree `/tmp/wide-t4-3f21f6eb` using
`cargo test --locked --workspace --no-fail-fast -- --test-threads=1`.
Complete output is `/tmp/wide-t4-3f21f6eb.log`. Workspace: 1,424 passed,
0 failed, 4 ignored (1,415.79 seconds). Production PTY: 266 passed,
4 failed, 1 ignored (5,243.28 seconds). Overall: 1,690 passed, 4 failed,
5 ignored; test-reported duration 6,659.07 seconds. This T4 **failed**.

Three PTY failures exercise B34 recursive-Scene behaviour explicitly deferred
by #120: `nested_scene_outline_is_visible_and_collapsible_through_the_production_pty`,
`nested_scene_subtree_removal_and_restore_work_through_a_real_pty`, and
`outline_duplicate_retains_recursive_scene_parent_in_the_production_pty`.
The fourth was `review_menu_exposes_spellcheck_and_grammar_actions_in_a_real_pty`.
Its test setup sent Escape, waited a fixed 250 ms, then sent F10 and a fixed
sequence of menu arrows; the assertion failed before Spell Check dispatch.
The PTY setup now waits for the rendered startup/workspace and menu, then
uses state-aware top-level navigation. In the current working tree that exact
test passed three consecutive times; Spell Check's six-test group passed
6/6 on its second serial group run. The first six-test group had one
`Ignore once` assertion failure; that exact test then passed 3/3 and passed in
the expanded gate. Treat that isolated group failure as an unresolved
intermittent PTY/application-input observation, not as a proven product fix
or confirmed application defect.

The expanded `tools/test_critical_regressions.sh` now includes the Review-menu
workflow and passed 39/39 production PTYs on the current test source, with no
failures or ignored cases; log `/tmp/wide-critical-3f21f6eb.log`. The
state-aware Review-menu correction is test-only and is not part of the full
T4 run above. Therefore T4 remains failed and has not been repeated after
that correction. Human acceptance remains separate and pending. The five
ignored cases are four workspace tests and the protected local Arrowmaking
PTY requiring `WIDE_PRIVATE_ARROWMAKING_PROJECT`; none are counted as passes.

## Latest full T4 attempt — 28 December 2026

The complete serial T4 command `cargo test --locked --workspace --no-fail-fast -- --test-threads=1`
completed on exact source `956307be64fcd618fa037841cad5a9408afd1705` in
`/tmp/wide-t4-956307be`. Full output: `/tmp/wide-t4-956307be.log`. Workspace:
1,423 passed, 1 failed, 4 ignored. Production PTY: 262 passed, 8 failed,
1 ignored. Total: 1,685 passed, 9 failed, 5 ignored; duration 6,727.31
seconds. T4 failed.

The two nested-Scene failures are B34, explicitly deferred by #120. The
story-ollama localhost bind and Screen/tmux PTY failures are sandbox resource
denials; each exact test passed with permission to create its local socket.
The Analysis report-tree focus/selection assertion and Unicode startup-modal
probe were corrected in production PTY test code. Planned-word and bulk-status
exit checks now wait for the already-visible asynchronous verified backup.
The remapped-pane and bulk-POV failures passed focused serial reruns; no
isolated product defect was reproduced. Focused post-correction evidence:
Analysis 1/1, whole-manuscript Unicode 1/1, remapped-pane 1/1, the five-test
selected-scene group 5/5, and the two permission-dependent tests 1/1 each.
All original assertions remain in place. T4 must still be repeated on the
corrected committed revision; this is not a full-suite pass or human
acceptance.

## Current full-regression evidence — 28 December 2026

Serial T4 on `15ab2755ec6b1a52467f71364d468ccb182ee780` completed all
workspace and production PTY phases: workspace 1,424 passed / 0 failed / 4
ignored; PTY 266 passed / 4 failed / 1 ignored; overall 1,690 passed / 4
failed / 5 ignored. Full log: `/tmp/wide-t4-15ab2755.log`; test-reported
duration: 6,418.93 seconds. Three failures are B34 recursive-Scene tests
excluded from Beta 1 acceptance by #120. The remaining readability drill-down
failure was caused by that PTY's fixed burst of ten navigation keys; the test
now waits on the shared state-aware Analysis navigation helper and passed
four exact isolated runs after the correction. The corrected PTY test source
is not yet part of a full T4 rerun. Therefore T4 is still recorded as
**incomplete/failed**, not passed. Four workspace tests and the private local
Arrowmaking PTY are ignored, not passed. Human acceptance remains pending.

**B15 import completeness:** Scrivener modern/legacy support and its shared
CLI exist, but the sanitized 26-folder run
(`docs/SCRIVENER_COLLECTION_IMPORT_RESULTS_2026-12-22.md`) marks all 24
manifest-bearing imports incomplete because warnings and unsupported items
remain; two folders lacked Scrivener manifests. Equal source/imported
word-token counts establish no formatting or metadata fidelity. Ranperen has
now received a first shared-service import path and non-interactive CLI in
the current uncommitted worktree. Synthetic import tests verify source
immutability, Book/Section/Chapter/Scene construction, cast matching and
metadata. The ODS parser now ignores empty repeated layout rows and explicitly
reports populated-row repeats beyond its 100-row safety bound; the three real
workbooks no longer produce padding-row warnings. The mapper also retains the
source `Conflict / Conflict Type` field as Scene metadata. Disposable
read-only imports yielded 21/61/62 Scenes, 15/21/20 Characters, 5/5/4
Plotlines and 14/19/20 Locations. All still report incomplete: name-only
dossier and merged-layout warnings remain, and both ODS workbooks contain
chart data retained in provenance/Research but not rendered. No private
workbook or project copy was staged. B15 remains incomplete; human acceptance
is pending.

## T4 regression qualification — 28 December 2026

Full serial T4 command
`cargo test --locked --workspace --no-fail-fast -- --test-threads=1`
completed on product revision `8a29ec0ef856dd242f69a2bd66f9066326809f17`.
Full log: `/tmp/wide-t4-8a29ec0e.log`; extracted failure diagnostics:
`/tmp/wide-t4-8a29ec0e-failures.log`. Workspace: 1,424 passed, 0 failed,
4 ignored. Production PTY: 265 passed, 5 failed, 1 ignored. Overall: 1,689
passed, 5 failed, 5 ignored; T4 failed.

Three failures exercise B34 recursive Scene behavior explicitly deferred by
#120: nested Scene outline, nested Scene subtree removal, and movement across
nested Scene parents. Retain the tests and do not add recursive Scene work to
the Beta 1 acceptance scope. Two in-scope PTYs failed at full-suite position
but pass alone on the same product revision: the last-Scene-Cards-pane exit
test and rendered empty-line/caret workflow. Captured diagnostics show the
former was still awaiting its asynchronous verified exit backup at the test's
five-second deadline; the latter sampled the PTY before the final caret frame
after batched Undo/Redo. The test harness now waits for the actual expected
exit and caret rendering (bounded at 30 and 3 seconds respectively); exact
reruns pass and assertions remain unchanged. Classify both as suite-context
timing pending a future integrated run, not as proven product fixes.

The corrected 38-workflow critical production gate passes 38/38, with zero
failed or ignored cases. Formatting, strict terminal Clippy, Python syntax and
scoped whitespace checks pass. The gate is targeted verification; it does not
convert the full T4 result to pass. Human acceptance remains separate.

The independent `./tools/build_latest_uat.sh` flow accepts optional exact
evidence inputs: `WIDE_UAT_REGRESSION_SUMMARY`, `WIDE_UAT_REGRESSION_LOG`, and
`WIDE_UAT_CHECKLIST`. Each must point to a regular non-symlink file; the
package records the complete supplied failure output and does not turn a
failed T4 into a pass.

## Direct manuscript export — 28 December 2026

File now exposes **Export Manuscript as Markdown…** as a direct author-facing
route to the existing Markdown compile service and destination dialogue. This
completes discoverability for exporting the whole Book alongside the existing
**Export Current Scene…** workflow without introducing a second renderer or
publication implementation. A production PTY creates a two-Scene Book,
exports through the File menu, verifies both sentinel passages in the
generated Markdown, confirms the authoring pane remains available, and
reopens the project to verify both source documents are unchanged. The new
whole-book PTY and the existing scene-export PTY pass 1/1 each. `cargo fmt
--all -- --check`, terminal `cargo check --locked`, and strict terminal
all-target Clippy pass. Alpha 212 packages exact commit `b01b2509` and passes
the 37-workflow critical gate, release build, launcher/synthetic-project
smoke and checksums. Alpha 212 omitted a correctly numbered focused
checklist and remains immutable. Alpha 213 supersedes it at
`test-builds/alpha-uat-213-6ef40ae`, exact source
`6ef40aeed78458da579398b2c494566d2dd54bb9`. Alpha 213's gate passes 37/37,
with no failures or ignored workflows; release build, launch/sample/clean-exit
smokes, and all package checksums pass. It includes `ALPHA_213_UAT_CHECKLIST.md`, and
`current-test` targets it. Human acceptance is pending; full T4 is
outstanding.

## P0 close/backup preflight correction — 28 December 2026

The previously reproduced `File → Close Project` freeze occurred before the
backup worker started: `project_replacement_requires_confirmation()` performed
the full explicit-save/database and project-file divergence scan synchronously
on the terminal event loop. The PTY failure log
`/tmp/wide-backup-close-focused.log` records the terminal in Linux `D` state at
`jbd2_log_wait_commit`; the dispatched Enter had no handled event. This is
application-level blocking exposed by an underlying kernel journal I/O wait.

Close preflight now opens a separate query-only SQLite connection and performs
the integrity/divergence inspection on a worker. The authoring loop remains
responsive with a visible pending state; Escape cancels the close decision and
Ctrl+Q is an explicit no-save exit route. If inspection fails, WIDE offers an
explicit close-without-writing choice or Cancel. It does not overwrite backups
or bypass the normal verification path after a successful check. A worker
already inside an uninterruptible kernel I/O wait cannot itself be cancelled;
the user-facing event loop and explicit exit route no longer depend on its
completion. This is an application safeguard, not a fix for host storage.

Focused verification on the current working source: storage read-only
inspection test 1/1; terminal `project_close` unit/PTY group 3/3; delayed
preflight Ctrl+Q production PTY 1/1; failed backup Close/Cancel/explicit
override production PTY 1/1; formatting, Python syntax and strict Clippy for
storage, app and terminal all-targets pass. The exact 37-case critical gate
The exact pushed revision `7f527188f0899660f83506bd93f5019ac7830011`
passes the complete 37-workflow critical production PTY gate: 37 passed, 0
failed, 0 ignored in 847.38 seconds. Log: `/tmp/wide-critical-7f527188.log`.
This is a targeted release-critical gate, not full T4. Human UAT of the P0
path remains required.

## Alpha 209 continuation — 28 December 2026

The external text workflows, tmux OSC 52 passthrough, and backup-close PTY
diagnostics are in `origin/master` through `027b576b` (preceded by the
synchronization change in `a0c8b69d`). A focused rerun of
`production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`
passes 1/1 (6.87 seconds) on `a0c8b69d` plus a diagnostics-only working-tree
change. The PTY retry-failure message now includes the menu input trace as
well as backup-choice trace. `cargo fmt --all -- --check`, Python syntax,
scoped diff check and strict terminal Clippy pass. A repository-wide
`git diff --check` is intentionally not treated as evidence because the
author-owned `plugins/character-generator/` worktree contains unrelated
existing whitespace; those files were not edited or staged.

The expanded clean-package critical gate has not passed as a whole since the
recent intermittent case-3 failure. The focused exact-case pass does not
classify that earlier failure as fixed application behavior. Alpha 208 remains
the last published UAT fallback until a new package's exact gate/build/smoke
evidence is recorded. Direct single-Scene external export and new external
text authoring are available; whole-book Markdown output remains available
through Publish → Compile, not a dedicated direct File export action. The
latest focused author checklist is `tools/ALPHA_209_UAT_CHECKLIST.md`.

## Regression and external-document continuation — 27 December 2026

Exact T4 source `a1f360845f640df1fa5b823be19b52d62a3cbe5d` completed all
workspace and production PTY phases. Workspace: 1,423 passed, 0 failed, 4
ignored. Production PTY: 253 passed, 12 failed, 1 ignored. T4 failed; output:
`/tmp/wide-t4-a1f36084.log`. Two failures are B34 recursive-Scene tests,
deferred by #120. Ten remaining failure cases passed their individual serial
reruns, including the five most recently retested after the PTY helper fix;
suite-context sensitivity is still unclassified. No full T4 pass is claimed.

Commit `1b2ebc2d` repairs PTY startup and Outline/Scene Cards helper behavior
and strengthens the desktop-paste assertion to check the Save confirmation
and cleared dirty state. The following production PTYs pass individually on
that commit: split-pane/Outline workflow, desktop bracketed paste, editor
preferences, individual custom-metadata Outliner view restoration, and
grammar re-anchoring after deleting a preceding line. These are targeted
reruns, not a repeat T4 qualification.

The current uncommitted increment exposes two requested external-file
workflows from #126: File → New External Text File creates an editable UTF-8
file outside the project using the existing Save Buffer As mechanism; File →
Export Current Scene writes the focused manuscript buffer to a new external
Markdown file without replacing the pane. Writes use a temporary file,
`sync_all`, no-clobber publication and parent-directory sync. Ctrl+S routes to
the focused named external scratch file. Production PTYs pass 1/1 for each
workflow and verify the output bytes, preserved source manuscript, unchanged
editor identity and refusal to overwrite. `cargo check -p
writers-ide-terminal --locked`, formatting, Python syntax and scoped diff
checks pass. Product changes still require commit, push and package evidence.

The following remain open and are not human accepted: #126's exact
discard/resume project-identity recurrence, Spell Check highlight progression
and dismissal, Windows Terminal over SSH clipboard behavior, and expanded
character dossier usability. Recent automated tests do not close those UAT
gates.

## Current follow-up — 27 December 2026

After the `ba149127` Character dossier checkpoint, temporary-project discard
cleanup was tightened in pushed commit `ef36edd124525e8b75cc65c070f2235749d2d2e4`
so startup cleanup removes a discarded project's exact
Recent Projects entry before deleting it. If recent-history persistence fails,
the marked project is retained for recovery. The production Recent Projects
confirmation test now checks the persisted list after discard; two focused
terminal unit tests cover cleanup success and the persistence-failure path.
Focused checks pass: the two unit tests, the production Recent Projects PTY
(1/1), terminal strict Clippy, formatting and scoped diff checks. This
follow-up is not yet a complete critical-gate or T4 qualification, and human
acceptance of #126 remains open.

On `da3a732759ca90c4ed870b15470a52f63e7f95c3`, the three-pane Character
journey uncovered and corrected a custom-metadata presentation regression: the
custom-field editor restored the obsolete Role field index, and the narrow
profile pane clipped wrapped metadata. Selection now returns to the actual
Custom Metadata row and its wrapped content is brought into view. The focused
scroll unit passes 1/1 and the complete three-pane authoring production PTY
passes 1/1 (66.82 s); formatting, Python syntax and strict terminal Clippy
pass. The complete critical production gate passes 36/36 (0 failed, 0
ignored), log `/tmp/wide-critical-da3a7327.log`. Human acceptance remains
pending. The full T4 result is still failed on older exact source `875feef0`;
it has not been rerun on `da3a7327`.

## Current qualification checkpoint — 27 December 2026

The latest committed source is `875feef0f31ebd762db7d0ce3206d2c873790a94`
(`origin/master`). The exact-revision full T4 run completed all required
workspace and production PTY phases. Workspace crates passed 1,420 tests,
with 4 ignored. Production PTY completed 266 tests: 252 passed, 13 failed,
and 1 was ignored. The full T4 therefore **failed**. Its complete output is
`/tmp/wide-t4-875feef0-loopback.log`.

Three PTY failures exercise B34 recursive Scene behavior, explicitly outside
Beta 1 acceptance scope: nested Scene outline, nested Scene subtree removal,
and movement across nested Scene parents. No further implementation is
authorised for these cases; retain them as separately identified deferred
failures.

The other ten T4-failed PTYs all passed in serial individual reruns on this
same source, including editor scroll/resize, editor preferences, collapsed
branch movement, snapshot, Previous Position, three-pane authoring, bulk POV,
bulk character participation, Write or Die and populated subtree conversion.
This classifies them as suite-context-sensitive/unresolved; isolated passes
do not establish a full-suite pass or prove whether resource pressure, shared
state or terminal synchronization is responsible. The exact per-test rerun
log is `/tmp/wide-t4-targeted-reruns.log`.

The expanded 36-workflow critical production regression gate passed 36/36,
zero failed and zero ignored on this revision, twice run at
`/tmp/wide-critical-875feef0-rerun.log`. The first attempt stopped at the
scene-linked Character Reference menu-navigation workflow; that exact test
then passed alone and in the full sequential rerun. This targeted gate is not
a substitute for T4. Human acceptance of Alpha 208 findings remains pending.

### Alpha 208 character dossier fields — current implementation increment

The reported missing basic dossier information was partly a presentation
gap: canonical name, aliases, description, background, secrets and conflict
fields already existed in the shared Character model, but the Characters
inspector exposed only a subset. The inspector now displays and edits full
name, preferred name, aliases/nicknames, Gender, public mask, goals,
motivations, vulnerability, moral boundary, primary plotline, physical
description, background, secrets, internal/external conflict and notes.
Aliases use a one-per-line editor backed by the existing alias collection,
with trimmed case-insensitive duplicate rejection. Age, pronouns,
pronunciation, initials, occupation and personality remain author-defined
fields managed through the existing custom metadata service; the inspector
now tells the author this directly. No parallel character schema was added.

Focused evidence: the `story-app` character profile/alias use-case test passes
1/1; terminal shared custom-metadata/profile unit test passes 1/1; the
production empty-cast Character authoring PTY passes 1/1 and now edits full
name, preferred name, aliases, physical description and background through
the visible profile, then quits, reopens and verifies exact persisted values.
`cargo fmt --all -- --check`, Python harness syntax and strict Clippy for
`story-app`/terminal all targets pass. Human acceptance remains pending.

## Historical UAT baseline — Alpha 208

Packaged exact pushed revision `c0fc2ce9fcefaa3fd071603daf36e23c6291305e`
at `test-builds/alpha-uat-208-c0fc2ce`; `current-test` points to it. Package
SHA-256 and launch/sample-open/clean-exit smoke passed. The package critical
gate stopped after five passes and one failure:
`save_all_preserves_an_external_conflict_and_saves_other_dirty_panes_in_the_production_pty`
could not advance its Edit-menu selection to Select All; 29 of 35 workflows
were not run. The full trace is in the package. Full T4 was not run. Human
acceptance is pending. #105 and #120 have checkpoint comments.

The exact failing workflow subsequently passed 1/1 in isolation in 23.45
seconds, and the first six critical workflows then passed serially in their
original order (6/6), including that workflow (21.93 seconds). The cause of
the package-gate failure remains unclassified; these reruns do not alter the
immutable package result or qualify the other 29 workflows.

In subsequent serial checks, the external-reference workflow passed (1/1,
156.91 s), followed by a blank-screen failure in the three-pane
Characters/Scene Metadata workflow after Edit→View navigation. That exact
workflow passed in isolation (1/1, 73.08 s). Character authoring, category
grouping and directional-reference cases then passed serially (3/3). This
sequence-sensitive failure remains unclassified; do not call the critical gate
green or infer a product correction. The remaining workflows and full T4 are
still outstanding. A later targeted rerun of the external-reference and
three-pane pair passed both (186.75 s and 57.76 s); the prior grouped failure
is not reproduced in that pair, but its cause remains unresolved.

## B33 direct conversion Undo/Redo — current increment

Direct Scene↔Section/Chapter type conversions now join the structural
conversion history. Schema migration 76 widens the journal's supported types
and preserves existing history while rebuilding its foreign-key dependencies.
Undo/Redo checks the recorded mixed sibling identity/type/order in the same
transaction and rejects an intervening change without a partial conversion.
Converting an unplaced Scene removes it from the unplaced draft list while
converted and restores its exact unplaced ordering on Undo; Redo removes the
draft entry again.
The production PTY now uses the Outline dialogue and real Ctrl+Z/Ctrl+Y for
Scene↔Chapter and Scene↔Section in both directions. Focused storage and
production PTY verification pass; human B33 acceptance and T4 remain open.
Complete `story-storage` library suite passes 216/216 (four test threads,
211.77 seconds); the direct-conversion PTY passes 1/1 (24.83 seconds). The
75→76 migration verifies its pre-upgrade backup. No full T4 was run.

## Verification correction — compile journal test expectations

Two existing compile-journal tests incorrectly expected a pre-upgrade backup
notice after reopening projects created at the current schema version. The
tests now assert that no migration notice is fabricated while retaining their
rollback/commit recovery, byte-preservation, conflict and journal-cleanup
assertions. Both focused tests pass; the full `story-app` library suite passes
100/100. This does not change application behavior or establish T4 or human
acceptance.

## Structural conversion Undo/Redo — current implementation increment

Section/Chapter structural conversions now journal their before/after direct
mixed Outline children and conversion identity in schema migration 75. Ctrl+Z
and Ctrl+Y apply the inverse/replay inside one SQLite transaction. Undo refuses
to act when the direct hierarchy or ordering differs from the recorded side;
this prevents later inserted or moved items from being silently transformed.
The journal also preserves direct Scene children that existed under a Section
before Section→Chapter conversion, so Undo restores the original mixed sibling
types rather than converting those pre-existing Scenes into Chapters.

Verification on the current worktree: complete `story-storage` library suite
212/212 passed with four test threads; the subsequently added schema 74→75 migration test passes 1/1; production PTY
`populated_subtree_conversion_round_trips_through_the_production_pty` passes
1/1 (22.03 s), performing the Outline menu conversion, Ctrl+Z, Ctrl+Y,
Save/Quit/reopen and persisted hierarchy checks. Focused storage regression
`structural_conversion_undo_redo_restores_mixed_direct_scenes_atomically`
passes 1/1, and `structural_conversion_undo_refuses_outline_changes_since_conversion`
passes 1/1. Migration-focused tests pass 8/8, including a verified backup before schema 74→75. Formatting, strict Clippy for
storage/app/terminal all targets, PTY Python syntax and diff checks pass.
Direct Scene↔Section/Chapter conversion history is not yet journalled; this
increment does not close every possible type-conversion Undo/Redo path. T4 and
human acceptance remain open.

## P0 backup/exit reliability — 22 December 2026

**Classification:** application safeguard implemented and targeted automated
verification passed; underlying Linux kernel-I/O behavior not reproduced;
human acceptance open; T4 not run. Alpha 206 observed the terminal in Linux
uninterruptible `D` state at `jbd2_log_wait_commit` after an explicit Exit
Anyway selection. Source tracing also found an application defect: explicit
no-backup exit still ran the optional Git exit snapshot. That project I/O is
now skipped after an explicit abandon/exit choice.

Required backup operations remain off the event loop. When a transition's
worker has not completed after 30 seconds, the UI offers Cancel or explicit
Close/Open/Exit Anyway. Cancel leaves the project usable while that same
worker continues; retry is not offered until completion, avoiding concurrent
backup writers. Exit Anyway records the explicit no-backup choice and does
not run a Git exit snapshot. Normal verified backup and normal snapshot paths
remain enabled. A debug-only worker delay is used only for the PTY fixture.

Focused production PTY evidence: `production_pty_can_explicitly_exit_while_backup_worker_is_stalled`
1/1; `production_pty_requires_an_explicit_choice_when_exit_backup_fails`
1/1; `production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`
1/1; `production_pty_verifies_a_whole_project_backup_before_normal_exit`
1/1. Format, Python syntax and diff checks pass. These tests establish app
responsiveness for a delayed worker and explicit choices, not recovery from
kernel D-state. A thread already blocked in uninterruptible kernel I/O cannot
be cancelled by WIDE; this residual environmental risk needs human/host
verification. The package critical gate and its result must be recorded
separately from full T4 qualification.

**Alpha 207 package result:** exact source `0f17523ce6b792c5f7de64027bd451b370b782c7`,
`test-builds/alpha-uat-207-0f17523`; `current-test` points to it. The serial
35-workflow critical gate failed at workflow 7 (`production_pty_independent_pane_buffers_external_reference_and_focus_workflow`,
“Close Buffer and Pane left its pane visible”). Workflows 1–6 passed,
including the three backup P0 workflows; the failure is outside this bounded
P0 correction and was not changed. Package publication used the explicit
exploratory-failure override and retains `CRITICAL-REGRESSION-LOG.txt`.
Release build, sample database integrity, launch/sample-open/clean-exit,
diagnostic/prefix smoke, relocation and package checksums passed. Full T4 not
run; P0 human acceptance remains open.

**Critical-gate workflow 7 follow-up:** The Alpha 207 pane failure was a
production-PTY synchronization defect, not reproduced application behavior.
After Enter, the test immediately accepted the Outline pane that was already
visible before the command, then inspected a still-rendered Buffer menu and
reported the Scratch pane as unclosed. The test now waits for the Buffer menu
to disappear, then waits for the Scratch pane to disappear and verifies the
Outline remains. The exact production journey passes 1/1 in 151.83 seconds.
This targeted test correction does not retroactively change Alpha 207's
failed immutable gate log. The complete critical gate has not been rerun on
the corrected test revision; no green gate or T4 is claimed.

**Critical-gate workflow 8 recheck:** The next serial critical-gate run on
`357ee5d6` passed workflows 1–7, including the corrected pane-close journey,
then `production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist`
timed out moving the open top-level menu from Insert to View; the reconstructed
screen was blank and the child remained alive. The exact three-pane workflow
passed twice in isolation (63.70 s and 46.08 s). This remains an intermittent,
unclassified terminal/menu responsiveness or PTY-load failure; no product
correction is claimed. Preserve it for the next integrated gate and retain
the explicit human acceptance requirement.

## Scene Metadata chronology edit dispatch — current correction

Scene Metadata's chronology prompt previously used the same internal mode
marker as Close Pane. The close-pane branch consumed every chronology edit
keystroke, so the inspector showed its prefilled interval but could not save
an edited one. Chronology now has a dedicated prompt mode, handled as an
editable single-line field (including Ctrl+A replacement and Escape cancel).
The production PTY now edits the Wednesday scene's end from 02:00 to 03:00
through the inspector, returns to Timeline, verifies the nine-hour duration
and 39-hour remaining deadline, and verifies persistence after Save/Quit/Open.

Focused verification: `story-app` chronology preference/reopen test 1/1;
terminal chronology preference/UI test 1/1; production chronology PTY 1/1
(latest run 33 s). The PTY verifies Escape cancels an edit without changing
the stored endpoint, then edits and persists a replacement. The first
attempts exposed the real mode collision; the regression now covers the
failure path. No full T4 or human acceptance is
claimed. The separate P0 backup/close gate is tracked below; its latest
targeted results and residual kernel-I/O limitation are recorded there.

## Basic story chronology increment — 22 December 2026

Implementation is pushed in `c26243a8`; the expanded production PTY
acceptance journey is committed in `64fee934`. The existing
signed `StoryTime` scene model remains authoritative;
`StoryCalendarOrigin` maps Gregorian date/time values to its fictional ticks.
Date-only input is represented as a bounded whole-day interval, not midnight.
The existing Timeline keeps chronological ordering separate from manuscript
placement, now renders calendar dates and exact scene duration, and shows an
elapsed/active-deadline clock against the selected Timeline scene or an open
manuscript scene in another pane. A configurable Outliner supports story time,
scene duration and active-deadline columns. Scene chronology edits are
available in the Selected Outline Item/linked Scene Metadata inspector and in
the Analysis menu. Per-book story origin and named deadline configuration is
saved in the existing chronology project file; backup/restore carries it.
Chronology remains disabled by default and disabling it preserves all values.

Focused evidence: story-core calendar unit tests 2/2;
story-app chronology save/reopen/relocation/backup-restore test 1/1; terminal
story-clock + Outliner-column test 1/1; existing Timeline ordering test 1/1;
existing optional chronology test 1/1; production terminal UI PTY
`production_pty_story_clock_edits_calendar_chronology_and_reopens` 1/1;
`cargo check -p story-app -p writers-ide-terminal`, strict Clippy for the
affected crates, formatting, Python syntax and diff checks pass. No T4 was run.
The production journey verifies the historical origin, named Friday deadline,
Wednesday 18:00 scene, overnight duration, displayed 39 hours remaining,
explicit save/quit/reopen and persisted scene/calendar data. The larger
expanded production PTY now creates a 1958 flashback, an overnight scene, a
post-deadline scene and an undated scene alongside the Wednesday scene. It
checks chronological rendering order, 39 hours remaining, an expired deadline,
and unchanged manuscript ordering after save/reopen. This expanded PTY passes
1/1. A full three-pane/unsaved-prose reference workflow and human acceptance
remain open. Alpha UAT 200 packages the expanded PTY from exact source
`46e8898fecca2f8c60d14eb59119f745ea2a07b8`; package smoke checks passed but
the critical gate failed at its first exit-backup workflow, and full T4 was
not run. See its manifest, log and checklist. Human acceptance is pending;
implementation and automated verification are separate from it.

**Alpha 200 follow-up (`124920fd`, 22 December):** the Timeline status now
uses compact duration text (`39h`, `1h 5m`) so the required deadline value is
visible in a side-by-side pane. The production PTY was extended to open
Timeline in pane 2 while pane 1 contains unsaved manuscript text, assert both
rendered panes and the visible 39h value, Save All, quit, reopen and verify the
exact prose. The test helper now recognises a workspace title in any pane on
the shared heading row; an old active-deadline assertion was corrected to the
fixture's actual name. Production PTY passes 1/1 (48.70s); chronology unit
passes 1/1 (15.44s), strict terminal Clippy, formatting, Python syntax and
diff checks pass. Commit is pushed. Alpha 201 contains this correction, but
its 34-workflow critical gate failed at the project-close backup conflict
workflow. Package release build, synthetic samples, launch/open/clean-exit,
diagnostic, pane, prefix, relocation and checksum checks passed. Full T4 and
human acceptance are pending. This does not qualify the P0 backup/exit
workflow; see the exact package failure log.

## Alpha UAT 198 regression checkpoint — 22 December 2026

Package: `test-builds/alpha-uat-198-2e59bfe`; source
`2e59bfe44556865c20245decbaba2d0923668dcb`; `current-test` points to this
bundle. Clean isolated release build, two synthetic sample integrity checks,
launch/sample-open/clean-exit, diagnostic and pane smokes, relocation and all
package SHA-256 checks passed. Human acceptance is pending.

The 33-workflow serial critical gate is **incomplete and failed**. In the
packaging run, 9 workflows passed before the Character Reference scene-follow
journey failed to move the Navigate-menu item. The exact test passed once
alone in 25.56 s. A separate same-source gate run passed that test but failed
the 25×3 bulk-generation test's process-exit bound; that exact test also
passed once alone. Preserve both logs/results as intermittent, unclassified
failures. They are not counted as passes; the remaining gate cases are
unexecuted. T4 was not run on Alpha 198.

Alpha 193's T4 (`970435f0`: 1,640 passed, 2 deferred recursive-Scene failures,
5 ignored) remains evidence only for that exact source. Its bundle has been
removed under retention; author data is preserved separately. Alpha 198 is
not T4-qualified.

## 22 December — legacy Ctrl+/ decoding regression

The custom Character category grouping production PTY initially failed at its
first menu invocation. A metadata-only diagnostic showed the input arrived as
Ctrl+Alt+7 after Escape dismissal, rather than the usual Ctrl+7 alias. The
normalizer now maps this ambiguous encoding to Ctrl+/ only when the exact
chord is not explicitly bound by the author.

Coverage: `escape_prefixed_ctrl_slash_opens_menu_without_overriding_explicit_binding`
passes; `character_custom_category_grouping_is_discoverable_and_collapsible_through_pty`
passes against actual menu input and rendered groups; the adjacent full
character authoring PTY passes. Formatting and diff checks pass. The 33-case
critical gate stopped at the former failure and has not yet been completed on
the corrected source. Human acceptance remains pending.

Alpha 193's source revision `970435f0342abc20ce8c47900f181affbb50d0fd`
remains the exact full-T4 baseline. Its generated bundle is no longer present
at the top-level output root after retention; writable author data is
preserved at `test-builds/preserved-uat-data/alpha-uat-193-970435f`. The
durable version counter is 197, so any reissued historical-source package
must use the next monotonic UAT number rather than reuse 193.

## Structural subtree duplicate history — current working revision

Single structural subtree duplication now enters the existing persistent
structural-history stream in the same SQLite transaction as the duplicate.
Ctrl+Z archives the copied Section/Chapter tree, copied Scenes and copied
structural prose units as one operation; Ctrl+Y restores the same identities.
The operation records initial content hashes and parent/position snapshots;
Undo refuses if copied manuscript text, placement or descendants changed.
Schema migration 73 adds copied prose-unit snapshots and keeps the existing
verified pre-upgrade backup path. For safety, branches rooted under a Scene or
containing structural items under Scenes are not journalled by this route.

Evidence: the focused storage test verifies Section + Chapter + Scene + owned
Section prose through reopen, Undo and Redo, then verifies Undo refuses to
hide prose edited after copying. The production Outline PTY duplicates a
populated Section (including owned Chapter prose and Scenes), uses Ctrl+Z and
Ctrl+Y, quits and reopens, and verifies copied and original content. Schema 73
upgrade backup test passes. `cargo test --locked -p story-storage` passes
208/208 (221.05 seconds). The production 25-Chapter × 3-Scene batch-generation
Undo/Redo journey passes 1/1. Strict Clippy for `story-storage`, `story-app`
and terminal, format, diff and PTY Python syntax checks pass. Human acceptance
is pending. Multi-selected top-level copies remain separate storage
transactions and Undo currently treats each copied structural root as its own
step; atomic one-step history for a mixed multi-selection and Scene-root
duplication remain incomplete. This source is after Alpha 197; no package or
T4 qualification yet.

**Selected structural multi-duplicate follow-up (`c3b1cf5e`):** when a
multi-selection consists entirely of structural roots, duplicate histories
are combined into one guarded structural creation. A single Ctrl+Z retires
all copied roots, descendants, Scenes and prose documents; Ctrl+Y restores the
same identities. The history merge refreshes root positions after sibling
insertion and recalculates affected parent budgets. Storage test
`selected_structural_duplicates_share_one_undo_and_redo_operation` passes;
the production mixed Section/Chapter/Section Ctrl+C/V + Duplicate + one
Ctrl+Z/Ctrl+Y + save/reopen workflow passes 1/1. After this change the full
`story-storage` crate passes 209/209 (216.91 seconds); `story-app` passes
100/100 (102.12 seconds). The injected later-copy-failure application test
also passes, confirming earlier copies remain recoverable. Strict affected-
crate Clippy passes. Copy creation still uses
per-root transactions with recoverable rollback if a later copy fails;
grouped history applies only to all-structural selections. Multi-selected
Scene roots and mixed Scene/structural selections do not share one Undo step.
Human acceptance and full critical/T4 qualification remain open. This change
is committed and pushed but not packaged.

## Alpha UAT 197 — exploratory package; critical gate incomplete — 22 December 2026

Alpha 197 packages exact pushed revision `5e7100b28f776705dc59685d6f052be4dcdbed26`
at `test-builds/alpha-uat-197-5e7100b`; `test-builds/current-test` points to it.
Fresh-project schema bootstrap now applies migrations 1–72 and their version
records in one SQLite transaction. The affected `story-storage` T3 passed
206/206; strict Clippy, formatting and diff checks passed; the exact failed-
backup close PTY passed twice in the warm local build. The 33-workflow critical
gate ran workflow 1 successfully and stopped on workflow 2 before input: the
terminal process was in `D` state waiting in `jbd2_log_wait_commit`, with a
blank screen at the 15-second readiness bound. This is unresolved I/O/load-
sensitive evidence, not a full critical-gate or T4 pass. The failure log is
included in the bundle. Release build, sample integrity, launch/sample-open/
clean-exit, diagnostic, pane and prefix smoke, relocation and checksums passed.
Human acceptance is pending.

Alpha 196 remains the previous 33/33 critical-gate checkpoint; its result
applies only to its exact older source. The packaging checklist append fix is
included in Alpha 197's generated checklist path.
## Publication default correction — 22 December 2026

New publication profiles now hide Section and Scene headings while showing
Chapter headings, as approved in the Alpha 167 UAT requirements. Heading
visibility remains independent of manuscript content and per-item overrides.
Regression evidence: `story-document` passed 49/49, including a rendered
default-output test proving Section/Scene titles are suppressed while Chapter
titles and prose remain; the actual Publish-menu profile test and production
heading/TOC PTY passed. Human acceptance is pending. Alpha 193 remains the
immutable T4 baseline at `970435f0342abc20ce8c47900f181affbb50d0fd`; this
correction is later source and is not included in that package.

## File-dialog location persistence — 22 December 2026

The shared last-used file-dialog directory now persists in the project session
snapshot and is restored only when the saved path still resolves to a
directory. Navigation changes checkpoint the session; stale paths fall back to
the dialog's normal starting directory. The production state/reopen regression
passes, along with the image-insertion production PTY. Strict terminal Clippy,
format and diff checks pass. Human retest remains open.

## Critical gate rerun classification — 21 December 2026

The first post-change gate run stopped at a transient three-pane menu-open
failure; that journey passed twice in targeted reruns and passed in the next
gate run. The next gate run stopped at the multi-Scene copy case because its
expected count was accidentally changed while extending a separate structural
copy test; the actual message correctly said two. Restoring the expectation
made the failing PTY pass 1/1. The 33-case critical gate remains incomplete
until rerun against the corrected expectation. On `4421aa257b4b15dc2d1861140dc8ba0d864abae2`,
the next serial run passed the first nine workflows, then the Character
Reference workflow failed before its product assertions: the shared PTY menu
helper did not observe any rendered menu after sending Ctrl+/. The exact
workflow passed in an immediate isolated rerun (1/1, 14.53s). This is an
intermittent gate failure, not a confirmed Character Reference defect; the
complete 33-case gate remains unqualified on this revision. Full output is
`/tmp/wide-critical-4421aa25.log`.

## Selected-text Scene split production coverage — 21 December 2026

The existing Edit-menu production journey for splitting a Scene with selected
text as the new Scene title passes 1/1 (11.86s), including save, quit, reopen,
exact prose and ordering checks. It is now in `tools/test_critical_regressions.sh`;
the complete critical gate has not yet been rerun with this addition.

## Test-only close workflow synchronization correction — 21 December 2026

The full terminal unit tier on the pre-correction worktree completed 836/846
passed, 6 failed, 4 ignored. Five failures were stale assertions that did not
wait for the now-asynchronous safe project-close transition; the sixth cleanup
assertion rejected verified migration-backup artifacts in its isolated test
staging root. The tests now await completion and clean only their thread-scoped
`/tmp` fixture. All six failing tests pass individually in serial reruns.
This is targeted test-harness evidence, not a full-suite pass; the terminal
unit suite has not been repeated. No production code was changed for this
correction.

## Current P2 authoring usability increment — multiline caret and typing-format status

Multiline synopsis/metadata/character editors now render a high-contrast block
caret at the insertion position, including at an empty field or end of line.
The main authoring status line shows the active insertion style (for example
`[B]`, `[B I]`, or `[plain]`) while an authoring editor is focused. Existing
formatting state is unchanged; the indicator reflects the pane-local state.

Verification on the working revision: formatting and diff checks pass; focused
cursor-render unit test passes 1/1; production PTY active-format toggle/persist
journey passes 1/1 (12.06s); multiline synopsis clipboard journey passes 1/1
(7.12s); strict terminal Clippy passes. No full critical gate or T4 was run for
this bounded UI change. Human acceptance is pending.


**Current implementation increment (21 December 2026):** The Outline
Duplicate command honours Ctrl+Space multi-selection for Scenes, Chapters and
Sections, pruning selected descendants when a selected ancestor already
contains them. This reuses the existing subtree duplication services and
stable identities. The production PTY selects two Scenes, performs Ctrl+C/V,
invokes Duplicate through the command palette, then reopens and verifies six
scenes and copied prose. Focused PTY: 1/1 (7.83s); the structural subtree
journey duplicates two selected Sections and verifies six root items and
copied descendants after reopen (1/1, 7.64s). Strict terminal Clippy and
format/diff checks pass. **Partial at that checkpoint:** multiple roots still
duplicated sequentially and were not atomic on an I/O error; batch
duplication Undo/Redo was outstanding. The later `c3b1cf5e` follow-up above
groups history for all-structural selections. Human acceptance is open. The
serial production critical gate passes all
32/32 workflows after the duplicate implementation and Scrivener PTY startup
readiness correction. One preceding gate run failed at Scrivener menu entry;
the isolated case and repeat full critical gate passed after the harness
waited for the rendered initial-project saved state. The failure is classified
as PTY startup synchronization, not a confirmed import defect. No T4 or human
acceptance is claimed.

**Cross-parent movement history increment (21 December 2026):** Structural
Move Earlier/Later, Move To and promote/demote now journal before/after
membership for both source and destination sibling sets. Ctrl+Z and Ctrl+Y
restore the parent and mixed sibling ordering together; replay rejects a
membership or position conflict atomically. A storage test verifies parent,
descendant Scene identity and ordering across reopen/undo/redo. The production
cross-Section PTY verifies rendered placement after the actual Shift+Down,
Ctrl+Z and Ctrl+Y sequence; it passed 1/1 (9.18s). `story-storage` T3 passed
206/206; strict Clippy for story-storage, story-app and terminal passed.
Collective cross-parent movement remains outstanding. Batch duplication/copy
paste still use per-root transactions, and conversion undo/redo remains
outstanding. Human acceptance is pending.

**Packaging gate setup correction (21 December 2026):** The first Alpha 195
attempt failed before its close-backup assertions because that PTY had not
suppressed first-run onboarding; the rendered screen was the Welcome chooser,
not the project. Adding the lifecycle test to the existing onboarding-dismissal
setup made the exact test pass 1/1 (6.04s). A rendered readiness check remains,
so the workflow now fails with a useful screen snapshot if the project does
not open. This was a test setup defect, not a reproduced close/backup
application failure. The full critical packaging gate must still pass before
Alpha 195 can publish.

The same gate then failed a different delayed-close PTY before menu input with
an empty terminal screen. Its focused non-debug rerun passed 1/1 (3.56s), and
a diagnostic-mode rerun also passed. The test now waits for the opened Scene
before interacting and records the child `/proc` state if startup remains
blank. Treat this as an unresolved intermittent startup/PTY condition until
the exact gate passes; do not claim the P0 close workflow or gate is qualified
from these focused passes.

**Current implementation checkpoint (21 December 2026):** Selected Outline rows
(Scenes, Chapters and Sections) move one sibling position as a group through
Shift+Up/Down, preserving selected order and mixed sibling identities. Schema
72 stores persistent before/after snapshots; one Undo/Redo transaction is
available while no intervening structural history exists, and conflicting
membership or ordering changes are rejected atomically. Focused storage
reopen/Undo/Redo and production PTY tests pass 1/1 each. The production
workflow was added to `tools/test_critical_regressions.sh`; full critical gate
has not yet been rerun after the latest single-row history follow-up. Full
`story-storage` T3 passes 205/205 with four threads, including
migration/back-up regressions. The single-Scene production PTY passes 1/1
(6.37s), and is included in the gate. Changes are pushed but not human
accepted. Cross-parent collective movement and one-step history for
duplication, conversion and explicit Move To remain outstanding.

The base increment is pushed at `800effe2`. Full `story-storage` T3 passed
205/205 and the serial 31-workflow critical production gate passed 31/31 on
that revision. A follow-up routes ordinary single Scene/Chapter sibling moves
through the same persistent history path; a new single-Scene Ctrl+Z/Ctrl+Y
PTY passes, as does the existing cross-parent movement PTY. This follow-up is
pushed as `ae5cc163`; the complete critical gate has not yet been rerun after
it (the latest complete result remains 31/31 on `800effe2`).

**Current implementation increment (21 December 2026):** Alpha 167-27's
one-step Undo/Redo for generated bulk Chapter/Scene batches is implemented in
the current uncommitted worktree. A schema-71 migration journals logical
batch history and creates a verified project backup when upgrading schema 70.
Storage T3 passed 202/202 before the last additional-child safety guard;
focused tests for that guard, migration backup, prose protection and the real
25×3 Ctrl+Z/Ctrl+Y production PTY pass. This increment is not yet committed,
packaged or human accepted. Do not mark general atomic Undo/Redo complete:
movement, duplication and subtree conversion remain without equivalent
single-operation history coverage.

**Collective Outline clipboard follow-up:** Ctrl+C/V now uses all visible
pane-local Ctrl+Space selections of Scenes, Chapters and Sections, pruning a
selected descendant when its ancestor subtree is also selected. Clipboard
copy remains in Outline context; the normal manuscript clipboard path is
unchanged. Production PTYs verify copying two selected Section subtrees and
two selected Scene documents, with fresh identities, descendant content and
exact prose checked after reopen. A focused unit preserves cursor-item
fallback when no bulk selection exists. These focused tests pass and the
new Scene case is included in the critical production gate. Multi-subtree
paste uses existing per-root duplicate transactions sequentially; it reports
a partial result if a later copy fails rather than claiming batch atomicity.
Human acceptance remains pending.

**Current regression-qualified application source:**
`970435f0342abc20ce8c47900f181affbb50d0fd` (Alpha 193). Full serial T4 on
that exact source completed with 1,640 passed, 2 failed and 5 ignored. Both
failures are recursive-Scene PTYs outside Beta 1 scope per #120; they remain
reported failures, so T4 is complete but not green. See the dated result and
full log `/tmp/wide-t4-970435f0.log`.

**Latest UAT snapshot:** Alpha 194, source
`e6098994898d6a06b94996d92df56ac5542ccea9`, at
`test-builds/alpha-uat-194-e609899`; `test-builds/current-test` launches it.
The serial critical T2 gate passed 27/27 workflows and package build, sample
integrity, launcher, clean-exit and checksum checks passed. T4 was not run on
this revision; human acceptance is pending. Alpha 194's generated manifest
still says 19 where the actual gate ran 27; the package is immutable and the
generator correction is being committed for subsequent packages. Alpha 193
remains the exact full-T4 baseline and is also retained.

**20 December targeted recheck on current source:** The P0 discard-baseline
unit, baseline-restoration PTY, failed-exit-backup choice PTY, failed-close-
backup Cancel/override PTY, external-conflict quit/close PTYs, and combined
external-conflict plus Scratch-discard recovery PTY all pass. Clipboard
bracketed-paste PTY, four importer format tests (Markdown/Org, DOCX/ODT, RTF,
HTML/HTM), shared-dialog filter unit and rendered format-guidance unit pass.
These are focused checks, not T4 or human acceptance. Binary `.doc` remains
unsupported; host clipboard translation remains terminal-dependent.

## Historical full T4 baseline — 21 December 2026

The complete serial workspace + production-terminal T4 ran against exact
committed revision `82eebe6683eba7207cbfc35a1bcb3dccf3c467a2` in an isolated
checkout. Command: `cargo test --locked --workspace -- --test-threads=1`.
All phases completed; the command exited 101 after 6,641 seconds of suite
time (about 1 h 51 m). Aggregate: **1,621 passed, 19 failed, 5 ignored, 0
measured, 0 filtered**. Terminal unit tests: 836 passed, 0 failed, 4 ignored
(840 total). Production PTY tests: 236 passed, 19 failed, 1 ignored (256
total). The ignored PTY requires the private Arrowmaking fixture. Full output:
`/tmp/wide-t4-82eebe66-retry.log`. This is a completed but failed T4, not
release qualification.

### Historical coverage map

This register is the durable crosswalk. `UAT_ALPHA_167_RECONCILIATION.md`
retains the Alpha 167 finding-level references; issue #105 retains the
historical UAT record (229 comments at this checkpoint). Representative
automated protection and current gaps:

| Area and references | Representative tests | Current qualification / gap |
|---|---|---|
| Project save, conflicts, discard, backup, recovery (#105, #124; #37, #38, #41, #59, #70, #79) | `project_save_from_scratch_and_discard_after_autosave_preserve_explicit_state_through_reopen`; failed-backup and external-conflict PTYs | Scratch discard/reopen and Save All external-conflict PTYs targeted-pass on the current worktree. Byte preservation across all exit/backup combinations still needs integrated qualification. |
| Panes, buffers, focus, clipboard (#105 167-01–07/39; #76, #77, #79, #117, #124) | three-pane journey, split-independent scenes, internal clipboard/reference | Three-pane, clipboard and split-independent-scene PTYs targeted-pass. Pane numbering/layout and cross-activity combinations remain incompletely covered. |
| Outline hierarchy/operations (#105 Alpha 108–192; #89, #109, #111, #113, #114, #120) | bulk hierarchy, movement, subtree, B33 conversion, continuous editing | Continuous-outline PTY passes after checking inspector identity instead of a non-selection tree marker. Two recursive-Scene PTYs fail but are explicitly deferred; retain and classify without expanding Beta 1. |
| Manuscript editing and formatting (#105 128-005–009/167-37; #43, #48, #56, #58, #81, #92) | mouse selection, Find/Replace, format, split/merge, save/reopen | Mouse-selection PTY now passes. Combined formatting/state-leak workflows still need qualification. |
| Characters and narrative entities (#105 Alpha 130–167; #121) | character profile/matrix author journey and persistence | Prior human acceptance includes relationship editing/matrix navigation; wider cast grouping, filters and activity-layout cases remain pending. |
| Proofreading (#105 167-39/44; #33, #79, #124) | source-follow, stale-anchor, correction/reopen, Escape PTYs | Spell Check first/next finding, replacement, Escape and persistence PTY passes after clearing Cargo-inherited `NO_COLOR` from that color-asserting child. Human acceptance remains pending. |
| Import and publication (#105 167-36; #53, #67, #73, #93, #124) | Scrivener import/edit/reopen/compile; DOCX output inspection; image/EPUB PTYs | Scrivener first-Save/edit/reopen/compile and DOCX compile PTYs targeted-pass after safe Save As location and expectation corrections. Binary `.doc` remains unsupported. |
| Menus and discoverability (#105, #106, #108; #37, #44, #76, #77, #83) | tutorial/menu, command dispatch, rendered menu/dialogues | Tutorial and structural Synopsis PTYs pass after removing an obsolete menu-footer precondition; command palette and other workflow gaps remain. |

### T4 failure inventory and focused follow-up

The baseline's 19 failing production PTYs are now classified. Seventeen have
passed their focused production rerun on the current worktree; the two
`nested_scene_*` failures concern recursive Scene descendants explicitly
outside Beta 1 acceptance in #120. The Spell Check failure was a test-harness
environment defect: Cargo supplied `NO_COLOR=1`, so Crossterm correctly
suppressed ANSI colors while the test asserted a yellow SGR. The
`spell_check_from_review_can_correct_and_reopen_the_open_document` wrapper now
removes that variable, and the complete production workflow passes 1/1,
including first/next finding highlighting, replacement, Escape and persisted
text. Renderer/frame tests also assert the pane-local highlight remains
revision-bound and visible while the activity retains focus.

Other focused follow-ups include the Research empty-list render crash (fixed
by safe empty selection clamping), Scrivener first-Save routing away from the
source package, and several PTY expectation corrections for menu recognition,
Save As interactions, visible content/selection and output path. The
Scrivener journey now snapshots every synthetic source-package file before
and after import and verifies byte-for-byte equality. Do not classify the
entire baseline as a test issue: these targeted runs do not rule out other
application regressions.

Seventeen of nineteen baseline failures pass individually; the two
recursive-Scene tests are retained and classified as explicitly deferred.
No full T4 has yet run against these worktree corrections. Exact prior full
output remains `/tmp/wide-t4-82eebe66-retry.log`; current tests are uncommitted
and the current-source aggregate is not qualified. Human acceptance is
unchanged.

**Additional targeted recheck on `fe15d3ff`:** Production PTYs pass for
explicit choice after failed exit backup (1/1), project-close backup failure
with Cancel/override (1/1), external-conflict no-save quit and project close
(1/1 each), external conflict plus Scratch discard/session recovery cleanup
(1/1), normal verified backup before exit (1/1), and normal verified backup
before project close (1/1). Bracketed desktop paste into a manuscript and multiline Synopsis
internal clipboard copy/paste pass (1/1 each). The Open Text/Import Document
filter unit and HTML/DOCX import staging units pass (1/1 each). These are
targeted checks only; no full T4 or human acceptance is claimed. Legacy `.doc`
has no parser and remains unavailable; Shift+Insert terminal-host behavior
still requires author UAT.

**Import-filter correction (`0afce62d`, followed by `c83a9e46`):** Import
Document now uses the importer's own extension-to-format mapping instead of
maintaining a second dialog-only list. Open Text File uses the text parser's
mapping for its intentionally narrower text/Markdown/Org formats. All 49
story-import tests pass, including case-insensitive coverage and explicit
rejection of legacy `.doc`; focused terminal filter and HTML/DOCX preview-import
tests pass 1/1 each. Human acceptance is pending; `.doc` parsing remains missing
functionality.

**Current-source B33 recheck (`6b6125c8`):** Production Linux PTY direct
Scene/Chapter conversion round trip passes 1/1 (41.87s), and populated
Section/Chapter subtree conversion round trip passes 1/1 (28.11s). Both
exercise author-facing Outline commands and persisted reopen state. Human B33
acceptance and full T4 remain open.

**Current-source B31 recheck (`6b6125c8`):** Production Edit-menu Scene split
passes 1/1 (19.69s) with both generated documents verified after reopen.
Selected adjacent-Scene merge passes 1/1 (20.28s), including metadata
resolution, session Undo/Redo, and persisted result after reopen. These focused
journeys do not establish non-adjacent merge support, human acceptance, or T4.

**Current source after Alpha 190:** Commit
`ef0b1fc4f5f033fe231c0563cecbc88cd0a80109` is the packaged source (implementation commit
`a761a43e8e71728733695f20f613a5c6a4d31900`). Ctrl+Space-selected
Sections/Chapters can now toggle publication inclusion for their descendant Scenes and prose in one transaction; mixed
stale selections roll back atomically. The new production PTY selects two
Section branches, toggles inclusion and verifies persisted Scene/prose state
after reopen, checking the exact scene and container prose bytes as unchanged.
The previous scene-only bulk inclusion PTY still passes. The
pane-local selection and storage atomicity tests plus strict Clippy pass. This
addresses inclusion routing only; it does not claim every bulk Outliner
command consumes structural multi-selection. The production PTY now selects a
Section and a Chapter together, confirming both structural row types. No new
UAT package, T4 or human
acceptance is claimed. The current-source production Spell Check PTY also
passes next-finding yellow highlighting and Escape cleanup for two findings.

**P0 Scratch discard follow-up (20 December):** the combined project-discard
then Scratch-discard exit now removes both discarded drafts from session
recovery. The prior path exited without replacing the session checkpoint,
allowing explicitly discarded Scratch text to return on reopening. A focused
unit and the production Scratch save/discard/cancel PTY pass; the PTY verifies
the saved manuscript remains unchanged and discarded Scratch text is absent
from `session.json`. A second production PTY combines external manuscript
conflict, cancelled Quit, dirty Scratch, both discard choices and final Quit;
it asserts the external file is unchanged and neither discarded draft remains
in session recovery. Formatting, diff and strict terminal Clippy pass. Human
acceptance and the release T4 gate remain open.

**Controlling scope:** GitHub issue [#120](https://github.com/rdearman/WritersIDE/issues/120), supplemented by the author-approved amendments in [#105](https://github.com/rdearman/WritersIDE/issues/105), [#121](https://github.com/rdearman/WritersIDE/issues/121), [#3](https://github.com/rdearman/WritersIDE/issues/3), and the 28–29 December v1.0 scope reinstatement. This register does not change scope. Recursive Scene descendants and B22–25, B29–30, B32 (except B31/B33), B34, B37–39, B41–43, B45, B47–51 except the narrowly authorized basic image insertion, B53–55, B58, and B61–66 remain deferred from the immediate Beta 1 subset; original v1.0 requirements are reinstated unless the author explicitly reclassifies them. B60 optional AI is retained and uses B67. B67 external plugin architecture is an added mandatory v1.0 requirement.

**Alpha 186 follow-up (20 December):** Import Document now reuses the shared
`inspect_manuscript` staging service and filters case-insensitively to handled
TXT/text, Markdown, Org, DOCX, RTF, ODT, HTML/HTM, and EPUB files. HTML/HTM is
plain-prose extraction with explicit fidelity warnings; legacy binary DOC
remains unsupported and is excluded. Existing DOCX/RTF/ODT/EPUB paths are now
available in the terminal preview/import flow, but complete fidelity and
human acceptance are not established. Focused importer (48/48), terminal HTML
and DOCX preview/import, and filter tests pass. In focused multiline synopsis
editing, Ctrl+C/X/V now route to the active field rather than the global
manuscript command; a production PTY verifies copy/paste and persisted text.
For manuscript editing, Ctrl+V still inserts WIDE's internal clipboard, while
terminal host paste commonly uses Shift+Insert or bracketed paste. Human
terminal-specific behavior remains open. The P0 conflict-safe explicit
no-save exit PTYs also pass; human acceptance remains required. Outliner structural selection is
visible and pane-local but not consumed by every bulk command. These are
targeted checks, not T4. See handover and known issues.

**P0 discard/recovery follow-up:** explicit Quit Without Saving and Close
Without Saving now replace the session checkpoint without discarded
manuscript or assembly recovery, while retaining separate Scratch recovery.
The production conflict/backup-failure PTYs assert the discarded local draft
is absent from persisted session JSON; a focused unit verifies project-draft
removal and Scratch retention. Both PTYs and the unit pass. This closes the
stale-draft resurrection path under automated checks only; human acceptance
remains open.

**P0 safe restore follow-up (20 December):** focused testing found that the
prior no-save path also left a WIDE-written, uncommitted project version on
disk when no external conflict existed. Explicit discard now attempts the
normal conflict-checked restoration of the last explicit baseline. If
restoration is refused, the exit remains non-blocking, preserves external
disk versions, and removes this project's transient recovery from session
state where safe. The previously passing conflict/backup and Scratch PTYs
still pass, as do the unit checks for baseline restoration and external
conflict refusal. A new production PTY verifies that an autosaved working
version returns to the last explicit baseline after Quit Without Saving, even
with an unsafe backup destination configured. Human acceptance remains open;
this does not claim T4.

**#124 hierarchy UAT follow-up:** production PTY `nonprimary_outline_insert_shortcuts_mutate_and_reopen_the_tree` passes with real xterm Alt+Shift+Insert input after correcting a stale assertion that expected a Section under a Chapter (disallowed by the approved hierarchy); it verifies insertion at the Chapter's parent and following order. `outline_move_earlier_later_crosses_sections_and_persists_through_the_pty` passes with Shift+Arrow movement across Sections and reopen. This clarifies current automated behavior but does not pass the human Alpha 185 report; author retest remains open.

**Previous package record:** Alpha 190 was an earlier package checkpoint. Alpha 208 is current; see the checkpoint above and the development handover.

**Current source follow-up for Alpha 185 (#124; packaged in Alpha 188 and
continued after Alpha 189):** The P0 exit trap is corrected for explicit
no-save exit and close. Explicit discard restores the last explicit baseline
when storage conflict checks permit it. On external-file divergence, it
leaves conflicting project files untouched, skips another backup, clears
discarded manuscript/assembly recovery where safe, and still allows exit.
This does not weaken normal save conflict checks.
Focused unit and production PTY tests verify the conflict plus rejected backup
path, discarded-draft removal from session recovery, and byte-for-byte
external file preservation. Spell Check Up/Down
now follows each finding in the source pane while retaining activity focus;
central activity dismissal removes its transient highlight from every pane
showing that source buffer. Unit and production PTY evidence verifies the
second yellow finding and Escape cleanup. Alpha 188 packages this source;
human acceptance and full T4 remain pending. #124's Alt+Shift+Insert, cross-parent
Shift+Arrow, Ctrl+Space multi-selection and hierarchy-ownership indentation
findings remain open.

**Alpha 167-09 dossier values / #121 Gender (working increment after `4421aa25`; human retest pending):** The existing shared typed Gender metadata field is now an editable first-class Character profile row near the top of the inspector. Custom metadata values render inside their editable dossier row at all pane widths. Focused unit coverage passes; production Character and three-pane author journeys pass with exact reopened goals, company metadata and scene association. One character PTY group's stale field-count expectation was updated to assert the new visible content, then the affected workflow passed 1/1. Strict terminal Clippy, format and diff checks pass. Full critical gate/T4 and human acceptance remain open.

**Alpha 167-11/12 shared multiline field editor (Alpha 184; human retest pending):** Synopsis, long metadata and character dossier fields now share visible Shift+Arrow selection and field-scoped Ctrl+Z/Ctrl+Y text history. The production Character PTY verifies multiline copy/cut, undo/redo, replacement, and saved/reopened final dossier text; a unit verifies highlighted selection and field-history isolation. The adjacent synopsis paragraph/save test passes. Targeted only; T4 and author acceptance remain open.

**Alpha 167-34 shared file-dialog location (implementation verified; human retest pending):** All file-browser workflows now use the same last-used directory, updated on navigation and preserved when the dialog is cancelled. The directory is saved in the project session and restored after reopening WIDE. The focused state/handler regression verifies Open Text File → Insert Picture → Save Buffer As reuse, persistence across an application reopen, and safe fallback when the remembered directory is missing. Production Insert Picture PTY navigates to a nested Pictures folder, cancels and reopens the dialog at that location before importing. Human acceptance, T4 and non-Linux terminal verification remain open.

**Latest pushed implementation (`5c0a596e69de63e4872fe8bd5a6b793025eaeaf6`):** Corrects scene-context resolution across panes. Scene Metadata now honors the selected Outline scene rather than choosing the first editor, and empty Editor panes are excluded as manuscript sources. The same resolver is used for Character Reference. Focused production PTYs pass for selected Outline metadata (1/1), linked metadata pinning (1/1), nested/shared-origin Grammar (2/2), and Character Reference (1/1); the resolver unit passes 1/1. Strict terminal Clippy, formatting, Python syntax and diff checks pass. Alpha 179 packages this revision; human retest remains pending. This is not T4 or acceptance.

**Alpha 178 packaged correction:** source `13502602064b53e4624275993dc3825b1d79e391` shares the pane-owned Revision diff projection between active and inactive rendering. The focused inactive TestBackend regression, production snapshot compare/selective-restore PTY, and Spell Check origin PTY across side-by-side Pane 2 and top-to-bottom Pane 3 pass. Package integrity and launch smokes passed. No T4 or human acceptance is claimed.

**Analytics inactive-pane correction (Alpha 175):** Focused and inactive Analytics share report construction; selection-readability snapshots are resolved from the corresponding registered pane. Inactive rendering uses pane-local selected report, expansion, scroll and result-focus state. TestBackend renderer coverage and the adjacent selected-passage readability unit test pass (1/1 each); strict terminal Clippy, formatting and diff checks pass. This is not production PTY, T4 or human acceptance; see the Alpha 175 checklist retained in its package.

**Other registered inactive workspaces (Alpha 176):** Dashboard, Plot Grid, Timeline, Revisions, Assemblies and Planning Boards now render project-backed content in the shared inactive-pane dispatcher instead of generic placeholder text. A focused TestBackend workflow exercises all six while Editor owns focus (1/1). Human interaction/layout acceptance and T4 remain open; the UAT checklist specifies retest steps.

**Revision diff in an inactive pane (Alpha 177):** The inactive Revisions view renders the selected snapshot's diff from that pane's own snapshot, scene, selected hunk and scroll state. A focused TestBackend test confirms the snapshot title and removed/added text remain visible while Editor owns focus (1/1); the existing production snapshot compare/selective-restore PTY passes (1/1, 12.91 s). Strict Clippy, format and diff checks pass. This is targeted Linux evidence, not T4 or human acceptance; see the Alpha 177 checklist.

**Reference Library inactive pane (unpackaged local milestone):** Common inactive rendering previously substituted generic placeholder text for registered Reference Library panes. A pane-ID-based renderer now displays each pane's selected source document and annotations. TestBackend identity/rendering/session regression passes 1/1 and production split/focus/switch/save/exit PTY passes 1/1 (12.53s). Strict Clippy, formatting, script syntax and diff checks pass. Human acceptance and T4 remain pending; Alpha 172 predates the correction.

**Research, Issues and Story Bible inactive panes (post-Alpha 173 source):** These views previously fell through to generic placeholder content beside another focused workspace. The shared inactive renderer now builds list projections from project records and uses pane-local selected rows. Focused TestBackend regression renders all three views while Editor retains keyboard focus (1/1); strict Clippy, formatting and diff checks pass. Alpha 173 predates this change; production package and human verification remain pending.

The packaging script now stamps each future `KNOWN-LIMITATIONS.md` with the exact candidate revision, build time, T4 disposition and human-acceptance status before the source-maintained notes. Alpha 166 remains immutable and retains its older source note; this correction will first appear in a later numbered bundle.

**Pane rendering correction (`2324bb69`, `71497073`, `dcae64e4`):** The two duplicated inactive-pane dispatch paths omitted the Relationship Matrix and character-associated-scenes views, and matrix selection sometimes came from the focused-pane alias. A common registered-pane renderer now serves both pane-layout paths for editor projections, continuous editing, external files, metadata, Outline, Cards, Search, Characters and Character subviews. The TestBackend matrix regression passes, and the production Character authoring PTY (1/1, 45.72s) verifies the inactive matrix after focus transfer and completes relationship save/reopen. Alpha 172 contains the consolidation. This is targeted automated evidence; broader pane/activity layouts, T4 and human acceptance remain open.

**Pane-render production regression (`46dd9da3`):** The Character workflow PTY splits the matrix from a second scratch pane, transfers focus, confirms the matrix and relationship remain visible in the inactive pane, then closes the test pane and verifies the existing save/reopen workflow. Alpha 172 packages this correction and the shared renderer. Human acceptance remains open.

The shared renderer also passes the production two-editor shared-buffer Grammar workflow (1/1, 22.56s) and the editable three-pane manuscript/Characters/Scene Metadata persistence workflow (1/1, 42.50s). These are focused Linux PTY regressions, not full pane/activity coverage or human acceptance.

**Inactive pane rendering consolidation (current local increment):** `draw_manual_pane_layout` and `draw_inactive_workspace_panes` previously duplicated registered-workspace dispatch and generic rendering, which had allowed Character Matrix and associated-scenes subviews to fall through inconsistently. Both now call one pane-ID/source-key-based inactive renderer, including shared editor projection, continuous-editor viewport, external-text rendering, scene metadata, Outline, Cards, Search, Character, matrix and associated-scenes views. The focused relationship-matrix TestBackend regression passes 1/1 through the consolidated path; the production Character authoring PTY passes 1/1 (45.72s), including inactive matrix visibility after focus transfer and persisted relationship state. Strict terminal Clippy, format and diff checks pass. This is targeted automated evidence only; broader activity/layout matrix, T4 and human acceptance remain open. Alpha 171 predates this local increment.

**Alpha 167 UAT reconciliation:** all 45 findings (30 P1, 15 P2) from the three author reports are itemised with separate human, automated and unresolved states in [`UAT_ALPHA_167_RECONCILIATION.md`](UAT_ALPHA_167_RECONCILIATION.md). Explicit Alpha 167 passes are recorded there as narrowly scoped acceptance only. The reports reveal common pane/render/activity, shared field editor, structural-selection/undo, challenge lifecycle and proofreading source-revision workstreams; no release scope was reduced. Current-source automation does not close the author's acceptance gates.

**Alpha 167 shared-buffer Grammar origin correction:** pushed as `3ff23ee4`. Current implementation prefers the temporary activity's originating author pane when two panes display the same scene buffer. Production PTY starts Grammar from Pane 2, verifies Escape returns there, applies a shared-buffer correction visible in both panes, and checks it after reopening (1/1, 23.85s). This targeted test does not yet establish yellow highlight rendering, stale-finding rebasing, other layouts or human acceptance.

**Alpha 167 Spell Check source-follow correction (`b49a0dc2`, not yet packaged):** Spell Check follows findings into the originating manuscript pane while retaining activity input focus. Diagnostic highlighting and source scrolling are pane-local; a finding no longer overwrites the manuscript pane's ordinary cursor or selection. Unit tests verify the original cursor/selection survive, the activity retains focus, the source highlight range is correct, and Escape preserves author panes. The shared-buffer production PTY verifies yellow rendering, source Pane 2, review Pane 3, focus cycling, Escape restoration and unchanged manuscript after reopen. Grammar Escape and Thesaurus replacement/reopen PTYs also pass on the corrected source. The spell PTY clears inherited `NO_COLOR=1` for its explicit yellow-color assertion and recognizes xterm indexed yellow. This is targeted Linux automation, not human acceptance; broader layout/lifecycle coverage, T4 and author retest remain open.

**Alpha 167-44 Grammar re-anchor correction (`2140740f`; included in Alpha 180):** Findings retain same-line context around exact source text. Saved edits re-anchor only if text/context uniquely resolve; ambiguous or missing source is refused. Undo/Redo refresh uses the same resolver. The production line-delete-above journey now passes and confirms the corrected manuscript after reopen. Multi-finding Undo/Redo and human acceptance remain unverified, so 167-44 remains partially automated rather than closed.

**Alpha 167-35 semantic image removal:** A production PTY exposed that Delete at the beginning of a rendered image placeholder selected a zero-width generated source anchor, resulting in “Delete: no changes needed.” Delete/Backspace now map a selected rendered image grapheme back to the complete semantic image source range. The focused unit verifies atomic Backspace and Delete removal; the production image-picker workflow verifies selection + Delete, unselected Delete, undo, normal save, attachment preservation, and EPUB/DOCX image compilation (1/1). Human retest is pending in Alpha 182.

**Alpha 167-37 repeated Enter search navigation:** The non-replacing Find panel now retains the active query/options/scope signature from incremental search. Enter advances to the next result, wraps, and reruns from the first match if search inputs change. Focused unit and production PTY tests pass, including persisted unchanged manuscript text. Human retest is pending in Alpha 182.

Follow-up production journey now covers 167-44's exact edit sequence: run Grammar on `Preamble.\nThey is ready.`, delete and save the preceding line through the Editor, apply the pending finding through the focused Grammar pane, save, exit and reopen. The reopened source contains exactly `They are ready.` and the second Scene is unchanged. The focused source unit and this PTY pass 1/1 each; the four current Grammar source/origin PTYs pass 4/4. This verifies one unambiguous saved line-shift case only. Ambiguous edits, multi-finding Undo/Redo and author acceptance remain open.

Pane visibility follow-up: the shared-buffer and nested top-to-bottom Grammar PTYs now transfer keyboard focus to the originating Editor and assert the unfocused Grammar pane still displays its selected finding and suggestion, then restore Grammar focus and complete the existing correction/reopen workflow. Both production PTYs pass (2/2). This covers two layouts and source identities; it does not establish all workspace combinations or human acceptance.

**Current-source pane-menu follow-up (`55da6940`):** the View menu previously
filtered Pin Reference Pane and Open Scene Metadata using only the app-wide
workspace value. In a multi-pane workspace, Characters could leave that value
active while the author focused a linked Scene Metadata pane, hiding its
reference actions. The menu now considers registered authoring panes; pinning
also keys directly off the focused reference pane. The focused menu unit test
passes 1/1 and the production PTY opens Characters + linked Scene Metadata,
pins through the View menu, changes the manuscript pane to another Scene, and
verifies that the metadata pane retains its original synopsis (1/1, 20.39s).
Human acceptance remains open; this change is not in Alpha 168 and is not T4.

**Latest implementation checkpoint:** packaged source `d3af1f16` is pushed to `origin/master` and includes the B33 corrections; Alpha 167 is exploratory. The old `nested_scene_outline_is_visible_and_collapsible_through_the_production_pty` exercises recursive Scene descendants, explicitly deferred by #120; no code or tests were changed to expand that scope.

Exact tests rerun against the Alpha 166 source after packaging: the empty-cast Character authoring journey passes 1/1 (39.15s); the full three-pane author journey passes 1/1 (138.03s), covering cross-parent outline movement, independent/shared manuscript buffers, cross-pane clipboard, undo, session restoration and persisted results. The selected Section remains visibly marked after cross-parent move up/down in its focused PTY (1/1, 6.12s). These are targeted Linux PTY checks, not T4 or human acceptance.

The Character production PTY was then extended to exercise the Characters → Group by Character Category chooser using the shared optional Gender Enum and confirm the visible `Unspecified` group without losing the selected dossier. It passes 1/1 (44.25s); no production code changed. The test update postdates Alpha 166 and requires inclusion in a later package for human retest.

The current source `0b41dbf4` production PTY `production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist` passes 1/1 (24.29s), exercising editable Characters and Scene Metadata panes with save/reopen persistence. Human acceptance remains open.

The exact Alpha 166 source production PTY `book_root_outline_workflow_inserts_moves_and_collapses_containers_through_the_pty` passes 1/1 (19.43s), exercising direct Book-root insertion, movement and structural-container collapse/expand. Human acceptance remains open.

The exact Alpha 166 source production PTY `production_pty_merges_selected_adjacent_scenes_and_persists_the_result` passes 1/1 (19.48s), covering the retained B31 merge workflow, conflict review, Undo/Redo and persistence. Human acceptance remains open.

**Current implementation checkpoint — mixed hierarchy insertion:** Commit `1f1f6432` is pushed. The legacy Chapter-at-selection command now uses the same valid mixed-sibling placement as the normal insertion action. Chapters cannot become children of Chapters or Scenes through that route; Sections created from Chapters/Scenes use valid parents; stale Cards selections cannot override the focused Outline selection. Focused unit tests pass for Chapter creation from Section, Chapter and Scene selections, Section placement from Chapter/Scene, and mixed-list append. The production Book-root hierarchy PTY passes 1/1 (19.40s), including mixed ordering, movement, collapse and persisted order. Terminal `cargo check`, strict Clippy, formatting, Python syntax and diff checks pass. This increment is not in Alpha 165 and has not received human acceptance. Recursive Scene support remains preserved but outside Beta 1 acceptance scope.

Follow-up `a6601f20` routes ordinary Scene insertion away from the explicit recursive-Scene creation path: selecting a legacy nested Scene now inserts beside its containing outline branch, leaves the existing hierarchy unchanged, and does not create further Scene descendants. The author prompt no longer says to create a Scene under a Scene. Focused tests pass for the nested legacy Scene route and stale Cards selection; the Book-root mixed-hierarchy PTY passes 1/1 (20.39s). `cargo check`, strict terminal Clippy, formatting, PTY Python syntax and diff checks pass. Both hierarchy corrections postdate Alpha 165; human UAT and T4 remain open.

Commit `b3792557` corrects author-facing Move To and Shift+Up/Down destinations so a Chapter or Section cannot move beneath a Chapter/Scene, and a Scene cannot move beneath another Scene. The underlying recursive compatibility APIs and their test coverage remain intact; only the Beta 1 author routes are constrained. Focused unit tests pass for the author destination matrix, chapter branch relocation and rejection of a Chapter as a Section parent. Production PTYs pass for Move To, mixed Section/Chapter movement and a Section subtree moved across Section parents and reopened; prose, subtree identity and parentage are verified. `cargo fmt`, terminal `cargo check`, strict terminal Clippy, PTY Python syntax and `git diff --check` pass. This work is not in Alpha 165 and has no human acceptance. T4 remains open.

Correction to that movement rule, pushed as `510dfd2d`: the approved hierarchy matrix does permit a Section beneath a Chapter. The earlier author-facing filter incorrectly rejected this valid placement. Move To and Shift+Up/Down now allow Section→Chapter while preserving the Beta 1 Scene-leaf rule. Focused hierarchy unit tests pass 2/2; a production PTY moves a populated Section under a Chapter, saves/reopens, moves it back under a Section, and verifies identity and prose persistence (1/1). Strict terminal Clippy, formatting, PTY Python syntax and diff checks pass. Human acceptance and T4 remain open.

The normative HIER-01 text now explicitly records that “Part” is a Section title and the Beta 1 parent matrix: Book→Section/Chapter/Scene; Section→Section/Chapter/Scene; Chapter→Section/Scene; Scene→none. It directs all hierarchy consumers to use the same matrix. This clarifies the approved design; it does not add scope or expand recursive Scene acceptance.

The follow-up production PTY now exercises the explicit Move To dialogue for Section→Chapter as well as the existing Section→Section route. Both pass 2/2; the Chapter destination is visibly offered and the moved Section identity and prose persist after save/reopen. See test `section_move_to_chapter_is_offered_and_persists_through_the_production_pty`; this is automated Linux evidence only, not human acceptance.

At pushed revision `62914e2c`, `production_pty_structural_insert_preserves_unfocused_outline_selection` and `production_pty_grammar_activity_preserves_unfocused_outline_selection` also pass (2/2), verifying structural insertion and temporary Grammar activity leave the inactive Outliner's selection intact. #79 human acceptance and T4 remain open.

The Screen/tmux pane-prefix PTY now supports setting `WIDE_PTY_MULTIPLEXER_ONLY=screen|tmux` to isolate either wrapper without altering default coverage. Host runs passed individually through tmux (16.36s) and Screen (16.62s), then combined (33.33s). An initial combined run hit a blank Screen-startup capture; reruns passed, so this is recorded as intermittent harness readiness rather than a confirmed application defect. The sandboxed skip is not counted. Windows Terminal over SSH and human acceptance remain open.

The Section movement production PTY now also asserts the rendered `▸` selection marker identifies the moved Section after both Shift+Down and Shift+Up. The strengthened exact PTY passes 1/1 (6.12s); formatting and Python syntax checks pass. It remains Linux automation, not human acceptance.

The current-source focused Analysis production PTY group also passes 12/12 (157.92s), covering the retained report journeys except the recursive-Scene-parent report explicitly deferred as B34. The group includes manuscript inclusion drill-down, structural headings, selected-passage analysis, readability, semantic images/tables, issue status, character events/conflicts, metadata completeness, research coverage, scene purpose and plot coverage. This is targeted Linux production-PTY evidence only; independent analytical reference-data comparison and human acceptance remain open.

Issue #43 follow-up: the Replace All production PTY now asserts visible behavior after applying the bulk preview: both Find/Replace fields are absent, the updated manuscript is back on screen, Undo restores the original, and save/reopen preserves it. Focused PTY passes 1/1 (11.52s). This strengthens observable regression coverage; human Find/Replace acceptance remains open.

Pane input compatibility: `window_prefix_survives_installed_screen_and_tmux_pty_layers` passes through installed Screen and tmux. Latest isolated tmux-only rerun against current source passes 1/1 (16.44s), exercising the real local tmux socket and PTY. This confirms the Linux tmux path only; Windows Terminal-over-SSH and author acceptance remain open under #79.


## Release-blocking and recent UAT work

**Alpha 167 rendering follow-up (#105 167-03/167-07):** Current-source
production PTY creates Editor, Characters, linked Scene Metadata and a
separate Outliner, then returns focus to the manuscript and inspects each
actual pane rectangle. The unfocused dossier, metadata fields and Outliner
remain visible; Outliner empty-state text is absent from the metadata region
(1/1, 30.06s). The follow-up linked-inspector PTY additionally proves the
Scene Two synopsis replaces Scene One while the Outliner opens Scene Two, and
that Scene Two's unique synopsis is absent from the metadata pane after focus
returns to Scene One (1/1, 51.83s). Current source did not reproduce 167-03/07.
Alpha 167 binary
inclusion and human acceptance remain unverified. The initial test failure
was caused by failing to focus the new Pane 4 before issuing its view command;
the screen confirmed the command was routed to Pane 2. The corrected test now
explicitly focuses each intended pane.

**Alpha 167-05 — F4 from Scene Metadata:** Reproduced and corrected in the
current source. Opening a Scene or structural prose buffer now clears the
linked reference's `follow_context` flag. Otherwise the ensuing follow refresh
reclassified the just-opened manuscript buffer as a Scene Card, leaving the
metadata view rendered. The focused state regression and production four-pane
workflow pass (1/1 each), including F4 to prose and reopening Scene Metadata.
Alpha 168 predates this correction; human retest remains required.

**Alpha 167-06 — linked Scene Metadata follows editor focus:** `focus_manual_pane`
now refreshes linked reference views from the focused Editor's scene. The
state test opens two different scenes in different editor panes, then verifies
the inspector follows the second pane on open and returns to the original
scene when its editor regains focus. The production four-pane journey verifies
the rendered synopsis changes in the actual metadata rectangle across these
transitions (1/1, 43.27s), including saved synopsis values after reopen. Alpha
168 predates this correction; human retest remains required.

**Alpha 167-01 — shared file-browser focus visibility (#52):** The browser
previously appended “focused” to the active region title while giving both
regions identical borders. Active tree/content focus now uses a double-line
border and the inactive region uses a single-line border, so focus remains
distinguishable without colour. A focused TestBackend rendering regression
checks both focus destinations (1/1). T4 and human acceptance remain open.

**Alpha 167-04 — author-facing workflow instructions:** Repository inspection
found a short Getting Started page but no practical workflow guide. Added
`docs/AUTHOR_GUIDE.md` and linked it from README/Getting Started. It documents
current project, outlining, pane, reference, linked metadata, character,
find/replace, spelling and compile workflows, with explicit Beta limitations.
The guide is a concise core workflow reference, not yet a complete command-by-
command manual; author usability/accuracy review remains open.

| Ref | Priority | Implementation | Automated verification | Human acceptance | Remaining work / dependency |
|---|---:|---|---|---|---|
| #38, #70 — Discard, Save As and external asset safety | P0 data safety | Corrected and pushed in `2ba6bb10`: project Discard leaves `attachments/` and `templates/` unchanged because these author-owned files have no storage-level working revision. Discard still restores managed manuscript state; external divergence is now tracked separately from WIDE's unsaved project state and shown as `[FILES CHANGED]` without blocking the explicit discard/quit choice. Save As uses the verified whole-project archive/restore path. | Storage project-save test verifies external edits/additions/deletions survive Discard and that divergence remains flagged until explicit Save. Terminal status TestBackend regression verifies the rendered `[FILES CHANGED]` indicator, then confirms explicit Save clears it; both focused tests pass 1/1. `save_as_preserves_populated_project_trees_through_the_production_pty` passes 1/1 (9.17s), checking source and independent copy retain attachments, templates, exports, research, custom files, empty directories, project identity and prose. Strict Clippy, format, Python syntax, diff and Linux tmux prefix checks pass. | Open; no author retest. | Retest explicit Save/Discard, external modifications, populated Save As and visible status reporting in the author's environment. Full T4 remains reserved for release preparation. |
| #105 167-01 / #52 | P2 | Shared file-browser panes now communicate keyboard focus using a double-line active border and single-line inactive border; removed reliance on the literal “focused” title suffix. | Rendered TestBackend regression checks both targets (1/1); production Insert Picture PTY tabs to the contents pane and back to the directory tree, verifies active border glyphs, then imports and compiles an image (1/1, 6.94s). Python syntax, format, strict terminal Clippy and diff checks pass. | Open; human retest required. | Retest focus movement, keyboard operation and resize across file-browser flows in Windows Terminal/tmux. |
| #88 (B30) / #117 (large-manuscript responsiveness) | Mandatory v1.0; continuous editing partially implemented | Stable Scene and Content Unit buffers remain authoritative in continuous container views. The flat Outline command opens selected Scenes and selected Chapter/Section subtrees in manuscript order, deduplicating overlapping source identities; direct container prose and descendant Scenes remain separate live source documents. Continuous Find searches direct Chapter/Section prose and descendant Scenes, navigates within the pane and supports source-aware replacement. | AppState tests cover cross-document Find/replace/Undo and full `handle` routing for Alt+N. Production PTY covers Chapter/Scene Find, Alt+N navigation across the source boundary, F3 wrap navigation after closing Find, plus selected Scene and Chapter multi-selection via Ctrl+Space, edit/save, Quit/reopen and exact source-content assertions. A prior assertion assumed Enter always left the first match selected; live incremental search means Enter can advance, so the PTY now verifies movement relative to the actually selected hit. Focused tests, formatting and strict all-target terminal Clippy pass for current increments; full T4 not run. | Open; synthetic Linux checks are not human acceptance. | Still verify B30's cross-document selection/copy/cut/delete, boundary behavior, Undo, recovery, proofreading and sustained-use workflow across every source type. Collection-specific continuous views remain deferred to v1.1 by #88. Exercise SSH/tmux and Windows Terminal. |
| #79, #120 B03–04, #105 132-013 | P1 | The View menu can convert a registered pane into a linked, editable Scene Metadata workspace. Characters panes retain a rendered cast list and dossier while inactive, with pane-local selection and field focus. Alpha 151 snapshots pane scroll positions across maximize/restore and avoids rebasing reference-pane scroll during editor viewport changes. | Focused production PTY creates three panes through the terminal UI, opens a manuscript, selects a word inside unsaved prose, edits a character dossier in Pane 2, links that character through the Scene Metadata pane, returns to Pane 1, replaces exactly the preserved selection, saves/reopens, and verifies exact persisted content, association and all three view identities. Current-source recheck passed 1/1 (26.95s). `split_panes_keep_independent_scroll_positions_through_the_real_view_menu` verifies independent manuscript scroll positions survive maximize/restore and later focus/split actions. `split_editor_panes_switch_and_save_independent_scenes_in_the_production_pty` passes 1/1 (24.22s), editing two document buffers, cross-pane copying/pasting, Ctrl+S, quitting/reopening and checking exact saved content for both identities. Current-source production Escape PTYs additionally close temporary Unicode Inspection, Spell Check and Grammar activity panes, restore the originating Editor focus and leave manuscript text unchanged (3/3, 18.76s); Thesaurus Escape cleanup also passes in a five-mode PTY group. | Open; no human acceptance yet. | Author retests full-height manuscript + editable Characters + Scene Metadata; verify selection/cursor/viewport and unsaved prose survive switching, resize and reopen. |
| #105 132-007, #121 | P1 | Corrected in `b7ca589`; Characters refresh now clamps selection to active cast rows. | Focused production PTY edits/replaces/deletes second character field and checks save/reopen and relationship persistence; package smoke passed. | Open; Alpha 133 retest required. | Author verifies identity remains selected through repeated edits in small/empty manuscripts. |
| #105 132-010, #81 | P1 | Shared selection formatting toggles cover Bold, Italic, Underline and Strikethrough. Their Format menu mnemonics now dispatch (`Alt+O`, then `b/i/u/s`). Ctrl+I remains indistinguishable from Tab on conventional terminal protocols; do not capture Tab. | Production PTY verifies removing each already-existing style from a selected rendered word using the menu mnemonic, saving, and preserving adjacent prose plus unsupported table source. Existing apply-then-remove PTY and undo/render/persistence unit tests pass. | Open; human retest required. | Author retests all four styles, mixed selections, undo/redo, persistence and compilation in Windows Terminal/SSH. Ctrl+I can only be used when enhanced keyboard reporting distinguishes it from Tab; Alt+O + I is the documented working route. |
| #105 132-008 | P2 | Pane-local insertion style state now covers Bold, Italic, Underline and Strikethrough, including combinations, explicit off state, cursor destination style and active-menu labels. Typed runs use balanced semantic inline HTML spans to avoid adjacent Markdown delimiter collisions. | Focused terminal unit test and production PTY passed for Bold → Bold+Italic → Italic → plain typing, rendered style and save/reopen. Story-document projection tests cover inline tags with and without tables; Pandoc multi-format renderer test passed. | Open; Alpha retest required. | Author verifies all four styles, toggle off, cursor movement into existing formatted prose, undo/redo, session reopen, and EPUB/DOCX output. Ctrl+I remains unbound on conventional terminals; preserve Tab. |
| #105 132-009 | P2 | Application Copy/Cut now writes selected text to the existing best-effort OSC 52 terminal clipboard bridge as well as WIDE's internal clipboard. Native terminal mouse-selection behavior is separate and controlled by the user's terminal emulator/SSH setup. | A production PTY author journey selects manuscript text, invokes Ctrl+C and asserts the exact emitted OSC 52 payload; focused suite and internal clipboard retention pass. Alpha 146 package build, sample integrity (2/2), launch/sample-open/clean-exit, diagnostic, pane-prefix and checksum checks pass. | Open; author must retest Windows Terminal over SSH. | Verify app Copy/Cut populates local clipboard for Unicode and multiline text; separately test native terminal selection with the author terminal's mouse-selection/Shift override settings. |
| #105 131-001, #109, #105 128-001 | P1 | Confirmed shared cause: archived Book-root structural rows retained positions covered by a unique index that did not filter archived rows. New migration 69 scopes uniqueness to active Book-root nodes; this fixes bulk insertion and root subtree duplication without deleting recovery records. | Reproduction test failed before migration; now passes bulk insertion and recursive duplication after archive/reuse. Schema-68→69 verified-backup migration test passes. Production PTY creates 25 Chapters × 3 Scenes on a visually empty Book and duplicates a populated Part while an archived root row occupies the insertion position; save/reopen checks pass. Full `story-storage` T3: 194/194 passed with four test threads. | Open; exact Vineyards project remains untouched and human retest required. | Author tests fresh/visually empty Book bulk creation, Section insertion, subtree duplication, save/reopen and recovery. |
| #105 132-014, #120 B02/B05 | P1 | Quit now presents a separate Scratch Save/Keep/Discard/Cancel decision after project Save or Discard. Save uses normal Save Buffer As; Keep retains recovery state; explicit discard clears only unnamed Scratch buffers. | Focused terminal unit test and production PTY verify visible Save/Discard/Cancel, exact text retention on Cancel, external Save As, explicit discard followed by exit, and project discard with Scratch Keep. Existing project save/recovery PTY also passes. | Open; no human retest yet. | Retest temporary and saved projects, including multiple panes and existing recovery buffers. Preserve named external buffers; data-integrity conflicts must block exit. |
| #105 132-012, #120 B02–04 | P2 | Session snapshots now persist pane viewport dimensions with scroll and cursor. Geometry changes rebase the viewport against the caret so a resize or split does not strand it at the top edge. | Focused production PTY now splits, navigates to the middle of a long manuscript, edits, autosaves, saves, closes, reopens with the previous cursor row, then verifies visible context through enlargement and restoration to 80×24. Focused session unit test verifies independent panes retain dimensions and scroll. | Open; automated evidence is not human acceptance. | Author retests cursor and surrounding context at start/middle/end, wrapped passages, terminal resizing, independent panes, and close/reopen. |
| #105 132-001–006, #121 | P1/P2 | Directional relationships, dossier/profile editing, shared typed metadata, pane-local role/category grouping and search, Insert-create, and optional Gender are implemented. Characters uses Alt+C for its contextual menu while Outline retains Alt+U; C is highlighted in `Characters`. Character and synopsis multiline editor caret follows display-cell wraps. Relationship inspector explains source-to-target semantics, trust and leverage. Relationship matrix cell lookup is now arithmetic rather than materializing an O(n²) pair vector; rendering draws only visible rows and queries sparse relationships for those rows. | Character metadata migration/default/value/clear/reopen tests; grouping/search/session unit test; character authoring production PTY; route/style/conflict test; wrap/cursor test and long-goal PTY exact save/reopen; relationship-help production PTY. New matrix boundary tests cover 1,000 and 10,000 cast indexing without dense allocation; TestBackend rendering exercised a 1,000-character cast with a sparse bottom-right relationship (2.75 seconds for fixture creation plus draw in the local test run). | Open; no human retest yet. | Author retest category creation/editing, search/group selection, Gender defaults/choices, visible Alt+C, relationship direction/trust help and large cast. Automated 1,000-cast rendering does not constitute human acceptance. |
| #3, #105 132-015/016 | P1 | Write or Die setup/runtime and recovery remain. Recovered drafts have a Tools → Review Challenge Drafts dialogue. Success completion waits for a whole-word boundary and 500 ms of input quiet, keeping queued terminal input in the isolated challenge buffer. This fixes a reproduced data-integrity defect where a target reached mid-word routed trailing keystrokes into the source scene. | Success unit/PTy, real one-minute timeout, early Save/Discard, Hall of Shame, and recovered-draft append-conflict journeys pass individually. A prior serialized group produced one failure: the PTY injected the whole Kamikaze sentence instantaneously and only `alpha beta` appeared. Retesting at a paced 50 ms/key then exposed the test sending Ctrl+P, command text and Enter as one burst at completion; the harness now waits for the visible palette and paces the command. The exact repeated-inactivity/two-challenge production PTY then passed twice (29.89s and 29.27s), with 77 bounded draft checkpoints (max 5 ms in both). The prior full six-case group passed 6/6 (147.38s). Logs retained at `/tmp/wide-wod-focused-group.log`, `/tmp/wide-wod-group-recheck.log`, `/tmp/wide-wod-paced-repro.log` and `/tmp/wide-wod-paced-repeat.log`. | Open; human acceptance required. | The intermittent failures now reproduce as unrealistic unsynchronized PTY bursts, not as a confirmed production defect; retain historical diagnostics and retest actual typing, repeated inactivity, success, timeout, early Save/Discard, recovery and statistics in human UAT. No T4. |
| #105 132-011, #84/#67 | P1 (bounded subset) | Implemented and pushed in `8adcef56`: Insert → Picture validates PNG/JPEG, copies it into project `attachments/`, requests editable alt text, and inserts an undoable semantic reference. Rendered Markdown shows `[Image: alt]`; placeholder boundaries map to the full source image. | Focused projection mapping, terminal action, and production PTY tests pass. The PTY inserts a PNG, saves/quits, reopens, then compiles EPUB and DOCX and verifies each archive contains identical image bytes. Focused Clippy passed. Alpha 143 package integrity and launch smoke passed; checklist wording verified. | Open. | Human verify insertion, alt text, remove/replace using normal placeholder selection, undo, reopen, and EPUB/DOCX display. PNG/JPEG only; advanced layout remains deferred. |
| #105 132-002/003/004/005/006, #121 | P1/P2 | Directional relationships, dossier/profile editing, shared typed metadata, pane-local role/alphabetical/plotline/custom Enum grouping, alias search, Insert-create, optional Gender, multiline caret visibility, Alt+C mnemonic, relationship semantics/help and sparse matrix rendering are implemented. Commit `68496fbe` makes Character Reference discoverable in View for an open manuscript Scene; linked content follows the editor's active Scene, and reciprocal relationship summaries render once per direction. | `character_reference_follows_scene_and_shows_directional_relationships_through_pty` passes on `68496fbe` (1/1, 14.00s): opens View, verifies both asymmetric relationships exactly once, types into the preserved editor, navigates to another Scene and confirms its cast follows, then saves/reopens and verifies prose/relationships. Existing empty-cast `production_pty_character_authoring_workflow_is_discoverable_and_persistent` rechecked on `e237a331` (1/1, 43.76s): character creation, dossier, plotline, relationship matrix and save/reopen. Strict terminal Clippy, fmt, PTY Python syntax and diff pass. | Open; no human retest yet. | Retest category creation/editing, search/group selection, Gender defaults/choices, Alt+C, relationship direction/trust guidance, large-cast responsiveness, and Character Reference follow/focus behavior in the author's terminal. |

## Retained #120 scope reconciliation

| Retained requirement | Priority | Implementation | Automated verification | Human acceptance | Remaining work / dependencies |
|---|---:|---|---|---|---|
| B01 stable manuscript editing and B02 save/reopen/quit | P0 | Core editing, save/reopen, recovery and project exit are implemented. The Alpha 185 backup/conflict exit trap has a conflict-safe explicit Save/Discard/Cancel correction, including restoration of the last explicit baseline after WIDE autosaves working text. | In Alpha 208, the first four critical-gate workflows covering failed backup exit, stalled backup exit, failed close backup and cancellation during slow start-screen creation passed. The gate later failed at `save_all_preserves_an_external_conflict_and_saves_other_dirty_panes_in_the_production_pty`: its Edit-menu PTY helper did not advance to Select All. On the current worktree, that workflow passed alone (1/1, 23.45 s), then the first six gate workflows passed serially in their original order (6/6), including the conflict workflow (21.93 s). The original gate failure remains unclassified and the other 29 workflows are not qualified. The P0 backup/exit application correction remains human-acceptance pending. A thread blocked in Linux uninterruptible kernel I/O remains an environmental limitation; WIDE cannot cancel such a kernel wait. Full T4 was not run. | Open; author acceptance pending. | Human retest failed/stalled backup, explicit Save/Discard/Cancel, close and quit against disposable projects, verifying external versions and reopened baseline. Preserve original kernel-I/O diagnostics if a host-level stall recurs. The full critical gate, sustained daily authoring and final T4 remain open. |
| B03–04 independent panes, document identity, scratch and session restoration | P0/P1 | Shared buffers, focus, split/maximise and restoration are implemented; editable Characters and linked Scene Metadata workspaces are available in registered panes. | Current-source production `production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard` passes 1/1 (132.33s): it moves two Scenes across Chapters, edits two distinct documents in the pane layout, edits a peer view of the shared buffer, issues Undo from another pane, saves/restores the workspace, and verifies exact persisted results. Three-pane Characters/Scene Metadata workflow passes 1/1 (26.95s). Independent external-reference journey passes 1/1 (151.56s), verifying same-pane buffer replacement, Pane 1 preservation, read-only source copy, cross-pane paste/save, view switching and persisted documents. Independent Scene panes pass cross-pane copy/paste and Save All followed by exact save/reopen (24.22s). A second production PTY externally modifies one of two dirty panes before Save All: the external version survives conflict handling while the other pane is saved and reopened exactly (26.29s). | Open; Alpha 65 accepted earlier pane mechanics, latest three-pane author workflow awaits retest. | Author verifies unsaved prose, selection, cursor and viewport through pane switching, resizing and reopening; verify the three-pane layout persists in the author terminal. |
| B05–08 project operations, Book/Section/Chapter/Scene hierarchy, outline CRUD/movement and bulk creation | P0/P1 | Core structures, Book root, B33 conversion and bulk insert implemented. Migration 69 fixes archived-root position reuse; migration 74 permits multiple absent-side entries in structural reorder history while keeping uniqueness for real positions. Selected contiguous Chapter blocks at a Section boundary now move into the adjacent valid parent as one undoable operation; calculated budgets rebalance while manual child targets remain fixed. | Production PTY `selected_chapter_block_moves_across_section_boundary_with_undo_redo_through_pty` passes (1/1, 6.29s), selecting Chapters through Ctrl+Space, moving the two-item subtree block across Parts, atomic Undo/Redo, Save/Quit/reopen, and exact descendant prose/identity checks. Storage `collective_outline_move_crosses_section_boundary_as_undoable_block` passes; `story-storage` first T3 run was 208/210 due two old expected-schema-73 assertions; both corrected tests pass individually. Existing same-parent collective Scene and single cross-Section movement PTYs pass. | Book-root visibility passed; bulk insert, collective cross-parent move and B33 human retest open. | Author verifies selection, movement direction, destination reveal, budgets, Undo/Redo, descendants and reopened order in the native terminal. Do not claim full post-fix T3 or human acceptance. |
| B09–12 entities, synopsis/status/POV, budgets and all-level custom metadata | P1 | Characters/plots/locations, metadata and hierarchical allocation have substantial implementations; character amendments and all-author workflows are incomplete. | Production Section/Chapter metadata PTY passes 1/1 (13.99s) for create/edit/rename/recoverable delete/restore; structural metadata Outliner filter PTY passes 1/1 (30.05s). These cases initially exposed stale PTY panel-title expectations; corrected assertions now match rendered UI. Current-source comprehensive Scene planning/metadata PTY also passes 1/1 (308.82s), covering synopsis, Goal/Outcome, custom field management, plot/character associations, status and reopen; Scene custom-metadata clear/save/reopen passes 1/1 (17.90s). The slow workflow is retained, not skipped. Hierarchical word-budget production PTY passes 1/1 (46.96s): Book and Section 52,000 target, one manual Chapter at 8,000, deterministic integer residuals across 12 calculated Chapters, and nested/manual/calc Scene target persistence are verified after reopen. Book metadata parity, all applicability combinations and cross-view acceptance remain unverified. | Partial. | Verify metadata at Book/Section/Chapter/Scene, associations and budgets through all views and reopening. |
| B13–14 regex Find/Replace and semantic formatting | P1 | Formatting insertion state and shared Bold/Italic/Underline/Strikethrough selection toggles are implemented; menu mnemonics provide the reliable conventional-terminal route while Ctrl+I remains unbound where it aliases Tab. Find/Replace review now highlights the active occurrence in original/proposed text, scrolls it into view, and gives dialog-local Alt+N/Alt+I precedence over colliding global menu shortcuts. Visible Alt+C case sensitivity control was already implemented. | Focused terminal tests cover individual-occurrence highlighting, scrolling, skip/apply correctness and case toggle; production PTY performs the Edit-menu search/replace workflow, navigates to occurrence 2 with Alt+N, skips it with Alt+I, applies the others, quits/reopens and verifies exact persisted text. A production PTY invokes Alt+R Replace This, verifies panel dismissal, resumes typing at the manuscript caret, saves/quits/reopens and verifies exact text; four adjacent unit tests and eleven Find/Replace PTYs pass, including no-match field editing and safe Replace This no-op, term/option restoration across panel reopen, Replace All undo, case-insensitive whole-word replacement that preserves `cater`, Regex capture replacement, malformed-regex recovery, author-facing wildcard replacement (`c?t`), and reviewed zero-width Regex replacement (`\\b`), with rendered outcomes and save/reopen assertions. The filtered group passes at 24×80; active-match review also passed at 30×180. Editor-only Find/Replace fixtures disable exit backup to isolate dialog behavior; separate backup PTYs cover exit backup. Production PTY `existing_inline_formatting_can_be_removed_from_rendered_selection_in_a_real_pty` passes (1/1, 17.60s) for selected-style removal; `active_insertion_formatting_combines_toggles_off_and_persists_in_a_real_pty` passes (1/1, 11.59s) for combined insertion styles, toggle-off and save/reopen. Formatting tests also cover publication projection. | Human retest open for Find/Replace and formatting. | Author retest occurrence highlight/scroll, individual Replace/Skip, one-shot Replace This and cursor restoration, case sensitivity and all formatting in Windows Terminal/SSH or tmux. Ctrl+I remains unbound where it aliases Tab. |
| B15 Scrivener/Ranperen import; B16 EPUB/DOCX compile | P1 | Scrivener modern and legacy layouts plus the shared CLI are implemented. The sanitized 26-project report records 24 manifest-bearing imports with matching token counts and unchanged source fingerprints, but marks every import incomplete because warnings/unsupported items remain; two folders lacked manifests. A first Ranperen read-only workbook inventory and shared-service mapper plus `writers-ide import-ranperen <workbook.xlsx|workbook.ods> <new-project-directory> [title]` are in the current committed implementation. Synthetic importer tests preserve single-column Notes rows and verify source immutability, hierarchy, cast matching, metadata and reopen. Explicitly separated scene-only cast names are now imported even when other names in the cell already exist in General; ambiguous whitespace-joined names are not split into invented identities, and missing dossiers are named in the diagnostic. Read-only exploratory imports of all three local workbook samples produced 21/61/62 scenes; all published only to temporary validation directories and returned incomplete status with explicit source-layout/chart/cast warnings. EPUB/DOCX compile paths are implemented. | Focused `story-import --lib` passes 57/57; `story-app ranperen_ --lib` passes 2/2; CLI tests pass 20/20; strict affected-crate Clippy passes. Real workbook commands created and validated staged projects but exited nonzero because diagnostics remain. No PTY or human acceptance. | Open; author UAT required. | Resolve and verify source-field mappings, chart/source-row treatment and cast-name warnings; test CLI no-overwrite and failure behaviour; validate representative imported outputs through author workflows. Scrivener fidelity review and human acceptance remain open. B15 remains incomplete. |
| B17–18 Book publication defaults and one-command Quick Compile | P1 | Implemented in Alpha 129 source; file existence is checked before success is reported, and Quick Compile reports the resolved output path. | The expanded production heading/TOC PTY now verifies the visible profile dialogue hides Section, Chapter and Scene headings; per-item Show overrides for all three levels; independent TOC inclusion/omission; and rendered Markdown plus EPUB, with prose and scene identity preserved. It passes 1/1 (46.30s). The earlier run exposed PTY synchronization: sending consecutive Escape bytes together left the profile chooser open; the test now waits for each visible transition before continuing. Quick Compile PTY passes 1/1 (19.20s), asserting success/path and refusing to overwrite an unrecognized file. Publish → Compile / Export DOCX PTY passes 1/1 (4.86s) with output content inspection. | Open. | Human verify front matter and all hierarchy headings, independent TOC behavior, selected Book format, output path/existence, and rendered EPUB/DOCX. T4 remains. |
| B19–20 backups/recovery, configurable shortcuts and reproducible packaging | P0/P1 | Recovery services, keymap infrastructure and reproducible safe Alpha packaging exist. File → Restore Project Backup restores a verified `.wide.zip` into a new folder. File → Automatic Backup Preferences configures periodic whole-project backups (default 15 minutes), destination, flat retention, normal-exit/project-close backup (both on by default) and changed-only behavior (default On). File → Backup Status displays the latest recorded automatic archive, its UTC time, path and file presence/size, and clearly distinguishes verification at creation from current re-verification. A periodic deadline saves attached manuscript buffers then creates a consistent SQLite snapshot and copies/rechecks assets off the event loop. On Unix, caught SIGHUP/SIGTERM now attempt to persist dirty manuscript buffers and session recovery before shutdown; a conflict still checkpoints the session and reports the save failure. This is best-effort signal handling, not a guarantee for SIGKILL or power loss. Normal exit, explicit File → Close Project and Open/Recent project replacement wait for verified snapshots; failures offer retry and context-specific Exit Anyway, Close Anyway or Open Anyway choices. SHA-256 fingerprints skip unchanged content only when the changed-only preference is enabled; only WIDE-generated archive names are eligible for bounded retention after verification. | Current-source `keybinding_manager_assigns_and_dispatches_captured_alt_k_through_the_pty` passes 1/1 (12.94s), assigning and invoking an actual captured binding. `production_pty_restores_verified_backup_without_replacing_open_project` passes 1/1 (11.58s), verifying backup restore while the current project remains intact. `modified_scratch_can_be_saved_discarded_or_cancelled_from_the_quit_workflow` passes 1/1 (5.29s), checking visible Cancel preservation, Save As, and explicit discard before exit. Production PTY covers preferences/persistence; normal-exit, explicit project-close and project-replacement source archives are restored and manuscript content checked; unsafe-destination exit choices cover Cancel → Retry → explicit Exit Anyway and Cancel Close → explicit Close Anyway; manual backup/restore and File → Backup Status are also covered. `production_pty_flushes_dirty_manuscript_on_sighup_and_sigterm` passes 1/1 (15.25s), sending each signal to the production PTY, reopening the project and checking exact prose plus an empty signal-checkpoint failure list. A timed production PTY configures the minimum five-minute periodic interval, observes the verified archive, restores it separately and checks exact manuscript content (1/1; 302.23s). Backup-state symlinks are rejected. No T4. | Open; author acceptance pending. | Verify periodic trigger, long-running authoring and mounted destination. Tiered hourly/daily/weekly retention, durable history beyond the latest recorded archive, open-time backup policy and cross-platform behavior remain incomplete. Human restore/backup acceptance and final T4 remain open. |
| B21–23 narrative analytics, custom reports and export, #102 | P1 | Hierarchical browser and built-in reports exist. A reusable report engine and terminal Report Builder support grouping by plotline, character, POV or location, scene/word measures, optional cross-tabulation, multiple named AND filters, and live Book/Section/Chapter structural scope. Report Builder also scopes to a managed publication profile, following the same canonical Scene inclusion flags or explicit included assembly items used by compilation. Saved definitions store profile identity and refresh report data on display/export. | Engine structural-scope and validation tests pass; app tests verify canonical and assembly profile inclusion and save/reopen. Production PTY selects a profile, verifies 4/4, exports and inspects CSV, TSV, Markdown, plain text, HTML and SVG (including cross-tab value and denominator), then reopens Saved Reports. Existing cross-tab/AND-filter and structural-scope PTYs remain. No T4. | Open; automated verification only; human report usability and dataset acceptance pending. | Compare calculations against independent reference datasets, finish remaining approved measures/scopes and obtain human acceptance. |
| B26 British-English spelling, B27 interactive grammar, B28 thesaurus | P1 | Offline spelling/grammar review and local thesaurus workflows exist. Grammar review preserves and renders engine severity, language, category and affected text without exposing internal byte offsets. Selecting/applying a Grammar finding keeps review focus, follows and highlights the source with a separate revision-bound diagnostic mark, routes Undo/Redo to the finding's Scene buffer, and changes the selected finding status back to Pending/Accepted as source history is undone/redone. Pane-local cursor/selection are not replaced. The Spell Check pane presents eight named actions as a keyboard-selectable group: Tab/Shift+Tab selects, Enter activates; Follow text remains the initial action and direct action keys remain available. Current-source production PTYs at `c2dd7de1` and `6231e69c` verify Escape retires temporary Unicode Inspection, Spell Check and Grammar activity panes, restores the originating Editor focus, and preserves the unchanged source (3/3, 18.76s). The five-mode Thesaurus PTY group also passes (43.70s), including Escape cleanup and save/reopen of unchanged prose. | Current-source production `spell_check_from_review_can_correct_and_reopen_the_open_document` passes 1/1 (10.06s), verifying the author-facing review correction and persisted manuscript after reopen. Earlier current-source checks: four Spell Check PTYs, including Shift+Tab/Tab action selection, no suggestions/Ignore All, non-first suggestion and broader scope; Grammar correction/reopen; selected-text Thesaurus replacement/reopen. Grammar source-follow/undo unit tests pass 2/2; production Grammar PTY verifies suggestion, Ctrl+Z/Ctrl+Y, next finding while Grammar stays focused, save/reopen and unchanged Outline. Human retest remains required; targeted only, no T4. | Open; author retest required. | Retest selectable actions and Enter activation, scope navigation, checker focus while source follows, undo/redo, ignore/replace semantics, dictionary, grammar and thesaurus in Windows Terminal/SSH/tmux; verify language compatibility and the approved Word-style workflow. Grammar-engine and language breadth remain incomplete. |
| B31 split/merge, B33 subtree type conversion | P1 | B33 supports Section↔Chapter subtree conversion and direct Scene↔Section/Chapter plus leaf Section/Chapter→Scene conversion. Stable IDs remain identical across the active Scene/structural record and associated prose buffer; typed metadata and publication inclusion move between owner stores, and Scene associations remain in the retained archived Scene identity. Unplaced Scenes can convert to a visible Book-root Section/Chapter. Conversions are transactional; incompatible parent kinds and Scene descendants are rejected without changing the outline. Conversion Undo/Redo now covers both structural subtree conversions and direct Scene↔Section/Chapter operations, checking recorded sibling identity/type/order atomically and restoring unplaced Scene ordering. | Current source after `929a90b2`: complete `story-storage --lib` passes 216/216 (4 threads, 211.77 s); production PTY `scene_chapter_conversion_round_trip_is_discoverable_and_persists_in_production_pty` passes 1/1 (24.83 s) with actual menu and Ctrl+Z/Ctrl+Y for direct Scene↔Chapter and Scene↔Section. Existing populated subtree conversion PTY and storage coverage remain. Full T4 not run. | Open; human acceptance pending. | Author retests direct Scene/Section/Chapter conversions, unplaced Scene conversion, populated subtree conversion both ways, identity/metadata/association/inclusion retention, invalid leaf rejection, atomic Undo/Redo and save/reopen. |
| B35 document references, B36 research library | P2 | Existing reference and research workspaces/services exist. | Current-source production PTY `production_pty_independent_pane_buffers_external_reference_and_focus_workflow` passes 1/1 (151.56s), exercising independent manuscript/reference panes, reference interaction/selection and pane focus through the production terminal. Research Coverage has separate production drill-down tests (see B21). | Not established through human UAT. | Author retests read-only external text, selection/copy, research links and cross-pane persistence, including the SSH clipboard environment. |
| B40 snapshots/recovery, B44 Reveal Codes, B46 annotations | P2 | Snapshot/recovery, semantic inspector and annotations have implementations. | Current-source production PTY `named_snapshot_compare_and_selective_restore_work_through_the_production_pty` passes 1/1 (12.95s): creates named snapshots through the author UI, compares revisions, selectively restores content and verifies a pre-restore checkpoint remains after reopen. | Open. | Author retests named checkpoints, readable comparisons, selective/full restore safety, Reveal Codes and annotation round trips. |
| B52 publication fields, B56 LaTeX, B57 preview, B59 help | P2 | Book fields/substitution, LaTeX and preview/help paths exist. | Current-source production PTY `publish_menu_creates_and_runs_compile_configuration_in_a_real_pty` passes 1/1 (43.93s): edits Book standard/custom metadata through Tools, compiles built-in and `<$cover-artist>` tokens, verifies independent heading/TOC controls, saved values and unchanged source after reopen. An earlier expanded heading/TOC PTY verifies visible profile controls, item overrides, generated Markdown and EPUB. Quick Compile DOCX workflow also passes 1/1 with output inspection. | Open; human acceptance pending. | Author retests canonical Book metadata, custom substitution, output formats, diagnostics, publication preview and help; no T4. |

Pane navigation follow-up: on current source `9894e83a`, the exact approved
Ctrl+Backslash prefix journey passes through a real tmux PTY outside the
sandbox (1/1, 16.73s). The sandbox attempt skipped nested tmux because socket
creation is denied and is not counted. Windows Terminal-over-SSH human
acceptance remains open.

## Immediate work order

Additional current-source evidence at `4036a7f1`: the production PTYs
`inline_plotline_creation_preserves_pending_membership_through_the_production_pty`
and `inline_character_creation_preserves_pending_roles_and_cancel_semantics`
pass 1/1 each (17.15s and 28.19s). The historical T4 plotline failure was a
PTY startup/readiness assertion before any menu was rendered; current Linux
production reruns pass. Association semantics still require author retesting.
The historical T4 `whole_document_snapshot_restore_requires_confirmation_in_the_production_pty`
failure also passes a current-source production recheck 1/1 (7.52s); the old
log exposes only its clean-exit assertion, so its original cause is unknown.
At `138cd6d8`, the pane-prefix PTY also passes 1/1 (32.78s) with both nested
Screen and tmux paths active outside the sandbox; the sandboxed run skipped
those paths due socket/PTY restrictions. Windows Terminal over SSH remains
unverified.
The stale-focused-pane recovery guard unit test passes 1/1 at this source and
proves the first ambiguous edit is discarded without modifying either the
fallback or formerly focused document; this is not human acceptance.

1. Alpha 193 is available for human acceptance; its package records the complete T4 result and focused retests. Continue independent retained Beta 1 work while that gate is open.
2. Keep P0 save/discard/backup recovery, pane/document identity, hierarchy, editor, character, proofreading and publication workflows under the exact-revision critical gate in `tools/test_critical_regressions.sh`.
3. T4 on source `970435f0` is complete but not green: the two retained recursive-Scene failures are explicitly deferred by #120; the five ignored cases are itemised in Alpha 193. Repeat T4 only for Beta release qualification and preserve all human acceptance gates.

**Critical package gate extension:** `tools/test_critical_regressions.sh` now
includes Write-or-Die and the combined P0 external-conflict/Scratch-discard
exit journey in addition to the 11 workflows previously passed on Alpha 193's
source. The exact Write-or-Die PTY passed 1/1 in 28.19 seconds, covering
repeated inactivity, resumed writing, re-armed penalties, two successive
challenges and persisted records (draft checkpoints max 6 ms). The combined
conflict/discard PTY passed 1/1 in 8.43 seconds and verifies external bytes
remain unchanged and discarded recovery is cleared. The full three-pane
outline/editor/clipboard author journey was then
added to the gate and passed 1/1 in 124.46 seconds, including workspace
restoration and persisted manuscript verification. Repeated Find/Enter
navigation plus save/reopen passed 1/1 in 4.51 seconds; the production
Scrivener import/edit/reopen/DOCX compile journey passed 1/1 in 27.62 seconds
with source fingerprint preservation. The gate now runs 16 cases. These
focused additions do not constitute a new full T4 result or human acceptance.

**Integrated gate result:** the complete serial command
`tools/test_critical_regressions.sh` passed 16/16 at commit `8f76ce38` with
zero failures. Full output is `/tmp/wide-critical-gate-970435f-16.log`. The
application source is unchanged from Alpha 193's T4-tested `970435f0`; this is
not a new T4 result or human acceptance.

The package gate has since added two character workflows. Empty-cast
character authoring/matrix/persistence passed 1/1 (45.43s), and directional
relationship plus scene-linked reference following passed 1/1 (13.59s) on the
same application source. The full serial 18-case sequence then passed with
zero failures; full output is
`/tmp/wide-critical-gate-970435f-18.log`. Human acceptance remains open.

Find/Replace now also has a critical-gate case for visible Replace All, Undo
and exact save/reopen restoration. The production PTY
`find_replace_replace_all_can_be_undone_and_the_original_persists` passed
1/1 in 11.47 seconds on the same application source. The gate now has 19
cases; the new case is targeted evidence and the 19-case sequence has not
been rerun.

This is a living register. Update a row only with source/test/package evidence; do not infer human acceptance from automation.


## T4 release-gate status — 18 December 2026

The first serial T4 at `4f5ce01d4782a16111da8b6df3c2d9c77bd2433c` was
incomplete and failed in terminal unit tests: 778 passed, 23 failed, 4
ignored; story-app 99/99 and story-storage 197/197 had passed. The PTY phase
was not reached. Every original failure has now been classified; the 23 cases
pass individually after fixture/assertion/reference corrections. The targeted
production backup-before-close PTY passes 1/1; strict terminal Clippy, format,
harness syntax and diff checks pass. This does not close T4. Restart the serial
full workspace + PTY gate against the next exact pushed revision and record
all ignored tests. Human acceptance remains open.

Focused current-source checks on `0b41dbf4` subsequently re-ran four PTYs that
failed in historical run `17aeea1c`: live manuscript counts (33.09s),
Keybinding Manager direct/menu routes (10.51s), staged SIGHUP recovery (5.35s),
and external Unicode review (8.21s); all pass. Additional older failures and
Analysis exact-document drill-down and heading-hierarchy/prose-open PTYs also
pass 1/1 each (7.20s and 8.16s). Their
dispositions are recorded in the handover. Recursive Scene hierarchy
cases are explicitly excluded from Beta 1 acceptance by #120. These targeted
rechecks do not replace a fresh T4 run, which remains reserved for Beta release
preparation.

## 21 December 2026 — complete T4 qualification status

Exact revision `bc48c812eefc10af39c94c83d668862185f7165d` completed all
workspace test targets up to the terminal PTY target under serial
`cargo test --locked --workspace -- --test-threads=1`. The PTY target took
5,318.34 seconds and reported 252 passed, 3 failed, 1 ignored; completed
targets total 1,639 passed, 3 failed and 5 ignored. Cargo stopped after that
failing target, so remaining workspace targets are not yet qualified.

Failure disposition:

| Historical/coverage item | Test | Finding | Classification / action |
|---|---|---|---|
| Clipboard and project-title paste | `full_screen_terminal_pastes_project_title_and_application_copy_emits_osc52` | Actual paste, OSC 52 emission, Save As and clean exit succeeded; assertion looked for the temporary staging path after promotion deleted it. | Harness expectation defect. Corrected to reopen the permanent destination; focused production PTY passes 1/1 (20.05s). |
| Recursive Scene hierarchy, deferred by #120 | `nested_scene_outline_is_visible_and_collapsible_through_the_production_pty` | Nested Scene creation was not selected in the PTY flow. | Deferred-scope failure; retain test and report, no Beta 1 scope expansion. |
| Recursive Scene hierarchy, deferred by #120 | `nested_scene_subtree_removal_and_restore_work_through_a_real_pty` | Test could not reach the expected Outline menu after its nested-Scene setup. | Deferred-scope failure; retain test and report, no Beta 1 scope expansion. |

The unrestricted run log is `/tmp/wide-t4-bc48c812-unrestricted.log`; the
earlier sandbox socket-permission failure is in
`/tmp/wide-t4-bc48c812.log`. Neither log indicates a manuscript-integrity
failure. The corrected harness test is not yet committed at this entry. The
next exact-revision T4 must use `--no-fail-fast` to attempt all workspace
targets, retain the two explicitly deferred failures, and expose any further
failures before classification.

### Completed no-fail-fast run and focused corrections

The full serial no-fail-fast run on `2c19cea5` completed all workspace test
targets: 1,638 passed, 4 failed, 5 ignored. Terminal unit tests were 837/1/4
(pass/fail/ignored, 639.44s); production PTY tests were 252/3/1
(5,318.22s). Failure details:

| Test | Classification | Correction / evidence |
|---|---|---|
| `inactive_research_pane_renders_its_project_items` | Test expectation defect. The Issues list is newest-first; pane index 1 selects the second visible row, “Check the coastal map”. | Updated the rendered-row assertion; focused unit passes 1/1. |
| `full_screen_terminal_creates_a_fiction_project_and_saves_a_scene_in_a_pty` | PTY synchronization weakness. Fixed sleeps did not establish the focus state before Enter; the suite snapshot retained the New Project dialogue. | Wait for rendered `[ Fiction ]` then `[ Create ]` before Enter; exact production PTY passes 3/3 (20.33s, 20.17s, 20.29s). |
| `nested_scene_outline_is_visible_and_collapsible_through_the_production_pty` | Recursive Scene feature outside Beta 1 scope per #120. | Retain and report; no scope expansion. |
| `nested_scene_subtree_removal_and_restore_work_through_a_real_pty` | Recursive Scene feature outside Beta 1 scope per #120. | Retain and report; no scope expansion. |

The full-run log is `/tmp/wide-t4-2c19cea5.log`. Targeted corrections are
currently uncommitted at the time of this note; after commit and push, run
another complete serial no-fail-fast T4. Preserve and report the two deferred
test failures unless a later author decision changes #120.

### Full T4 qualification on `970435f0` — 21 December 2026

Exact pushed revision `970435f0342abc20ce8c47900f181affbb50d0fd` completed the
serial full workspace suite with `--no-fail-fast` in isolation. Log:
`/tmp/wide-t4-970435f0.log`. Aggregate: **1,640 passed, 2 failed, 5 ignored**;
terminal unit 838/0/4, production PTY 253/2/1 (5,335.93s). The two failures
are retained recursive-Scene PTYs, which #120 explicitly excludes from Beta 1
acceptance. They remain test failures, not passes or suppressed tests; all
retained-scope test targets passed. Therefore T4 execution is complete, but the
full gate is not green. Automated results do not imply human acceptance.

### Alpha 193 package

Alpha 193 at `test-builds/alpha-uat-193-970435f` is built from exact T4-tested
application source `970435f0342abc20ce8c47900f181affbb50d0fd`; the
`current-test` link points to it. The package includes the exact T4 summary,
full raw test output, and focused consolidated human UAT checklist. Release
build, two generated sample integrity checks, launch/sample-open/clean-exit,
diagnostic sidebar, pane-prefix, relocation and checksum verification pass.
The critical production regression gate passed when the package was
published; the gate is now 19 workflows and its full current-tree run is
recorded below. Human acceptance is pending; T4 remains completed but not
green because of the two deferred recursive-Scene tests and five ignored
cases documented above.

### Post-Alpha 193 verification on current pushed tree — 21 December 2026

At exact current tree `45fc4b917533836ea329a2e08aaf8e6490bf9ebe` (application
source remains the T4-qualified `970435f0342abc20ce8c47900f181affbb50d0fd`),
`bash tools/test_critical_regressions.sh` passed all **19/19** package-critical
production PTY author workflows, serially. This includes P0 backup/exit,
conflict and Scratch discard, Save All conflict, independent references,
three-pane Characters/Scene Metadata, character relationships, integrated
outline/edit/clipboard, bulk hierarchy, B33 conversion, formatting, spelling,
Write or Die, Find/Replace with Undo, sustained typing, Scrivener
import/edit/reopen/DOCX compile, and publication heading/TOC output. This is a
targeted T2 gate, not a new T4 run and not human acceptance.

The existing private real-manuscript harness was also run as
`python3 tools/real_manuscript_regression.py --phase full --book all
--run-id alpha193-full`. Fixture SHA-256 validation passed and all three
Scrivener source trees were fingerprint-identical before and after. The three
generated EPUBs passed EPUBCheck. The tool reports all checked manuscript
bodies preserved after the documented import policy and reopen, with no
unexplained body changes; however, the imports remain marked incomplete due to
known Scrivener RTF fidelity review warnings, and differences from historical
EPUB references remain provisional pending source-side and author review.
This does not establish publication fidelity or human acceptance. Private
reports and generated projects remain only in ignored `reports/alpha193-full`
and `generated/alpha193-full`; no fixture content or report was added to Git.

The initial comparison used the default WIDE EPUB while Scrivener imports also
store one source-format profile per compile format. The harness now compiles
each stored profile to EPUB and records separate candidate-only comparisons;
it does not infer which historical EPUB maps to which source format. On the
follow-up run `alpha193-profile-full-2` at tree `6f8dabff`, all six imported
Scrivener-profile EPUBs compiled and passed EPUBCheck. The output still carries
profile warnings, and candidate differences remain unresolved rather than
being declared import or renderer defects without a confirmed source-format
mapping. Harness unit tests pass 27/27. This strengthens evidence and exposes
the remaining fidelity question; it is not a product correction or acceptance.

## 21 December — production character-category grouping regression

The retained #121 character workflow now has a production Linux PTY test for
the previously unit-only custom categorical grouping path:
`character_custom_category_grouping_is_discoverable_and_collapsible_through_pty`.
It opens Characters through Navigate, opens the contextual Characters menu,
chooses an author-defined Enum field, checks two populated categories and
Unassigned in rendered output, collapses/reopens a group, and verifies the
character metadata after reopening the project. It passes 1/1 (14.62 s).
The existing empty-cast character creation/dossier/relationship journey also
passes 1/1 (45.37 s); the grouping unit test passes 1/1. Strict terminal
Clippy, formatting, PTY Python syntax and diff checks pass. The critical gate
script now contains 20 workflows. After a clean-worktree package gate exposed
intermittent PTY failures, the complete sequence was run from one compiled
test binary and passed 20/20. No application behavior changed, T4 was not
rerun, and author acceptance remains open.

## 21 December — package-gate PTY timing follow-up

Clean-worktree package attempts stopped intermittently at the Scrivener import
and failed-backup close PTYs, while focused and development-tree sequence
reruns passed. An extra wait in the close test did not resolve the failure. A
diagnostic package attempt captured the close command dispatch with no
completion event before timeout and the File menu still open; this leaves
application responsiveness as well as harness timing to investigate. The
gate now compiles its PTY executable once and runs the exact 20 workflows
serially from that binary; the complete sequence passed 20/20 in the working
tree. A clean-worktree packaging run using the revised runner remains
required. Logs and diagnostics are recorded in the handover.

The revised single-binary runner itself passed all 20 workflows on the
development tree, but a clean-worktree package run at `316e11dc` still failed
the failed-backup close journey with `Close Anyway (x)` visible after the key
was sent. Focused normal and diagnostic reruns passed. Diagnostic timing of
the project-close preflight was 0.6–0.7 ms in those passing runs, ruling out
that operation as a demonstrated source of the delay but not explaining the
package-only failure. Alpha 193 remains current; this backup close path is
not considered regression-qualified for the newer revision until the clean
package gate passes.

The package gate at `f3403901` failed the same way; the exact package log is
`/tmp/wide-alpha194-f3403901.log`. Five repeated serialized pairs of the
failed-exit and failed-close backup PTYs passed 10/10 in the development
tree. The discrepancy is still unclassified. Do not count these reruns as a
clean-worktree package pass; Alpha 193 remains the current UAT package.

**Backup modal focus safety hardening:** an app-level backup failure choice
now precedes stale-pane key guards, because its explicit choices cannot edit a
document and must remain available when pane focus needs repair. The unit
`backup_failure_override_precedes_stale_focus_key_guard` and production
failed-close backup PTY pass 1/1 each; strict terminal Clippy, formatting and
diff checks pass. This does not yet explain the package-only intermittent
failure. Run the complete critical gate and a clean-worktree package check at
the new commit before claiming regression qualification.

An opt-in test-only key trace records only Esc/r/x receipt and backup-modal
state. The focused failed-close production PTY passed 1/1 and verified that
`x` reached the dispatcher and dismissed the modal. The clean-worktree
intermittent remains unresolved; Alpha 193 is still the qualified fallback.

At pushed revision `b8d7bd53`, the serial critical production PTY gate passed
20/20. This protects the listed P0 backup/exit, pane identity, outline,
formatting, proofreading, Write-or-Die, sustained editing, import and
publication journeys at T2. The clean-worktree packaging discrepancy for the
failed-backup close test remains an open investigation, and Alpha 193 remains
the last revision with full T4 evidence. Human acceptance is still required.

The critical T2 script now also includes three previously uncovered Alpha 185
Outliner workflows: non-primary `Alt+Shift+Insert` Section creation,
`Shift+Arrow` cross-Section Chapter movement, and Ctrl+Space-selected
Section/Chapter publication inclusion. Each production PTY passed individually
at `a82e403d` (1/1 each, persisted outcomes checked). The updated 23-workflow
combined gate must still be run at its committed revision before it is called
green as a whole.

**Expanded critical gate at `7f9bcf85`:** all 23 production PTY workflows
passed serially. This added permanent coverage for the historically regressed
non-primary Section shortcut, cross-Section Chapter movement, and structural
Ctrl+Space inclusion. Exact-source T2 is green at this commit. Ten repeated
clean-worktree runs of the P0 failed-backup close PTY at `a82e403d` passed,
but earlier isolated failures remain unexplained. Do not close the P0 human
acceptance gate or label the intermittent fully resolved. T4 remains the
completed-but-not-green Alpha 193 baseline: 1,640 pass, 2 explicitly deferred
recursive-Scene failures, 5 ignored.

**P0 close-gate classification:** traced clean-worktree failure showed the PTY
screen on `Close Project` while Enter dispatched `file.import-scrivener`.
The cause was the shared test helper's queued Down input during a short poll
window, not the WIDE Close Project command. The helper now waits for each
rendered selection change and requires the target highlight to stay stable
before Enter; diagnostics record the command ID. The focused failed-backup
close PTY passed seven consecutive runs after the harness correction. The
application's human acceptance gate for safe failed-backup/discard/exit is
still open. Full 23-case T2 and packaging must be repeated at the corrective
commit.

**Final menu-helper recheck at `31810614`:** all 23 critical production PTYs
passed serially. The prior run at `646c0eae` exposed that the new selection
parser read an Outliner `▸` in a split pane; parsing is now bounded to the
rendered menu overlay, and the long pane test plus the whole gate pass. The
failed-backup close harness race is considered corrected with repeated
focused and combined evidence. Human acceptance of the P0 safety behavior
remains pending; full T4 remains the non-green Alpha 193 baseline.

**Backup-close follow-up:** after the menu synchronization correction, the
fresh isolated gate at `f7c0bb2c` still intermittently failed after `x`. Trace
shows the app received it with `pending=CloseProject` and set
`backup_transition_bypass=true`; it does not prove that project closure and
redraw completed. A passing focused transition measured 636,531 µs. Added
transition start/finish tracing for the next isolated reproduction. The stale
Down/menu dispatch defect is fixed as a test-harness race; the post-dispatch
close/refresh discrepancy remains unclassified and the full 23-case package
gate is not green at `f7c0bb2c`.

The menu-selection helper also waits for the rendered `· actions` overlay
before sending Down, addressing a second harness race observed after cancelling
a backup prompt. The focused failed-backup close case passed with this change;
its transition trace recorded a 628 ms completion. This diagnostic correction
requires repeat and full critical-gate verification before package publication.

### 21 December — production critical regression gate update

The serial critical PTY gate at exact pushed revision `bd44d3c1` passed
23/23 workflows. A reproduced failed-backup exit failure was caused by the
PTY harness not dismissing the first-run Welcome screen before waiting for
fixture prose and sending Ctrl+Q. The harness now establishes startup state,
waits for the fixture content, and verifies Ctrl+Q event receipt through an
opt-in trace. Failed-backup close and exit tests both pass individually and in
the combined gate. Human UAT remains required for safe exit/discard behavior;
this automated evidence does not close that acceptance gate. No T4 was run.

The critical serial production gate was expanded to 25 workflows and passed
with zero failures. It now includes actual Outline subtree Ctrl+C/Ctrl+V and
structural Undo/Redo in addition to the earlier 23 workflows. The workflow
assertions verify post-reopen structure/content for copy/paste and author-facing
removal Undo/Redo. The 25×3 bulk-generation PTY also drives one Ctrl+Z and
one Ctrl+Y through the production terminal before reopening and verifying all
25 Chapters and 75 Scenes. This exact journey passes 1/1 on the Alpha 201
source (11.25 s). It supersedes the older recorded 167-27 automated coverage
gap; human acceptance remains separate.

**Backup-close qualification follow-up:** an isolated package gate at `544fafe4`
failed after Close Anyway reached the close transition but before its completion
trace appeared within the prior four-second assertion. Focused current-tree
measurement then completed in 560 ms, including 493 ms to create the temporary
start project. Added opt-in stage tracing and a 15-second diagnostic wait; the
focused test passed. This is unresolved intermittent behavior, not a proven
product or harness fix. Do not publish a newer UAT until a clean package gate
passes; Alpha 193 is preserved as fallback.

A follow-up isolated package attempt after `83c19c79` failed before the second
Close Project menu overlay: the rendered screen and PTY tail were blank after
Cancel Close. Because F10 receipt was not captured in that attempt, the cause
is unresolved. Test-only tracing now includes F10 and `/`; a focused rerun
passed but does not clear the isolated failure. Keep the failed-backup close
P0 human acceptance gate open and do not claim stable isolated packaging until
a clean critical gate passes.

A third isolated package gate at `163a07f6` failed before Ctrl+Q because the
exit-backup PTY observed no startup screen within its prior ten-second wait.
This differs from the post-Cancel blank-screen and close-transition failures.
The test now captures process liveness/state and allows a bounded 30-second
cold-start diagnostic window. The focused current-tree test passes, but isolated
startup/close reliability is unresolved until a clean package gate completes.

**Close-transition correction (working source after Alpha 193):** repeated
process sampling showed the synchronous temporary-start-project creation could
hold the terminal UI thread in I/O wait after Close Anyway. That work now runs
in a background worker; Escape cancels while retaining the project, and Ctrl+Q
can exit while preparation is pending. Session and manuscript checkpoints are
suppressed during the pending transition to prevent restoring a discarded
draft. Focused unit and four production close PTYs pass, including a debug-only
three-second delayed start-project creation with live Escape cancellation,
external-conflict discard, failed-backup override and verified backup close.
The PTY verifies project prose is unchanged after the cancelled operation. The
serial critical gate `./tools/test_critical_regressions.sh` passed all 26
production PTY workflows after `93256ffc`. This is targeted T2 evidence, not a
new T4 run. Alpha 193 remains the immutable T4-qualified snapshot at
`970435f0342abc20ce8c47900f181affbb50d0fd`; this correction is not in that
package and has not yet been packaged. Human acceptance remains pending.

**Proofreading regression-gate addition:** the production PTY
`escape_dismisses_spellcheck_activity_and_returns_to_its_author_pane_through_production_pty`
exercises the previously reported repeated-finding defect: it follows the
second misspelling, asserts the yellow source highlight moved, dismisses Spell
Check, and asserts the transient highlight and activity pane are gone. It
passes 1/1 (8.75 s) on current source and is now included in
`tools/test_critical_regressions.sh`. The 26-case gate passed at its prior
revision. The expanded 27-case gate has now passed as a whole. Its first run
had failed at the multi-buffer conflict PTY's five-second post-quit assertion;
the test lacked screen/status diagnostics. Three isolated reruns and the
expanded gate passed after adding prompt and timeout diagnostics. The earlier
failure is unclassified, so do not claim intermittent exit timing is fixed.
No T4 or human acceptance is claimed.

The first clean Alpha 194 packaging gate also aborted in the external
conflict/Scratch test. The terminal output was a manuscript conflict error
before the workflow's expected live-editor assertion. The PTY had replaced the
file without confirming that the editor had rendered the saved baseline. A
readiness wait now guards the external mutation. The affected combined
conflict/Scratch, external-save, no-save-quit and no-save-close production
PTYs pass individually (4/4). This is consistent with a test startup race but
not a proven root cause; repeat the clean package gate before claiming it.
Alpha 194 was not published; Alpha 193 remains the T4-qualified fallback.

The second clean Alpha 194 gate at `ddb5044d` passed the conflict workflows,
then failed `production_pty_sustained_typing_autosaves_and_reopens_exact_manuscript_text`:
the final paragraph was visibly incomplete after the eight-second render wait.
Three isolated current-source runs pass (~29 s each), so the failure remains
unresolved under serial-gate conditions and cannot be dismissed as harness-only.
The PTY now records sent character count, elapsed time, terminal tail, exact
managed manuscript state and a compact render/persistence trace on failure.

### Alpha 194 exact-source package result and evidence correction — 21 December 2026

The later clean packaging attempt completed successfully from pushed source
`e6098994898d6a06b94996d92df56ac5542ccea9`. Its critical serial production
gate passed **27/27** workflows, including the sustained typing journey; the
isolated release build, two generated sample database integrity checks, bundle
checksums, launch/sample-open/clean-exit smoke, pane restoration checks, debug
diagnostic PTY and package-prefix recovery checks passed. Alpha 194 is at
`test-builds/alpha-uat-194-e609899`, and `current-test` references it. It is a
T2 exploratory snapshot; no T4 was run on this revision and human acceptance
remains pending.

The Alpha 194 bundle summary accidentally retained hard-coded “19” workflow
counts while the actual gate ran and passed 27. The package is immutable; its
summary count is inaccurate, although the package run output recorded the
27-case success. Pushed correction `3cce84f1` makes the generator parse the
actual gate count and include the complete critical gate log in future
bundles. Its packaging-state tests pass 17/17 with one historical retired-
package fixture skipped. This does not alter Alpha 193 or its full T4 evidence.

The prior sustained typing gate failure remains a recorded intermittent event
and was not erased by the later pass. On the successful current-source run,
instrumentation recorded 506 input/render samples (56 ms p95 and 92 ms max
end-to-end; handler p95 5 ms, draw p95 43 ms, 11 autosaves, 45 ms max
autosave). This is useful responsiveness evidence but not exhaustive
large-project performance acceptance.

### Additional retained Beta regression protection — 21 December 2026

The current source already had production PTYs for Ctrl+Space multi-select of
Sections/descendants and bulk editing of selected Scenes; these are now added
to `tools/test_critical_regressions.sh` so Alpha 185's container-selection
report (#124) is protected through visible workflow, not just unit state.
Both additions passed individually. The complete 29-workflow serial T2 gate
then passed on the exact worktree with log `/tmp/wide-critical-29-final.log`.
An earlier run failed once in the three-pane workflow (empty rendered screen
after menu navigation); that case passed alone and immediately after its
longest predecessor. A later run failed once while the planned-word PTY waited
for clean exit; the case passed in an adjacent three-test sequence and five
consecutive isolated repetitions. These remain unclassified intermittent
failures. The planned-word PTY now includes terminal-tail and child-process
status diagnostics if it recurs. No T4 or human acceptance is claimed.

**Alpha 167-27 follow-up:** one Ctrl+Z now undoes the 25 Chapter × 3 Scene
generation as a single structural operation; one Ctrl+Y restores it. Storage
history persists across reopen and reuses stable identities. Undo refuses
atomically if generated prose or additional child content has been authored,
so it cannot hide that content. Verification: the affected storage crate
passed 202 tests, focused safety tests pass for changed prose and an added
Scene, and the production PTY `bulk_hierarchical_outline_generation_creates_twenty_five_chapters_and_seventy_five_scenes`
passes 1/1 through the actual Outline dialogue and Ctrl+Z/Ctrl+Y. Formatting,
diff checks and strict Clippy pass. This is automated evidence only; human
acceptance is pending. Atomic Undo/Redo for other structural operations
(duplication, movement and subtree conversion) remains outstanding.

**Alpha 195 packaging checkpoint:** revision `91fb3b0e` passed all 33 critical
production PTY workflows; a following run at `c28c5d31` failed the backup
close case (“Cancel Exit did not keep the project open”), then that exact case
passed alone 1/1 (2.58 s), leaving the cause unclassified. Packaging also
revealed that the sample CLI creates migration snapshot projects; sample
generation now identifies only the two configured project roots and ignores
snapshots. This is critical T2 evidence, not full T4. Neither attempt
published a bundle. Human acceptance remains pending.

At `c28c5d31`, the selected-container production PTY failed once with no
rendered menu, then passed alone 1/1 (8.63 s). The packaging debug-sidebar
restore smoke also failed once because test input was sent before menu
dismissal/palette activation; explicit visible-state synchronization is now
added. A fresh isolated journey passed, although one run had an 8-second clean
exit timeout despite `shutdown_authoring_completed`/`shutdown: ok` in its
diagnostics. Process-state evidence is now emitted on recurrence. These cases
remain unclassified; no assertion or timeout was weakened. Latest package
candidate is not yet published.

The `bf6e2efd` package attempt then showed relocated smoke was selecting a
hidden migration snapshot created during the first smoke. Bundle smoke now
chooses the two names from the committed fixture definition; the helper test
passes with an extra snapshot present, and an actual smoke against a disposable
Alpha 194 copy with snapshot directories passed diagnostic launch, sample
open and clean exit. The current exact revision still requires critical-gate
and complete package verification.

Alpha 195's critical-gate stop was traced to missing onboarding dismissal in
the structural Undo/Redo test mode: first-run Welcome consumed Ctrl+/ and kept
the PTY out of the expected workspace. Added that mode to the existing
onboarding setup; the exact production test now passes 1/1 (8.12 s). Alpha 195
remains immutable with its original failure log; this correction will be in a
later package after the next coherent implementation checkpoint.


**Collective Outline duplication failure containment (22 December 2026):**
Duplicate and Ctrl+C/Ctrl+V now use one application-level multi-root operation.
It checks that each selected identity is active and pre-reads every Scene and
structural prose document in the selected subtrees before creating a copy. If
a later storage operation still fails after an earlier root copied, completed
copies are moved to recoverable Removed Documents; they are not deleted and no
partial copy remains active in the Outline. A story-app failure-injection test
forces the second Scene copy to fail and verifies both original sources remain
byte-identical, the active outline contains only the originals, and the first
copy remains recoverable. The real production subtree copy/paste and Duplicate
PTYs both pass (1/1 each); strict Clippy and format/diff checks pass. This is
story-app T3 now passes 100/100; focused PTY copy/paste and Duplicate each pass
1/1. The initial crate run surfaced three stale assertions: one expected the
old visible Scene heading, and two expected no notice despite a verified schema
72 pre-upgrade backup. Tests now assert the approved hidden-heading default and
that the relocated verified backup still exists. Strict Clippy, format and diff
checks pass. No T4 or human acceptance. Residual limitation: compensating rollback is recoverable rather than a single SQLite/filesystem
transaction; if archival itself fails, the error names the copies that remain
recoverable and does not claim the operation was atomic. Batch duplication
Undo/Redo and cross-parent collective movement remain outstanding.


**Critical-gate startup readiness correction (22 December 2026):** The first
Alpha 197 gate stopped in `production_pty_independent_pane_buffers_external_reference_and_focus_workflow` before its first key: the reconstructed terminal screen was blank and the test attempted to open View after only a 250 ms sleep. The exact workflow reproduced this 26-second startup race in isolation. The harness now waits for a rendered Welcome or project status before sending input, then waits for Editor or opens Outline with visible-state checks. The same exact production workflow passed after this correction (1/1, 146.03 s). This establishes a PTY startup-synchronization defect, not an application pane regression. The complete critical gate and package verification must still pass on the corrected pushed revision; the failed Alpha 197 attempt published nothing.


**Critical-gate shared PTY startup readiness (22 December 2026):** The corrected
external-reference journey passed, but the next workflow failed at the same
pre-input blank screen in `open_outline_menu`. This confirms the defect was a
shared harness startup race, not limited to one workflow. Both Outline/global menu
helpers now wait for rendered Welcome/project status and dismiss Welcome before
Ctrl+/; the same collective Scene movement PTY that failed at startup now passes
1/1 (6.93 s). No menu operation or product assertion was weakened. The critical
gate must still be rerun against a pushed revision before packaging.

**P0 close-path responsiveness (22 December 2026):** Fresh-project schema bootstrap now applies migrations 1–72 and their version records in one transaction. This removes dozens of durable commits from creating the blank temporary project used after explicit close. Existing-project upgrades remain unchanged and retain pre-upgrade backup handling. Evidence: focused `story-storage` create/reopen and migration tests 5/5; `production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override` 1/1, 5.79 s total (prior isolated reproduction failed at 23.68 s with 13.5 s in blank start-project creation). Full critical-gate, T4 and human acceptance remain outstanding.

**Verification note (22 December 2026):** After the fresh-project bootstrap change, the critical package gate failed at workflow 2/33 because the child was in uninterruptible `jbd2_log_wait_commit` during startup while host I/O pressure was elevated. The exact workflow passes 1/1 twice against the warm local build (5.79 s, 5.74 s). This is presently classified as environment/load-sensitive, not proven harness-only or application-only. The gate did not complete; no new UAT bundle was published. Alpha 196 remains current until a later package succeeds.

## Alpha UAT 197 — exploratory package after P0 close-path correction — 22 December 2026

Package `test-builds/alpha-uat-197-5e7100b` was published from exact pushed source `5e7100b28f776705dc59685d6f052be4dcdbed26`; `current-test` points to it. The new schema bootstrap applies fresh-project migrations 1–72 in one SQLite transaction. Affected `story-storage` T3 passed 206/206, strict Clippy/format/diff checks passed, and the exact failed-backup close PTY passed twice in the warm local build. The package's 33-case critical gate did not complete: workflow 1 passed; workflow 2 failed before interaction because the terminal process was in `D` state waiting in `jbd2_log_wait_commit`, with blank screen at the 15 s startup bound. The gate exit was 101 and the failure log is included. Treat this as unresolved I/O/load-sensitive evidence; do not claim 33/33 or a full T4 pass. Offline release build, generated sample DB integrity, diagnostic PTY, launch/sample-open/clean-exit, prefix create/restore, relocation and SHA-256 checks passed. Human acceptance pending.

**All-level metadata analytics regression coverage (22 December 2026):** The existing custom-metadata analytics test now also applies a shared typed field to Book, Section, Chapter and Scene and verifies Book's applicable-owner denominator and value row. Focused `analytics_custom_metadata_reports_applicable_owner_denominators` passed 1/1. Existing Outliner rendering tests cover Book/Section/Chapter custom columns and Scene custom columns; structural metadata filter PTY exists. This is added automated evidence, not a new feature and not human acceptance. All-level workflow acceptance remains open.

## Alpha 208 UAT attribution and Write or Die warning — 26 December 2026

The author clarified that all findings reported in #126 were observed on
Alpha 208; Alpha 202 was used first and then replaced for the UAT session.
Do not classify these as 202-only findings. The markup rendering, word-count
and Kamikaze deletion accounting correction is pushed as `cb65f88c`. Commit
`c4bc55c6` adds a visible live countdown and five-step progress indicator,
progressive red/bright-red background on the active challenge draft, and keeps
the status visible while the grace count changes. Production PTY coverage
verifies emitted terminal color, repeated one-word penalties, resumed typing,
re-arming, consecutive challenges and source-manuscript isolation.

Verification on `c4bc55c6`: all 11 terminal challenge unit tests and the two
challenge/recovery PTYs passed; the full repeated-inactivity production PTY
passed 1/1 (65.62 s); terminal all-target strict Clippy, formatting, Python
syntax and scoped diff checks passed. This is automated verification only.
Write or Die human acceptance, Alpha 208 Spell Check acceptance, and the full
T4/release gate remain open. The historical full-workspace regression failure
on Alpha 208 remains unresolved and is not represented as passing.

## Critical gate correction on current source — 26 December 2026

The current 35-workflow critical production gate now passes 35/35 after
correcting a PTY sequencing gap in the 25-Chapter × 3-Scene test. That test
waits for the quantity and Scene count to render before it submits the real
dialogue operation; the batch, Undo/Redo and persisted hierarchy assertions
remain intact. Exact command: `./tools/test_critical_regressions.sh`.
The failed Alpha 208 package record remains immutable and failed; this pass
applies only to current source. Full workspace/PTY T4 and human acceptance
remain outstanding. Details and sequence are in the current handover section.

## Character Gender first-class choices — #126 / 132-005 — 26 December 2026

**Implementation:** The standard optional Character Gender value is Male,
Female, Other, or blank. It remains a field in the existing typed metadata
service; no parallel character schema was added. Existing Gender enums gain
the standard choices without losing their prior options or values. The
one-time standard-field check removes the old `Unspecified` default and
required flag, but does not rewrite stored character values. The profile's
Gender row normalizes legacy Man/Woman values for display and treats stored
former `Unspecified` values as blank. Authors can assign and clear the field
through the visible choice dialogue; grouping by Gender uses the same value.

**Automated verification:** `standard_character_gender_choices_use_shared_metadata_and_remain_optional`
and `standard_gender_choices_extend_legacy_schema_without_removing_existing_values`
pass (1/1 each), with the latter also verifying new characters in upgraded
projects start blank; `character_profile_opens_shared_custom_metadata_editor`
passes (1/1); `production_pty_character_authoring_workflow_is_discoverable_and_persistent`
passes (1/1, 46.49 s), including group filtering and save/reopen;
`production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist`
passes after one intermittent blank-screen/menu-navigation failure (1/1 on
retry, 59.55 s). Formatting and strict Clippy for the affected crates pass.
The intermittent menu result remains unclassified. This does not establish
human acceptance or a new full T4 result. The finding remains open pending
author retest of all four values, clearing, legacy-project display and grouping.

## Critical-gate cross-parent exit wait — 26 December 2026

The 35-case critical gate stopped at the cross-parent Outline move workflow
after all visible movement and persistence assertions had completed; the
process did not exit inside that test's 5-second post-save wait. The quit
helper returns once it submits the Save choice, while the real application may
still be completing its required asynchronous backup. The PTY now waits up to
45 seconds for process termination and retains full screen/output diagnostics
on timeout. The exact journey then passed 1/1 (8.51 s), including reopen
checks. Classify the first result as a test synchronization defect candidate,
not a demonstrated product failure. The complete critical gate must be rerun
on the corrected committed revision; T4 and human acceptance remain pending.

**Rerun on `bb673b09`:** `./tools/test_critical_regressions.sh` completed
35/35 production PTY workflows, zero failures and zero ignored tests. The
suite includes backup/exit choices, conflict-safe Save All, Scratch discard,
multi-pane and three-pane authoring, Character workspace, Outline bulk and
structural operations including B33, formatting, Spell Check, Write or Die,
search, sustained typing/autosave, Scrivener import/compile, publication
headings and chronology. This resolves the current critical-gate failure
classification on this exact source; Alpha 208's immutable failed log is
unchanged. Full workspace/PTY T4 and human acceptance remain mandatory and
open.

## Discarded edits and exact project resume — #126 — 26 December 2026

The author reported that Resume Last Project occasionally opened another
project after discarding changes. `production_pty_discard_restores_saved_baseline_after_autosave_without_backup_trap`
passes 1/1 on current source (6.85 s): it prepares two recent projects,
changes and discards autosaved working text, restarts, resumes, and verifies
the exact path, title and persisted manuscript baseline. This synthetic
journey does not explain the author's repeated real-project observation;
human acceptance is open. It is added to the critical P0 regression list.
The 35-case pass above predates this addition; a full run of the expanded
36-case gate is pending.

## External text authoring and tmux OSC 52 — #126 — 27 December 2026

File → New External Text File creates an unnamed Scratch buffer and opens the
existing safe Save Buffer As flow. File → Export Current Scene saves the
focused Scene to a new Markdown file outside the project; it refuses overwrite
and does not switch or mutate the source buffer. Targeted production PTYs
verify create/edit/Ctrl+S and export/overwrite refusal with persisted checks.
Committed and pushed as `a01d6046`; human acceptance remains pending.

WIDE's internal Ctrl+C/Ctrl+V cross-pane clipboard is independent of host
clipboard access. When `TMUX` is present, OSC 52 copy output now uses the tmux
DCS passthrough envelope. Exact-sequence unit coverage and a production PTY
with a tmux environment pass. This still depends on tmux allowing passthrough
and the outer terminal allowing OSC 52. The author must retest Windows Terminal
over SSH; synthetic Linux PTY evidence cannot establish host policy or key
interception. The author guide documents internal versus terminal clipboard
routes and the tmux prerequisite.

Targeted Spell Check production PTY currently exercises first and second
highlighted findings and Escape cleanup successfully. Human acceptance remains
open; no claim is made that this reproduces every Alpha 208 host/pane layout.

## Package-gate backup-close synchronization — 27 December 2026

The first Alpha 209 packaging attempt stopped before publication. Its 36-case
critical production gate passed the first two P0 backup-exit workflows, then
`production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`
timed out while reopening File → Close Project after Cancel Close. The app
screen still showed the menu, and the diagnostic trace recorded the first
close command but not a second Enter dispatch. On a serial exact-case rerun,
the workflow passed (1/1, 6.65 s); the trace showed Cancel, a second close
command, explicit Close Anyway, and clean start-screen transition. The PTY
now waits for the cancelled modal state and a fresh menu render, then polls
after the selected row settles before sending the retry. This is classified
as a test synchronization defect candidate, not a confirmed application fix.
The failed package did not publish or advance retention. Rerun the full
critical gate through the safe packager against the next pushed revision;
retain Alpha 208 as the last published fallback until then.

## B67 selected structural subtree duplication — 29 December 2026

Verified implementation commit: `0ff08869`.

API v1 now offers separately granted `outline.duplicate/selected_outline_item`
for the exact selected Section or Chapter. WIDE checks the captured project
revision and stable selected identity, displays an author confirmation, then
uses `WriterApp::duplicate_outline_items`; it does not expose a database or
direct file mutation route to the plugin. Existing recursive copy and grouped
structural history retain identity/content handling and guarded Undo/Redo.
The Python SDK exposes `duplicate_outline_subtree(...)`. Scene targets are
rejected. Dirty managed editor buffers are saved before the invocation
revision is captured because the canonical duplication service copies stored
documents.

Verification: Plugin Host 36/36, Python SDK 19/19, production terminal PTY
`production_pty_previews_and_applies_selected_plugin_outline_movement` 1/1
(13.83 seconds), covering external Python IPC, selected movement and subtree
duplication previews, rendered duplicate, Undo/Redo, save, clean exit and
persisted new identity. App rollback and storage grouped structural
Undo/Redo tests each pass 1/1. Formatting, Python syntax, scoped diff checks
and terminal compilation passed. Full T4 and human acceptance were not run;
B67 remains partial.

## B67 selected structural subtree conversion — 29 December 2026

The external plugin API now has a separately granted
`outline.convert/selected_outline_item` proposal for converting the exact
selected Section to Chapter or Chapter to Section. WIDE captures the stable
selection and project revision, saves dirty managed documents, previews the
target kind, rechecks identity and revision, then calls the existing
`WriterApp::convert_structural_node` service. That service validates the full
subtree and preserves its atomic conversion and guarded Undo/Redo behavior;
no plugin database/file access or parallel conversion implementation was
added. The Python SDK exposes `convert_outline_subtree(...)`; Scene, same-kind,
malformed and stale-selection proposals fail closed.

Verification: Plugin Host 37/37; Python SDK 20/20; production PTY
`production_pty_previews_and_applies_selected_plugin_outline_movement` 1/1
(20.82 s), extended to run an external Python conversion command and verify
preview, rendered Section, conversion Undo/Redo, save, clean exit and reopened
structural kind/identity. Existing B33 conversion service tests remain the
subtree-preservation evidence; this PTY specifically verifies the plugin
boundary. Formatting, terminal compilation and scoped diff checks pass.
Human acceptance and full T4 remain outstanding; B67 remains partial.

## P0 stalled-backup explicit exit retest — 29 December 2026

On current source `6b912a4a`,
`cargo test --locked -p writers-ide-terminal --test pty_smoke
production_pty_can_explicitly_exit_while_backup_worker_is_stalled -- --exact
--nocapture` passed 1/1 in 2.57 seconds. This is an isolated current-source
regression pass. It does not erase Alpha 216's failed/incomplete integrated
39-workflow gate, establish a full T4 pass, or close human acceptance of the
P0 backup/exit behavior.
