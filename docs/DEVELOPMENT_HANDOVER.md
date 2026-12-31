# Version 1.0 development handover — 29 December 2026

## B54 scoped File → Print workflow — 31 December 2026

File → Print now captures the originating manuscript pane context and lets the
author cycle, using Alt+S, through any available Selection, Current Document,
Current Continuous View and Entire Manuscript scopes. Selection text and
document identities are captured before the destination chooser opens, so
subsequent modal navigation cannot retarget the scope. Current-document and
continuous-view output use a temporary Compile IR projection; selected prose
uses an ephemeral segment. The renderer does not write or rearrange canonical
manuscript content. The chooser identifies the selected scope and output
format and the completion message reports the scope and resolved output path.

Focused app coverage inspects single-document, multi-document continuous-view
and selected-text output, and confirms the source prose remains unchanged.
The production PTY opens Print from the File menu, enters a Scene, creates a
text selection, cycles through Selection and Current Document using Alt+S,
and cancels; the existing File → Print PDF PTY compiles and verifies the
full-manuscript PDF. Human acceptance remains open.
Direct printer dispatch and real Typst renderer verification remain
outstanding under B54.

## B51 missing-versus-excluded reference diagnostics — 31 December 2026

Compile diagnostics now distinguish a dangling cross-reference whose target
Scene no longer exists (`xref-target-missing`) from a valid target omitted by
the current project/publication inclusion (`xref-target-excluded`). The
application passes a catalog of non-deleted Scene IDs into the Compile IR
while continuing to omit excluded prose from rendered output. Messages and
remediation differ: a missing target directs the author to select an existing
Scene or remove the stale Story Link; an excluded target directs them to
include it or update/remove the link.

Focused verification passed: the renderer test covers both classifications,
stale destination anchors, and omitted cross-reference lists; the app test
creates a real Story Link, excludes its destination and checks the diagnostic;
the pipeline test checks catalog propagation for an unplaced Scene. These are
automated results, not human acceptance. No T4 suite was run.

## B24/B38 guided timed-event authoring — 30 December 2026

Analysis now directly exposes guided creation and editing of timed Story
Events. Event creation preserves the current workspace, so authors remain in
Timeline when adding chronology while manuscript focus and pane identity stay
untouched. The production PTY verifies the menu dialogues, 39h/11h/expired
deadline display, chronological ordering, live Timeline beside unsaved prose,
linked Scene Metadata edits, and persisted event and scene times after
save/reopen. `cargo fmt --check` and
`cargo test -p writers-ide-terminal
production_pty_story_clock_edits_calendar_chronology_and_reopens --test
pty_smoke -- --nocapture` pass (1/1, 68.33 s). This remains automated evidence;
human acceptance and broader B24/B38 completion are outstanding. The complete
T4 suite was not run.

## B45 selected-text footnote safety — 30 December 2026

Insert → Note previously replaced a selection with the footnote reference,
discarding the selected prose from the working buffer. It now inserts the
reference at the selected range's trailing edge and preserves the original
selection content. Automated coverage now selects actual prose in both a
focused terminal unit workflow and the production Insert-menu PTY, then checks
the persisted source after Save/reopen. `cargo fmt --check`, the focused
footnote command unit (1/1), and
`cargo test -p writers-ide-terminal
footnote_is_inserted_through_the_real_insert_menu_and_persists --test pty_smoke
-- --nocapture` (1/1, 9.50 s) pass. Existing footnote/endnote output and note
manager coverage remains. Human acceptance and broader B45 output-format
coverage remain open; no T4 suite was run.

## B51 passage-anchored source references — 30 December 2026

Insert → Cross-Reference now captures a selected source passage as the link's
revision-aware `source_anchor`. Compilation renders a stable source anchor and
links the selected excerpt back to it in the generated cross-reference list;
the list's destination link remains attached to the target Scene. A source
buffer revision change while the dialogue is open aborts creation, and stale
passage anchors produce a publication diagnostic instead of a broken source
link. Verification: the document renderer test passes across HTML, EPUB and
DOCX with both source and target links; stale-source and unavailable-target
diagnostics pass; the real menu authoring PTY selects `hidden pass.`, saves,
reopens and verifies the anchor and generated link (1/1, 48.89 s). Target
passage anchors, numbering/display modes, non-Scene targets and PDF link
inspection remain incomplete. No T4 or human acceptance is claimed.

## B53 publication-only replacement rules — 30 December 2026

Named publication profiles now support ordered replacement rules. Authors can
add/edit a find and replacement value, choose literal or regular-expression
matching, and toggle case sensitivity, whole-word matching and the target
publication format in the Publish profile editor. Rules apply in list order to the compile projection after
publication variables resolve; they may change rendered headings and prose,
but never write into the canonical manuscript buffer or source file. Invalid
regex is rejected during profile validation before rendering. Legacy profile
TOML without these rules continues to load with an empty rule list.

Verification: two `story-document` tests pass for ordered profile-only
replacement, literal/regex selection, case and whole-word behavior, malformed
regex validation, source preservation and source-map identity. The terminal
profile-dialog test passes; production PTY publication workflow verifies
author entry, setting changes, compiled output and unchanged source. The full
T4 suite was not run. Conditional passage/paragraph markers, format-specific
conditions and visual nonprinting indicators remain outstanding under B53;
no human acceptance is claimed.

## B50 semantic index increment — 30 December 2026

The Insert menu and command palette now expose **Mark Index Entry…**. From a
selected Scene passage, the author enters a subject plus optional subentry,
sort-as key, See and See also values. The mark uses the existing revision-aware
passage anchor, survives unique-context edits, and is generated into an
alphabetically ordered Index at compile time. Repeated terms/subentries group
their included Scene destinations into one row; hidden Scene titles receive a
stable invisible destination so links remain valid. Manuscript source remains
free of index marker syntax. New projects and existing projects migrate to
schema 79.

Verification: storage index persistence/reanchoring, renderer sorting/link
generation and production PTY mark/save/reopen/compile tests pass. The first
complete `cargo test --locked -p story-storage` run reported 211 passed and 15
failed migration-fixture tests because those fixtures still retained the new
schema-79 marker; after updating fixture rollback markers and making the
additive migration idempotent, all 15 previously failing migration cases pass
individually. The complete storage crate was not rerun after that correction.
`cargo fmt --all -- --check` passed before the final grouped-index adjustment;
focused tests were rerun after it. No T4 or human acceptance is claimed.

B50 remains partial: there is not yet an author-facing entry manager for
editing/removing marks, exact passage-level references/page ranges, locale
aware collation, or explicit diagnostics for broken and excluded marks.
DOCX/EPUB output conversion of the generated section has not received a
dedicated output inspection in this increment.

Follow-up on 31 December: the entry manager, diagnostics, and HTML/EPUB/DOCX
passage links above have since been implemented. Index sort order now uses
ICU4X compiled collation data selected from the Book's BCP-47 language tag;
focused tests verify `en-GB` and `sv-SE` ordering. Invalid or absent tags use
ICU4X's default collation. Verification: `cargo test -p story-document
semantic_index_order_uses_the_book_language_collation -- --nocapture` passed
(1/1). This increment has not yet been committed. Print page-range locators
and direct PDF output inspection remain outstanding; human acceptance and T4
qualification remain pending.

## Grammar rule provider parity — 30 December 2026

The Review → Grammar Rule Settings dialogue now applies individual rule
overrides to the provider itself. Harper receives the existing rule map in its
native configuration; the local LanguageTool adapter sends true/false IDs as
`enabledRules` and `disabledRules` in its `/v2/check` request. A loopback fake
server test verifies both request fields. A non-sandboxed focused run passed;
the default sandbox denied the test's temporary listener creation. This does
not validate a live LanguageTool installation. Human acceptance remains open.

The provider parameter names follow LanguageTool's documented HTTP API:
https://languagetool.org/http-api/swagger-ui/

## B51 generated cross-reference increment — 30 December 2026

The existing typed `Navigates` Scene-to-Scene relationships now flow through
the Compile IR. Compilation emits a generated Cross-references section with
links from the source Scene title to the target Scene title; hidden target
headings receive stable invisible destinations. The author-facing searchable
Story Link dialogue remains the entry point, and the production PTY authoring
journey now creates a `Navigates` relationship, reopens the project and
inspects its generated Markdown. Existing manual manuscript order and prose
are unchanged.

Verification: the production PTY authoring/link/compile journey passes 1/1;
the document semantic-index/link renderer test passes 1/1; formatting check
passes. B51 remains partial: source passage anchors are not yet captured by
the link dialogue; references do not yet render chapter/figure numbering,
page references or format-specific fields; non-Scene targets, generated-list
settings and diagnostics for broken/excluded targets remain outstanding.
EPUB/DOCX cross-reference output has not been inspected, and no T4 or human
acceptance is claimed.

## Current increment — B54 optional Typst print PDF

The shared Compile IR can now target `typst`, which converts through Pandoc's
Typst writer and invokes an optional local Typst CLI to create a print PDF.
The path carries WIDE title/author metadata, maps supported print profile
paper sizes, margins and line spacing, keeps temporary `.typ` files inside a
RAII cleanup scope, checks PDF output magic, and returns the generated Typst
source as a compile sidecar. Existing LuaLaTeX PDF, EPUB and DOCX paths are
unchanged. The compile format is selectable as `typst` in CLI and terminal
format cycling.

Verification: `cargo test -p story-document` passed 52/52; the three Typst
tests exercised the installed Pandoc Typst writer and a fake Typst process,
checking headings, emphasis, bold, trim size, margins and metadata.
`cargo test -p writers-ide-terminal --test pty_smoke
publish_menu_exposes_typst_print_pdf_in_a_real_pty -- --nocapture` passed 1/1.
`cargo check -p story-app -p writers-ide-terminal -p writers-ide --all-targets`
and `cargo fmt --check` passed.
Typst itself is not installed on this host, so a real-engine compile and PDF
inspection remain outstanding. Custom Typst templates and platform packaging
are not implemented. No UAT package or T4 run was performed.

## Current increment — PTY child process safety

A process inspection following the host resource alert found one orphaned
`writers-ide-terminal` child from the synthetic stalled-backup exit PTY,
reparented to PID 1 and using a CPU core. Its isolated test project was under
`/tmp`; it was not an author project. SIGTERM did not stop it, so that exact
process was terminated with SIGKILL after confirming its command and project
path. The PTY harness now arms Linux `PR_SET_PDEATHSIG` for its direct WIDE
test child, so forced termination of the test runner cannot leave that child
running indefinitely. The ordinary harness cleanup remains in place.

Verification: `production_pty_can_explicitly_exit_while_backup_worker_is_stalled`
passed 1/1 in 2.70 seconds; Python syntax and scoped diff checks passed. A
post-test process check found no remaining WIDE test process. This protects
test process cleanup only; it does not change WIDE's backup or exit behavior.

## Current increment — B24 Timeline selection and target pane identity

Timeline selection now follows stable Scene/Event identity across chronology
refreshes instead of remaining attached to an old row number. Up/Down updates
the pane-local selection and its semantic key. The story clock follows the
selected Timeline Scene, and scene-time edits refresh the ordering immediately.
Opening a Timeline in a split or metadata context resolves its initial Scene
from the authoring editor context. Enter on a Timeline Scene opens it in the
pane most recently focused before the Timeline, using the stable preferred
pane identity; it falls back to another available authoring editor only when
that pane is no longer usable.

Verification: `timeline_refresh_preserves_selected_scene_identity_when_chronology_reorders_rows`
passed 1/1; `production_pty_story_clock_edits_calendar_chronology_and_reopens`
passed 1/1 (35.03 s), exercising the selected 39-hour countdown, expired
deadline, duration edit, split Timeline, unsaved prose, Save and reopen. The
previous `timeline_drilldown_uses_the_preferred_editor_pane_without_touching_other_editors`
unit remains in the source and passed earlier. No T4, package or human
acceptance is claimed. B24 and B03 remain partial for the broader timeline,
continuity and pane requirements.

## Current increment — B30 Select All in continuous manuscript views

Ctrl+A now selects the complete continuous view across ordered authoritative
source buffers, including container-owned prose and descendant Scenes. The
selection keeps source boundaries; Delete, Cut, copy and grouped Undo operate
through the existing shared-buffer services without flattening the hierarchy.
The focused unit test checks the actual Ctrl+A and Ctrl+X dispatch, selected
text across three sources, source-preserving deletion, one grouped Undo, save
and reopen. The production Outline PTY checks Ctrl+A, Edit > Delete Selection,
visible removal from both Chapter-owned prose and Scene, and one Undo restoring
both; the existing journey then continues with cross-document formatting,
replacement, paste, persistence and returning to Outline.

Verification: `select_all_in_continuous_view_covers_all_sources_and_cut_undo_restores_them`
passed 1/1; `continuous_outline_edits_ordered_source_buffers_and_explicitly_switches_to_outline`
passed 1/1 in 15.12 seconds. No T4, package or human acceptance is claimed.
B30 remains partial for the other boundary, concurrent-view and large-manuscript
cases recorded in the matrix.

## Current increment — B39 return from selected-passage analysis

Selected-passage Linguistic Analysis now offers a keyboard-selectable return
to the manuscript source when the selected text maps exactly to one Scene or
prose-document buffer. The source identity, UTF-8 byte range and buffer
revision are captured with the analysis snapshot. Returning checks the current
revision and exact text before restoring the selection; it refuses stale or
unmappable ranges rather than applying old coordinates. The PTY exercises the
Analysis result, return command and visible manuscript passage. The initial
PTY attempt exposed that the new row was not in the Selected passage report;
the report grouping and subsection mapping were corrected before the passing
run.

Verification: unit tests
`opening_linguistic_analysis_captures_only_selected_manuscript_text` and
`selected_passage_return_refuses_a_changed_source_revision` passed; production
PTY `production_pty_analysis_measures_a_selected_manuscript_passage` passed
1/1 in 20.32 seconds. No T4, package or human acceptance is claimed. B39
remains partial for other approved measures and independent reference
comparisons.

## Current increment — B12 custom metadata report drill-down

The Custom Metadata Analysis report already covered Book, Section, Chapter and
Scene values, but its value details only named Scene owners. A report result
could not take an author to a matching Book or structural container. Every
owner detail now includes its stable type and identity; Enter opens the
corresponding Scene or selects the exact Book, Section or Chapter in Outline.
Structural ancestors are expanded before selection, and stale or type-changed
results report an error rather than selecting a similarly named item. Existing
Scene title rows remain available.

Verification: `analytics_custom_metadata_reports_applicable_owner_denominators`
and `analytics_metadata_drilldown_selects_stable_structural_owner` passed;
production PTY `production_pty_custom_metadata_report_opens_structural_owner_by_identity`
passed 1/1 in 7.21 seconds. The adjacent required-metadata completeness PTY
passed 1/1 in 7.38 seconds. `cargo fmt --all -- --check`, terminal all-target
Clippy with warnings denied, and scoped `git diff --check` passed. A
repository-wide diff check still encounters whitespace in unrelated
pre-existing plugin working files; those files were not changed or staged. No
T4, package or human acceptance is claimed.
B12 remains partial; applicability, reporting coverage, bulk editing and
migration checks remain open.

## Current increment — B39 hypergeometric lexical diversity

Linguistic Analysis now reports HD-D with the conventional 42-token draw.
WIDE computes the expected number of types in a without-replacement
hypergeometric sample and divides by the draw size. It uses WIDE's shared
Unicode/case-insensitive tokens; samples under 42 tokens are labelled
unavailable rather than silently changing the draw size. Formula and output
were checked against the published LexicalRichness implementation, without
adding its Python runtime. Unit coverage checks the all-unique and two-type
cases and the minimum sample size; the readability PTY now navigates to HD-D
and checks its short-sample explanation. `cargo test -p
writers-ide-terminal lexical_diversity -- --nocapture` passed 2/2;
`production_pty_analysis_compares_document_readability_and_drills_down`
passed 1/1 in 24.83 seconds; formatting and strict terminal Clippy passed.
This is focused Linux evidence, not T4 or human acceptance.

## Current increment — B30 cross-document selection and clipboard paste

The rendered-Markdown editor's non-Shift cursor path moved the visible caret
but did not clear its continuous-view selection anchor. As a result, Ctrl+V
after moving the caret replaced the older cross-document selection instead of
pasting at the new location. `move_editor_cursors_in_view` now clears that
pane-local anchor on ordinary cursor motion, matching the plain-source editor
path. The production Outline PTY copies a selection spanning Chapter-owned
prose and a Scene, moves to the Scene end, pastes the copied formatted prose,
checks the visible duplicate, exercises Undo/Redo, saves, quits and reopens to
verify the original Chapter buffer and destination Scene content. The PTY
passed 1/1 in 12.42 seconds. This is focused Linux synthetic evidence, not T4
or human acceptance; B30 remains partial for concurrent views, conflict
handling, remaining cross-boundary combinations and large-manuscript
responsiveness.

## Current increment — B39 MTLD and moving-average lexical diversity

The existing Linguistic Analysis report now adds moving-average type-token
ratio (MATTR) over a 100-token window and bidirectional mean textual lexical
diversity (MTLD, TTR threshold 0.72), using WIDE's shared Unicode word tokens
and case-folding policy. Short passages are labelled as unstable for MTLD;
MATTR explains when fewer than 100 tokens prevent a result. The measures remain
descriptive and do not assess prose quality. LexicalRichness was checked as an
upstream formula reference; WIDE does not add its Python runtime or a second
tokenisation path. Unit fixtures verify known examples and token-window bounds.

Verification: `cargo test -p writers-ide-terminal lexical_diversity --
--nocapture` passed 2/2; production PTY
`production_pty_analysis_compares_document_readability_and_drills_down` passed
1/1 in 23.27 seconds and checked visible rows, caveats and result navigation;
`cargo fmt --all -- --check` and
`cargo clippy -p writers-ide-terminal --all-targets -- -D warnings` passed.
This is focused Linux evidence, not T4 or human acceptance. B39 remains partial.

## Current increment — stable character-event Timeline navigation (B24/B25)

Parallel character-event Analysis rows used event and scene titles as their
navigation keys. Duplicate titles could resolve ambiguously or select the
wrong manuscript scene. The report now includes stable Event and Scene IDs in
its event and linked-scene result rows, while retaining chronological ordering,
overlapping lanes, event-only entries and manuscript order. Linked scene rows
remain in the Character Timeline subsection and use the existing stable Scene
drill-down route. Regression fixtures include two linked Scenes named “The
council”. Verification: terminal unit
`analytics_parallel_character_events_keeps_event_only_rows_and_shared_lanes`
passed 1/1 and production PTY
`production_pty_analysis_shows_parallel_character_events_and_drilldown`
passed 1/1 (8.82 s), selecting one exact Scene identity from the duplicate
titles. No T4, UAT package or human acceptance is claimed. Next: continue the
remaining metadata and continuous-edit requirements in the completion matrix.

## Current increment — categorical Character grouping (B09/B12)

The Characters workspace's existing Group Characters By dialogue previously
offered Enum metadata only. It now accepts the existing typed scalar Text and
Enum fields, reads values in one storage query, keeps missing values in an
Unassigned group and preserves the virtual grouping model (no duplicated
Character entities). Long text and multi-valued fields remain excluded; unset
or whitespace-only values appear under Unassigned.
Automated evidence: `character_cast_supports_role_custom_category_and_alias_search_groups`
passed 1/1; production PTY
`character_custom_category_grouping_is_discoverable_and_collapsible_through_pty`
passed 1/1 (20.94 s), exercising Text groups, blank/unset Unassigned values, existing Enum groups,
collapse/expand and persistence. Formatting passed. This is not T4 or human
acceptance. Next actionable work remains in the B09/B12 matrix; no package was
created for this bounded increment.

## Follow-up — Character search covers dossier and custom text (B09)

The existing Find Characters route now matches the character's name, preferred
name, aliases, dossier text (description, background, motivations, goals,
secrets and conflicts), and text/long-text/choice/date custom metadata. Numeric
and entity-reference IDs are not searched as text. Clear Character Search
remains unchanged and restores the full cast. The production character PTY now
filters on `shipping` stored only in a custom Company field, verifies that Mara
alone remains, clears the query and verifies the full cast returns. It also
keeps the prior Text/Enum grouping and persistence checks. Unit test and
production PTY both pass 1/1; latest PTY duration 41.05 s. This is focused Linux
synthetic evidence, not T4 or human acceptance.

## Current increment — B24 duplicate-label Timeline drill-down

Plotline Timeline entries now show a short stable Scene ID and resolve
navigation by that identity, so two scenes with the same title and fictional
time no longer become an ambiguous result. Verification passed:
`plotline_timeline_drilldown_uses_stable_identity_for_duplicate_scene_labels`
(1/1) and production PTY
`production_pty_analysis_drills_down_from_chronological_plotline_lanes`
(1/1, 7.34 s). Human acceptance remains pending. No full T4 or UAT package was
run for this increment.

## B24 linked-pane Timeline navigation

Timeline now initializes its selection from the current Scene or to its first
item instead of inheriting an unrelated Outliner/Analysis index. Enter opens
the selected Scene in an existing manuscript pane when one is available,
leaving Timeline visible; the prior manuscript buffer remains loaded and dirty
when it had unsaved edits. Focused state test and the production PTY journey
passed after this correction. The PTY initially exposed the stale-index defect
(`8 of 3`); the test now verifies the two-pane path. Human acceptance remains
pending.

## Recent B30 continuous-view formatting increment

Inline and Block Quote formatting commands now recognize selections spanning
stable Content Unit and Scene buffers. Formatting is applied within each
original source, with one grouped Undo/Redo history operation; it does not
concatenate the sources into an editable replacement document. Toggling an
inline format back off removes the per-source delimiters. Verification includes
`continuous_cross_document_formatting_preserves_sources_and_undoes_as_one_edit`
and the production Outline PTY, which invokes Format → Bold Selection and
Format → Block Quote Selection across Chapter-owned prose and a descendant
Scene and checks grouped Undo before continuing its author journey. Human
acceptance remains pending. Next: verify the focused suite and lint, then
continue to the next actionable completion matrix gap.

## B24 plotline timeline lanes — pushed checkpoint

Analysis now includes fictional-time-ordered lanes per plotline. A scene in
multiple plotlines appears in each associated lane, while scenes without a
plotline remain in an unassigned lane; undated entries sort last. Selecting a
lane scene drills down to the matching manuscript scene. The report uses the
existing chronology and plotline associations and does not alter manuscript
order. The subsequent stable-ID drill-down correction is recorded above.
Commit `a696a64e` is pushed to `origin/master`.

## Current increment — B39 basic lexical diversity measures

The existing Linguistic Analysis report now adds case-insensitive Unicode
word-form counts, type-token ratio (TTR), Guiraud's R and Herdan's C for each
language-grouped manuscript, document and selected-passage result. The report
states its Unicode token and lowercase policy and warns that TTR depends on
sample length; Herdan's C is explicitly unavailable for a one-token sample.
These are descriptive measurements, not an assessment of prose quality.
Existing English, Swedish and Spanish readability reporting is retained.

The LexicalRichness MIT package remains an optional B67 candidate for advanced
measures such as MTLD and moving-average TTR. Basic measures require no Python
or service dependency, so it is not added as a runtime dependency. The
author-visible document-readability PTY journey now checks lexical results.
Focused verification: terminal unit
`lexical_diversity_is_unicode_case_insensitive_and_labels_short_samples`
passed 1/1; production PTY
`production_pty_analysis_compares_document_readability_and_drills_down`
passed 1/1 in 21.83 seconds, including keyboard selection of the visible TTR
result and navigation to its source. Python syntax, formatting, scoped diff
checks and `cargo clippy -p writers-ide-terminal --all-targets -- -D
warnings` passed. A whole-worktree diff check reports existing changes in
author-owned plugin and Ranperen files, which were not touched or staged. This
is not T4 or human acceptance; B39 remains partially implemented.

## Current increment — B29 optional local LanguageTool provider

The shared grammar-provider route now supports an opt-in LanguageTool adapter
to an explicitly configured local loopback server. Harper remains the default.
The project Grammar Settings command can switch engines or set an explicit
`http://127.0.0.1:PORT` endpoint; external hosts and HTTPS endpoints are
rejected, so this integration does not transmit manuscript text to a public
service. LanguageTool's service-installed language modules determine language
availability. Its UTF-16 response offsets are converted into WIDE UTF-8 spans,
author exclusions and disabled rule IDs are honoured, and spelling diagnostics
are omitted to keep the existing Spell Check workflow authoritative.

Focused evidence: `cargo test -p story-analysis proofread_tests` passed 16,
failed 0, ignored 1; the terminal per-project Grammar Settings test passed
1/1; `cargo clippy -p story-analysis -p story-app -p writers-ide-terminal
--all-targets -- -D warnings` passed; formatting passed. A local HTTP server
test could not bind a socket in this sandbox, so live transport is not
qualified here. Pure response mapping tests cover an emoji and accented text
before findings. LanguageTool does not yet preserve rich Markdown source
mapping, expose installed language discovery, or run continuously in the
multi-document view without blocking; these remain B29 gaps. The latest
previous UAT remains Alpha 218 from `6f22a9989959ef83137278ceb0e2c68325834f33`
with its 39/39 critical production workflows passed; this increment is not in
that immutable package. No full T4 or human acceptance is claimed.

## B15 Ranperen template audit — 29 December 2026

Read-only CLI imports were run for the three supplied workbook templates into
temporary directories, then removed. `.xlsx` yielded 40 source rows and 21
Scenes; the two `.ods` files yielded 119/61 and 125/62 rows/Scenes. Each
destination was validated, and all imports returned the intended `incomplete`
status because the records contained unresolved participant names and the ODS
workbooks each declared embedded chart content not represented by the row
inventory. No source workbook changed, no imported project was retained, and
the report/diagnostic contents were not copied to the repository. This is
exploratory template evidence only; it does not establish fidelity for the
author's real Ranperen projects or close B15.

## Latest implementation increment — B30 Grammar Check across continuous views

Review → Grammar Check now examines all source documents in the focused
continuous Chapter/Section view, including prose owned by the container and
descendant Scenes. Findings retain either Scene or Content Unit identity.
Selecting a finding follows its source while keeping the review focused. A
suggestion is applied only after rechecking source hash, UTF-8 range and exact
passage through the normal app save path; the matching editor buffer and Undo
history are updated. The status line retains the container-prose breadcrumb
instead of claiming no manuscript is open. Ordinary single-Scene Grammar Check
continues through its asynchronous path.

Verification: `story-app` test
`content_unit_suggestion_is_revision_checked_and_persisted` passes 1/1;
terminal unit `grammar_check_current_continuous_view_includes_and_corrects_container_prose`
passes 1/1; production PTY
`grammar_review_corrects_container_prose_from_a_continuous_view_in_a_real_pty`
passes 1/1 (18.58 seconds) and reopens the project to assert persisted
container prose while the adjacent Scene is unchanged. Existing single-Scene
Grammar PTY passes 1/1. Formatting, Python syntax, and strict targeted Clippy
pass. This remains partial B30; no
T4 or human acceptance is claimed.

## B22/B23 selected publication-profile report scope

Report Builder's flat Scope selector now offers each managed publication
profile alongside Entire Book and structural branches. A saved report records
the profile configuration identity and, when run or displayed, refreshes its
scene set from the same inclusion source used by compilation: canonical
per-Scene inclusion flags or included Scene items in the selected assembly.
Profile and structural scopes are mutually exclusive. If a saved profile is
deleted or points to a missing assembly, WIDE reports that instead of silently
running against all material. Existing report definitions remain readable
because the new profile field defaults to no selection.

Verification: `story-analysis report_builder::tests` passes 7/7;
`story-app analysis_publication_scope_matches_canonical_and_assembly_inclusion`
passes 1/1, including changed assembly inclusion; terminal saved-report unit
passes 1/1; terminal SVG escaping/denominator unit passes 1/1; production
Report Builder PTY passes 1/1 (46.34 seconds), selecting a publication
profile, checking the scoped 4/4 result, exporting and reading CSV, TSV,
Markdown, plain text, HTML and SVG, confirming saved profile identity and
reopening the saved-report list. Every export contains the expected cross-tab
result and explicit denominator. Full T4 and human acceptance have not been
run. The open-source register
was checked before this analytics increment: BookNLP is an optional heavyweight
analysis adapter, Textstat is not needed for this report-scope work,
LexicalRichness remains an optional B39 provider candidate, and Typst applies
to the separate B54 print-output gap; none replaces WIDE's profile inclusion
rules or report UI.

## Latest implementation increment — B22 structural report scopes

Report definitions now optionally carry a stable Section/Chapter scope. The
analysis engine includes only Scenes whose live structural path contains that
identity, so nested descendants and new Scenes under the selected branch are
included on rerun. The Report Builder exposes Entire Book and all current
structural containers in a single flat choice, with ancestor paths to
disambiguate repeated titles. Saved definitions retain scope across reopen;
deleted scope identities fail with an actionable error. Existing saved
definitions without a scope remain compatible. At this historical checkpoint,
selected-publication-profile scope remained outstanding; it was completed in
the B22/B23 increment above.

Focused evidence: story-analysis report tests 6/6; story-app analytics path and
portable scope save/reopen tests 1/1 each; terminal multi-filter/report unit
1/1; production Report Builder PTY 1/1 (21.98s), selecting Chapter One while
an equally associated Scene in Chapter Two is present, verifying the scoped
4/4 result, persisted scope, cross-tab CSV contents, and saved-report edit,
rename and delete workflow. No T4 or human acceptance.

Latest available UAT package is Alpha 217 at
`test-builds/alpha-uat-217-6109c32`, built from `6109c320f1ef611bdb5bf5c9f7083298934583bf`;
`test-builds/current-test/run.sh` points there. Its offline release build,
integrity, launch, sample-open, clean-exit, relocation and SHA-256 checks
passed. Its 39-workflow critical gate did not pass: the first backup-failure
workflow passed, then the stalled-backup workflow timed out once before showing
the safe-exit prompt. On that exact source, the stalled case passed in
isolation and after the adjacent backup-failure workflow (1/1 each). The
package diagnostic showed the editor still rendered but did not establish why
the prompt was absent. Classify it as an unconfirmed load/order-sensitive
failure candidate, not a fixed application defect or a proven harness defect.
No full T4 was run; human backup acceptance remains open. Do not overwrite the
immutable package or its gate log.

## Current checkpoint — B30 production Find navigation

Continuous Find keyboard navigation now has focused app-handler and
production Linux PTY coverage. The PTY searches Chapter-owned prose and a
descendant Scene, uses Alt+N while Find is open, then F3 after closing it.
Live incremental search may leave either hit selected when Enter is pressed,
so the test starts from the actual visible hit and verifies movement to the
other source. Production PTY passed 1/1 (5.31 s). The Find panel's control keys
are routed before underlying workspace handlers. Human acceptance remains
open; no T4 was run.

The earlier test's fixed first-result assumption caused its apparent failure;
the author-facing navigation path now passes. Remaining B30 work includes
cross-document selection/edit workflows, recovery, proofreading and sustained
use across source types. Next proceed to B39/B54 and other incomplete
requirements; candidate evaluations are recorded in
`OPEN_SOURCE_INTEGRATION_REGISTER.md`.

## Current B22–23 report-builder increment

Report Builder supports multiple independent AND filters and an optional
second grouping axis (cross-tab) across plotline, character, POV and location.
Rows show both labels, values and explicit denominators, retain overlapping
association warnings and drill down by contributing Scene identity. Saved
report definitions preserve cross-tab settings and all filters across project
reopen and edit/rename. Older report files without the optional cross-tab
field remain readable. The production PTY creates and runs a cross-tab report
with two filters, then exercises saved report edit/rename and deletion
cancel/confirm. Cross-tab output initially clipped the last character of the
measure in the narrow result pane; the report row was shortened and the PTY
now asserts the complete measure is visible. Focused verification: story-
analysis report tests 5/5; story-app save/reopen 1/1; terminal unit 1/1;
production PTY 1/1 (20.85 s), including a CSV file check for the cross-tab
cell and denominator; `cargo fmt --all -- --check`, strict Clippy for
story-analysis/story-app/terminal, scoped `git diff --check` and Python AST
parse pass. Configurable manuscript scopes, non-CSV export-content
verification, T4 and human acceptance remain open.

## Previous checkpoint — B23 saved-report management

The Saved Reports UI edits/renames existing definitions and deletes them only
after a confirmation key; Escape cancels deletion. The app service keeps
report files inside `.writers-ide/reports`, rejects links/non-files and
destination collisions, and writes a renamed definition before removing the
old path. At this earlier checkpoint, reports with multiple filters were
protected from edits; the current B22–23 increment above now preserves and
edits all stored filters.

Targeted verification: 2 story-app report service tests pass; the production
Report Builder PTY passes create/run/edit/rename/delete-cancel/delete/reopen;
format and strict Clippy for story-app and terminal pass. No T4 or human
acceptance.

Packaging: the exact pushed critical-gate candidate failed at the character
reference Navigate-menu journey after 10 preceding workflows. The same
character-reference test passed four isolated serial attempts immediately
afterwards. This is a load-sensitive test synchronization suspicion, not an
established application defect. No new package was published, the counter was
not advanced and retention was not applied. Existing Alpha 216 remains the
latest available package until a later coherent exact-revision gate succeeds.

Upstream reuse: the bounded BookNLP/Textstat/LexicalRichness/Typst evaluation
is now in `OPEN_SOURCE_INTEGRATION_REGISTER.md`. Textstat overlaps WIDE's
existing readability formulas; BookNLP and LexicalRichness need a
host-rendered structured-analysis result path before plugin adoption; Typst
remains a print/PDF candidate only. Code licences are not treated as model or
dataset redistribution approval.

The single row-per-ID matrix is
[`V1_COMPLETION_MATRIX.md`](V1_COMPLETION_MATRIX.md). Its B01–B20 titles are
provisional because the original numbered catalogue is not present as one
canonical file in this checkout; detailed mappings must be corrected from the
approved source before release, with no scope reduction. The B23 row records
saved-report management; B30 navigation is the current checkpoint above.

## UAT 217 packaging gate follow-up — 29 December 2026

The first packaging attempt fetched exact pushed revision `7326eca1` and stopped
safely after 10 critical production PTYs passed and
`production_pty_character_authoring_workflow_is_discoverable_and_persistent`
failed. The assertion checked for a persisted dossier value immediately after
waiting only for cast names. The targeted workflow passed on rerun (1/1,
57.08 s); the harness now waits for the exact dossier values before performing
the unchanged persistence assertions. This is classified as a PTY render
synchronization defect, not an established application data-loss failure. The
full critical packaging gate must pass before a package from this or a later
revision can be published. No package counter or retention cleanup was
advanced by the failed attempt.

## B27 Harper provider checkpoint — 29 December 2026

`harper-core 3.2.0` was already WIDE's embedded/default English grammar engine.
This increment added a provider boundary, project-persisted individual Harper
rule on/off overrides, a validated byte-based custom Weirpack analysis API,
and disabled Harper's `Spelling` category by default to avoid duplicate
spelling output beside WIDE Spell Check. The deterministic legacy mechanical
proofreader remains separate. See `docs/B27_HARPER_EVALUATION.md` for the
upstream/API audit and exact limitations.

Targeted evidence: story-analysis provider boundary, individual rule
validation, fiction/non-fiction comparison and Weirpack tests pass; terminal
project-settings persistence passes; production Grammar Check correction / save
/ reopen PTY passes (1/1). Strict all-target Clippy for `story-analysis` and
`writers-ide-terminal`, formatting and scoped diff checks pass. The latest
debug benchmark measured 510 and 5,032-word fiction inputs (7.755 s and 3.638
s); its 80,000-word case exceeded a 180-second limit. Long-document performance
is not qualified. No full T4 or human acceptance is claimed.

Outstanding B27 work: managed/persisted Weirpack workflows, rules compatibility
policy, global/project profile selection, global/project/narrative-entity
dictionary integration, human-reviewed English false-positive testing, and
scene/chapter/full-book release-build benchmark. B29 language-provider and B67
plugin capability integration remain open. Harper provider work is committed
at `7326eca1`; user-owned plugin/workbook paths remain untouched.

## B21–23 reusable Analysis reports — 29 December 2026

The Analysis menu now opens a terminal Report Builder for named reports grouped
by plotline, character, POV or location, measured by scene count, actual words
or planned words, and optionally filtered by a named entity or unassigned
association. Definitions are stored as versioned TOML under the project
metadata directory, with symlink/path checks, atomic writes and deterministic
listing. Reports recalculate from current scene inputs and drill down using
stable Scene identities; existing Analysis export actions read the active
report rows. The report engine supports multiple AND filters by stable
association identity or `unassigned`, with explicit denominators and overlap
indication.

Verification on this source: report-engine tests 3/3, story-app portable
save/list/reopen 1/1, and production PTY
`report_builder_saves_runs_and_reopens_a_definition_in_a_real_pty` 1/1. The
PTY enters a mixed-case name character-by-character, saves/runs from the
Analysis menu, opens and reruns from Saved Reports, and exits. Formatting,
strict Clippy for the three affected crates and `git diff --check` pass. No
full T4 was run and no human acceptance is claimed.

This is a partial B21–23 increment, not completion of the report builder:
terminal cross-tabulation and scope controls are absent, and saved definitions
cannot yet be edited, renamed or deleted. Full analytics breadth, independent
numerical comparison, export-content verification, T4 and author acceptance
remain open. The full register is in
`docs/BETA1_COMPLETION_REGISTER.md`.

## B30 selected-scene continuous editing — 29 December 2026

Outline multi-selection now offers **Open Selected Scenes as Continuous
View**. It projects the selected Scene buffers in manuscript order, independent
of the selection order, while retaining each Scene as the authoritative
editable and saveable document. The selected-scene view has no structural root
identity; persisted structural continuous views retain their existing root.
No prose is copied or flattened.

Verification: `tests::selected_scenes_open_as_ordered_live_continuous_documents`
passed, including menu availability, source order, source identity, edit and
save. The production PTY workflow
`selected_scenes_open_as_continuous_view_through_outline_menu_in_a_real_pty`
passed through Ctrl+Space multi-selection, the flat Outline menu, visible
rendering, edit, Save, Quit and reopen with exact content checks. This does not
establish full B30 completion or human acceptance; cross-document editing
semantics for all selection shapes, recovery, sustained use and proofreading
remain to verify.
`cargo fmt --check` and strict all-target terminal Clippy also pass for this
increment. No full T4 run was performed.

## B30 continuous Find coverage — 29 December 2026

The active container view can now search each of its ordered live source
buffers, including prose owned directly by a Chapter or Section as well as
descendant Scene documents. Match positions remain tied to stable buffer keys
and per-buffer source fingerprints. Navigation retains the continuous view;
selected matches feed the existing cross-document replacement and grouped
Undo path. No concatenated manuscript copy is created or saved.

Verification: `tests::continuous_find_navigates_and_replaces_matches_in_each_source_document`
passed 1/1, covering direct Chapter prose and Scene prose, Alt+N dispatch,
source-specific replacement, Save and Undo. Production PTY
`continuous_find_searches_and_navigates_chapter_and_scene_prose_in_a_real_pty`
passed 1/1 (4.85 s), opening the Chapter through Navigate → Outline and
searching both sources with Ctrl+F. The prior continuous Outline workflow PTY
passed 1/1 (8.89 s). `cargo clippy --offline -p writers-ide-terminal
--all-targets -- -D warnings` and `cargo fmt --check` pass. This closes only
the direct-container-prose Find gap; complete B30 search/replacement,
proofreading, selected-collection editing, recovery, large-manuscript sustained
use and human acceptance remain open. The earlier PTY assertion assumed the
initial hit would always be the first match. Live incremental search means
Enter can advance, so the corrected PTY verifies navigation relative to the
visible current hit instead.

## B30 selected structural subtrees — 29 December 2026

The Outline's continuous-view action now accepts multiple selected Scenes and
Chapter/Section roots. It obtains each selected subtree's direct prose and
descendant source descriptors through the existing app service, unions them by
stable source identity, then filters the whole manuscript's canonical order.
Overlapping selections therefore appear once, and structural direct prose
remains distinct from descendant Scene buffers. The menu label now reflects
all selected Outline items. No flattened manuscript is stored.

Verification: `selected_structural_subtrees_open_once_in_manuscript_order`
passes for two Chapters plus an overlapping Scene selection, checking direct
Chapter prose, descendant Scene identities and source order. Production PTY
`selected_chapter_subtrees_edit_together_in_manuscript_order_in_a_real_pty`
passes 1/1 through Ctrl+Space selection of two Chapters, the Outline menu,
rendering of both direct prose documents and both Scenes, an edit, Save, Quit,
reopen and exact source checks. The prior selected-Scenes unit and PTY also
pass. Full cross-document text selection/copy/cut/delete, recovery,
proofreading and human acceptance remain open. Collection-specific continuous
views remain deferred to v1.1 under #88.

## Alpha UAT 216 and B67 checkpoint — 29 December 2026

Alpha UAT 216 is available at `test-builds/alpha-uat-216-4bbcb19`; the
`test-builds/current-test` reference points there. Its exact source is
`4bbcb193f4df557a5c8912886410978e03f93f51`. Use
`./test-builds/current-test/run.sh` to launch it. Package integrity, sample
database verification, launcher, chooser, start/restore and diagnostic smoke
checks passed. The bundled 39-workflow critical gate failed early and is
incomplete: the failed-backup close-choice PTY passed (1/1, 51.35 s), while
`production_pty_can_explicitly_exit_while_backup_worker_is_stalled` failed
before opening the project. Its child was observed in Linux `D (disk sleep)`
state. An isolated exact-case rerun passed (1/1, 9.11 s); this is not evidence
that the integrated failure is harmless. The remaining 37 cases were not run
in that gate invocation. Full T4 was not run, human acceptance is pending, and
the package remains exploratory. Do not edit the immutable package.

B67 remains mandatory for v1.0. The external plugin API now includes the
selected Outline movement proposal alongside scoped plotline reading, mixed
Section/Chapter creation, Character/metadata/relationship proposals, versioned
JSONL IPC, explicit grants, terminal restoration and conflict-checked
Undo/Redo. Latest code revision is `3be8c046b4974fc5fedc273b37ce3c532677db1e`;
latest handover/register checkpoint is `4c46d9af331cf898571e3a1c9716bc383c7fe98c`.
The `local-ai-selection-summary` example uses the shared WIDE provider broker;
its manifest-backed host contract passes and a production PTY verifies scoped
selection, source preview, cancellation before provider contact, terminal
return and unchanged save/reopen. The complete Plugin Host suite passes 38/38;
the production consent/cancel PTY passes 1/1 (7.01 s); strict Clippy for the
Host and terminal, formatting and scoped diff checks pass. The Host also
cross-compiles for `x86_64-pc-windows-gnu` without warnings. Alpha UAT 216
remains the latest package and its incomplete failed critical gate is
unchanged. This does not close B67: other justified mutation/import proposal
needs, heterogeneous service transactions, cross-platform/sandbox
qualification, B60 provisional-claim/provider success-failure paths and human
acceptance remain open. Author-owned `plugins/character-generator/` and
`ranperen/` changes were not staged or modified.

## B67 SDK outline-read contract — 29 December 2026

The vendored Python SDK's `project_outline(request)` now validates structural
item kind, title, optional synopsis, planned-word target, position and Scene
actual-word counts. Invalid or malformed planning records raise
`ProtocolError`; valid synopsis and word-count fields remain available to
plugins under the same explicit `outline.read/current_project` grant. This is
SDK-side contract validation, not broader project access or human acceptance.
Verification: the SDK suite passes 18/18, including malformed-field and valid
projection assertions; `git diff --check` passed for the SDK files. No host,
database, private plugin, or author-owned project files changed in this
increment.

## B67 external outline-read production journey — 29 December 2026

The Linux production PTY `production_pty_runs_external_plugin_and_restores_authoring_terminal`
now uses the vendored Python SDK to read separately granted synthetic
`outline.read/current_project` and `plotline.read/current_project` context.
It verifies a Book-level Scene's stable identity, title, synopsis, parent and
position reach the external process, then confirms controlling-terminal use,
WIDE restoration and non-destructive plugin removal. The production PTY
passed 1/1 in 13.38 seconds. Python SDK tests pass 18/18. The SDK and host
remain separate processes and the plugin receives no database path. No T4 or
human acceptance is claimed; cross-platform sandbox verification and the
remaining B67/B60 register items remain open.

## Ranperen mixed scene-cast preservation — 29 December 2026

The shared Ranperen mapper previously skipped every name in a participant
field as soon as it found any character already present in the General sheet.
For semicolon/newline-separated lists, it now preserves known identities and
creates a minimal named dossier for each explicitly listed missing name. It
does not split ambiguous whitespace-joined text when known names were found.
The resulting import remains marked incomplete and the warning identifies
the source row, participant field and missing name. Source inventory and the
exact workbook-copy safety path are unchanged; no private workbook was read or
staged in this increment.

Verification: `cargo test --locked -p story-app ranperen_ --
--test-threads=1` passes 2/2, including a synthetic ODS with Ada and Grace
already in General and Mary Jackson only in a semicolon-separated scene cast;
the test verifies all three identities and scene roles after close/reopen,
source bytes unchanged, explicit incomplete status and actionable warning.
`cargo test --locked -p writers-ide --test ranperen_import --
--test-threads=1` passes 1/1 for the CLI import/no-overwrite/source-integrity
workflow. Strict Clippy for story-app/writers-ide, formatting and scoped diff
checks pass. Human import-fidelity acceptance and full T4 remain open.

## B67 mixed Section/Chapter plugin transactions — 29 December 2026

The existing `outline.create/selected_outline_parent` proposal now accepts a
single ordered batch containing mixed Sections and Chapters beneath one
captured parent. The host still requires a shared project revision and parent,
and validates each child kind against the approved hierarchy. WIDE displays
the item kinds and synopses, then applies the complete batch through the
existing storage transaction and persistent structural Undo/Redo history. The
vendored Python SDK adds `create_outline_items(...)`; the previous homogeneous
`create_outline_batch(...)` helper remains compatible. No database access or
new plugin capability was introduced.

Verification on the working source: storage mixed-order/persisted Undo/Redo
test 1/1; Plugin Host mixed-batch/parent validation 1/1 and full crate 34/34;
Python SDK suite 16/16; production plugin author journey 1/1 (233.25 s),
including Plugins-menu selection, mixed-item preview, apply, Edit-menu Undo
and Redo, save, quit and reopen; strict Clippy for affected crates and terminal
all-targets, `cargo fmt --all -- --check`, and scoped `git diff --check` pass.
The first PTY attempt exposed a stale fixture expectation after changing its
synthetic hierarchy; the corrected same journey passes. No T4 or human
acceptance is claimed. B67 remains partial: heterogeneous mutation groups,
other structural operations, demonstrated import proposal types,
cross-platform/sandbox qualification and the remaining B60 work stay open.
No author-owned Character Generator or Ranperen files were staged or changed
by this increment.

## B67 scoped Python context readers — 29 December 2026

The vendorable API v1 Python SDK now has validated readers for granted
Character, sparse directed relationship, active Scene, outline, plotline and
selected custom-metadata context. Each fails closed when its independently
granted context is missing or has an unsupported shape; no helper requests or
widen access. The documented external Character dossier example uses the
Character reader to reject a duplicate canonical name and the plotline reader
to resolve a display name to a stable WIDE identity before returning its
existing revision-bound proposal. Its host integration test covers both the
accepted proposal and duplicate refusal. No author-owned plugin files were
changed.

Verification: SDK tests 16/16; Plugin Host 34/34; the focused external
Character example host test 1/1; the production external-plugin PTY passes
1/1 (12.96 s) using the actual vendored `project_plotlines` SDK helper and
checking WIDE terminal restoration/uninstall; strict Plugin Host Clippy,
workspace format check and scoped diff check pass. This is an incremental B67 API usability
improvement, not completion or human acceptance. Full T4 was not run. Remaining
B67 work remains as listed in the completion register, especially broader
outline/import proposals, cross-platform sandbox verification, and the
remaining B60 provider/provisional-claim workflows.

## Alpha UAT 215 — exact package and qualification status — 29 December 2026

Package `test-builds/alpha-uat-215-c7e4be3` was built from pushed commit
`c7e4be3358005f6ec91355acbd1fe5a2f5d912ac`. The managed `current-test`
launcher points to it. The bundle checksum, sample-project integrity,
production launch/clean-exit journeys, diagnostic PTY, pane regression and
relocation checks passed. The focused three-pane Characters/Scene Metadata
journey also passed 1/1 (48.40 s), including saved data and session reopening.

This is an exploratory package, not a regression-qualified release. Its
39-workflow critical gate failed early (exit 101) in the backup/close tests.
The child terminal process was in Linux uninterruptible `D` state with
`wchan=jbd2_log_wait_commit`; separate runs stalled in this same kernel journal
wait. The gate did not complete and this is not recorded as a full T4 result.
The package manifest and `CRITICAL-REGRESSION-LOG.txt` retain the exact
failure. Do not infer that the application-side backup/exit risk is cleared
from this environment evidence. No repeat full gate is warranted until the
filesystem wait is understood or a clean environment is available.

Focused evidence on this checkpoint: Python SDK suite 14/14; Plugin Host
Character-update target binding 1/1; Plugin Host metadata owner/value bounds
1/1; Character metadata editor unit test 1/1; the three-pane production PTY
1/1. Full T4 was not run. Human acceptance remains pending. The latest
character-pane rendering change omits unset shared metadata values and keeps
the separately displayed Gender row; it does not remove any metadata from the
editor or project.

Follow-up isolation of the two backup workflows that failed under the package
gate passed against the same working application source: `production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`
1/1 (10.93 s) and `production_pty_can_explicitly_exit_while_backup_worker_is_stalled`
1/1 (2.58 s). Both package-gate failures recorded the process in
`jbd2_log_wait_commit`; isolated execution did not reproduce them. Classify
this as environment/load-sensitive evidence, not as a proven product defect
or a proven harness defect. Alpha 215 remains marked with its failed,
incomplete integrated gate; these targeted passes do not change its immutable
manifest or qualify it as a regression-clean package.

## B67 Python SDK mutation helpers — 29 December 2026

The versioned Python SDK now exposes `update_character(...)`,
`set_custom_metadata(...)` and `create_outline_batch(...)` for existing B67
capabilities. Each helper constructs project-revision-bound proposals; none
applies changes. WIDE remains responsible for permission checks, target
validation, preview, application-service mutation and conflict-checked
Undo/Redo. The metadata helper rejects unsupported owner types and non-JSON
values, while WIDE remains authoritative for field definition, type and
applicability. The outline helper emits only same-parent, same-kind Section or
Chapter groups supported by the host. These typed conveniences match the host
API without changing or importing the author-owned standalone Character plugin.

Verification: `python3 -m unittest discover -s plugins/sdk/python/tests -v`
passes 13/13, including the three proposal shapes, shared revisions, metadata
clear and rejection of empty/non-text-key character patches, unsupported
metadata owners and non-finite JSON, and invalid outline batch shapes. Focused
host regressions for Character update target binding and custom metadata
owner/value bounds pass 1/1 each. The existing host regression
`cargo test -p story-plugin-host
character_update_proposal_is_bound_to_granted_project_revision_and_target`
passes 1/1. Scoped `git diff --check` passes. No terminal PTY was needed for
this helper-only change; the host's update preview/apply/Undo/Redo PTY evidence
remains as recorded below. This is automated verification only; human
acceptance remains pending.

## B67 non-destructive plugin removal — 29 December 2026

Plugin Manager `U` now removes a plugin from WIDE without deleting its source
files, saved configuration or private plugin data. Removal clears capability
and unsandboxed-trust grants, disables commands, and persists an explicit
removed state. The plugin remains visible in discovery as removed; Enter
requires a fresh permission review before it can be used again. This is
purposefully different from `V` grant revocation, which leaves the plugin
registered as installed/disabled. The implementation does not delete project,
UAT or plugin-owned directories.

The production PTY covers Plugin Manager display, capability use, revocation,
`U` removal and clean exit. Rust host assertions verify the plugin executable
and private data remain, invocation is denied after reopening, configuration
persists, and new permission review reinstalls the plugin. Full `story-plugin-host` suite passes 34/34. Strict Clippy for host and
terminal, `cargo fmt --all -- --check`, and scoped `git diff --check` pass. A
production Plugin Manager PTY passes 1/1 (12.96 s), including visible checks
for the full manager key guide, remove, retained files/data and clean exit. An
earlier attempt found the old test expected a long help string clipped at 80
columns; the status prompt was shortened and full key instructions now appear
in the manager panel. No full T4 or human
acceptance is claimed.

## B67 atomic Character-to-Scene association batches — 29 December 2026

Added `associate_characters` to the versioned plugin proposal contract and
`associate_characters_with_scene` to the Python SDK. A proposal carries 1–100
unique stable Character IDs, the captured project revision and the active
Scene ID. The terminal resolves all names and displays them before consent;
WIDE rechecks the project and identities, then uses the existing
scene-participation application service. The batch uses the existing
`mentioned` role, and its guarded Undo/Redo compares the entire participant
set so it cannot partially remove or overwrite later author edits. The host
rejects duplicate IDs and proposals targeting a different Scene.

Verification: `story-plugin-host` 34/34; Python SDK 13/13; focused app tests
cover batch apply, Undo/Redo and conflict refusal while preserving the
single-Character API; terminal `cargo check` passes. The real Plugins-menu
production PTY passes 1/1 (232.48 s), including preview of two names, apply,
Undo, Redo, Save/Quit/reopen and exact persisted participant identities. Two
initial PTY attempts exposed test-only tuple and outdated persistence
expectations; assertions were corrected, not relaxed. Strict Clippy (`cargo clippy --locked -p story-storage -p story-app -p story-plugin-host -p writers-ide-terminal --all-targets -- -D warnings`), `cargo fmt --all -- --check`, and scoped `git diff --check` pass. No full T4 or human
acceptance is claimed.

The authored standalone Character plugin remains untouched. Read-only review
of its architecture, README and acceptance matrix confirms that its integration
is intentionally outside that plugin's current scope. Its documented
compatibility needs include stable UUID identity, separate canonical/preferred
names, extensible dossier attributes, directed asymmetric relationships and
standalone operation. The WIDE API/SDK coverage above addresses the applicable
host boundary without altering its working tree. No plugin has direct SQLite
or manuscript-file access; B60 continues through the same B67 host. Remaining
B67 work includes other justified outline/import mutations, cross-platform and
sandbox verification, and provider-success/failure plus provisional-claim
review workflow coverage.

## B67 atomic directed relationship batches — 29 December 2026

Extended `character.relationship.write/current_project` to accept a
homogeneous set of up to 100 unique directed edges from one captured project
revision. WIDE resolves and previews every pair and its fields. The app/storage
service validates all expected edge values inside one immediate transaction
before writing any. The group is one guarded Undo/Redo operation; Undo/Redo
prechecks the entire set and refuses without partial changes if any edge was
subsequently changed. Reciprocal edges remain independent. The Python SDK now
provides `set_character_relationship_batch` with field and trust validation.
The terminal preview dispatcher was updated to recognize its plural review
title; before that correction, Enter could leave a plural batch unapplied.

Verification: host 33/33; Python SDK 12/12; focused storage rollback,
application atomic Undo/Redo, existing single-edge compatibility and terminal
unit tests pass. Production PTY
`production_pty_previews_and_applies_undoable_plugin_buffer_insertion` passes
1/1 (206.87 s), covering a real Characters-menu plugin command, complete
directional preview, apply, one Undo, relationship read, Redo and the cast
batch workflow. Full T4 and human acceptance remain outstanding. Strict Clippy passed with `cargo clippy --locked -p story-storage -p story-app -p story-plugin-host -p writers-ide-terminal --all-targets -- -D warnings`; `cargo fmt --all -- --check` and scoped diff checks pass. Full T4 and human acceptance remain outstanding.

## B67 atomic Character batch proposals — 29 December 2026

The Python plugin SDK can now prepare a bounded batch of up to 100 Character
creation proposals against one captured project revision. The host accepts only
homogeneous, unique-name batches and the WIDE application service validates
and creates the complete set in one SQLite transaction. Preview and apply are
one author-visible action; guarded Undo and Redo cover the whole batch, and
refuse to overwrite later changes. Plugins still have no database path or
direct SQLite access. This extends the current B67 proposal model for cast
generation/import use cases; it does not integrate or modify the
author-owned character-generator plugin.

Focused evidence on the worktree: story-plugin-host 32/32; Python SDK 11/11;
the app atomicity/Undo-Redo test, storage rollback test, host batch validation
test and terminal unit test pass. Production PTY
`production_pty_previews_and_applies_undoable_plugin_buffer_insertion` passes
1/1 (159.11 s): actual menu invocation, full two-Character preview, one-step
apply/Undo/Redo, return to the named Character by search, save/reopen, and
both created dossiers persisted. Two earlier attempts exposed test-only
issues: a singleton marker tuple and an incorrect assumption about the cast
baseline; both assertions were corrected without changing application
expectations. A repository-wide diff check encountered pre-existing and
author-owned edits under `plugins/character-generator/`; those files are
excluded from this change and must remain untouched. Scoped formatting and
whitespace checks pass. Strict Clippy is the remaining local check before
commit. Full T4 and human acceptance are not claimed.

## B67 practical Character plugin example — 29 December 2026

Added a WIDE-owned Python example that uses typed command parameters to
prepare a Character dossier and returns a `create_character` proposal bound
to the captured project revision. It declares only
`character.create/current_project`; WIDE remains responsible for validation,
preview, application-service transaction and Undo/Redo. The host contract test
copies the example and SDK helper into an isolated temporary plugin root,
grants that capability, invokes the executable, and checks the returned
identity, revision and dossier fields. The focused test passes 1/1. This is
automated API evidence, not a production PTY author-workflow test, human
acceptance or B67 completion. Author-owned `plugins/character-generator/`
remains untouched and unstaged.

## B60 local-provider responsiveness through B67 — 29 December 2026

After explicit confirmation, the B67 `ai.generate/local_provider` request now
runs the existing localhost-only `story-ollama` client on a background worker.
The terminal event loop remains available for manuscript editing. Completion
shows bounded untrusted text read-only; no document mutation is made. Escape
dismisses the result but does not claim to cancel an HTTP call already in
progress. The worker remains tracked until completion so repeated requests
cannot accumulate; dismissed output is discarded. Focused worker tests
`plugin_ai_provider_runs_off_the_terminal_event_loop` and
`plugin_ai_provider_worker_returns_failures_without_panicking` pass 2/2.

`production_pty_plugin_ai_requires_consent_and_can_be_cancelled` passes 1/1
(7.26 s): WIDE shows the source, requires a second confirmation, Escape cancels
before provider contact, then save/quit/reopen confirms the Scene is unchanged.
A separate delayed mock-provider attempt remains blocked because
`127.0.0.1:11434` is already in use. The sandbox first denied local binding;
after a scoped retry outside that sandbox, the port was still occupied. No test
request was sent to the existing service. Provider-success/provider-failure
PTY coverage and provisional-claim review integration remain open. `cargo fmt
--all -- --check`, `cargo check --locked -p writers-ide-terminal`, and strict
terminal Clippy pass.
This does not claim B60/B67 completion or human acceptance. No author-owned
plugin tree was staged or edited.

## B67 executable example contract — 29 December 2026

Added `plugins/examples/selection-word-count/`, a dependency-free Python
plugin with a v1 manifest, a separately granted read-only word count and a
separately granted uppercase replacement proposal. The replacement echoes
captured stable project/buffer IDs, revisions and exact selected byte range;
WIDE still owns preview and application. Instructions show installation into
a disposable project's plugin root and say WIDE does not delete plugin files.
A host test invokes both real example commands and validates the response and
the revision-bound proposal. An import sample and author UAT remain open. No
author-owned plugin tree was changed.

## B67 manifest API compatibility negotiation — 29 December 2026

Plugin manifests may now declare `compatible_api_versions` in addition to
their primary `api_version`. WIDE selects its host version when either entry
matches and rejects unsupported manifests before process launch. Existing v1
manifests remain valid; compatibility lists reject zero, duplicates, the
primary version repeated, and more than eight entries. A host regression
accepts a primary v2 manifest declaring v1 compatibility and rejects
unsupported/invalid declarations. This establishes manifest negotiation only;
the response/request wire protocol remains version 1 and API evolution still
requires explicit tests and documentation. Human acceptance and full T4 are
pending.

## B60/B67 persisted model preference — 29 December 2026

The existing B67 Plugin Manager now exposes a WIDE-owned local Ollama model
preference. It is persisted in `PluginState` with a serde default for existing
state files. Setting it requires no plugin-specific configuration, endpoint,
credential or network grant; it overrides a plugin's model suggestion at the
shared `ai.generate/local_provider` broker preview. An empty value clears the
preference. Host crate 25/25 and terminal Plugin Manager, model-precedence and
AI-preview tests 3/3 pass; scoped `cargo check` and formatting pass. The host
test covers reload persistence, invalid-value rejection and compatibility
with a state file missing the new field. Production PTY now configures and
reopens the preference through the actual Plugin Manager. No full T4 was run;
human acceptance remains open. The provisional-claim review workflow and
integrated provider-success/failure PTY coverage remain outstanding.

## B60/B67 local AI broker and persisted plugin configuration — 29 December 2026

API v1 now has a separate `ai.generate/local_provider` permission and a
bounded typed `ai_generate` proposal. WIDE validates the model label,
instruction and source size, shows the exact destination and a source preview,
and requires a second author confirmation before sending anything. It calls
the existing `story-ollama` localhost-only client at `127.0.0.1:11434` and
shows the generated result as read-only, untrusted text. Plugins do not choose
network destinations, receive credentials or gain a project mutation route.
No generic network grant is involved. Review of configuration propagation
confirmed `PluginHost::invoke` already replaces the terminal's placeholder
configuration with the author's persisted, schema-validated value. The new
regression test exercises that full host path; no configuration-delivery
product defect remains.

Focused verification: host crate 24/24, including AI bounds and full
configuration round-trip; `story-ollama` 4/4 including its local-only HTTP
contract; terminal preview UI test 1/1; Python SDK tests 7/7. The Ollama tests required permission to bind an ephemeral
loopback port and made no external request. Production plugin PTY workflow
passed 1/1 in 101.50 s at commit `49669a67` (menu/palette/shortcut, scoped
reads, previewed proposals, Undo/Redo, save/reopen and normal exit). `cargo check`, strict Clippy,
format and diff checks pass. Full T4 and human acceptance were not run/claimed.
Remaining B60/B67 integration includes WIDE-persisted
provider/model selection, routing provisional claim extraction through the
broker and production PTY coverage of accepted generation and provider
failure. The model is still named in the plugin proposal; therefore this
slice does not satisfy all of B60.

## B67 typed custom metadata read and update — 29 December 2026

Added `metadata.read/active_entity` and `metadata.write/active_entity`. The
read exposes only the selected Book, Section, Chapter, Scene or Character's
existing typed definitions and values (bounded to 192 KiB). A write proposal
must match that captured stable owner and field ID, pass the existing typed
field and applicability validation, and is previewed before applying through
the canonical custom-field service. Its Undo/Redo checks only the modified
field and refuses to overwrite a later edit. Verification on this increment: `cargo test --locked -p story-app` 109/109
(135.77 s); `cargo test --locked -p story-plugin-host` 22/22; production PTY
`production_pty_previews_and_applies_undoable_plugin_buffer_insertion` 1/1
(99.88 s), including the metadata read, preview, apply, Undo/Redo, return to
Outline and save/reopen workflow; `cargo check`, strict Clippy, formatting and
diff checks pass. This uses existing metadata infrastructure and gives
plugins no SQLite access. Human acceptance remains open; full T4 was not run.

## B67 selected Character dossier update proposal — 28 December 2026

The external plugin boundary now accepts a bounded partial update for the
selected Character's allow-listed standard dossier fields. WIDE binds the
proposal to the invocation's project ID/revision and stable selected Character
ID, previews current and proposed values, then applies through the canonical
application service. Conflict-checked Undo/Redo restores only fields included
in the patch, preserving unrelated edits. Null `primary_plotline_id` clears
the optional assignment. Host and application tests pass; the production PTY passes the selected-profile
preview, acceptance, Undo/Redo, return-to-Outline and save/reopen journey. Human acceptance remains pending. This does not
authorize direct database access. Other structural mutation contracts,
plugin installation/removal lifecycle, sandbox verification and the B60
provider broker remain outstanding.

## B67 multi-item outline proposal batches — pushed `b7444334782e4cebe29e50868676bfd3a12961bd`

The plugin host and terminal accept a bounded batch of up to 100 Sections or
Chapters under the same captured parent and project revision. WIDE previews
every title and synopsis and applies the set through the structural batch
service as one persistent Undo/Redo unit. The host rejects mixed proposal
types, parents, kinds and revisions. Production PTY verifies preview,
Undo/Redo, save/reopen, parentage, order and synopses. `cargo test --locked -p story-plugin-host
outline_batches_require_one_parent_kind_and_project_revision -- --nocapture`
passes 1/1, including mixed parent/kind/type and 101-item rejection. The
production PTY `production_pty_previews_and_applies_undoable_plugin_buffer_insertion`
passes 1/1 (77.55 s), verifying actual menu invocation, the two rendered
proposals and synopses, one-step structural Undo/Redo, save/reopen, parentage,
ordering and persisted synopses. `cargo check`, strict Clippy for host and
terminal, scoped rustfmt and scoped diff checks pass. Full T4 and human
acceptance are not claimed. This increment is not yet committed or pushed.
Other structural mutation types, B60 provider brokering, human acceptance and
remaining B67 lifecycle/security gates remain open.

The worktree also contains author-owned edits under `plugins/character-generator/`,
`ranperen/`, and a generated Python bytecode cache. Do not stage or alter these
unrelated files.

## B67 directional Character relationship proposal — 28 December 2026

Added `character.relationship.write/current_project` for one stable-ID directed
relationship proposal. WIDE validates both Characters and trust bounds,
previews all fields plus both resolved names, then applies through the existing
relationship service. Guarded Undo/Redo captures only the selected direction,
preserves the reciprocal direction, and refuses to overwrite a later author
edit. It does not grant the plugin direct database access.

Verification: app test for directionality/conflict refusal 1/1; host
proposal/capability/trust validation 1/1; production Python-SDK PTY covering
relationship and Outline proposal previews, applies, Undo/Redo, save and reopen
1/1 (78.10 s); terminal check and strict Clippy pass. The PTY also verifies the
new Outline structural Undo precedence found in testing. No full T4 or human
acceptance is claimed. Remaining B67 work includes multi-proposal atomic
batches, other necessary project mutations, lifecycle/security gaps, sandbox
verification and the B60 broker.

## B67 selected-parent outline proposal — 28 December 2026

Added the `outline.create/selected_outline_parent` proposal path for one
Section or Chapter. The command captures the selected Book/Section/Chapter
identity and project revision; WIDE validates the hierarchy and renders a
proposal preview. On approval it rechecks identity/revision and creates the
item through the existing structural batch service, whose persistent history
supports the ordinary structural Undo/Redo commands. This adds no direct
database access for plugins and does not support multi-item proposals yet.

Verification: the new storage regression passes (same created identities and
synopsis through Undo, reopen and Redo); host scope validation passes; terminal
compilation passes; and the production plugin PTY passes 1/1 in 64.45 seconds.
The PTY caught an ordering defect where a prior plugin association took
precedence over a newer Outline structural change. Undo/Redo routing now gives
pending structural history priority when an Outline pane is focused, and does
not route Outline undo to the old manuscript buffer. Full T4 and human
acceptance are not claimed. Author-owned plugin files and `ranperen/` are
untouched.

## B67 active-Scene Character association — 28 December 2026

External plugins can now request one `association.create/active_scene` typed
proposal. WIDE binds it to the invocation's project revision and active Scene,
resolves the Character and Scene for an author-facing preview, then rechecks
project identity/revision and both records before applying through the existing
scene-participation service. The v1 proposal uses the `mentioned` role. Edit
Undo/Redo compares the complete participant set before restoring it; conflicts
refuse rather than overwrite later author changes. No plugin database access
was added. The synthetic Python SDK production PTY covers menu invocation,
preview, apply, Edit-menu Undo/Redo, save and reopen; the app unit covers a
conflicting intervening association.

Verification: `cargo test --locked -p story-app external_character_association_has_conflict_checked_undo_and_redo -- --nocapture` passes 1/1; `cargo check --locked -p writers-ide-terminal` passes; the combined plugin PTY passes 1/1 (53.44 s). Full T4 and human acceptance are not claimed. An initial PTY failed because its menu label exceeded the row width; shortening the synthetic test label fixed discovery. A second harness attempt passed a bare byte string instead of a one-element marker tuple; the corrected targeted run passed. Remaining B67 gaps include outline mutation proposals, multi-proposal atomic batches, plugin removal/install lifecycle, additional failure/sandbox verification and the B60 provider broker. `plugins/character-generator/` and `ranperen/` remain author-owned and unstaged.

## B67 Character creation through the plugin boundary — 28 December 2026

Added `character.create/current_project` to the supported capability registry.
The external Python SDK plugin can return a bounded `create_character`
proposal; WIDE validates its fields, displays the dossier summary, checks the
captured project identity/revision again, and creates through the existing
application/storage transaction. The ordinary Edit Undo/Redo routes use a
conflict-checked inverse and preserve the Character if its dossier,
associations, relationships or custom metadata have changed. Creation-time
custom defaults do not falsely block the inverse. The production PTY now
exercises proposal review, create, save and reopen; focused terminal tests
cover stale-project rejection and Undo/Redo, and storage tests cover default
metadata plus refusal after a custom field edit.

Verification so far: storage guarded-undo tests 2/2; terminal proposal unit
tests 2/2; combined production plugin PTY 1/1 (43.19 s). An initial PTY
attempt exposed that `character.create` was omitted from the terminal's
capability allow-list; the host correctly refused the invocation. Adding the
capability and `current_project` scope resolved that defect. This is targeted
evidence only: no full T4 or human acceptance. Service-backed association and
outline proposals, install/removal, remaining lifecycle/security and B60
provider/credential brokering remain outstanding. Author-owned plugin and
Ranperen trees remain untouched and unstaged.

## B67 rendered revocation workflow — 28 December 2026

Extended `production_pty_runs_external_plugin_and_restores_authoring_terminal`
to revoke the plugin from Tools → Plugin Manager after menu, shortcut and
palette invocations. The real production PTY checks the rendered `V revoke
grants` title, the revocation result and Disabled state, then exits normally.
This exposed a stale static frame-title hint that still advertised the old
controls; that author-visible defect is corrected. The PTY passes 1/1 (8.97 s),
and strict Clippy for `story-plugin-host` and `writers-ide-terminal` plus
formatting and scoped diff checks pass. The first PTY attempt timed out at
normal exit because the test sent Escape and quit without waiting for the
manager to close; synchronizing against the rendered frame fixed the harness
without loosening assertions. B67 project mutations/Undo/Redo, B60 brokering,
sandbox qualification, other lifecycle cases and human acceptance remain
open.

## B67 plugin grant revocation — 28 December 2026

Plugin Manager `V` now revokes all of the selected plugin's reviewed
capabilities and unsandboxed trust in one persisted host state update, and
disables that plugin. The operation leaves plugin files, configuration and
plugin-owned data untouched. A host lifecycle test verifies invocation denial
and persistence after reopen; the Plugin Manager workflow test verifies the
real key route clears grants and removes the Plugins menu. Targeted test and
format/Clippy results are recorded with the corresponding commit. B67 remains
partial: canonical project mutation services with atomic Undo/Redo, install /
removal, remaining lifecycle failures, platform sandbox verification, and the
B60 provider/credential broker remain outstanding. Human acceptance is open.

Verification for `f14f2892`: both targeted tests pass (1/1 each):
`cargo test --locked -p story-plugin-host host_lifecycle_requires_review_persists_configuration_and_disables_commands -- --nocapture`
and
`cargo test --locked -p writers-ide-terminal --bin writers-ide-terminal plugin_manager_is_discoverable_from_tools_and_opens_without_running_plugins -- --nocapture`.
`cargo fmt --all`, strict Clippy for `story-plugin-host` and
`writers-ide-terminal`, and scoped `git diff --check` pass. Full T4 was not
run. Attempts to comment on #82 and #123 failed because `gh` could not connect
to `api.github.com`; post the concise implementation evidence when GitHub
connectivity is available.

## B67 plugin command integration — 28 December 2026

Plugin Manager has per-command shortcut configuration. Overrides persist,
Backspace restores the manifest default, collisions against current WIDE and
plugin bindings are rejected, and existing WIDE bindings retain priority.
Enabled commands applicable to the focused workspace now appear individually
in Search All Commands; selection reuses the Plugin Commands permission,
parameter, terminal and proposal path. The flat Plugins menu still exposes a
context-filtered picker rather than one menu row per command.

Latest pushed commits: `da4bb1f1` adds shortcut configuration and dispatch;
`474760d5` adds production PTY coverage. Host tests pass 16/16. The focused
Plugin Manager/palette test passes 1/1. Production PTY
`production_pty_runs_external_plugin_and_restores_authoring_terminal` passes
1/1 (7.53 s) covering menu invocation, configured Alt+G, palette search and
launch, and terminal restoration after external processes. `cargo fmt
--check` and strict Clippy for `story-plugin-host` plus terminal passed on
the pushed palette increment. No human acceptance or full T4 is claimed.

Commit `7472e242` implements `selection.read` for the exact
selected manuscript text only. For this grant, the plugin receives neither
project/buffer identity nor document revision, cursor, or surrounding prose.
The production insertion PTY also tests the read path after the author selects
text. The first attempt exposed a test-helper call error; the next two exposed
dispatch support and scope matching that treated
`selection.read/selection` as `manuscript.insert/active_buffer`. After the
application corrections, the complete production PTY passed 1/1 (9.95 s).
Focused unit coverage confirms exact selection text and no wider context leak;
the Plugin Manager/palette unit test passes 1/1. Strict Clippy and formatting
pass. Broader read scopes, entity/outline service transactions and Undo/Redo,
dynamic per-command flat-menu rows, and B60 provider integration remain
outstanding.

Current uncommitted menu-lifecycle increment hides the top-level Plugins menu
when no enabled plugin has commands and refuses direct menu invocation in that
state; the existing manager test passes with disabled → enabled → disabled
visibility assertions. Strict Clippy also passes. Final status/docs commit is
pending.
Linux required sandboxing still fails closed in this environment; explicit
unsandboxed trust is required. Author-owned plugin work and generated Python
bytecode remain unstaged.

## Version 1.0 scope and latest importer increment

The author reinstated the original B01–B66 requirements as the v1.0 objective
and added mandatory B67 external plugin architecture. The prior #120 release
deferrals no longer exclude those requirements from v1.0. B67 has a tested
host foundation but is not integrated into WIDE's author-facing terminal
workflows; its remaining work is recorded below and in the completion
register. The existing author-owned
`plugins/character-generator/` worktree remains untouched and unstaged.

The current Ranperen correction keeps a readable text inventory in the
Research library and stores the exact XLSX/ODS source separately as a
fingerprinted managed asset. A v77 storage migration adds the sidecar source
record; opening a reference verifies both the readable and original bytes.
Focused verification: story-app synthetic import 1/1; CLI import/no-overwrite
1/1; complete story-storage unit crate 218/218; strict Clippy for
story-reading, story-storage, story-app and writers-ide passed; formatting
check passed. The CLI test compares the imported ODS bytes exactly with the
synthetic source. No full T4 or human acceptance is claimed. Real Ranperen
workbook reports still identify embedded chart objects as preserved source
material rather than rendered WIDE charts.

## B67 external plugin host foundation — 28 December 2026

New `crates/story-plugin-host` establishes API v1 manifest/typed IPC models,
regular-file/path validation, plugin/command discovery, explicit grant and
manifest-review checks, parameter validation, stable ID/revision-bound
proposals, TOML host settings, bounded process I/O, cancellation, timeouts,
process-group cleanup and Linux bubblewrap fail-closed isolation. A plugin
cannot receive a database path through the contract. Unsandboxed operation is
rejected unless the persisted plugin setting records author trust. Public
contract and current limitations are in `docs/plugin-api-v1.md`.

Focused host results: `cargo test --locked -p story-plugin-host` 16/16;
strict Clippy for host and terminal passes. The terminal now has Tools → Plugin
Manager, permission review, a flat Plugins → Run Plugin Command picker, and
bounded external command execution. The runner leaves the fullscreen/raw
terminal before launching a plugin and re-enters it after success or failure.
A production PTY journey now passes for external Python command dispatch,
terminal restoration and clean quit.
Typed command parameters and manifest-schema-backed plugin configuration are
supported. A command granted `manuscript.insert/active_buffer` can return one
revision-bound text insertion proposal; WIDE previews it, rechecks project,
buffer and cursor identity, and applies it through the ordinary undoable editor
path. The proposal unit tests verify undo and stale-target rejection, and a
production PTY journey covers preview, apply, save and exit. Other project
capabilities and proposal kinds remain unavailable. Dynamic individual command
menu and keybinding routes, plus scoped read/entity/outline service APIs remain
outstanding. Interactive terminal access is declared in the
command manifest and requires explicit unsandboxed trust. Linux sandbox
execution remains unavailable here: `/usr/bin/bwrap --unshare-all ...` failed
with `loopback: Failed to create NETLINK_ROUTE socket: Operation not
permitted`. The host fails closed unless a plugin has explicit persisted
unsandboxed trust. Do not call B67 complete or human accepted. Keep
`plugins/character-generator/` and all author changes unstaged.

## Current Ranperen importer increment

The importer now carries non-empty pre-header/context rows and rows from
unheaded sheets into the existing source inventory, provenance and readable
Research reference. A real supplied XLSX exposed that its merged Timeline,
Characters and Setting labels lived above the Arc table header and were
previously omitted. Entity mapping now filters inventory item types so those
retained context rows cannot create phantom Scenes or Characters. The workbooks
under `ranperen/` were inspected/imported read-only; no source or imported
project was staged.

Verification on the current source: `cargo test --locked -p story-import
--lib` 59/59; `cargo test --locked -p story-app --lib ranperen_` 2/2;
`cargo test --locked -p writers-ide --test ranperen_import` 1/1; formatting
and strict Clippy for `story-import`, `story-app` and `writers-ide` pass. The
CLI journey verifies a context label appears in the imported Research source,
one Scene is created, the workbook bytes remain unchanged, and a repeated
import refuses to overwrite an existing destination. The three supplied
workbooks were exercised through the CLI in disposable `/tmp` destinations;
their projects were removed afterwards. All still return explicitly
`incomplete` with diagnostics for name-only cast dossiers, merged layout and,
for ODS, chart objects. Their import counts and residual limitations are in
the completion register. This is targeted verification, not T4 or human
acceptance.

## Latest implementation checkpoint — Ranperen and author workflows

Latest pushed implementation source is `f3d22e50`, with Alpha 214's initial
checklist revision `75025061`. The package-critical gate on `75025061`
failed once at `production_pty_can_explicitly_exit_while_backup_worker_is_stalled`:
the PTY remained on the editor screen when the prompt check timed out. That
exact current-source test then passed four isolated runs (4/4, 2.52–4.34 s).
No application root cause has been established, and the gate attempt is not
reported as passed. The checklist records this; a package attempt will record
its own exact gate result.

The prior PTY rendering regression milestone `539b09c4` adds the current
Chapter indentation assertion. The existing typed Character metadata exposes optional
Age/age range, Pronunciation, Initials, Pronouns, Occupation/function,
Personality, Birthplace/origin, Family situation, Education and Formative
experience fields; the empty-cast authoring PTY passed 1/1 (53.46 s) through
editing and save/reopen. The current Ranperen increment fixes ODS empty-row
padding diagnostics and records the actual combined conflict field. Focused
import tests pass (1/1 each), and strict story-import/story-app Clippy passes.
Read-only runs of the three local workbooks imported into disposable
temporary directories and produced explicit incomplete reports for remaining
warnings/chart representation. No workbook copies were retained. Alpha 214
is being packaged from a pushed revision; no T4 is claimed on this revision.
Human acceptance remains pending. Author-owned plugin files,
workbooks and generated Python bytecode remain unstaged.

The historical Alpha 202 hierarchy-indentation report (#126) now has explicit
production PTY coverage in the cross-Section Chapter movement journey. After
moving a populated Chapter into Part Two, the test temporarily moves focus to
its child Scene and verifies that the moved Chapter renders in the same
terminal column as its sibling, then resumes the Undo/Redo workflow. The
current source passes this expanded PTY 1/1 (8.51 s), including persisted
movement/reversal. This is current automated evidence, not human acceptance;
the screenshot came from the older Alpha 202 UAT and still needs author
retesting on a current build.

## Current increment — Ranperen workbook import

Pushed commit `8af36ffe` adds the first read-only XLSX/ODS inventory and
shared import service, with CLI syntax
`writers-ide import-ranperen <workbook.xlsx|workbook.ods> <new-project-directory> [title]`.
It stages under the destination parent, refuses an existing destination and
publishes only after project validation. The synthetic ODS test verifies
source-byte immutability, mapped hierarchy, cast matching, scene fields and
save/reopen persistence. Single-column Notes rows now remain in the inventory
and readable Research reference. Focused results: story-import 57/57, Ranperen
story-app 2/2, CLI 20/20, and strict Clippy for affected crates passed.
Follow-up commit `cf031ac3` asserts that reopening the synthetic imported
project retains its Scene, both Character entities and Scene purpose.

Read-only checks of the three local author workbooks created 21/61/62 Scenes,
15/21/20 Characters, 5/5/4 Plotlines and 14/19/20 Locations in disposable
temporary destinations. Their sources were not modified and no project copy
was retained. This exposed ODS layout padding incorrectly reported as repeated
source records; empty repeated rows are now ignored, while populated repeats
above the safe 100-row expansion bound are reported as unsupported rather than
silently truncated. The mapper now also recognises the workbook's combined
`Conflict / Conflict Type` column as a retained Scene custom field. Synthetic
ODS coverage verifies the bound and persistence of that mapped value.

Focused results: ODS repeated-row test 1/1; synthetic Ranperen app import and
reopen test 1/1; strict Clippy for story-import/story-app passed. The real
workbook imports still report incomplete: all three have source-name dossier
warnings and merged-layout notices; both ODS workbooks also contain chart data
which is preserved in provenance/Research but not represented as rendered
charts. This is not human acceptance or a fidelity claim. Local workbooks
remain untracked. Commit `539b09c4` separately adds the current-source PTY
assertion for the historical moved-Chapter indentation report.

## Latest T4 and critical gate — 28 December 2026

Full serial T4 ran against exact pushed source
`3f21f6ebde1720e9d32422838d67440f7f502c0c` in isolated worktree
`/tmp/wide-t4-3f21f6eb` with
`cargo test --locked --workspace --no-fail-fast -- --test-threads=1`.
The full log is `/tmp/wide-t4-3f21f6eb.log`. Workspace: 1,424 passed,
0 failed, 4 ignored (1,415.79 s). Production PTY: 266 passed, 4 failed,
1 ignored (5,243.28 s). Total: 1,690 passed, 4 failed, 5 ignored; total
test-reported duration 6,659.07 s. T4 failed.

Three failures are the recursive-Scene B34 tests explicitly deferred by
#120. The fourth, `review_menu_exposes_spellcheck_and_grammar_actions_in_a_real_pty`,
failed before Spell Check dispatch because its harness sent Escape, waited a
fixed 250 ms, then sent F10 and a fixed arrow burst. The working tree now
waits for rendered startup and menu state and navigates one observed menu at
a time. The updated exact Review-menu PTY passed three consecutive times.
The six-case Spell Check group passed 6/6 on its second serial run. Its first
group run had one Ignore Once assertion failure; that exact test passed three
isolated reruns and passed again in the critical gate. No application defect
has been reproduced, but retain this as an intermittent input/timing
observation rather than claiming it is conclusively harness-only.

The critical regression script now covers 39 workflows, including Review
menu discoverability. It passed 39/39, 0 failed, 0 ignored, on the current
working test source; complete log `/tmp/wide-critical-3f21f6eb.log`. The
Review-menu test synchronization change is test-only and was made after the
full T4 run, so the full T4 has not been rerun on that updated test source.
T4 is not green; human acceptance is not established. The five ignored tests
are four workspace tests and the protected local Arrowmaking PTY, which needs
`WIDE_PRIVATE_ARROWMAKING_PROJECT`.

## Latest full T4 attempt — 28 December 2026

The complete serial command `cargo test --locked --workspace --no-fail-fast -- --test-threads=1`
completed on exact source `956307be64fcd618fa037841cad5a9408afd1705` in
`/tmp/wide-t4-956307be`. Full log: `/tmp/wide-t4-956307be.log`. Workspace:
1,423 passed, 1 failed, 4 ignored. Production PTY: 262 passed, 8 failed,
1 ignored. Total: 1,685 passed, 9 failed, 5 ignored; test-reported duration
6,727.31 seconds. This T4 failed.

Classifications and follow-up evidence:

- `nested_scene_outline_is_visible_and_collapsible_through_the_production_pty`
  and `nested_scene_subtree_removal_and_restore_work_through_a_real_pty` are
  B34 recursive-Scene failures explicitly deferred by #120. Preserve the tests;
  do not expand Beta 1 to fix them.
- `story_ollama::tests::localhost_generate_request_round_trips_json_extraction`
  could not bind its test-only localhost socket in the sandbox. The exact test
  passed 1/1 when rerun with local-socket permission.
- `window_prefix_survives_installed_screen_and_tmux_pty_layers` failed when
  the sandbox denied the Screen control socket/PTY; the exact test passed 1/1
  with local PTY/socket permission.
- `production_pty_analysis_compares_document_readability_and_drills_down`
  exercised the results tree while it still had focus, then searched result
  text for a label that appears in the left report tree. The test now
  explicitly returns focus to the report tree, waits for the selected report
  title, and parses the selected result without including the pane border.
  The exact production PTY passed 1/1 after correction.
- `whole_manuscript_unicode_findings_navigate_to_the_correct_document_in_the_production_pty`
  used a one-second startup-panel probe that could miss the asynchronous first
  run panel. It now uses the shared readiness-aware dismissal helper and
  includes the rendered screen on failure. The exact PTY passed 1/1.
- `selected_scenes_receive_a_shared_planned_word_target_through_the_production_pty`
  reached the explicit Save/Quit choice, then failed while the required
  asynchronous whole-project backup was visibly verifying. The bulk planned
  words and bulk status PTYs now wait up to 45 seconds for the actual clean
  process exit while retaining exit-code assertions. The five-test
  `selected_scenes_receive` group passed 5/5 after this correction.
- `selected_scenes_receive_a_shared_pov_character_through_the_production_pty`
  failed to select the target scene only in the full-suite run; it passed in
  the five-test serial focused group (including the planned-word and status
  cases). No product defect was reproduced.
- `remapped_pane_identities_survive_split_close_and_hidden_draft_recovery_in_a_real_pty`
  failed once in the full suite and passed in an exact isolated PTY rerun.
  This remains a suite-context-sensitive observation, not proof of a product
  fix.

The affected Analysis, Unicode, pane-remapping and selected-scene PTYs passed
their focused runs after the test-harness corrections; the two host-resource
tests passed with the required permissions. Formatting, Python syntax and
scoped diff checks passed. Full T4 must be repeated on the corrected committed
revision before claiming release qualification. Human acceptance is pending.

## Second full T4 result and targeted correction — 28 December 2026

The complete serial T4 command
`cargo test --locked --workspace --no-fail-fast -- --test-threads=1`
completed against exact pushed source `15ab2755ec6b1a52467f71364d468ccb182ee780`
in `/tmp/wide-t4-15ab2755`. Full output is retained at
`/tmp/wide-t4-15ab2755.log`. Workspace tests: 1,424 passed, 0 failed, 4
ignored. Production PTY: 266 passed, 4 failed, 1 ignored. Overall: 1,690
passed, 4 failed, 5 ignored. Test-reported duration summed to 6,418.93
seconds (workspace 1,240.44; PTY 5,178.49). T4 did not pass.

Three PTY failures are B34 recursive-Scene coverage explicitly deferred by
#120: `nested_scene_outline_is_visible_and_collapsible_through_the_production_pty`,
`nested_scene_subtree_removal_and_restore_work_through_a_real_pty`, and
`outline_duplicate_retains_recursive_scene_parent_in_the_production_pty`.
The fourth, `production_pty_analysis_compares_document_readability_and_drills_down`,
was a PTY harness synchronization defect: that case sent ten Down keys at
80 ms intervals and then treated a visible category as proof it was selected.
Under suite load, those inputs were not reliably reflected in the selected
category/report. It was observed to pass twice and fail on a third isolated
run before correction. The harness now uses the existing state-aware
`select_analysis_report` helper; its exact production PTY passed once after
the change and three consecutive times in a subsequent repeat. The workflow
assertions remain intact. No application-code change was made for this test
failure. A complete T4 rerun after this test-only harness correction has not
been performed; do not claim the suite now passes.

The 4 ignored/1 ignored counts above consist of four workspace tests plus the
protected local Arrowmaking import PTY, which requires
`WIDE_PRIVATE_ARROWMAKING_PROJECT`. No skipped test is counted as passing.
Previous T4-only diagnostic details and the two corrected suite-position
synchronization cases remain below for historical traceability.

## Current qualification status

Revision `15ab2755ec6b1a52467f71364d468ccb182ee780` is the latest
regression-qualified source baseline in the sense that all workspace tests
passed and the production PTY suite had only the three deferred B34 failures
plus the identified harness failure. It is not a clean T4 pass. Retained
Beta 1 implementation and human acceptance remain separately tracked in
`docs/BETA1_COMPLETION_REGISTER.md`; current author acceptance is pending.

**Retained import gap:** #120 B15 names Scrivener and Ranperen import. The
sanitized Scrivener collection report marks all 24 manifest-bearing projects
incomplete because warnings/unsupported items remain; two folders lacked
manifests. Matching token counts do not prove hierarchy, formatting, synopsis,
notes or metadata fidelity. The author-provided workbooks are available under
the untracked local `ranperen/` directory; they were opened read-only and were
not staged. The current worktree adds a Ranperen XLSX/ODS inventory, shared
application-service mapping and the CLI command:
`writers-ide import-ranperen <workbook.xlsx|workbook.ods> <new-project-directory> [title]`.
Synthetic import and source-immutability tests pass. Exploratory imports of
the three local samples created 21, 61 and 62 Scenes in isolated `/tmp`
destinations, but each reports `incomplete` and returns nonzero due to
merged-layout, chart-rendering and source-cast diagnostics. These counts are
not fidelity evidence. The source workbooks and generated copies are private
and must never be staged. B15 remains incomplete; no human acceptance or
full T4 is claimed for these uncommitted changes.

## T4 regression qualification — 28 December 2026

The complete serial command
`cargo test --locked --workspace --no-fail-fast -- --test-threads=1`
completed against exact pushed revision
`8a29ec0ef856dd242f69a2bd66f9066326809f17`, in detached worktree
`/tmp/wide-t4-73dfe81`. Full output is retained at
`/tmp/wide-t4-8a29ec0e.log` and its extracted diagnostics at
`/tmp/wide-t4-8a29ec0e-failures.log`. Test-reported duration was 6,227.06
seconds across workspace and terminal phases (the PTY phase took 5,138.11
seconds).

- Rust workspace: 1,424 passed, 0 failed, 4 ignored.
- Production PTY: 265 passed, 5 failed, 1 ignored.
- Overall: 1,689 passed, 5 failed, 5 ignored. T4 **failed**.

Three failures are the retained recursive-Scene (B34) PTYs explicitly outside
Beta 1 acceptance in #120: `nested_scene_outline_is_visible_and_collapsible_through_the_production_pty`,
`nested_scene_subtree_removal_and_restore_work_through_a_real_pty`, and
`outline_scene_moves_across_adjacent_scene_parents_and_returns`. Preserve
those tests and report them separately; do not expand Scene-leaf scope to make
them pass.

Two retained-scope PTYs failed only in the full-suite position:
`last_scene_cards_pane_can_return_to_interactive_outline_in_a_real_pty` and
`rendered_empty_lines_and_caret_survive_production_edit_and_reopen`. Both
passed exact individual reruns against the same product revision (37.54 and
4.85 seconds). The first failure captured the normal asynchronous verified
exit backup still pending at its five-second test deadline. The second sampled
the PTY immediately after a burst of Undo/Redo input, before the final caret
frame rendered. These are classified as suite-context-sensitive harness
timing, not confirmed application defects. The test harness now waits up to
30 seconds for the backup-driven clean exit and up to 3 seconds for the
asserted caret frame; exact targeted reruns pass on the updated test source.
Assertions and expected content are unchanged.

After the full T4, `bash tools/test_critical_regressions.sh` passed all 38
production workflows (0 failed, 0 ignored), including close/backup exits,
pane identity, bulk and subtree editing, character workspaces, proofreading,
writing challenge, persistence, Scrivener, chronology, publication, and whole
Book export. `cargo fmt --all -- --check`, terminal strict all-target Clippy,
Python syntax compilation, and scoped `git diff --check` pass. The full-suite
failures remain recorded; no overall T4 pass or human acceptance is claimed.

The immediate packaged checkpoint is Alpha 214. It contains the corrected
test synchronization and this current evidence. Its full T4 product baseline
is commit `8a29ec0e`; the packaging commit changes only UAT/regression
documentation and PTY synchronization, not application implementation. The
critical 38-case gate and targeted tests were rerun after the test-only
changes. Human acceptance of the P0 backup/exit path, Alpha 208/213 findings,
external clipboard and all newly packaged workflows remains pending.

To supply evidence when independently packaging, set regular non-symlink
files via `WIDE_UAT_REGRESSION_SUMMARY=/path/to/summary.md`,
`WIDE_UAT_REGRESSION_LOG=/path/to/full.log`, and
`WIDE_UAT_CHECKLIST=/path/to/checklist.md` before running
`./tools/build_latest_uat.sh`. With all three unset, the script retains its
normal critical-gate/package-smoke path. Do not represent a failed T4 as a
pass; keep its complete log in the package.

## Current functional increment — direct manuscript export

The change adds **File → Export Manuscript as Markdown…** and the
Search All Commands alias “export manuscript”. It delegates to the existing
Markdown compile service and destination browser, saving dirty manuscript
buffers first and leaving the current authoring workspace in place. The
production PTY exports two separately stored Scenes, checks both unique
passages in the resulting `Manuscript Export.md`, and reopens the source
project to verify that both original Scene documents remain unchanged. The
new whole-Book export PTY and the existing safe current-Scene export PTY each
pass 1/1. Formatting, terminal `cargo check --locked` and strict all-target
terminal Clippy pass. Commit `18559970f0ff3c3081f2bf1df478152cf3cc2b00` is
pushed. Alpha 212 is packaged from
`b01b25097abda347bca78cfcd352752bf1e0ce39` at
`test-builds/alpha-uat-212-b01b250`; its 37-workflow critical gate, release
build, launch/sample-open/clean-exit smoke and checksums pass, and
`current-test` points to it. Alpha 212's builder omitted the focused numbered
checklist because only an Alpha 211 checklist was present. Alpha 213
supersedes it without mutation at `test-builds/alpha-uat-213-6ef40ae`, exact
source `6ef40aeed78458da579398b2c494566d2dd54bb9`. Its 37-case critical gate
passes with zero failures/ignored, the clean release build and package/launcher
smokes pass, and all package checksums verify. The focused numbered checklist
is included and `test-builds/current-test` points to Alpha 213. Human
acceptance remains pending. Full T4 is outstanding.

The production whole-Book Markdown export workflow is also added to
`tools/test_critical_regressions.sh`; it was exercised directly (1/1) before
Alpha 213 packaging and is included in the exact-source T4 currently running
on `73dfe81c`. The expanded critical script has not yet been rerun as a full
gate; its next expected size is 38 workflows.

## Active P0 close/backup follow-up — 28 December 2026

The close/backup hang is traced to the synchronous project divergence
preflight invoked directly by `File → Close Project`, before backup worker
startup. `/tmp/wide-backup-close-focused.log` captured Enter dispatched but
not handled and the terminal process in Linux `D` state at
`jbd2_log_wait_commit`. The current implementation performs that read-only
scan on a separate query-only SQLite connection in a background worker. WIDE
shows the pending state, accepts Escape to cancel the close decision, and
accepts Ctrl+Q as an explicit no-save exit while inspection is pending.
Inspection errors provide explicit close-without-further-writes or cancel
choices. A successful check continues through the existing verified-backup
route.

Focused evidence: storage inspection regression 1/1; terminal
`project_close` group 3/3; delayed preflight and explicit-exit PTY 1/1;
failed-backup Close/Cancel/Close Anyway PTY 1/1. Formatting, Python syntax,
scoped diff checks and strict Clippy for `story-storage`, `story-app` and
`writers-ide-terminal` all-targets pass. The complete exact-source critical
gate on pushed `7f527188f0899660f83506bd93f5019ac7830011` passes 37/37 (0
failed, 0 ignored, 847.38 seconds); full output is
`/tmp/wide-critical-7f527188.log`. Full workspace T4 has not been run on this
revision; no human acceptance is claimed.

Residual risk: WIDE cannot cancel an operation already in an uninterruptible
kernel filesystem wait. The author-facing event loop and explicit exit path
no longer wait for this read-only preflight worker. This is not a host storage
repair; normal Save or required backup preparation may still depend on host
I/O completing. Retest on the affected storage setup.

The current package remains Alpha 209 at
`test-builds/alpha-uat-209-6aff23a`; it does not contain this correction.
Package the exact pushed checkpoint as the next UAT build, then continue
remaining retained Beta 1 work; human UAT is not a development blocker.

## Alpha 209 continuation — 28 December 2026

Latest pushed commit: `027b576b` (`test(terminal): retain backup close
retry dispatch diagnostics`). The preceding `a0c8b69d` added render/input
poll boundaries after cancelling a failed project-close backup. A focused
production PTY rerun passes 1/1 in 6.87 seconds; the retry-failure diagnostic
now reports received/handled menu Enter state, alongside the backup-choice
trace. Strict terminal Clippy, rustfmt, Python syntax and scoped whitespace
checks pass. This is not a complete critical-gate pass; the earlier package
gate stopped at workflow 3, and the cause remains a test-synchronization
candidate rather than an established application defect.

`a01d6046` exposes File → New External Text File and File → Export Current
Scene, using existing named-buffer save and safe no-clobber file publication.
`d3a6eaa1` wraps OSC 52 copy for tmux passthrough; external host clipboard
access still depends on tmux and outer-terminal policy. Human acceptance of
the SSH/Windows Terminal path, project resume, Spell Check source-highlight
progression/dismissal, and character dossier remains open. Whole-book Markdown
output is available through the existing Compile workflow; there is not a
separate direct File → Export Manuscript command.

`tools/ALPHA_209_UAT_CHECKLIST.md` records focused author retests and exact
known limits. Alpha 208 remains the latest published fallback; no package was
published by the recent failed critical gate. Next, attempt a fresh exact
critical gate/package from a pushed checkpoint. If it fails, keep its complete
log and classify each failure without weakening assertions; use the explicit
exploratory packaging override only if the build/integrity/startup/clean-exit
smokes pass, and label the critical gate failure in the package manifest.
Continue the Beta 1 backlog after packaging; human UAT is not a blocker.

## Latest continuation checkpoint — 27 December 2026

The exact serial T4 baseline is `a1f360845f640df1fa5b823be19b52d62a3cbe5d`
(`origin/master` before this continuation). It completed the workspace (1,423
passed, 0 failed, 4 ignored) and production PTY phases (253 passed, 12 failed,
1 ignored); therefore T4 failed. The full log is
`/tmp/wide-t4-a1f36084.log`. Two failed PTYs exercise deferred B34 recursive
Scene behavior. All ten other failed PTYs have passed serial individual
reruns, but suite-context sensitivity remains unclassified and no complete
T4 pass is claimed.

Commit `1b2ebc2d` (`test(terminal): stabilize startup and save assertions in
PTY regressions`) is pushed. It fixes a PTY helper control-flow error in
Outline/Scene Cards restoration, waits for the rendered startup welcome before
dismissing it, and requires visible Save confirmation plus a clean buffer
indicator after bracketed paste. On that source, the five T4-sensitive
workflows for split panes, desktop paste, editor preferences, custom Outliner
metadata and grammar re-anchoring passed individually. Other five non-B34
failures had already passed individual reruns on the T4 source. This focused
evidence does not replace T4.

The current uncommitted product increment adds File → New External Text File
and File → Export Current Scene. New text starts in an isolated scratch buffer
and uses the existing no-overwrite Save Buffer As path; Ctrl+S saves its named
external file. Scene export writes the focused Scene/content-unit buffer as a
new Markdown file outside the project, atomically and without overwriting an
existing file or replacing the open pane. Production PTYs for both workflows
pass (1/1 each), including save/reopen checks, manuscript preservation and
export overwrite refusal. T0 formatting, Python syntax, scoped whitespace
checks and `cargo check -p writers-ide-terminal --locked` pass. The changes
have not yet been committed or pushed; rerun focused PTYs after final review.

Human acceptance remains pending for the #126 wrong-project-after-discard
sequence, spell-check highlight lifecycle, SSH clipboard interoperability,
and the Alpha 208 workflows. Do not close those gates based on automated
results.

## Latest continuation checkpoint — 27 December 2026

The latest pushed implementation before this checkpoint is `ba149127`
(`feat(characters): expose basic dossier fields in profile`). It followed the
full T4 run on `875feef0`, which completed but failed: workspace 1,420 passed,
0 failed, 4 ignored; production PTY 252 passed, 13 failed, 1 ignored. Three
failures are deferred B34 recursive-Scene cases. The other ten failed only in
the full run and passed their serial targeted reruns; they remain unresolved
suite-context-sensitive cases. The 36-workflow critical production gate
passed on `875feef0`. These results do not qualify `ba149127` or later source.

The character dossier correction on `ba149127` exposes the existing canonical
name, preferred name, aliases, gender, description, background and narrative
fields in the Characters inspector. Its focused app/terminal tests, production
authoring PTY, formatting and strict affected-crate Clippy passed; human
acceptance is pending.

The pushed follow-up `ef36edd124525e8b75cc65c070f2235749d2d2e4` hardens
discard cleanup for temporary projects. Startup cleanup removes an exact
discarded project from Recent Projects before deleting its data, rejects
unsafe staging paths/markers, and retains recoverable data if recent-history
persistence fails. The production Recent Projects confirmation PTY checks the
persisted history; focused unit tests cover successful cleanup and failure
preservation.

The next pushed source is `da3a732759ca90c4ed870b15470a52f63e7f95c3`. Its
production three-pane Character workflow exposed stale field-position
assumptions after dossier expansion and a real scroll defect: selecting Custom
Metadata restored the old Role row, while a wrapped custom value could be
clipped from the narrow pane. The PTY now navigates the visible field order and
checks that the full custom value remains visible after pane focus changes.
The application restores the Custom Metadata row and scrolls the entire
selected wrapped row into view. Focused scroll unit passes 1/1; complete
three-pane Character/Scene Metadata production workflow passes 1/1 (66.82 s).
Strict terminal Clippy, formatting, Python syntax and scoped diff checks pass.
The complete critical production gate passes 36/36, zero failed and zero
ignored on `da3a7327`; log: `/tmp/wide-critical-da3a7327.log`.

The only complete T4 result still applies to `875feef0`, not these newer
commits: it failed with 1,420 workspace passes/4 ignored and 252 production
PTY passes/13 failures/1 ignored. Three are explicitly deferred B34 recursive
Scene tests; the other ten passed their individual serial reruns but remain
unclassified suite-context failures. No T4 pass or human acceptance is
claimed on `da3a7327`. The author-owned
`plugins/character-generator/` working tree remains untouched and must not be
staged.

Outstanding high-priority human checks include the repeated discard/resume
project identity report (#126), Spell Check source-follow/highlight lifecycle,
SSH clipboard interoperability, and the Alpha 208 author workflow. Keep all
human acceptance gates open until retested by the author.

## Current implementation — B33 direct conversion history

Commit `c0fc2ce9fcefaa3fd071603daf36e23c6291305e` is pushed. Alpha UAT 208
was built from that exact revision at
`test-builds/alpha-uat-208-c0fc2ce`; `test-builds/current-test` points there.
Launch with `./test-builds/current-test/run.sh`. The package is integrity-
verified and its launcher passed sample-open and clean-exit smoke tests.

The critical package gate failed after five workflows passed, at
`save_all_preserves_an_external_conflict_and_saves_other_dirty_panes_in_the_production_pty`;
its Edit-menu PTY helper did not advance to Select All. The gate stopped there,
so 29 of 35 workflows were not run. The exact trace is retained in the package
`CRITICAL-REGRESSION-LOG.txt`. Full T4 was not run. This unrelated menu/test
failure was not changed in the bounded B33 increment. The first four gate
workflows covering failed backup exit, stalled backup exit, failed close
backup, and cancellation during slow start-screen creation passed. Human
acceptance of B33 and the Alpha 207 P0 backup/exit correction remains pending.

Follow-up on the isolated gate failure: the exact test
`save_all_preserves_an_external_conflict_and_saves_other_dirty_panes_in_the_production_pty`
passed alone (1/1, 23.45 s), then the first six critical workflows passed in
their original serial order (6/6), including the external-conflict Save All
journey (21.93 s). The failure is not reproduced in isolation or in this
six-test sequence; its cause remains unclassified. This targeted pass does not
change Alpha 208's immutable failed gate result, qualify the 29 unrun
workflows, or establish a T4 pass.

Further serial follow-up: the external-reference pane workflow passed 1/1
(156.91 s). The next three-pane Characters/Scene Metadata workflow failed in
that sequence after sending Right from Edit to View: the PTY reconstruction
was blank and the child remained alive. The exact three-pane test then passed
in isolation 1/1 (73.08 s). Character authoring, custom-category grouping,
and directional character-reference workflows subsequently passed serially
(51.26 s, 13.21 s, and 17.79 s). This repeats the previously observed
sequence-sensitive menu/navigation failure without establishing whether the
cause is application responsiveness or PTY synchronization. No product fix
is claimed. A second targeted two-test sequence of external-reference then
three-pane workspace passed 2/2 (186.75 s and 57.76 s); its captured output is
`/tmp/wide-alpha208-pane-sequence-2.log`. This pass does not explain the prior
failure. The remaining critical workflows and full T4 remain unqualified.

For B33 acceptance, test direct Scene→Chapter→Scene and Scene→Section→Scene
through Outline → Change Outline Type, using Ctrl+Z and Ctrl+Y after every
conversion. Verify visible type, title, prose, metadata/associations, order,
save/reopen, and rejection without mutation after changing siblings. Also
convert an unplaced Scene, Undo/Redo, and confirm its original position in the
unplaced draft list.

After `929a90b2`, the source adds schema 76 and transactional
Undo/Redo history for direct Scene↔Section/Chapter conversion. The journal
records mixed siblings and preserves an unplaced Scene's exact unplaced order
through Undo/Redo. Replay checks identity, type and order atomically. The
complete `story-storage --lib` T3 suite passes 216/216 (four threads, 211.77
seconds), including unplaced-scene recovery and migration-backup tests.
Production PTY
`scene_chapter_conversion_round_trip_is_discoverable_and_persists_in_production_pty`
passes 1/1 (24.83 seconds), exercising direct Scene↔Chapter and Scene↔Section
in both directions through the Outline dialogue and actual Ctrl+Z/Ctrl+Y.
Strict Clippy, formatting, Python syntax and diff checks pass. The complete
storage suite ran before a helper-only Clippy cleanup; all direct conversion
and unplaced round-trip tests were rerun after that cleanup. No full T4 or
human acceptance is claimed.

## Follow-up verification — current source after Alpha 207

The two complete `story-app` failures were invalid expectations in compile
journal tests: fresh current-schema projects were incorrectly expected to
report a pre-upgrade migration backup. The rollback, committed cleanup,
conflict-preservation and journal-removal assertions remain unchanged; only
the unrelated backup-notice assertions were corrected. Focused tests pass
2/2, then the full `story-app` library suite passed 100/100 (four test
threads, 93.19 seconds). This is an affected-crate result, not T4. The
correction is committed as `929a90b2` and pushed, but not included in Alpha
207.

## Current checkpoint — Alpha UAT 207

The Alpha 206 gate failure combined a Linux kernel `D`-state wait at
`jbd2_log_wait_commit` with an application shutdown path that still invoked
the optional Git snapshot after the author explicitly chose Exit Anyway
without a verified backup. The kernel wait is environmental/filesystem-level
evidence; it has not been reproduced after this correction, and WIDE cannot
cancel a thread blocked in uninterruptible kernel I/O. The application path
has been corrected: the explicit no-backup exit skips all optional project
snapshot I/O, and a backup transition taking over 30 seconds now presents
Cancel or an explicit continue-without-backup action while keeping the UI
responsive. Retry is withheld until the active worker completes to avoid
overlapping backup writers. A stalled-worker PTY verifies the prompt, cancel,
re-prompt, explicit exit, and preservation/reopen of saved manuscript content.

Focused evidence on pushed source `0f17523ce6b792c5f7de64027bd451b370b782c7`:
stalled-worker exit PTY 1/1; failed-exit-backup choice PTY 1/1; failed-close
backup Cancel/override PTY 1/1; verified whole-project backup before normal
exit PTY 1/1. Formatting, strict terminal Clippy, Python syntax and diff checks
pass. Alpha 207 is at `test-builds/alpha-uat-207-0f17523`, and
`test-builds/current-test` points to it; launch with
`cd test-builds/current-test && ./run.sh`. Release build, two sample DB
integrity checks, startup/sample-open/clean-exit smoke, diagnostic and prefix
smokes, relocation and SHA-256 checks passed. The 35-workflow package critical
gate failed at workflow 7, `production_pty_independent_pane_buffers_external_reference_and_focus_workflow`,
with `Close Buffer and Pane left its pane visible`. Workflows 1–6 passed,
including all three backup P0 workflows. The package was published with the
explicit exploratory-failure override; see its complete immutable log. This
is not a full T4 pass or release candidate. Human acceptance remains open.

## Current work — atomic Section/Chapter conversion Undo/Redo

The current implementation increment adds persistent conversion history for
structural Section/Chapter type changes, including legacy Group conversions.
Undo and Redo perform the inverse/replay and history-state update in one
SQLite transaction. Before/after direct mixed children and ordering are
recorded; if that immediate outline changed after the conversion, Undo/Redo
refuses without applying a partial transformation. Existing direct Scene
children under a Section are distinguished from Chapter children converted
to Scenes, so Undo restores the original mixed child types.

Verification: `story-storage --lib` passes 212/212 with four test threads; the subsequently added schema 74→75 migration test passes 1/1;
migration-focused tests pass 8/8, including a verified schema 74→75 backup; the production PTY
`populated_subtree_conversion_round_trips_through_the_production_pty` passes
1/1 (22.03 s) through menu conversion, Ctrl+Z, Ctrl+Y, Save/Quit/reopen and
persisted hierarchy checks. The test also covers a population change after
conversion being refused by the storage guard. Formatting, strict Clippy for
storage/app/terminal all targets, PTY Python syntax and `git diff --check`
pass. Direct Scene↔Section/Chapter conversion is not yet included in this
history journal. No full T4 or human acceptance is claimed; package Alpha 207
remains the current UAT build until another checkpoint is built.

Residual limitation: tests exercise a delayed background backup, not a thread
already blocked in Linux kernel D-state. WIDE cannot interrupt that kernel
wait. The application now bounds how long a transition waits before offering
the explicit choices, but the host/filesystem may still keep its blocked
worker/process in D state until I/O returns. Keep the original diagnostics
when reporting such a wait.

**Post-package regression harness correction:** The Alpha 207 critical gate's
workflow 7 had checked for a still-visible Scratch title immediately after
Enter without waiting for the Buffer menu to redraw; its Outline-preservation
check was already true before the close command. The harness now waits for
menu dismissal, then Scratch-title disappearance, and finally confirms the
independent Outline. The exact workflow passes 1/1 (151.83 s). Alpha 207's
immutable gate remains failed as published; the full critical gate has not
been rerun on this harness correction.

The next critical-gate run on `357ee5d6` passed workflows 1–7 and failed at
workflow 8, `production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist`,
while moving the open menu from Insert to View. The rendered screen was blank
and the child remained alive. That exact three-pane PTY passes twice in
isolation (63.70 s, 46.08 s). Root cause remains unclassified; this is not a
claimed application fix or a completed critical gate. No T4 was run.

## Current UAT checkpoint — Alpha 206 (previous)

Alpha 206 was published at `test-builds/alpha-uat-206-85b8f0b` from exact
pushed revision `85b8f0bb73bfa8d4cca89401425dfae388fdb1ec`; it was the
`current-test` target until Alpha 207 superseded it. The release build, sample database
integrity, launch/sample-open/clean-exit, diagnostic sidebar, pane and prefix
smokes, relocation, and package checksums passed. The critical production gate
is **failed**: `production_pty_requires_an_explicit_choice_when_exit_backup_fails`
failed after the explicit Exit Anyway choice; the application remained in
Linux `D` state waiting at `jbd2_log_wait_commit`. The P0 close/backup/exit
defect is unresolved. Full T4 was not run and is not claimed; human acceptance
is pending. The package is exploratory only.

The first Alpha 206 packaging attempt stopped on a PTY harness `select()`
negative-timeout race. The test helper now clamps its computed wait to zero;
`cargo test --offline -p writers-ide-terminal --test diagnostics
shell_debug_sidebar_preserves_navigation_and_private_input -- --exact --nocapture`
passed 1/1 in 57.58 seconds, and the packaged production diagnostics journey
then passed. This was a harness correction, not an application correction.

The non-interactive importer is included in Alpha 206. From the package root,
run `./bin/writers-ide import-scrivener <source.scriv> <new-project-directory>`
for the default plan; an optional mapping JSON and title/book-type flags are
also supported. It calls the same `WriterApp` import service used by the
interactive flow, refuses an existing destination, and returns failure for
an unresolved mapping. The CLI prints import status, source/provenance counts,
up to five warning and unsupported-item diagnostics, and the report path.
`incomplete` imports explicitly require review; exit success does not certify
fidelity. `cargo test --offline -p writers-ide --test scrivener_import` passes
7/7; strict CLI Clippy, fmt, and diff checks passed on the prior CLI increment.
The anonymized 26-folder collection results are in
`docs/SCRIVENER_COLLECTION_IMPORT_RESULTS_2026-12-22.md`; 24 projects imported
with matching normalized manuscript word counts and unchanged fingerprints,
while two folders had no project manifest. Broad fidelity and author review
remain open. Alpha 206 is exploratory.

## Scrivener collection and non-interactive import — pushed `aa7d8e24`

Latest pushed source revision is `a680152ec01662f5ca9400064cdc3b2872d207cd`;
it adds the focused acceptance checklist. Alpha UAT 203 is published at
`test-builds/alpha-uat-203-a680152`, and `test-builds/current-test` launches
it. The release build, sample database checks, launch/sample-open/clean-exit,
diagnostic and pane/prefix smoke checks, relocation checks, and package
checksums passed. The 34-workflow critical production gate stopped at workflow
2: the terminal child was in Linux uninterruptible `D` state at
`jbd2_log_wait_commit` before project render. Workflow 1 passed. The gate
failure is in the immutable package log. Full T4 and human acceptance are not
claimed.

The common front-matter mapping correction and one-command importer are
implemented and packaged. Compile-selected direct
front-matter leaves remain WIDE matter content units. Nested front/back matter
containers remain Sections/Chapters so their descendants and prose retain a
valid hierarchy; the import preview warns that the source compile placement
needs publication review. The three reported projects (`TimeMachine2`, `The
Perfect Crime (screenplay)`, and `Note-Taking.2nd.Edition`) imported through
the production CLI after this shared correction.

`writers-ide import-scrivener <source.scriv> <new-project-directory>` now
imports immediately when the proposed mapping is resolved. Ambiguous plans
print JSON diagnostics and return failure for an explicit mapping review;
existing destinations are rejected before changes. Final publication now
uses the storage layer's no-replace directory publisher, so a destination
created during import is not replaced on Linux. The existing optional mapping
file and interactive import service remain the same shared path.
Empty source titles remain unchanged in the inventory and receive a visible,
position-based proposed title override with an import warning.

The full top-level collection pass used this CLI and disposable destinations:
24 of 26 imported; the other two directories contain no `.scrivx` manifest or
files and cannot be inspected/imported. All 24 inspectable sources had equal
pre/post importer fingerprints. Normalized manuscript word-token estimates
matched for all 24 imports. The anonymous per-project metrics report is checked
in at `docs/SCRIVENER_COLLECTION_IMPORT_RESULTS_2026-12-22.md`. It omits
project names, manuscript text, metadata values, item identities, private
source paths and fingerprints. The collection has 11 revision-2.0 projects,
13 revision-1.x projects, and two incomplete no-manifest folders.

Verification on the current source: `story-import` 52/52; CLI Scrivener
integration tests 7/7; production modern direct+nested front-matter
import/edit/save/reopen/DOCX PTY 1/1; legacy Files/Docs import/save/reopen PTY
1/1 on isolated rerun. The first legacy PTY attempt failed during the
Save-Copy confirmation, then the immediate isolated rerun passed; that
intermittent project-promotion behavior remains unclassified and is not
claimed fixed. The CLI suite remains 7/7 after adopting no-replace
publication, and the shared storage publisher's concurrent-destination test
passes 1/1. Full T4 and human UAT are not claimed. The source collection
remained read-only and uncommitted. The importer correction is pushed as
`aa7d8e24e7f48cc81aac5ee9da87b26ac04a44ce`; Alpha 203 packages it, and #53
has the implementation and collection results. Retain the unexplained first
Save-Copy PTY failure as a follow-up.

## Current pushed revision — 22 December 2026 10:52 UTC

`70e0f9a9c252e25fab26761f1ddc2798d6d95dee` is pushed to `origin/master`;
it follows Scrivener legacy-layout support in `e8cd1d5a`. Import inspection now reads modern `Files/Data` and
legacy `Files/Docs/<ID>.rtf` plus synopsis/notes sidecars while preserving
stable binder identity and warning for missing legacy prose. A separate
collective Outline movement increment adds cross-parent selected Chapter
blocks, atomic structural Undo/Redo, calculated-budget rebalancing, and
schema migration 74 for duplicate absent-side undo positions.

Focused verification: `story-import` 50/50; legacy production Scrivener
import/save/reopen PTY 1/1 (24.48 s); modern import/edit/reopen/DOCX PTY 1/1
(31.86 s). Collective Chapter block production PTY passes 1/1 (6.29 s),
same-parent collective Scene PTY 1/1 (6.41 s), and single Chapter cross-Part
movement PTY 1/1 (8.34 s). The first `story-storage` T3 run executed 210
tests: 208 passed, with two stale assertions expecting schema 73. Those two
tests now pass individually after updating their expected current schema to
74; the full crate was not rerun after those expectation corrections. Strict
Clippy for storage/import/terminal all-targets, formatting, diff checks and
PTY Python syntax pass. No T4 or package-critical gate was run on this exact
revision; human acceptance remains pending.

The supplied legacy Scrivener source was inspected read-only only. No
manuscript text or identifiers were committed, copied into tests, or posted
to GitHub. The legacy import fix and test evidence are recorded in #53. Alpha
203 (`a680152ec01662f5ca9400064cdc3b2872d207cd`) is the latest package;
its targeted package checks passed, while its critical gate failed at startup
under Linux `D` state / `jbd2_log_wait_commit` before the project rendered.
After packaging, on pushed source `302d5d6c`, the exact production PTYs
`production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`
(5.71 s), `production_pty_close_without_saving_bypasses_backup_after_external_conflict`
(6.86 s), and `production_pty_requires_an_explicit_choice_when_exit_backup_fails`
(2.43 s) passed individually. These focused reruns do not explain the
packaged-gate failure or reproduce the author's existing-project conflict.
The #124 backup/exit P0 and human acceptance remain open; no full critical
gate or T4 result is established for `302d5d6c`.

## Current implementation focus

Continue with retained Beta 1 authoring work after Scrivener import and
collective Chapter movement. B33 was rechecked on current source `4bd42f76`:
the populated subtree production round trip passes (1/1, 21.58 s), direct
identity-preserving conversion passes (1/1, 11.04 s), and the storage
identity/prose/association test passes (1/1, 0.55 s). Human B33 acceptance
and full T4 remain open. Continue to prioritize the #124 project-close
backup P0 and other retained authoring gaps. Do not claim latest package
qualification from these focused passes; use the critical production gate at
the next suitable UAT checkpoint and do not run routine full T4.

## Previous UAT checkpoint — Alpha 202 (superseded by Alpha 203)

Alpha 202 is published at `test-builds/alpha-uat-202-3916b89`, exact source
`3916b89604af87efe1aa83a916ae745054d37aaf`; `test-builds/current-test/run.sh`
launches it. Package checksums, release build, synthetic samples, application
startup/sample-open/clean-exit, diagnostic sidebar, pane and prefix regression,
relocation checks passed. The 34-workflow critical production gate did not
pass: project-close backup workflow failure is in the package's
`CRITICAL-REGRESSION-LOG.txt`. T4 and human acceptance remain pending. Alpha
201 is retained as fallback. The focused chronology retest is in
[`docs/UAT_ALPHA_202_CHRONOLOGY_RETEST.md`](UAT_ALPHA_202_CHRONOLOGY_RETEST.md)
alongside the package's broad checklist; the package itself remains immutable.

## Scene Metadata chronology correction — pushed and packaged

The Alpha 201 chronology PTY extension exposed an application bug: Scene
Metadata chronology editing reused `mode = 'C'`, which the same input
dispatcher reserves for closing a pane. Consequently the prompt rendered but
ignored editing keys. Chronology now uses a dedicated prompt mode and routes
selection, editing, save and cancel through the field editor. The production
PTY enters chronology through the linked Scene Metadata pane, changes the
Wednesday scene's end to 03:00, returns to Timeline, checks a nine-hour
duration and 39 hours remaining, and verifies the change after save/quit/open.

Focused results: story-app chronology persistence/reopen 1/1; terminal
chronology setting/persistence unit test 1/1; production chronology PTY 1/1
(32.0 s). Do not claim T4 or human acceptance. The failed project-close backup
gate remains an open P0; Alpha 202 records its failed critical gate and is
exploratory. The focused author retest is in the companion Alpha 202 document.

## Current post-Alpha 200 correction — pushed `124920fd`

Exact source is `124920fddb8f9c39b76faf5e74f403c3b1e5a502` on
`origin/master`. The Timeline story-clock duration is compact enough to keep
the 39-hour deadline visible in a split pane. The chronology production PTY
now keeps unsaved prose in pane 1 while opening a live Timeline in pane 2,
checks both rendered views and the 39h value, saves, quits and verifies the
prose after reopening. The PTY title helper was corrected to inspect each pane
heading; its previous row-1-only assumption caused a false failure when the
Timeline actually opened successfully in pane 2. A fixture deadline-name
expectation was corrected as well.

Verification: chronology production PTY 1/1 (48.70 s); story-clock unit
1/1 (15.44 s); strict terminal Clippy, `cargo fmt --all -- --check`, Python
syntax and `git diff --check` pass. Alpha 200 predates this commit. Alpha 201
is now packaged at
`test-builds/alpha-uat-201-3fa46cf` from exact commit
`3fa46cf883977faee215a79cca5abc6c2fcdb0dd`; `current-test` points to it. The
34-workflow critical gate failed at
`production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`,
so the package is exploratory, not release-qualified. Its release build,
sample integrity, launch/open/clean-exit, diagnostic, pane, prefix, relocation
and checksum checks passed. Full T4 was not run. Human acceptance is pending.
The focused author retest is also recorded in
[`docs/UAT_ALPHA_201_CHRONOLOGY_RETEST.md`](UAT_ALPHA_201_CHRONOLOGY_RETEST.md).
Alpha 198's exact source and verification evidence are preserved without
retaining its binary package at
`test-builds/preserved-uat-data/alpha-uat-198-2e59bfe/evidence/`; its
writable-project/preference data are preserved separately. Next: continue the
outstanding selected-Outline collective-operation work. Do not claim P0
backup/exit qualification from this failed gate.

## Historical Alpha 199 / basic story chronology checkpoint — source dee3a007

The current worktree adds Gregorian calendar mapping to the existing signed
scene `StoryTime` axis, preserving the existing scene/event model and default
off behavior. The Analysis menu exposes story origin, named deadlines and
selected-scene chronology editing. The Outline/linked Scene Metadata inspector
edits scene start and end; ISO date-only values stay bounded to the full day.
Timeline and configurable Outliner columns show calendar intervals, exact
duration and remaining/expired active deadline time. Clock values use fictional
scene times only. Timeline and metadata remain normal pane views and do not
change manuscript buffers.

Verification on this worktree: story-core calendar tests 2/2, story-app
chronology persistence/relocation/backup-restore 1/1, terminal story-clock and
column test 1/1, Timeline ordering test 1/1, existing optional chronology test
1/1, production UI PTY 1/1. `cargo check` and strict Clippy pass for story-core,
story-app and terminal; formatting, Python syntax and `git diff --check` pass.
No T4 was run and no human acceptance is claimed. Remaining acceptance coverage:
the complete multi-pane novel scenario with flashback, multiple overnight
scenes, undated and after-deadline scenes, Timeline editing while the manuscript
has unsaved prose, and restored-backup UI review. The production PTY currently
covers menu setup, Wednesday 18:00, 39h remaining, overnight duration and
save/quit/reopen. Alpha 199 is now published at `test-builds/alpha-uat-199-dee3a00`;
`test-builds/current-test` points to it. Source is exactly
`dee3a007d2e7834c36e73989e58f95dc6138529b`. Build, generated sample
integrity, startup/sample-open/clean-exit, pane, diagnostic, relocation and
checksums passed. The critical 33-workflow gate failed on its second case
(`production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`): the packaged run dispatched `file.close-project` but did not render the expected backup failure choices. The child was in kernel D-state during one earlier gate attempt; this case passed twice in isolated reruns. The failure remains intermittent/unclassified and P0; see the preserved package log and issue #124. Full T4 was not run and human acceptance is pending. The package is exploratory only.

## Alpha 200 — exploratory chronology UAT package, critical gate failed

Package `test-builds/alpha-uat-200-46e8898`; `test-builds/current-test`
points to it. Exact source is pushed commit
`46e8898fecca2f8c60d14eb59119f745ea2a07b8`. Build, sample database
integrity, launch/sample-open/clean-exit, diagnostic PTY, pane smoke, prefix
regression, relocation and SHA-256 checks passed. The 34-workflow serial
critical gate failed at workflow 1,
`production_pty_requires_an_explicit_choice_when_exit_backup_fails`, with
`explicit Exit Anyway did not finish cleanly`; details are retained in the
package log. Full T4 was not run. Human acceptance is pending. This is an
exploratory package, not a regression-qualified candidate.

## Alpha 200 implementation and gate investigation

The production chronology journey was expanded to seed a 1958 flashback,
Wednesday at 18:00, an overnight scene, a post-deadline scene and an undated
scene. It checks rendered chronological order, exactly 39 hours remaining,
expired-deadline wording, persisted chronology and unchanged manuscript order.
The exact production PTY passes 1/1. Story-core calendar conversion tests pass
2/2; the story-app chronology persistence/relocation/backup-restore test passes
1/1; formatting, Python syntax and diff checks pass.

The first clean Alpha 200 package gate passed workflows 1–4, then the
multi-buffer Save All/conflict workflow failed because it had a five-second
post-confirmation process-exit bound. Its failure screen showed the expected
whole-project exit backup still in progress, not an application error; the
same workflow passed alone (1/1, 21.68 s). The PTY now waits up to 45 seconds
for this conflict variant's exit backup and fails with the explicit backup
failure dialogue if one appears. The assertion that the app exits cleanly and
that the saved files remain correct is unchanged. Targeted workflow after this
test-harness correction passes 1/1 (21.95 s). The next clean gate attempt
again stopped at workflow 2 before input: the child was in Linux `D` state at
`jbd2_log_wait_commit`, with blank terminal output at the project-readiness
timeout. `/proc/pressure/io` reported `avg10 4.91`, `avg60 23.13`, and
`avg300 13.65` immediately after the run. No unrelated processes remained.
The exact close-backup PTY still passes isolated runs, but the staged gate is
incomplete and this P0 remains unclassified; the author's existing-project
backup-conflict report has not been reproduced by this disposable-project
scenario. Alpha 200 was published only as an exploratory candidate with the
failed gate log included. No full T4 was run and no human acceptance is
claimed.

## Historical Alpha 198 package — exploratory, critical gate incomplete

`test-builds/alpha-uat-198-2e59bfe` was the package at that historical
checkpoint. Exact source:
`2e59bfe44556865c20245decbaba2d0923668dcb`. Packaging ran the 33-workflow
serial critical PTY gate in a clean archive; it passed the first 9 workflows
then failed `character_reference_follows_scene_and_shows_directional_relationships_through_pty`
at Navigate-menu Down selection. That exact test passed 1/1 in an immediate
local isolated rerun (25.56 s). A separate full-gate attempt on the same
source passed the Character reference case but failed bulk-generation clean
exit; that exact bulk test passed in isolation. Both remain intermittent and
unclassified; do not call the gate green or attribute either solely to the
harness. All unrun workflows are not passes.

The package build and synthetic sample DB integrity, startup/sample-open/
clean-exit, diagnostic sidebar, pane regression, relocation and checksums
passed. T4 was not run on Alpha 198. Its checklist and full critical failure
output are in the bundle. Alpha 193's exact-source T4 remains historical
evidence (1,640 passed, 2 explicitly deferred recursive-Scene failures, 5
ignored), not Alpha 198 qualification. Alpha 193's numbered bundle has since
been pruned; its writable author data remains under
`test-builds/preserved-uat-data/alpha-uat-193-970435f`.

The Ctrl+/ correction in `2e59bfe4` is proven on the real Character grouping
PTY: Crossterm can report the post-Escape byte as Ctrl+Alt+7, and the shared
normalizer now handles that alias unless the exact chord is explicitly
bound. The Character grouping and complete Character authoring PTYs passed
both focused and in the staged gate. No human acceptance is claimed.

## Latest corrective increment — Ctrl+/ legacy terminal alias

The character custom-category production PTY exposed a real keyboard input
edge: immediately after dismissing the welcome screen, the legacy terminal
parser reported the Ctrl+/ control byte as Ctrl+Alt+7. Menu dispatch accepted
only Crossterm's usual Ctrl+7 alias, so the first menu command was lost. Key
normalisation now recognises the Escape-prefixed Ctrl+Alt+7 form as Ctrl+/,
while preserving an explicit author binding for that exact chord.

Verification: the focused terminal unit covers the ambiguous alias and custom
binding precedence; the actual custom Character grouping/collapse/expand PTY
passes; the full Character authoring PTY passes. Format and diff checks pass.
The 33-case critical gate stopped earlier at this character PTY; its remaining
cases have not run after correction. This is targeted verification, not a
green critical gate or T4. No human acceptance is claimed.

## UAT 193 package status

The handover below records Alpha 193 at `970435f0` and its full T4 evidence.
The numbered bundle is no longer in the top-level `test-builds` directory
(retention has kept 195–197); its author-owned files are preserved under
`test-builds/preserved-uat-data/alpha-uat-193-970435f`. Do not recreate or
overwrite Alpha 193: the durable counter is 197. A reissued exact-source
package must use the next monotonic number and must state that its application
source is historical `970435f0`.

## Current implementation increment — grouped structural duplicate Undo/Redo

Pushed commit `c3b1cf5e` extends the `50afada9`
single-subtree work. When a selected multi-copy contains only Section/Chapter structural roots, persistent history
for the copies is grouped into one guarded Undo/Redo operation. The copied
branches retain their separate stable IDs, Scenes and prose files. Undo
refuses to hide edited prose or changed descendants; Redo restores the same
identities. Schema migration 73 adds prose-unit history and still creates a
verified pre-upgrade backup for schema-72 projects.

Verification after `c3b1cf5e`: full `story-storage` T3 passes 209/209 in
216.91 seconds; full `story-app` T3 passes 100/100 in 102.12 seconds. The
focused grouped-history storage test, injected later-copy-failure app test,
and production mixed Section/Chapter/Section copy/paste + Duplicate +
Ctrl+Z/Ctrl+Y + save/reopen PTY each pass 1/1. Strict affected-crate Clippy,
format and diff checks pass. The serial critical production gate and T4 have
not been run after this change; human acceptance remains pending. Handover
evidence is pushed in `3e7f9fb6`.

Limitations: copy creation still uses per-root transactions with recoverable
rollback if a later copy fails; grouped history applies only when all selected
items are structural roots. Multi-selected Scene roots and mixed Scene /
structural selections do not share one Undo step. Structural copies rooted
under Scenes are not journalled by this path. Atomic Undo/Redo for type
conversion and explicit Move To remains outstanding. Alpha 197 predates these
changes; no UAT package or critical gate exists for `165d30e8` yet.

## Current package and verification status — 22 December 2026

Alpha UAT 197 is at `test-builds/alpha-uat-197-5e7100b`, built from pushed
source `5e7100b28f776705dc59685d6f052be4dcdbed26`; launch with
`./test-builds/current-test/run.sh`. The package contains the fresh-project
SQLite bootstrap optimization. Package release build, sample integrity,
launch/sample-open/clean-exit, diagnostics, pane checks, prefix regressions,
relocation and checksums passed. Its 33-workflow critical gate did not
complete: workflow 1 passed; workflow 2 stopped before terminal interaction
with a blank screen while the child waited in `jbd2_log_wait_commit` and the
PTY readiness bound expired. The same exact workflow passes twice in the warm
local build. Treat this as unresolved I/O/load-sensitive evidence; neither
the critical gate nor T4 is passed on Alpha 197. Human acceptance is pending.

Previous exact-source 33/33 evidence applies to Alpha 196 only. The package
record and full failure diagnostic are in Alpha 197's manifest and
`CRITICAL-REGRESSION-LOG.txt`.

## Earlier 22 December implementation notes

`09a6bbfd` corrects the approved new-profile heading defaults; the next
checkpoint also persists the shared file-dialog directory in the project
session and safely ignores stale paths. The file-dialog production state/reopen
regression and image-insertion PTY pass. See the completion register for the
heading test evidence. Human acceptance remains open; neither increment is
included in Alpha 193 or Alpha 195.

## 22 December — publication profile defaults

New publication profiles now default to hidden Section headings, visible
Chapter headings and hidden Scene headings. Existing per-item heading overrides
and manuscript-content inclusion remain independent. `story-document` passed
49/49 tests; strict Clippy for the affected workspace crates passed; the
publication-profile unit test and real terminal Publish-menu heading/TOC PTY
passed. Human acceptance is pending. This source correction is after the
frozen Alpha 193 regression-qualified baseline and is not in that package.

## Character dossier usability increment — working tree after `4421aa25`

The Character profile now exposes the existing shared typed Gender field as a
directly editable dossier row, near the top of the inspector. Character custom
metadata values remain visible in the dossier at all pane widths, and choosing
a custom Enum value returns the inspector to that field. The active Character
detail uses the same pane-local viewport calculation as its inactive-pane
projection; narrower profiles can reveal the selected row without losing the
other panes.

Focused verification: the Character profile/shared metadata unit passes 1/1;
the production three-pane Character/Scene Metadata author journey passed,
including exact reopened goals, company metadata and scene association. The
production Character author journey passed 1/1 after updating its expected
field order. A 12-case Character PTY group had 11 pass and one test-only
expectation still using the former `Custom metadata: 1 field(s)` summary; the
updated journey then passed in isolation. Strict terminal Clippy, formatting
and diff checks pass. The 33-workflow critical gate and full T4 remain
unqualified; human acceptance remains open.

Next: check the latest #105/#120 acceptance text and implement the selected
Outliner collective operations and atomic structural undo/redo. Commit this
Character increment before beginning that work.

## Terminal unit regression finding — close workflow test synchronization

A full terminal unit tier on the working source (`cargo test --locked
--offline -p writers-ide-terminal -- --test-threads=4`) completed 846 tests in
632.23s: 836 passed, 6 failed, 4 ignored. The six were four close-project unit
assertions reading state before the intentional background start-screen worker
completed, one temporary-project test with the same missing wait, and one
thread-scoped tutorial staging test assuming its temporary directory contained
no verified migration-backup artifacts. No production PTY or app failure was
shown by these assertions. The tests now wait for the worker's actual completion
and clean their isolated test root. All six previously failing cases pass
individually, serially; strict Clippy, format and diff checks pass. The full
unit tier has not been rerun. The targeted backup/close production PTYs pass
3/3. Preserve the full-run failure output in the terminal session record; do
not describe this revision as passing the complete terminal unit suite.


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




## Critical T2 rerun classification — exact revision `4421aa257b4b15dc2d1861140dc8ba0d864abae2`

The 33-workflow serial critical gate was rerun after correcting the Scene
copy test's expected count. Its first nine workflows passed, then the
Character Reference PTY failed before opening the View menu: the shared
`open_global_menu_category` helper sent Ctrl+/ but did not observe a rendered
menu within three seconds. The exact Character Reference workflow passed
immediately in isolation (1/1, 14.53s), including the relationship and linked
scene assertions. This intermittent run is not a confirmed application
failure and does not establish a complete gate pass. Full run output is
`/tmp/wide-critical-4421aa25.log`.

## Earlier critical T2 rerun classification — exact revision `f804dbe7`

The 33-workflow serial gate reached the multi-Scene Outline copy case and
stopped because its expected message had been changed from `2 selected` to `3`
while expanding the separate mixed Section/Chapter structural-copy fixture.
The application correctly reported two Scene copies. Restoring the original
expectation makes that exact PTY pass 1/1 (7.64s). Earlier in the same gate,
the three-pane journey passed; its preceding gate failure at menu opening did
not reproduce in two isolated runs or the later gate run. The critical gate is
incomplete on `f804dbe7`; a complete post-correction run is still required
before package qualification. No product failure is confirmed by these two
stopped runs.

## Production gate coverage update — selected-text Scene split

The production critical gate now includes
`production_pty_splits_a_scene_through_the_edit_menu_and_persists_both_documents`.
This actual Edit-menu workflow uses selected prose as the next Scene title,
removes it from prose, then verifies the resulting three Scene documents and
exact persisted text after reopen. The focused PTY passes 1/1 (11.86s). It was
not previously in the named critical gate. No full gate rerun has happened
since adding it.

## Latest focused regression results — 21 December 2026

After `e95db920`, the production backup-failure exit, failed project-close
choice, and combined external-conflict/Scratch-discard/quit PTYs passed 3/3.
The bounded current UAT worktree also extends the multi-subtree Outline PTY to
select two Sections and a direct Book Chapter together, copy/paste and
Duplicate the three branches, then reopen and verify fresh identities and the
Chapter's Scene prose; this exact production PTY passes 1/1 (8.62s). Formatting,
Python syntax, diff checks and strict terminal Clippy pass. The expanded test
is not yet committed. These are targeted results; no new T4 or human acceptance
is claimed.

## Current implementation increment — collective Outline Duplicate

The Outline Duplicate command now honours Ctrl+Space multi-selection using
the same stable-identity, visible top-level subtree selection as Ctrl+C/V.
Selecting a parent and its descendant duplicates only the parent subtree; the
existing single-item behavior remains. A production PTY selects two Scenes,
copies/pastes them, invokes `document.duplicate-selected` through the actual
command palette, then saves, quits and reopens to verify all six records and
their prose. That PTY passes 1/1 (7.83s); the structural subtree journey also
duplicates two selected Sections, then verifies six root items and copied
descendants after reopen (1/1, 7.64s). Strict terminal Clippy passes, and formatting/diff
checks pass. The existing multi-item duplication services still run one root
at a time: an I/O failure after a successful root reports how many copies
remain. Atomic batch duplication and one-step Undo/Redo remain outstanding.
No human acceptance is claimed. Latest source is the pushed revision recorded
in Git; the complete critical gate has now passed all 32 workflows. An earlier
run reached the Scrivener import journey after the sustained-typing test but
failed before opening File: the PTY sent Escape/F10 after a fixed 200 ms with
no rendered startup-ready assertion. The Scrivener PTY passed isolated and
immediately after the typing case. Its harness now waits for the rendered
initial-project `[SAVED]` state before sending F10; the full 32/32 rerun passed.
This is classified as a PTY startup synchronization defect, not a confirmed
application import defect. The run was T2 only; no T4 or human acceptance is
claimed.

## Current implementation checkpoint — collective Outline movement and history

Ctrl+Space selections in the Outline now move together one sibling slot with
Shift+Up/Down. The storage change groups mixed Scene/Chapter/Section rows by
their existing parent and reorders each group transactionally. Schema 72
records before/after identity and position snapshots; Ctrl+Z/Ctrl+Y restore
the full sibling order only when identities and positions still match, and
refuse atomically after conflicting changes. A production PTY now performs
the actual multi-select, Shift+Down, Undo and Redo, then saves and reopens to
verify order and prose. Storage tests pass 205/205 (four threads), including a
schema-71→72 verified-backup upgrade and legacy-schema migration fixtures. The
reopen/undo/redo storage test and production PTY pass 1/1 each. The ordinary
single-Scene movement PTY also passes 1/1 (6.37s) and is listed in the
package-critical gate. Cross-parent collective movement and atomic Undo/Redo
for duplication, conversion or explicit Move To remain outstanding. Human
acceptance remains outstanding.

The base movement/history milestone is pushed as `800effe2` (full revision
obtainable with `git rev-parse HEAD`). `story-storage` T3 passed 205/205, and
the serial package-critical production gate passed all 31 listed journeys on
that revision, including selected Scene movement with Ctrl+Z/Ctrl+Y and
existing cross-parent movement. The follow-up routes ordinary single
Scene/Chapter sibling movement through the same history operation and is
pushed as `ae5cc163`; its single-Scene production PTY passes 1/1 (6.37s), as
does the existing cross-parent movement PTY. The complete critical gate has
not been rerun after this follow-up; its latest complete result remains
31/31 on `800effe2`.

## Current worktree increment — bulk outline Undo/Redo

The Alpha 167-27 gap is now addressed in current source: the production
25-Chapter × 3-Scene Outline operation is one Undo and one Redo, with
persisted structural history. Undo validates that generated scenes retain
their initial text and placement, and refuses if new prose or child content
was added; this avoids archiving author work. Schema 71 stores the operation
history and schema-70 upgrades get a verified pre-upgrade backup.

Verification: storage T3 `cargo test --locked -p story-storage --
--test-threads=4` passed 202/202 before the final extra-child refusal guard;
focused tests for that guard, migration backup, prose protection and
undo/reopen/redo pass after it. The actual production PTY for bulk creation
plus Ctrl+Z/Ctrl+Y passes 1/1. `cargo fmt --all -- --check`, `git diff --check`
and strict Clippy pass. This work is committed and not human accepted yet.
Other structural operations still need atomic Undo/Redo; this does not close
the broader requirement.

## Collective Outline clipboard follow-up

Ctrl+C/V now captures all visible Ctrl+Space selections in the focused
Outliner across Scene, Chapter and Section rows; selecting both a branch and
its descendant copies only the ancestor subtree. Existing cursor-item
fallback remains covered by a focused unit. Production PTYs exercise two
selected Section subtrees and two selected Scenes, then reopen and verify
fresh identities, hierarchy and exact prose. The Scene PTY passes 1/1 and the
structural multi-selection PTY passes 1/1. The new Scene PTY was added to the
critical regression script, but the full gate has not yet been rerun after
this addition. Multi-item paste is sequential, not atomic; a failure reports
the completed-copy count. Human acceptance remains pending.

## Current checkpoint — Alpha 193 baseline and Alpha 194 snapshot — 21 December 2026

Alpha 193 remains the immutable full-workspace T4 baseline for exact source
`970435f0342abc20ce8c47900f181affbb50d0fd`. Its complete evidence is in the
package at `test-builds/alpha-uat-193-970435f`, including the raw full log and
consolidated human checklist. T4 completed with 1,640 passed, two explicitly
deferred recursive-Scene PTY failures under #120, and five ignored tests. It is
not a green T4 run and human acceptance remains separate.

Latest pushed source is `e6098994898d6a06b94996d92df56ac5542ccea9`.
Alpha 194 is packaged at `test-builds/alpha-uat-194-e609899` and
`test-builds/current-test` points to it. Its clean exact-revision critical gate
passed all 27 named production PTY workflows; package build, synthetic sample
database integrity, checksum, launch/sample-open/clean-exit, pane regression,
debug diagnostic, and packaged-prefix checks also passed. This is a targeted
T2 exploratory snapshot: no T4 was run on `e6098994`, and human acceptance is
pending.

**Alpha 194 evidence erratum:** the bundle generator on `e6098994` had stale
hard-coded “19” workflow counts in its manifest and verification summary,
although the captured console run completed 27 workflows successfully. The
package is left immutable. Commit `3cce84f1` corrects the packaging generator
to derive the count from gate output and retain `CRITICAL-REGRESSION-LOG.txt`
in future bundles; its focused test suite passed. Treat the actual 27-case
result as verified from the runner output; use this handover for the
correction rather than the stale count in Alpha 194’s two summary lines.

Packaging evidence-generator correction is pushed as `3cce84f1`; its unit
suite passed 17 tests with one historical package-retention test skipped.
Worktree regression changes now add two direct container-selection/bulk-edit
journeys to the critical gate and capture child status plus raw terminal tail
for the intermittent planned-word exit failure. The resulting 29-workflow
serial gate passed on the current application source (`e6098994`) and test
tree; full output is `/tmp/wide-critical-29-final.log`. This remains T2, not
T4. A preceding 29-case attempt failed once in the three-pane journey, and
another failed once while the bulk planned-word workflow waited for process
exit. The three-pane case passed alone and in the long-test pair; planned-word
passed in an adjacent three-test sequence and five isolated repetitions. The
failures are unclassified, so the new diagnostics are retained and no root
cause is claimed. The 167-27 whole-batch structural Undo/Redo gap also remains
explicitly open.

The recent sustained-typing exact PTY run passed with 506 input/render samples,
56 ms p95 and 92 ms maximum end-to-end latency; handler p95 was 5 ms, draw p95
43 ms, and 11 autosaves had a 45 ms maximum. The earlier package-gate timeout
remains recorded as an intermittent failure; this pass does not erase that
history or replace a broader performance review.

### Package-gate investigation — 21 December 2026

Initial package-gate runs on `6f70d8b7` failed intermittently in the Scrivener
import and failed-backup close workflows. Each affected test passed in
isolation; a serial 20-case run in the development tree subsequently passed.
The existing extra prompt wait did not prevent another package-run failure.
With diagnostics enabled, a package attempt failed earlier: the close command
was dispatched but had no completion event before timeout, and the rendered
File menu remained open. This is evidence of timing-sensitive production-PTY
behavior under a clean isolated build, not proof that the earlier `x` was
dropped or that the application is correct. Logs are
`/tmp/wide-alpha194-attempt2.log`, `/tmp/wide-alpha194-attempt3.log`,
`/tmp/wide-alpha194-attempt4.log`, and
`/tmp/wide-alpha194-diagnostic-gate.log`; diagnostic JSONL is under
`/tmp/wide-alpha194-gate-diagnostics/`.

The critical runner has now been changed to compile its PTY test executable
once and execute the 20 named serial workflows from that same binary, avoiding
repeated Cargo rebuilds between workflows. The revised runner completed all
20/20 workflows with zero failures; output is
`/tmp/wide-critical-gate-once.log`. This is T2 package-critical verification,
not T4. The fresh-worktree packaging gate still needs a successful run against
the pushed runner revision before Alpha 194 can be published. Alpha 193 and
`current-test` remain untouched as the verified fallback.

After pushing runner commit `316e11dc`, the fresh-worktree package run still
failed the same failed-backup close PTY (package log
`/tmp/wide-alpha194-runner-revision.log`). The 20-case single-binary run in
the development tree had passed, so the package gate remains an unresolved
discrepancy. Added diagnostic timing around the project-close preflight; the
exact close-choice PTY passed 1/1 both normally and with diagnostics, and the
preflight measured 0.6–0.7 ms in those passing runs. This does not explain the
intermittent package failure. Do not publish Alpha 194 or describe the backup
workflow as regression-qualified on the new revision; Alpha 193 remains the
fallback while the package-only failure is investigated.

The next packaging attempt at pushed `f3403901` again failed the same close
override PTY (`/tmp/wide-alpha194-f3403901.log`), so no package was published.
The failure screen still showed the backup-choice prompt after `x`. After
that failure, five fresh serial pairs of the failed-exit-backup test followed
by the failed-close-backup test passed (10/10, close cases 7.0–7.2 s) on the
development test binary. This narrows the issue to an intermittent clean
package execution condition, but does not classify it as harness or
application. Stop repeating full package gates until a reproducer or
instrumented event trace explains why the key is not reflected in the screen.

At the next corrective checkpoint, backup-failure modal dispatch was moved
ahead of stale-pane focus guards. These safety choices do not edit a pane, so
an ambiguous editor-key guard must not consume Escape/Retry/Close Anyway.
Regression `backup_failure_override_precedes_stale_focus_key_guard` passes
1/1 and the production failed-close PTY passes 1/1; strict terminal Clippy,
formatting and diff checks pass. This is justified safety hardening, not a
demonstrated cause of the intermittent package failure. Full 20-workflow gate
and clean packaging remain to be rerun on the pushed correction.

## Current checkpoint — Alpha 193 and regression gate

Latest pushed commit is `c46d1dcf` (critical regression gate, package evidence
support, and updated handover/register). The exact application/test source
qualified by the complete serial T4 is
`970435f0342abc20ce8c47900f181affbb50d0fd`. All workspace targets completed
with `--no-fail-fast`: **1,640 passed, 2 failed, 5 ignored**. Terminal unit
tests were 838/0/4 and production PTYs 253/2/1. Both remaining failures are
recursive-Scene PTYs, explicitly outside Beta 1 acceptance in #120; they remain
reported failures, so T4 is complete but not green. Full log:
`/tmp/wide-t4-970435f0.log`.

Alpha UAT 193 is packaged from that exact application source at
`test-builds/alpha-uat-193-970435f`; `test-builds/current-test` points to it.
It contains `REGRESSION-RESULTS.md`, the full raw `REGRESSION-LOG.txt`, and a
consolidated `UAT-CHECKLIST.md`. Package integrity and targeted launch/sample
smokes passed. The critical gate has since been extended to 19 workflows and
passed 19/19 serially on current pushed tree `45fc4b917533836ea329a2e08aaf8e6490bf9ebe`.
This is focused T2 evidence, not a new T4 run. Human acceptance remains
separate and pending.

The private three-book Scrivener import/compile regression on that same tree
passed fixture checksums, left all source trees byte-identical, produced three
EPUBCheck-clean outputs, and reported no unexplained manuscript-body changes
after import and reopen. Import summaries retain known RTF fidelity-review
warnings; historical-publication differences remain provisional. Private
reports and generated projects are confined to ignored
`reports/alpha193-full/` and `generated/alpha193-full/`; no private content is
tracked. See the completion register for commands and limitations.

The private fidelity harness now additionally compiles every stored imported
Scrivener output profile to EPUB instead of relying only on the default WIDE
profile for historical-reference comparisons. On follow-up run
`alpha193-profile-full-2`, all six profile outputs passed EPUBCheck. Their
reference comparisons remain candidate-only because source-format mapping is
unconfirmed; stored profile warnings remain visible. The harness unit suite
passes 27/27. No application source or Alpha 193 package changed.

The historical failure inventory and workstream coverage map are in
`docs/BETA1_COMPLETION_REGISTER.md`. The earlier 19-failure baseline was
followed by a complete T4 on the current source: only the two explicitly
deferred recursive-Scene PTYs fail; every retained-scope test target passes.
The in-scope harness issues corrected include Cargo's inherited `NO_COLOR=1`
in a Spell Check child, stale Save As paths, PTY menu recognition and timing,
and output/selection expectations. Product corrections include safe rendering
of empty inactive Research panes and preventing the first WIDE Save from
modifying an imported Scrivener source package; the Scrivener PTY verifies the
source tree byte-for-byte.

This earlier `82eebe66` run is retained below as historical baseline evidence.
Its in-scope harness and test corrections were committed and the subsequent
full T4 result is recorded later in this handover. Alpha 192 remains the
latest UAT package; human acceptance has not changed.

## Previous T4 checkpoint — revision `99bcaddb`

Full serial T4 was started in an isolated archive of pushed revision
`99bcaddb71c1475de45a966eedd10071d4caa1fb` with
`cargo test --locked --workspace -- --test-threads=1`. The sandboxed attempt
stopped in the Ollama localhost mock because loopback bind returned
`PermissionDenied`; the unchanged run with local-socket permission passed that
test and reached the terminal binary. Workspace suites before it passed; the
terminal unit binary reported 824 passed, 12 failed and 4 ignored in 743.64 s.
Cargo stopped before production PTYs, so this was a failed, incomplete T4.
Complete logs: `/tmp/wide-t4-99bcaddb.log` (sandboxed) and
`/tmp/wide-t4-99bcaddb-unsandboxed.log` (full failure diagnostics); timing and
environment metadata are beside the latter.

The 12 failures were audited against current author-approved behavior. They
were stale assertions/reference outputs: current menu labels and Character
Reference entry, checkbox-decorated outline rows, yellow proofreading mark,
explicit no-save exit that preserves external disk versions, conflict-free
baseline restoration on discard, and an empty singleton Scratch recovery
record. The two generated keybinding references were regenerated. Each of the
12 affected tests passes individually at the corrected worktree; focused log:
`/tmp/wide-t4-focused-99bcaddb-final.txt`. No application source behavior was
changed in this correction. Commit these test/reference changes, then repeat
the complete T4 run at that exact pushed revision; the production PTY phase is
still unverified.

**Latest pushed application/test source:**
`970435f0342abc20ce8c47900f181affbb50d0fd` (full T4 source; current
`origin/master` additionally contains the documentation-only T4 record
`c043c5dc`).
**Latest verified UAT:** Alpha 192 at `test-builds/alpha-uat-192-23b029a`,
frozen from `23b029aeaeaa7308d72b50f327ca3eca450494dc`; `test-builds/current-test`
points to it. Launch with `./test-builds/current-test/run.sh`. Its isolated
release build, generated sample integrity, startup/sample-open/clean-exit,
diagnostic sidebar, pane-prefix create/restore and checksum smokes passed.
The complete T4 on the current source has two explicitly deferred
recursive-Scene PTY failures; no retained-scope test target failed. Human
acceptance is pending.

## 20 December current-source recheck (`fe15d3ff`)

The Alpha 185 P0 backup/save/discard/quit routes were rechecked on current
source with production PTYs: explicit choice after exit backup failure;
failed project-close backup Cancel/override; no-save exit with an external
conflict; no-save project close with an external conflict; conflict plus
modified Scratch discard and recovery cleanup; and normal verified whole-
project backup before exit and before project close. All seven pass. The latest
#124 clipboard/import report is classified in code
and tests: WIDE Ctrl+V is its internal clipboard; terminal host paste arrives
as `Event::Paste` (Shift+Insert works in the reported Linux desktop setup and
host-specific translation still needs author retest). Open Text File filters
to handled UTF-8 text/Markdown/Org; Import Document is integrated for
TXT/text, Markdown, Org, DOCX, RTF, ODT, HTML/HTM and EPUB. HTML is imported as
plain prose with warnings. Legacy binary `.doc` remains unsupported because
there is no parser; it is a capability gap, not a filter defect. Focused
current-source PTYs pass for bracketed manuscript paste and multiline Synopsis
copy/paste; filter and HTML/DOCX staging tests pass. These are targeted checks,
not T4 or human acceptance. Do not claim desktop-host clipboard acceptance.

## 20 December import filter/integration follow-up (`0afce62d`, `c83a9e46`)

The shared Import Document chooser previously duplicated the import service's
extension list. It now asks `story_import::manuscript_source_type_for_extension`
for the same mapping used by `inspect_manuscript`. Open Text File uses the
text parser's own extension mapping while retaining its intentionally smaller
reference-text/Markdown/Org list. This makes the current capability
distinction explicit: DOCX, RTF, ODT, HTML/HTM, TXT/text,
Markdown, Org and EPUB route to import; legacy binary DOC remains unsupported
because no parser exists. No parser or other import functionality was added.

Verification on the exact implementation commit: all 49 `story-import` tests
pass, including a case-insensitive format-mapping test that rejects `.doc`;
the shared-dialog filter test and HTML/DOCX import-dialog staging tests pass
(1/1 each); bracketed terminal paste and multiline Synopsis clipboard PTYs
pass (1/1 each). Strict Clippy for `story-import` and terminal passes, as do
workspace formatting and diff checks. P0 exit PTYs were separately rerun at
parent source `fe15d3ff` and all six passed. No full T4 was run; no human
acceptance is claimed. The UI filter and terminal paste paths still need
author retest, and `.doc` remains a known import limitation.

## 20 December current-source focused verification (`6b6125c8`)

Rechecked the P0 project-discard unit and production terminal routes on the
current source: explicit saved-baseline restoration, exit after failed backup,
failed project-close backup with Cancel/override, normal verified-backup exit,
external-conflict quit and close, and combined conflict plus Scratch discard
all pass. The six-case `write_or_die_` PTY group passes 6/6, including repeated
Kamikaze inactivity penalties and real timeout; the traced draft checkpoints
measured a 7 ms maximum in that run. The focused clipboard/import checks also
pass: bracketed desktop paste, multiline Synopsis internal copy/paste with
reopened text, supported-format filtering, and DOCX/HTML dialog imports. These
are targeted tests only. P0, Write or Die, clipboard-terminal compatibility
and importer human acceptance remain open; full T4 was not run.

## 20 December follow-up — structural multi-selection publication inclusion

The pane-local Ctrl+Space selection of Sections and Chapters previously had
no consumer in the Space/Toggle Inclusion action. The action now resolves the
selected structural branches by stable node identity, gathers descendant
Scenes plus each selected container's own prose documents, and updates all
publication inclusion records in one storage transaction. A stale identity
aborts the entire change; the transaction test verifies rollback when a mixed
batch contains an invalid scene. Scene-only selection retains its existing
status wording and behavior.

Targeted verification passed: the production PTY selects a Section and a
Chapter together, toggles both branches and verifies persisted inclusion plus
byte-exact Scene and owned prose
after reopening; the existing
production scene-only bulk status/inclusion PTY passes; the pane-local
selection unit passes; the storage atomicity/persistence unit passes; and
strict Clippy for story-storage, story-app and terminal passes. Alpha 191
includes this change. T4 and human acceptance remain outstanding.

**Post-package focused retest:** On the exact Alpha 191 source, production PTYs
pass for Grammar after deleting/saving a line above a pending finding
(`production_pty_grammar_reanchors_after_deleting_line_above_finding`, 1/1,
20.13 s) and for repeated Enter Find navigation through 1→2→3→1
(`find_enter_advances_through_matches_in_the_production_pty`, 1/1, 4.56 s).
The Grammar journey verifies exact corrected prose after reopen and unchanged
second-scene prose; the Find journey verifies Escape and unchanged persisted
manuscript. Both still require human acceptance.

## 20 December corrective increment — discard restores baseline only when safe

Focused state testing exposed a regression in the prior P0 change: Quit
Without Saving always skipped storage restore, so a project version already
written to working files by autosave/Save All remained on disk even when
there was no conflict. Explicit project discard now calls the existing
conflict-checked restore path. If an external modification or session conflict
blocks restoration, it does not overwrite that version; it filters discarded
project buffer recovery where the session can be safely updated and proceeds
with the requested exit. Scratch resolution (Save, Discard, Keep, Cancel)
continues to use the same no-trap exit path.

The targeted unit that first reproduced the issue now passes, as do the
explicit-discard recovery unit, the external session-conflict refusal unit,
and saved-baseline-vs-newer-working-version unit. A new production PTY writes
an autosaved working version, chooses Quit Without Saving with an unsafe
backup destination configured, then reopens the project and verifies exact
restoration of the prior saved prose; it passes (1/1, 4.53 s). Other PTYs pass
for external-conflict no-save exit, conflict plus Scratch discard/reopen,
failed backup exit choice, Scratch Save/Discard/Cancel, and failed
project-close backup Cancel/override. This is focused automated evidence. The
Alpha 189 package predates this correction; human acceptance and T4 remain
pending.

**Focused verification after Alpha 190:** On current pushed source, the P0
discard-baseline unit and production PTYs for no-save baseline restore,
failed exit-backup choice, failed close-backup Cancel/override,
external-conflict quit and close, and combined conflict plus Scratch discard
all pass. The production bracketed desktop-paste PTY passes. Importer tests
for Markdown/Org, DOCX/ODT, RTF, and HTML/HTM pass, along with the terminal
shared-dialog filter and rendered-guidance tests. These checks re-exercise
the 20 December 14:41 #124 findings without claiming host-specific clipboard
acceptance, legacy `.doc` support, T4, or human acceptance. No application
source changed during this recheck.

**Latest package:** Alpha 190 is at `test-builds/alpha-uat-190-42e0d13`,
frozen from `42e0d13a8ae3715608729909d380ed3c9bab4c90`; the
`test-builds/current-test` symlink points to it. Its immutable checklist
covers safe no-save baseline restore, external conflict, failed backup,
Scratch decisions, clipboard routes, and file filtering/import capability.
Package build, integrity/checksums, startup/sample-open/clean-exit, pane
smoke and diagnostic PTY smoke passed. Full T4 was not run. Package smoke is
not human acceptance.

**Alpha 89 path recurrence:** No active Alpha 89 bundle exists or is
registered, and `test-builds/current-test` points to Alpha 193. A second
preserved-data folder still had the old package name even though it contained
only unique preferences and diagnostic evidence. It is now relocated to
`test-builds/preserved-uat-data/retired-uat-preferences-and-diagnostics`;
all 15 recorded preference/state file hashes matched both before and after
the move. The old exact directory name no longer exists. Existing historical
notes may still mention the retired package, but no packaging tool refers to
or recreates it.

## 20 December follow-up — clipboard PTY project location and exit assertion

The production terminal regression for bracketed title paste and OSC 52 copy
initially failed after the PTY workflow printed success. The failure was in
the test's reopen step: New Project correctly placed its temporary project in
WIDE's managed `data/writers-ide/staging` directory, but the test looked in
the process HOME root. The PTY now reopens the actual managed staging path and
fails if its exit helper cannot confirm completion. The corrected production
PTY passes (1/1, 14.00 s). This was a test-path/assertion defect, not a
reproduced clipboard or application-save failure.

Current targeted checks also pass for production bracketed desktop paste
(1/1, 4.29 s), multiline Synopsis field copy/paste and persisted text (1/1,
5.27 s), the Open Text/Import Document extension filter unit (1/1), and the
three P0 backup/quit journeys: failed project-close backup Cancel/override
(1/1, 6.63 s), failed exit-backup choice (1/1, 2.38 s), and external conflict
with explicit project/Scratch discard and recovery checks (1/1, 8.37 s).
Formatting, Python syntax, diff checks and strict terminal Clippy pass. This
does not close P0 human acceptance, establish T4, or provide legacy `.doc`
import support. The #124 format audit remains: DOCX, RTF, ODT, HTML/HTM,
TXT/text, Markdown and existing Org/EPUB routes are wired; HTML is plain-prose
with warnings; binary DOC has no parser and is filtered out. Clipboard host
translation remains terminal-dependent; Ctrl+V is contextual WIDE clipboard
inside editor/fields and Shift+Insert/bracketed terminal paste is the host
paste route.

## 20 December follow-up — explicit discard from Scratch resolution

The P0 no-save path had one remaining branch: after choosing project discard
and then **Discard Scratch**, the terminal exited without replacing session
recovery. That could revive the Scratch draft after the author had explicitly
discarded it. The branch now clears the dirty Scratch buffer and checkpoints
the session without discarded project buffers. The focused state test and the
production PTY `modified_scratch_can_be_saved_discarded_or_cancelled_from_the_quit_workflow`
pass; the PTY also verifies that the saved manuscript is unchanged and the
discarded Scratch text is absent from `session.json`. Formatting, diff check,
and strict terminal Clippy pass. This is targeted automated evidence only;
human acceptance and T4 remain open. Next, continue the P0 backup/save/quit
acceptance work; do not treat this branch correction as closing #124.

## 20 December follow-up — #124 clipboard, file picker, and Outliner

The focused synopsis clipboard route is now corrected: when a multiline
Synopsis/custom field is active, Ctrl+C/X/V dispatch to that field's own
selection and history rather than the global manuscript buffer. A new short
production PTY selects, copies, pastes, saves, exits and verifies the exact
persisted two-paragraph result; the field unit and PTY pass. This does not
change manuscript clipboard bindings or claim remote-terminal acceptance.

The 14:41 #124 amendment distinguishes terminal paste from WIDE clipboard
commands. The application accepts bracketed terminal paste (`Event::Paste`);
Ctrl+V inserts WIDE's internal clipboard, while host clipboard paste depends
on the terminal emulator and commonly arrives through Shift+Insert. Command
help and copy/empty-clipboard feedback now explain that distinction without
changing established bindings. Production PTY tests pass for bracketed
multiline desktop paste and cross-pane/reference copy/paste. The latter
recheck took 145.94 seconds; an earlier run failed at the Outline-return
step, but the diagnostic rerun passed. Cause of that intermittent result is
not established.

**P0 session-recovery correction:** review found that a failed storage restore
after explicit Discard could leave the pre-discard session checkpoint
containing the local manuscript draft. Quit Without Saving and Close Without
Saving now replace the session checkpoint without recovered project
manuscript/assembly buffers, while preserving separate Scratch recovery when
the author chooses Keep Scratch. When the author chooses Discard Scratch, the
dirty Scratch buffer is cleared and the session is checkpointed. Focused
conflict/backup-failure and Scratch-resolution production PTYs assert that
discarded drafts are absent from persisted session JSON. Existing failed-
backup cancel/retry/explicit-override PTYs also pass. Human retest of the
full conflict/backup/save/discard/quit workflow remains required.

The combined production journey
`production_pty_conflict_and_scratch_discard_quit_clears_recovery_without_overwriting`
also passes. It creates an external file conflict, preserves the local edit
when Quit is first cancelled, creates dirty Scratch, then exercises both
discard choices. After exit it verifies the external manuscript remains
unchanged and neither draft text is present in `session.json`. This is still
targeted automated verification; the author must retest on Alpha 188 or a
later package.

**Latest packaged source:** `e0ff26ac6f3b277bfcc6685fb8974afb1b7ec226`.
The preceding corrective commits are `04129e8d` (clear discarded Scratch and
project recovery), `9d3446d2` (production PTY for combined external conflict
and Scratch discard), and `ecd13163` (accurate file-dialog format guidance).
Commit `d675efe7` clarifies that no-save means no further manuscript/asset
writes; it does not assert that a previous failed partial Save was rolled
back.

The focused Alpha 189 checklist is `tools/ALPHA_189_UAT_CHECKLIST.md`; it
separates P0 conflict/backup/discard/quit retests from clipboard and import
format checks. Alpha 189 packaging is the next UAT checkpoint; Alpha 188
remains the `current-test` fallback until the new package is verified.

**Latest verified UAT:** Alpha 189 at
`test-builds/alpha-uat-189-e0ff26a`, frozen from
`e0ff26ac6f3b277bfcc6685fb8974afb1b7ec226`; `test-builds/current-test` points
to it. Launch with `./test-builds/current-test/run.sh`. The isolated locked
release build, generated sample integrity, startup/sample-open/clean-exit,
diagnostic sidebar, pane-prefix create/restore, relocation and checksums pass.
Its focused checklist covers P0 conflict/backup/discard/quit and the 20 Dec
clipboard/import report. Full T4 was not run; human acceptance remains
pending. Package evidence is in its immutable manifest and verification file.

The shared browser filters Open Text File and Import Document entries by the
formats their handlers accept. Import Document now routes through the common
`inspect_manuscript` staging API, exposing its DOCX, RTF, ODT, and EPUB
support, plus TXT/text, Markdown, and Org. HTML/HTM uses plain-prose extraction
and reports styling, links, media, and structure as unsupported. Legacy binary
DOC has no parser and is excluded. This resolves the incorrect filter and
missing UI integration for existing import handlers, but not full fidelity or
the legacy DOC requirement. Focused coverage: importer crate 48/48; terminal
case-insensitive filter and HTML/DOCX preview/import pass; app text/Org
staging test passes. T4 was not run and human acceptance remains pending.
The picker now displays its supported format list and distinguishes the
read-only UTF-8/Markdown/Org reference path; a rendered terminal unit asserts
the guidance. Legacy `.doc` remains a genuine missing parser/capability, not a
filter-only issue.

Clipboard routing is also covered: Ctrl+V inserts WIDE's internal clipboard;
terminal host-paste protocol (usually Shift+Insert) remains the supported
desktop paste route and is still explained in UI feedback. Production
bracketed-paste PTY, internal multiline clipboard unit, and the previously
recorded cross-pane clipboard PTY pass. Host-specific translation awaits
author retest. The P0 conflict-safe explicit no-save exit and close tests were
re-run in the same checkpoint (two targeted PTYs pass); this is not human
acceptance or T4.

The current Alpha 185 regression report's Alt+Shift+Insert Section finding
was checked through the production modified-Insert PTY. The key event created
and selected a Section. That test had failed afterward because its assertion
expected the Section beneath a selected Chapter; the approved hierarchy
requires inserting it at the Chapter's parent level. The corrected PTY passes
and checks that parent/order. The production Shift+Arrow cross-parent Chapter
movement PTY also passes. These results do not close the author's human UAT
reports; placement clarity and terminal behavior still need retest. Ctrl+Space
container selection remains not fully connected to bulk operations.

This working tree also completes pane-local structural selection and
hierarchy-aware Outliner indentation from #124: Ctrl+Space visibly selects
Section/Chapter rows and the rendered tree distinguishes scenes beneath a
Chapter from scenes beneath a Section. A focused unit passes. Structural
selection is not yet consumed by all bulk outline commands, so broader
selection semantics remain incomplete. The prior uncommitted partial field
was incorporated into this change; it is now serialized in pane session
state. The P0 conflict-safe explicit Save/Discard/Quit correction remains
the highest-priority completed implementation checkpoint, with human
acceptance pending. Alpha UAT 186 is a retained historical package at
`test-builds/alpha-uat-186-99fa688`; Alpha 188 is the current package (above).
The Alpha 186 package's
isolated locked release build, generated sample integrity, startup/sample
open/clean-exit, diagnostics, pane-prefix, relocation and checksums passed.
This is package smoke, not T4; human acceptance is pending.

## 20 December checkpoint — Alpha 185 P0 exit and Spell Check corrections

GitHub #124's P0 report is reproduced in synthetic projects. Before this
correction, Quit Without Saving called storage-level restore and could refuse
to exit on external-file divergence; project close used the same blocking
restore, and a required backup could then fail. Explicit no-save quit and
close now leave project files untouched, skip another required backup, and
clear discarded manuscript/assembly recovery from the session checkpoint
while retaining separate Scratch recovery. Normal Save, ordinary backup, and
conflict-protection paths remain unchanged. Focused unit and production PTY
tests cover both exit and close with an external manuscript conflict plus a
backup destination rejected as unsafe; they verify external file preservation
and absence of the discarded draft from session recovery. Human acceptance is
pending; full T4 remains for release qualification.

Alpha 185's Spell Check report is also reproduced. Arrow navigation selected a
different review finding but did not update the manuscript marker. Navigation
now follows the selected finding while retaining review focus. Central
temporary-activity dismissal now clears the diagnostic marker from all panes
showing that source buffer. A targeted unit verifies the second range, rendered
yellow span and Escape cleanup; the production PTY exercises second-finding
navigation, yellow output and activity dismissal. Human acceptance remains
pending.

Targeted evidence on this working revision: `quit_without_saving` unit group
(2/2), project-close conflict unit (1/1), production PTY quit with conflict
and rejected backup destination (1/1), production PTY close with the same
conditions (1/1), Spell Check follow/clear unit (1/1), Spell Check activity
Escape PTY (1/1), and Character authoring/save/reopen PTY (1/1). These are
focused T1/T2 results, not T4. The existing external-conflict review workflow
also passes its PTY recheck. The `NO_COLOR` environment is explicitly removed
in the Spell Check color regression because that test asserts actual yellow
terminal output.

Outstanding #124 hierarchy findings remain: Alt+Shift+Insert Section,
cross-parent Shift+Arrow movement, Ctrl+Space selection for containers, and
the visible ownership indentation of scenes under Sections versus Chapters.
They remain open and are not part of this correction. Other UAT 167/185 gates
and the complete open issue reconciliation are still outstanding; no human
acceptance or Beta 1 readiness is claimed.

Alpha 185 is verified from source `fa004ce9d2992d349bebc0555e07ac888c2b78ef`
at `test-builds/alpha-uat-185-fa004ce`;
`test-builds/current-test` points there. Launch with
`./test-builds/current-test/run.sh` in a terminal. Its isolated locked release
build, synthetic sample integrity, startup/sample-open/clean-exit, diagnostic
sidebar, pane-prefix, relocation and checksum checks passed. Full T4 was not
run; human acceptance is pending. Alpha 183–185 are retained.

**Alpha 167-09 custom character metadata (Alpha 185; human retest pending):**
The Character inspector now shows applicable typed custom metadata names and
values inline near its instructions, including unset values. The inline summary
is omitted only when the pane is too narrow for it, preserving the compact
four-pane layout; the existing Custom Metadata field remains the editor. The
profile projection unit and production three-pane Character/Scene Metadata/
manuscript PTY pass, including visibility of `Gender=Unspecified` and the saved
`company=House Orin` value. The production journey completes its persistence
checks. The compact four-pane path also passed. No full T4 or human acceptance
is claimed. Source checklist: package `UAT-CHECKLIST.md`.

**Alpha 167-11/12 shared multiline field correction:** the common `Y`-mode
editor previously cleared the selection on vertical movement and had no
field-local Undo/Redo, affecting character dossier, synopsis and long metadata
editing together. It now extends Shift+Up/Down selections across logical lines,
renders the selected graphemes highlighted, and keeps a bounded 100-step text
history scoped to the active field; Ctrl+Z/Ctrl+Y do not touch manuscript
history. Save and Cancel end that history scope. The production Character
workspace PTY performs multiline dossier selection, copy/cut, Undo/Redo,
replacement, save and reopen; the reopened value is asserted exactly. A unit
asserts highlighted selected text and history isolation, and the adjacent
multiline synopsis persistence test passes. Formatting, strict terminal
Clippy, Python syntax and diff checks pass. Human acceptance and T4 remain
open. Checklist: `test-builds/alpha-uat-184-7ac99a2/UAT-CHECKLIST.md`.

Alpha 183 also addresses Alpha 167-34 by sharing the in-memory last-used
location across all file-browser purposes, including Cancel and missing-folder
fallback. Production Insert Picture PTY and focused state test pass. Directory
preference is not restored across app restarts. Alpha 184 retains this
correction and checklist; both 167-11/12 and 167-34 human retests remain open.

Alpha 180 adds a production test/checklist for Grammar re-anchoring after a
saved line deletion above a finding. The exact stored text, a second scene's
unchanged contents, package launch/sample-open/clean exit, pane regression,
diagnostic flows and bundle hashes were verified. The application-code
behavior was already in Alpha 179; 180 adds production acceptance evidence.

## Pane context and document identity — current source `5c0a596e`

Scene Metadata could select the first Editor pane before considering the
focused Outline selection. The related empty-editor case could also be
mistaken for a manuscript source and hide a valid scene buffer in another
pane. Scene context now resolves from stable `scene:<id>` buffer identity,
prefers the focused author pane or activity origin, honors the focused Outline
scene, and skips Editor panes without a manuscript scene identity. Character
Reference and Scene Metadata use the same context resolver.

Focused production evidence: selected Outline Scene Two opens its own metadata
beside an unchanged Scene One manuscript (1/1, 12.04 s); linked Scene Metadata
pin workflow still passes (1/1, 20.68 s); nested top-to-bottom Grammar origin
and the existing shared-buffer Grammar journey pass (2/2, 27.88 s); Character
Reference follow workflow passes (1/1, 13.66 s). The resolver unit passes 1/1.
Strict terminal Clippy, formatting, Python syntax and diff checks pass. These
are targeted Linux automated results, not human acceptance or T4. The initial
pin regression exposed the empty-editor case; the fix and affected workflow
were rerun successfully.

Alpha 179 includes this correction and a focused author checklist at
`test-builds/alpha-uat-179-a996376/UAT-CHECKLIST.md`. The source checklist is
`tools/ALPHA_179_UAT_CHECKLIST.md`; package evidence is in `VERIFICATION.md`.

The first Alpha 174 package smoke hit the prefix-restore exit-backup timeout.
The exact production prefix test passed on the optimized current-source build
(both create and restore, 1/1), then a clean package retry passed the same
regression and all package checks. The initial failure was not hidden or used
to weaken assertions; keep the human save/exit workflow on the checklist.

## Latest pane-render follow-up — Reference Library

The shared inactive-pane dispatcher rendered Reference Library as generic
placeholder text, despite each registered pane retaining its selected
reference identity. Added a renderer that uses that pane's selected reference,
source text and annotations without borrowing the focused pane's identity. This
corrects one confirmed inactive-view defect; it does not establish correct
rendering for every activity and workspace in every layout.

Verification: the TestBackend independent-reference rendering/session test
passes 1/1; the production Reference Library PTY passes 1/1 (12.53s), opening a
reference, splitting, moving focus to a second pane, confirming the unfocused
pane still shows its own source, returning focus, closing the test Scratch pane,
switching explicitly to Manuscript and cleanly saving/exiting. The terminal
crate passes strict Clippy; formatting, PTY script syntax and `git diff --check`
pass. These are focused Linux checks, not T4 or human acceptance. Alpha 173
packages this correction for human retest.

The same fallback audit found Research, Issues and Story Bible panes also
rendered generic placeholder strings when inactive. They now use a registered
list-pane projection and preserve pane-local selection while showing current
project records. A focused TestBackend regression exercises all three views
while another Editor pane owns keyboard focus (1/1); strict terminal Clippy,
formatting and diff checks pass. This follow-up is newer than Alpha 173 and
still needs production package/human verification. Continue auditing the
remaining non-editor workspaces through this common dispatch path, prioritizing
author-facing panes over decorative views.

## Current implementation — inactive Analytics pane

The same shared renderer audit found that Analytics became a generic
placeholder whenever another pane held focus. Its data builder also read the
selected-passage snapshot through the focused-pane alias, so an unfocused
Analytics pane could lose its own snapshot. The Analytics row builder is now
shared by focused and inactive rendering and accepts the pane whose local
selection snapshot it should include. Inactive rendering uses that registered
pane's selected category/result, expanded categories, scroll and result-focus
state. A TestBackend regression renders a pane-local selected-passage report
while an Editor pane holds focus (1/1); the adjacent selected-passage
readability regression passes (1/1), terminal strict Clippy, formatting and
diff checks pass. This is focused rendering evidence, not a production PTY or
human acceptance. Alpha 175 packages this correction; its focused acceptance
steps are in that package's checklist.

## Current renderer follow-up — other registered workspaces

The same fallback path omitted visible project data for unfocused Dashboard,
Plot Grid, Timeline, Revisions, Assemblies and Planning Boards panes. Their
inactive renderers now use existing project services and pane-local view
identity/selection rather than generic `… view` text. A single TestBackend
workflow renders project-backed rows for all six views while Editor owns focus
(1/1); strict terminal Clippy, formatting and diff checks pass. Alpha 176
packages the change. It is focused render verification, not production PTY,
T4 or human acceptance. Continue checking remaining activity and workspace
projections for pane identity and stale focused-state access.

## Current un-packaged pane correction — Revision diff

Source after Alpha 176 had shown the Revisions list in an inactive pane, but
not its open diff. Revision diff identity, selected hunk, and pane scroll are
already stored in `PaneState`; inactive drawing now uses that pane's snapshot,
scene and hunk, and displays both the snapshot list and its colored diff. A
TestBackend regression confirms the named snapshot plus old/new text remains
visible while Editor has focus (1/1). The existing production named-snapshot
compare/selective-restore PTY passes (1/1, 12.91 s); strict terminal Clippy,
formatting and diff checks pass. Alpha 176 predates this change. Human
acceptance remains pending. Alpha 177 packages this correction.

## Shared active/inactive Revision projection — Alpha 178 candidate

Active and inactive Revision panes now use the same diff projection with the
owning `PaneState` passed explicitly. The snapshot, source Scene, hunk,
dirty-state warning and colors therefore follow pane identity instead of a
separate focused-render path. The inactive TestBackend regression passes 1/1;
the production named-snapshot compare/selective-restore PTY passes 1/1 (12.71
s). The production Spell Check origin workflow now also repeats from nested
top-to-bottom Pane 3 after the side-by-side Pane 2 case; it passes 1/1 (20.42
s). Strict terminal Clippy, formatting, Python syntax and diff checks pass.
Implementation `c8602d36` is pushed. Alpha 178 packaging remains pending; T4
and human acceptance remain open.

## Previous coherent checkpoint — Alpha 172 (`dcae64e4`)

## Latest pane-render follow-up — `71497073`

The Character subview renderer correction in `2324bb69` exposed one remaining
selection-routing inconsistency in the active Relationship Matrix path: its
wrapper still supplied selection through the focused `AppState.selected`
alias, while inactive panes used their registered pane selection. The active
matrix now resolves selection from the pane whose stable source identity is
`workspace:character-matrix`. This follows the same pane-local model for
focused and unfocused rendering. The TestBackend workflow verifies the
relationship cell remains selected across focus transfer, both character
subviews render in the inactive pane, and the 1,000-character sparse viewport
still renders. Focused tests, formatting, warnings-denied terminal Clippy and
diff checks pass. Commit `71497073` is pushed.

The production character authoring PTY was then extended and passed against
this source (`46dd9da3`, 1/1, 44.62s). After editing asymmetric relationships,
it splits the matrix pane, focuses a second scratch pane, and asserts that Pane
1 still visibly renders the matrix, both characters, and relationship content.
It closes the test pane and continues the existing save/reopen, dossier and
relationship checks. Initial attempts exposed test assumptions about the
actual scratch-pane title and persisted test layout; the final journey keeps
the assertions and removes the temporary pane before save/reopen. Production
Linux PTY evidence is now present; human acceptance and full T4 remain open.
Alpha 170 still does not include these corrections.

## Current corrective increment — render every registered Character subview

The renderer audit found that inactive panes special-cased only the Cast list.
Character Relationship Matrix and character-associated-scene views carry
distinct registered `source_key` identities, but both inactive render paths
fell through to generic `workspace_reference_text(Characters)`. The focused
matrix wrapper also supplied its selection through the focused-pane alias
instead of explicitly resolving its matrix pane. Both inactive paths now
render the actual pane subview; the focused matrix now uses its pane-local
selection, and associated-scenes rendering uses pane-local selection and
scroll. TestBackend coverage exercises both inactive render paths, focus
transfer and the 1,000-character sparse viewport. The production character
authoring PTY (`46dd9da3`, 1/1, 44.62s) keeps the matrix and relationship
content visible after focus moves to a second scratch pane, then completes
character save/reopen checks. Source correction is `2324bb69` plus `71497073`;
production regression is `46dd9da3`. Human UAT remains open. Alpha 170 does
not include these changes.

## Current corrective increment — preserve pane view state during Spell Check follow

The pane lifecycle review reproduced a common view-state violation in Spell
Check: following a diagnostic assigned the finding to the manuscript pane's
ordinary editor cursor and selection. That conflated transient review state
with author editing state and could destroy an existing selection. Spell Check
now updates only the source pane's diagnostic highlight and scroll position;
the focused activity remains the keyboard target. The redundant focus hop was
removed. Focused regressions preserve the source pane cursor and selection
through opening, following and dismissing the activity while verifying the
separate highlight and retained author panes. Three spelling state tests pass.
Production PTYs pass for shared-origin Spell Check (13.12s), Grammar Escape
(17.43s), Thesaurus replacement/reopen (43.57s), and Spell Check Escape
(8.61s). Strict warnings-denied terminal Clippy, formatting and diff checks
pass. Human retest, other pane layouts and a complete temporary-activity matrix remain open. The correction is in pushed source `b49a0dc2` and Alpha UAT 170, built from `999b70a60572d654723d3a46cf4f5ea6b0cfe99e`. Its isolated release build, sample database integrity, checksums, startup/sample-open/clean-exit, diagnostics sidebar and packaged pane-prefix smokes passed. Full T4 was not run; human acceptance is pending. Launch with `./test-builds/current-test/run.sh`.

## Current corrective increment — Grammar finding re-anchoring

Committed and pushed revision `2140740f` addresses part of Alpha 167-44.
Each finding now retains up to 32 bytes of same-line context on both sides.
When text shifts, the original range is kept only if text and context both
match; otherwise re-anchoring requires one unique text/context match. Saved
content hash and exact range/text remain required before storage accepts a
correction. Undo/Redo refresh uses the same resolver. Focused unit tests pass:
anchor resolution 1/1, saved edit above finding and correction 1/1, and related
grammar review tests 3/3. Existing production Grammar correction/reopen and
Escape PTYs pass 2/2. Format, Python syntax, diff checks and warnings-denied
terminal Clippy pass. The actual PTY edit/delete-above journey, multi-finding
Undo/Redo and human acceptance remain open; this is not T4. Next, verify the
line-deletion case through a production terminal workflow, then continue the
common temporary-activity lifecycle audit across Grammar, Thesaurus and Spell
Check. No unrelated changes are in this increment.

## Alpha 167 UAT reconciliation and pane-render correction — current work

The follow-up Spell Check correction is verified in production PTY: opening
review from a second author pane highlights the first finding in yellow in that
origin pane, leaves the Spell Check pane as the input target, displays the
shared buffer in its peer editor, and Escape closes only the temporary activity
and restores the origin. The exact two-editor/shared-buffer journey passes
1/1; focused source-owner and yellow-render tests pass 2/2. Existing Grammar
shared-origin and Spell Check correction/reopen PTYs also pass. The PTY
explicitly clears inherited `NO_COLOR` because it asserts emitted yellow SGR;
the initial failed assertion was a harness issue (the child had `NO_COLOR=1`
and the parser only accepted SGR 43, while xterm emitted indexed yellow
`48;5;3`). This changes test setup/assertion only; the application continues
to respect `NO_COLOR`. It does not establish human acceptance or coverage for
every pane orientation, stale findings after arbitrary edits, or the complete
activity lifecycle matrix.

Follow-up shared-buffer Grammar routing is committed and pushed as `3ff23ee4`:
proofreading source selection now prefers the
activity's author-owned origin pane when multiple panes display the same
scene. A production PTY opens Grammar from Pane 2 with Pane 1 showing the
same scene, verifies Escape restores Pane 2, applies a correction, observes
the shared edit in both panes, then reopens the project and checks persisted
text (1/1, 23.85s). Focused unit test passes 1/1; the existing Outline/Grammar
isolation PTY passes 1/1 (25.40s). Formatting, Python syntax, strict terminal
Clippy and diff checks pass. Exact highlight-color rendering, other pane allocations,
stale finding rebasing after edits, and human acceptance remain open.

All three author reports (167-01–45) are reconciled in
[`UAT_ALPHA_167_RECONCILIATION.md`](UAT_ALPHA_167_RECONCILIATION.md), linked
from the Beta 1 completion register. This preserves the distinction among
human failures, narrowly accepted behavior, later automated evidence, and
untested functionality. The major work packages are pane/render/activity
lifecycle and proofreading source identity; shared dossier editing; structural
selection/atomic undo; Write or Die lifecycle; and publication/search/image/file
chooser behavior. All human acceptance gates remain open unless the report
explicitly records a narrowly scoped pass.

Source audit found a concrete 167-03 defect: the generic `Switch View`
transition formatted the Characters view identity using Rust's debug spelling
(`workspace:Characters`), but both inactive-pane render paths only recognized
the lowercase literal `workspace:characters`. As a result, after focus moved
away before a character-specific command ran, the pane took the generic
reference fallback rather than the cast/profile renderer. Current source now
canonicalizes the new key and recognizes the legacy spelling case-insensitively
in both render paths. The production three-pane character/metadata authoring
PTY now checks the inactive cast pane immediately after switching focus, before
any character command can normalize view state. The Character group unit passes
1/1; the full three-pane Character/Scene Metadata production PTY passes 1/1
(43.30s) after canonical key generation. Formatting, PTY harness syntax,
diff-check and warnings-denied terminal Clippy pass. This is one confirmed
cause only; it does not explain 167-07 or other workspace
rendering and activity failures. Human retest and T4 remain open.

## Resume checkpoint — 18 December 2026, Alpha 169

Alpha 169 is the latest immutable UAT package at
`test-builds/alpha-uat-169-400703a`; `test-builds/current-test` points to it.
Launch it with `./test-builds/current-test/run.sh`. Its exact pushed source is
`400703abe52df855dd3fdd0ef50be323daede812` on `origin/master`. Alpha 168 and
167 remain as the two prior managed packages. Alpha 166 was removed only after
verified data preservation; unrelated `archive/` and `preserved-uat-data/`
were not affected.

The focused #38/#70 correction and regression are in `5ba67a8c` and
`6532a78b`; the guide update is `e055e03f`; `55da6940` corrects a
reference-pane menu context defect:

- `5ba67a8c` separates external project-file divergence from WIDE's ordinary
  unsaved project state and exposes a cached `[FILES CHANGED]` footer status.
  This avoids repeated hashing during render and avoids routing an already
  external attachment/template change through the ordinary unsaved prompt.
- `6532a78b` extends the real AppState status regression through explicit
  Discard: preserved external files render `[FILES CHANGED]`, and explicit
  Save clears it back to `[SAVED]`.
- `e055e03f` expands the author guide with exact steps to build the Editor +
  Characters + linked Scene Metadata workspace, including split commands,
  focus sequence, character field navigation, pinning and save/reopen checks.
- `55da6940` makes View commands for manuscript panes depend on registered
  authoring panes, not only the stale app-wide workspace. Pin Reference Pane
  now remains available when Scene Metadata is focused while another pane is
  in Characters. A production PTY verifies pinning through the View menu and
  confirms the inspector retains Scene One while the manuscript pane opens
  Scene Two.
- `400703ab` updates this handover and the Beta completion register for the
  packaged checkpoint; it does not change application behavior.

Focused verification passes: storage external-asset Discard test 1/1;
terminal rendered status workflow 1/1; the existing production Save/Discard/
reopen PTY 1/1; affected-crate warnings-denied Clippy; format; Python harness
syntax; and `git diff --check`. The production PTY also confirms the external
attachment survives Discard and close/reopen. This is automated evidence only;
human retest remains required. The file divergence check is refreshed when
project file state is explicitly checked or discarded, while the cached result
is safe for the per-frame renderer. For `55da6940`, the focused View-menu unit
test passes 1/1; the Scene Metadata pin production PTY passes 1/1 (20.39s);
strict terminal Clippy, formatting, PTY Python compilation and diff checks
pass. This is targeted automated Linux evidence; human acceptance remains
open. T4 remains open. Alpha 168 predates these source corrections.

Alpha 169 was built from the exact pushed revision above. The isolated
`cargo build --offline --locked --workspace --release`, generated sample DB
integrity, checksums, launch/sample-open/clean-exit, diagnostic sidebar, and
packaged pane-prefix create/restore smokes all passed. Full T4 was not run;
this is an exploratory Alpha package and human acceptance remains pending.

The latest human-authored #105 UAT finding remains the Alpha 167 report at
15:39 UTC on 18 December; subsequent comments through this checkpoint are
implementation/test updates, with no later author finding in the fetched
comments. Latest reviewed controlling scope is #120; no new amendment was
present. #121 and #3 remain retained work with author acceptance open.
Alpha 169 is the package for the 18:20 UTC checkpoint. Do not republish that
revision; the next two-hour package check is due after 20:20 UTC at a coherent
pushed checkpoint.

## Resume checkpoint — 18 December 2026, current working tree

**Latest package:** Alpha UAT 168 at
`test-builds/alpha-uat-168-f716d40`, built from exact pushed source
`f716d40554a9ea542229c0d13db6f990ba0cda2d`. `test-builds/current-test`
resolves to Alpha 168. Run `./test-builds/current-test/run.sh` in a terminal.
The isolated locked release build, synthetic sample integrity, immutable
checksums, launch/sample-open/clean-exit smoke, pane-prefix regressions and
diagnostic sidebar PTY passed. Full T4 was not run; human acceptance is
pending. The package is immutable and exploratory; see its manifest,
verification, limitations and checklist.

**Latest pushed source:** `a33c2714` on `origin/master`. Since Alpha 168,
source fixes address UAT 167-01/04/05/06 and the 167-07 regression has been
strengthened:
F4 from linked Scene Metadata now clears its follow lifecycle when the pane
becomes a manuscript editor, and linked metadata refreshes when focus transfers
between manuscript panes. The four-pane production PTY verifies F4, View-menu
reopen, linked synopsis changes across pane focus, save/reopen and distinct
rendered panes (1/1, 43.27s); the focused state test passes 1/1. Human retest
and T4 remain open.

UAT 167-01 focus visibility is corrected and pushed in `947b6472`: the active
file-browser region uses a double-line border and the inactive region a
single-line border, with a TestBackend assertion for focus in each region
(1/1). The production Insert Picture PTY now switches focus between browser
regions and verifies the visible active-border glyph before importing and
compiling an image; it passes 1/1 (6.94s). Strict terminal Clippy, format,
Python syntax and diff checks pass. Human acceptance remains open.

UAT 167-04 documentation is pushed in `1d08c42d`. Repository review found a
short Getting Started page but no practical author workflow guide. Added
`docs/AUTHOR_GUIDE.md` and links from README and Getting Started, covering
project creation, outlining, panes, references, linked metadata, characters,
Find/Replace, spell checking and compilation. This is not yet a comprehensive
command-by-command manual. Human usability/accuracy review remains open.

Alpha 167 remains preserved as the previous immutable fallback at
`test-builds/alpha-uat-167-d3af1f1`. Commit
`2ba6bb103732419ad5ada3af8269449a70fde9f2` is pushed and contains a focused
#38/#70 safety correction: project Discard no
longer restores or removes external attachment/template paths that have no
storage-level working revision. A new storage test reproduced the prior
overwrite and now verifies external attachment/template edits, additions and
deletions survive while unsaved manuscript structure is discarded. The
production Save/Discard/reopen PTY modifies an attachment externally during
the real workflow and verifies its bytes remain. Targeted tests pass: storage
project-save tests 16/16, production PTY 1/1; strict Clippy on story-storage
and terminal, format, PTY Python syntax and diff checks pass. The tmux-wrapped
pane-prefix production PTY passes on the host outside the sandbox (1/1,
16.41s). T4 and human acceptance remain open.

The populated Save As author journey was also rerun on current source against
the #38 UAT-18 concern. `save_as_preserves_populated_project_trees_through_the_production_pty`
passes 1/1 (9.17s). It verifies the original and independent copy both retain
project identity, manuscript prose, attachments, templates, exports, research,
custom files and an empty author-owned directory. The author guide now
accurately states that New Project begins in private temporary storage and
first Save creates the permanent project copy; the previous text incorrectly
implied that New Project itself asks for a permanent location.

The current four-pane PTY for UAT 167-06/07 now asserts the unique Scene Two
synopsis disappears from the metadata rectangle after focus returns to
Scene One; the inverse check ensures no stale Scene One synopsis is mixed into
Scene Two. It passes 1/1 (51.83s). This strengthens evidence against the
reported rendering bleed; the exact Alpha 167 binary remains unavailable for
reproduction and human acceptance is still required.

Pane input was rechecked on current source using the host tmux server outside
the sandbox: `WIDE_PTY_MULTIPLEXER_ONLY=tmux cargo test --offline -p
writers-ide-terminal --test pty_smoke
window_prefix_survives_installed_screen_and_tmux_pty_layers -- --exact
--nocapture` passes 1/1 (16.44s). This verifies the approved Ctrl+Backslash
sequence through Linux tmux, not Windows Terminal over SSH or human acceptance.
Alpha 168 was packaged at 16:10:31 UTC from `f716d405`; under the two-hour
policy the next package check is due at the next coherent pushed checkpoint
after 18:10 UTC. Do not package the same revision again if already verified.

Changed source: `crates/story-storage/src/project_save.rs`,
`apps/terminal/src/main.rs`, `apps/terminal/tests/pty_smoke.rs`, and
`apps/terminal/tests/pty_smoke.py`. Updated the Beta completion register to
mark #88/B30 as explicitly deferred for Beta 1 by #120 while preserving its
existing implementation and tests. `.serena/`, `UAT/`, and generated Python
cache paths are untracked user/local data and must not be staged.

The latest #105 comments (15:39 UTC) add Alpha 167 findings 01–07. Alpha 168
contains a current-source regression for findings 03/07. The
current-source production PTY now reproduces the four-pane Editor, Characters,
Scene Metadata and separate Outliner layout, focuses each target explicitly,
then returns focus to the manuscript and inspects each actual pane rectangle.
The inactive dossier, metadata fields and Outliner remain visible; the
Outliner's empty-state text does not appear inside the metadata rectangle.
It passes 1/1 (30.06s). Initial failure was test setup: the harness attempted
to change Pane 4's view before focusing it, and the captured screen showed
Pane 2 correctly received the command. The test now explicitly focuses Pane
4. Current source did not reproduce 167-03/07, but Alpha 167 binary inclusion
and human acceptance remain unverified. The test/doc update is committed in
`f716d40554a9ea542229c0d13db6f990ba0cda2d`, the packaged source.

Next actions: commit the strengthened linked-inspector rendering regression
and evidence, then take the next actionable retained Beta 1/UAT defect from
#105. Do not run T4 during routine Alpha work.

## Previous resume checkpoint — 18 December 2026, 15:23 UTC

Latest pushed source is `489200a2` (`perf(terminal): avoid repeated full
projection scans`). Alpha 167 remains the latest immutable package from
`d3af1f166fdd42d74a13ce00fd282eec19faa412`; `current-test` still launches
Alpha 167. The new Character Reference correction and this renderer correction
are not in that package. Human acceptance and full T4 remain open.

The renderer no longer scans every projected grapheme for every manuscript
line when detecting block-quote rows. A 64 KiB synthetic manuscript exposed
the former repeated full projection scan. The full production PTY probe now
reconstructs visible terminal state (rather than requiring unchanged text to
be retransmitted in a terminal diff) and waits for rendered output between
navigation events. On the release-profile binary, 60 edit/backspace and 60
navigation samples pass: edit input-to-visible p95 28.6 ms, edit draw p95
10.3 ms, navigation event-to-render p95 34.4 ms, navigation draw p95 17.8 ms,
and navigation handler p95 17.1 ms. The same workload in the debug test
profile measured edit visible p95 220.3 ms and draw p95 125.6 ms. These are
synthetic Linux PTY measurements, not sustained human or Windows Terminal/SSH
acceptance. Quote rendering regression passes; strict terminal Clippy, format,
Python syntax and diff checks pass. Exact command:

```sh
cargo test --release --offline -p writers-ide-terminal --test pty_smoke production_pty_latency_probe_measures_visible_edits_and_navigation -- --exact --nocapture
```

A stale local November `story-core` release metadata artifact initially made
`cargo build --release` report missing current public types. Removing that
single generated cache artifact caused Cargo to rebuild the current crate; the
optimized terminal build and release PTY then passed. No source or project data
was removed. Full T4 was not run. Latest GitHub checks found no new author
comments on #105, #120 or #121 since the recorded 09:38/14:13/14:35 updates.

**Next:** continue the retained Beta 1 author workflow backlog, checking #105
and functional-owner issues at the next coherent checkpoint. At the next
push/package checkpoint around 16:04 UTC, build the latest pushed revision if
it is not already packaged; preserve Alpha 167 and keep T4/human gates open.
Do not stage `.serena/`, `UAT/` or generated Python cache paths.

## Resume checkpoint — 18 December 2026, 14:11 UTC

**Packaged source:** `d3af1f166fdd42d74a13ce00fd282eec19faa412`, Alpha UAT 167
at `test-builds/alpha-uat-167-d3af1f1`; `test-builds/current-test` resolves to
it. Package release build, generated sample database integrity, launch/sample
open/clean-exit, diagnostic sidebar, pane smoke, relocation and SHA-256 checks
passed. Full T4 was not run; human acceptance is pending. The package is
immutable and exploratory. The source handover commit is being updated after
packaging; no application source changed in this documentation update.
Preserve untracked `.serena/`, `UAT/`, and Python cache paths.

The latest implementation completes direct Scene↔Section/Chapter conversion
alongside Section↔Chapter subtree conversion (B33). Focused storage and
terminal conversion tests pass; the actual Outline-menu Scene↔Chapter/Section
round-trip PTY passes with save/reopen, preserved identity, prose and inclusion.
The expanded three-pane Character + Scene Metadata production journey also
passes on this exact source (1/1, 24.29s). No full T4 or human acceptance is
claimed. Exact evidence and acceptance requirements are in the B33 and pane
rows of `BETA1_COMPLETION_REGISTER.md` and GitHub #120.

Four additional historical T4 PTY failures were rerun on `0b41dbf4` and pass:
live word counts (33.09s), Keybinding Manager direct/menu routes (10.51s),
SIGHUP staged-project recovery (5.35s), and external Unicode review (8.21s).
Two additional Analysis PTYs pass on the current workspace: drill-down to the
exact source document (1/1, 7.20s) and heading hierarchy with prose opening
(1/1, 8.16s).
The approved Ctrl+Backslash pane-prefix journey was also rerun outside the
sandbox with `WIDE_PTY_MULTIPLEXER_ONLY=tmux` on source `9894e83a`; it passed
1/1 in 16.73s with real tmux PTY/socket creation. This validates Linux tmux
routing, not Windows Terminal-over-SSH human acceptance.

Commit `68496fbe` corrects the #121 Character Reference workflow. The audit
found it missing from the actual
View menu despite having a registry entry and working command handler. The
command is now exposed in View when a manuscript scene is open. A second
production PTY assertion found reciprocal relationships rendered twice
because the storage lookup includes incoming and outgoing directions; the
reference now filters to each participant's outgoing edge. New production PTY
`character_reference_follows_scene_and_shows_directional_relationships_through_pty`
passes on `68496fbe`: opens the View command, inspects both
asymmetric perspectives exactly once, proves typing remains in the manuscript,
opens a second Scene and verifies the linked cast updates without stale people,
then saves/quits and checks both prose and relationship records after reopen.
The pre-existing empty-cast character workflow also passes on `e237a331`
(1/1, 43.76s), including character creation, dossier edits, plotline, asymmetric
relationships, matrix, save/quit/reopen. Strict terminal Clippy, format, PTY
Python syntax and diff checks pass. This fix is not in Alpha 167; author
acceptance remains pending.
These are focused rechecks, not a T4 rerun. Recursive Scene tests remain
deferred under #120. The current sandbox cannot create nested tmux sockets; its
skip is not tmux evidence. Host-side tmux and Screen checks previously passed
at `c32cb1b1`; Windows Terminal/SSH human acceptance remains open.

**Next:** continue the highest-priority independently actionable retained
Beta 1 correction from #105/#120, keeping acceptance open. At the next
coherent pushed checkpoint, update #120/#105 and package the latest verified
revision if the two-hour cadence is due. Do not treat packaging or focused
passes as completion or as a substitute for final T4 and human acceptance.

## Current checkpoint — 18 December 2026

Alpha UAT 166 is the latest immutable exploratory package at
`test-builds/alpha-uat-166-c451539`, built from pushed commit
`c45153925fd8c7bd7b8fd8554ad1cc02e44545a4`. `test-builds/current-test`
resolves to this package; launch with `./test-builds/current-test/run.sh`.
The locked isolated release build, generated sample integrity, launch/sample
open/clean exit, diagnostic and pane-navigation production PTY smokes,
relocation and SHA-256 checks passed. Full T4 was not run; human acceptance is
pending. Package smoke does not imply full regression or acceptance. The
package's copied `KNOWN-LIMITATIONS.md` contains an older checkpoint header;
its frozen contents were not edited. This handover and the source
`tools/UAT_KNOWN_LIMITATIONS.md` are being refreshed for subsequent packages.
Packaging now prepends each candidate's exact revision, build time, T4
disposition and human-acceptance status to `KNOWN-LIMITATIONS.md`. This
correction is committed after Alpha 166 and will first appear in a later
numbered bundle.

The latest pushed revision is `c32cb1b1`; hierarchy implementation is in
`510dfd2d` (`fix(outline): allow sections beneath chapters`). Review found
that the preceding author-facing destination filter
had over-constrained the approved matrix by preventing a Section from moving
under a Chapter. Move To and Shift+Up/Down now allow that valid parent while
still rejecting Scene parents; Scenes remain leaves for Beta 1. Focused unit
tests pass 2/2 and the production save/reopen PTY verifies moving a populated
Section under a Chapter and back under a Section with identity and prose
intact. Strict terminal Clippy, format, harness syntax and diff checks pass.
Human acceptance and full T4 remain open. Issue #120 records this correction.
The normative HIER-01 clause now states that Part is a Section title and
includes the approved Book/Section/Chapter/Scene parent-child matrix, linked to
#120 so future implementations and tests share one explicit rule.

Current production PTYs `production_pty_structural_insert_preserves_unfocused_outline_selection`
and `production_pty_grammar_activity_preserves_unfocused_outline_selection`
also pass 1/1 each (33.81s and 24.31s), verifying that structural insertion
and temporary Grammar activity do not overwrite the inactive Outliner's
selection. These checks reinforce the retained independent-pane behavior; they
do not close #79 human acceptance or T4.

The pane-prefix test now supports an optional `WIDE_PTY_MULTIPLEXER_ONLY`
selector (`screen` or `tmux`) for isolating wrapper startup; its normal run
still exercises both. A sandboxed run skipped both wrappers due socket
restrictions and is not counted. On the host, the isolated tmux run passed
(16.36s), the isolated Screen run passed (16.62s), and the combined default
run passed (33.33s). One initial combined run failed at Screen startup with a
blank capture before WIDE rendered; isolated and combined reruns passed, so
this is currently classified as intermittent PTY startup readiness, not a
confirmed pane-prefix defect. Windows Terminal over SSH remains a human gate.

Exact Alpha 166 source rechecks: `production_pty_character_authoring_workflow_is_discoverable_and_persistent`
passes 1/1 (39.15s), and
`production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard`
passes 1/1 (138.03s). These exercise empty-cast creation, dossier/plotline and
asymmetric relationships with save/reopen, and the three-pane outline/editor,
shared-buffer, clipboard, undo and workspace-restoration journey. They are
focused Linux PTYs; human SSH/tmux visual acceptance and full T4 remain open.

Follow-up test coverage for #121 extends the production Character journey to
open the author-defined Character Category chooser, select the shared optional
Gender Enum, and verify the visible `Unspecified` group while retaining the
selected dossier. This exact PTY passes 1/1 (44.25s). No application code
changed; this test update is not yet included in Alpha 166. Human acceptance
remains open.

The exact-source editable three-pane Characters + Scene Metadata workflow
also passes 1/1 (24.56s). It edits the character profile and scene inspector
from registered panes, saves, quits/reopens and checks both identities and
persisted values. This is targeted Linux PTY evidence; the author's Windows
Terminal-over-SSH/tmux acceptance remains open.

The exact-source Book-root hierarchy production workflow also passes
`book_root_outline_workflow_inserts_moves_and_collapses_containers_through_the_pty`
1/1 (19.43s), covering insertion and movement at the Book root and collapse /
expand interaction for structural containers. The earlier selectable-Book
root/mixed hierarchy and bulk 25×3 scenarios remain separately covered. Human
acceptance of Book/Section collapse and direct-root author navigation remains
open.

The B31 adjacent-Scene merge author workflow also passes on Alpha 166 source
(`production_pty_merges_selected_adjacent_scenes_and_persists_the_result`,
1/1, 19.48s), including conflict review, Undo/Redo, save/reopen, and persisted
merged prose/metadata. Merge remains restricted to adjacent sibling Scenes;
human acceptance and T4 remain open.

Alpha UAT 165 remains the latest package, built from
`6e5fc82b0a08e016506908f74f9c0a1b410f51f4` at
`test-builds/alpha-uat-165-6e5fc82`; `test-builds/current-test/run.sh` launches
it. Package launch/sample-open/clean-exit, pane regression, diagnostic PTY,
SQLite integrity, relocation and checksum verification passed. The package
manifest correctly states that full T4 was not run and human acceptance is
pending. A bounded hierarchy insertion correction is now in progress after
that package; do not claim it is in Alpha 165.

Four cases that failed in historical T4 at `17aeea1c` were rerun against the
current committed source and pass unchanged: selected-passage analysis
(1/1, 11.60s), long-document cursor/resize (1/1, 16.42s), fiction project
create/reopen/save/compile (1/1, 19.33s), and semantic image/table analysis
(1/1, 6.94s). The current production terminal was not changed for these runs.
The retained Analysis production-PTY journeys pass 12/12 (157.92s) when the
single recursive-Scene-parent report is excluded as deferred B34. This covers
inclusion, headings, passage statistics, readability, semantic objects,
issues, characters/conflicts, metadata, research, scene purpose and plots.
Independent analytical reference-data comparison is still outstanding.
The old recursive-Scene PTY remains outside the retained Beta 1 scope because
#120 defines Scene as a leaf and explicitly defers recursive Scene descendants;
do not expand or require that functionality for Beta 1. The historical full
T4 result is still failed/incomplete and has not been rerun.

Commit `b3792557` corrects author-facing move
destinations to match the retained Beta 1 hierarchy: Chapters and Sections
can move only beneath the Book or a Section, and Scenes cannot be moved beneath
another Scene. Shift+Up/Down candidate selection now rejects structurally
invalid resulting parents. Existing lower-level recursive compatibility APIs
and their regression coverage remain intact. Focused unit tests pass for the
destination matrix and branch relocation. Production PTYs pass for Move To
relocation, cross-parent Chapter reordering and cross-parent Section movement,
including save/reopen and preservation of descendants and prose. The Section
movement PTY checks the rendered selection marker after both directions as
well as destination visibility. A reverse
Section move places it at the preceding valid Book-level position, rather
than under a Chapter or Scene. These changes are not in Alpha 165 and have not
received human acceptance. `cargo fmt --all -- --check`, terminal `cargo check`,
strict terminal Clippy, PTY Python syntax and diff checks pass; full T4 was not
run. The exact focused tests are `author_move_to_destinations_follow_the_beta_leaf_hierarchy`, `outline_move_to_reparents_a_chapter_branch_and_preserves_its_scene_content`, `outline_reordering_never_uses_a_chapter_as_a_parent_for_a_section`, `structural_move_to_reparents_a_chapter_branch_through_the_production_pty`, `outline_section_move_earlier_later_crosses_section_parents_and_persists_through_the_pty`, and `outline_move_earlier_later_crosses_sections_and_persists_through_the_pty`.

At pushed source `4036a7f1`, focused production rechecks for `inline_plotline_creation_preserves_pending_membership_through_the_production_pty` and `inline_character_creation_preserves_pending_roles_and_cancel_semantics` pass 1/1 each (17.15s and 28.19s). The historical T4 plotline failure at `17aeea1c` stopped in the PTY harness while the terminal screen was still empty, before a menu rendered. Current rechecks are positive evidence against a persistent runtime defect, not proof of Windows Terminal acceptance; the inline association author workflow remains open for human retest.

The historical T4 `whole_document_snapshot_restore_requires_confirmation_in_the_production_pty` failure was rechecked against the current production executable at `4036a7f1` and passes 1/1 (7.52s), including the restore confirmation and clean exit. The old log only records the clean-exit assertion, so its original cause remains unverified; no T4 rerun or human acceptance is claimed.

The approved Ctrl+Backslash pane-prefix regression was rerun at `138cd6d8` outside the sandbox: `window_prefix_survives_installed_screen_and_tmux_pty_layers` passes 1/1 (32.78s) with the installed nested Screen and tmux paths active. A sandboxed attempt skipped those nested paths because socket/PTY creation was denied; do not count that attempt as tmux evidence. This still does not verify Windows Terminal over SSH or human acceptance.

The focus-recovery guard test `stale_focused_pane_recovery_discards_the_ambiguous_editing_event` also passes 1/1 at the same source: when rendering discovers an invalid focused pane identity, the first ambiguous editing key is discarded and neither the fallback nor formerly focused document changes. This is a focused unit regression; a user-generated stale focus event and human acceptance remain open.

The current implementation increment corrects mixed-type insertion ordering
for Chapters and Sections. It removes a duplicate legacy chapter-insertion
path that could nest Chapters beneath Chapters or create structural children
beneath a Scene, routes that command through the shared insertion logic, and
prevents stale Scene Cards selection from overriding the focused Outline
selection. Normal Scene creation from a selected legacy nested Scene now
places it beside the containing outline branch rather than creating another
descendant; existing nested Scene data and specialized compatibility APIs are
retained. Focused unit tests pass for legacy Chapter creation from Book root,
Sections, Chapters and Scenes, Section placement from Chapter or Scene,
appending a Chapter after mixed siblings, and preserving Scenes as leaves when
creating from legacy nested data. The production PTY
`book_root_outline_workflow_inserts_moves_and_collapses_containers_through_the_pty`
passes 1/1 (19.40s), checking Book-level placement, mixed ordering, movement,
collapse and persistence. `cargo check`, strict terminal Clippy, formatting,
Python syntax and diff checks pass. These changes postdate Alpha 165; no human
acceptance is established.

Untracked `.serena/`, `UAT/` and Python cache directories are preserved
user/work data; do not stage or remove them. Latest #105 comments (09:38 UTC)
record focused test evidence and no later author UAT finding; #120 remains the
controlling reduced Beta 1 scope. Recheck both at the next coherent checkpoint.

Next: continue with the highest-priority independently actionable retained
Beta 1 requirement in `docs/BETA1_COMPLETION_REGISTER.md`, using focused
verification rather than routine T4. Keep human acceptance open until the
author retests an immutable package.

## Focused #43 Find/Replace acceptance assertion

The existing Replace All PTY now checks the visible post-action state, not
only the result message and internal state: Find/Replace fields are gone,
the updated manuscript is displayed, Undo restores the original prose, and
save/reopen preserves it. Exact test
`find_replace_replace_all_can_be_undone_and_the_original_persists` passes
1/1 (11.52s); PTY Python syntax and diff checks pass. This is test coverage
for already implemented behavior, not a product-code change or human
acceptance. #43 remains open pending author retest.

## Focused terminal compatibility follow-up

On the committed Alpha 165 source, the production
`window_prefix_survives_installed_screen_and_tmux_pty_layers` test passes
1/1 (66.33s) with the installed Screen and tmux wrappers. This confirms the
approved Ctrl+Backslash pane command sequence through these Linux multiplexer
layers. It does not verify the author's Windows Terminal-over-SSH path; human
acceptance remains open.

## Reopen/view-menu PTY failure classification — 18 December 2026

The failing `full_screen_terminal_creates_a_fiction_project_and_saves_a_scene_in_a_pty`
journey was a harness defect, not a runtime focus or project-open defect. Its
second Python process was already launched with the saved project path, which
is the actual reopen. The test then redundantly opened another project
browser, navigated the isolated HOME instead of the intended project directory,
matched stale scene text from the already-open editor, and sent later keys
while the browser modal was active. It now verifies the reopened Editor and
saved prose directly, continues editing, saves, and verifies persistence and
compilation. The View menu PTY also now selects the actual rendered presentation
command and checks the matching pane title; this replaces stale/sequential
expectations. No application source changed.

Verification on the current working tree:

- `cargo test -p writers-ide-terminal --test pty_smoke full_screen_terminal_creates_a_fiction_project_and_saves_a_scene_in_a_pty -- --exact --nocapture` — pass (1/1; 19.27s).
- `cargo test -p writers-ide-terminal --test pty_smoke view_menu_switches_between_unified_outline_presentations_in_a_real_pty -- --exact --nocapture` — pass (1/1; 4.28s).
- `cargo test -p writers-ide-terminal --test pty_smoke switch_view_remains_in_the_named_view_menu_outside_the_editor_in_a_real_pty -- --exact --nocapture` — pass (1/1; 9.48s).
- PTY Python syntax check passes. The historical T4 at `17aeea1c` remains failed/incomplete (213 PTY passed, 25 failed, 1 ignored); this focused harness correction does not close T4 or any human acceptance gate.

The View-menu navigation helpers now detect an active bordered menu popup
rather than confusing a selected Outline row with an open menu, and wait for
the currently visible presentation choice. Continue with another reproducible
retained Beta 1 failure from `/tmp/wide-beta1-t4-17aeea1c.log`; do not rerun T4
yet.

## Pane-local editor viewport restoration — 18 December 2026

Commit `86a5427147d1a24260e051b2de00bb28ae2e3248` fixes editor cursor and
scroll rendering to use the focused registered pane's own state. Terminal
resizes and split-layout changes now refresh that pane's viewport dimensions;
when a wider viewport moves the caret above the old scroll offset, the redraw
keeps surrounding manuscript context visible rather than pinning the caret to
the top edge. This addresses the previously reported 19-versus-17 row
restoration failure through the real terminal path.

Targeted production PTY
`cargo test -p writers-ide-terminal --test pty_smoke editor_cursor_scrolls_a_long_document_and_tracks_terminal_resizes_in_a_real_pty -- --nocapture`
passes 1/1 (16.20s), exercising long-document scrolling, continuous edits,
save/reopen, the emitted terminal caret position and both resize directions.
The test now compares the terminal's actual cursor-position escape sequence
relative to its pane header, rather than using a wrapped prose marker as a
caret proxy. Focused pane-scroll unit tests pass 2/2. Strict terminal Clippy,
workspace formatting, PTY Python syntax and `git diff --check` pass. No T4
rerun or human acceptance is claimed. Windows Terminal/SSH/tmux acceptance and
the other T4 failures remain open.

Next: push this viewport correction, then continue isolating the
remaining production PTY failures from `/tmp/wide-beta1-t4-17aeea1c.log` using
focused journeys. In particular, retest the project reopen → View menu → tree
Outline route before changing its test or runtime behavior. Do not restart T4
until a coherent integration checkpoint.

## Screen/tmux PTY cleanup correction — 18 December 2026

At current source `87ae04a2`, inspection of the retained failed T4 log found
that the multiplexer cleanup probe could leave the uniquely scoped WIDE test
process alive after Screen/tmux detached it. The PTY harness now terminates
only the exact WIDE executable whose argv contains that probe's unique
temporary project path. Its Screen socket-denial detection also accepts the
stable truncated `Operation not per` diagnostic emitted in a narrow PTY.
`python3 -m py_compile apps/terminal/tests/pty_smoke.py`, `cargo fmt --check`,
and the exact production regression
`cargo test -p writers-ide-terminal --test pty_smoke window_prefix_survives_installed_screen_and_tmux_pty_layers -- --nocapture`
pass outside the sandbox (Screen and tmux wrappers plus cleanup probes).
Inside the sandbox, both wrappers are correctly skipped because socket/PTY
creation is denied; that run does not verify multiplexer behavior. The focused
editor viewport restore PTY still fails (expected cursor row 19, observed 17);
no correction has been retained for that issue. Full T4 remains outstanding.

## Latest regression checkpoint — 18 December 2026

The latest complete-workspace attempt used exact pushed revision
`17aeea1c91f90c7fbe4ce94a0f9c44836aaaec66` in isolated worktree
`/tmp/wide-beta1-t4-17aeea1c`, log `/tmp/wide-beta1-t4-17aeea1c.log`.
Terminal unit tests passed 801 with 4 ignored. The production PTY suite then
reported 213 passed, 25 failed and 1 ignored, so Cargo stopped before later
workspace suites: this is a failed, incomplete T4, not release verification.
The failures include stale UI expectations around analysis report trees,
live word-count rendering and project-exit backups; unresolved authoring
checks around editor viewport/cursor restoration, pane identity, formatting
rendering and recovery; and three recursive-Scene cases outside Beta 1
acceptance. Exact failing names and diagnostics remain in the log. No full T4
rerun has been started.

Since that revision, analysis report grouping was corrected for character
timeline events, issue-linked scenes and scene-purpose scenes. Three focused
unit tests pass; the production analysis PTY group passes 13/13 (261.05s).
The `live_manuscript_counts` PTY journey had obsolete assertions: Outliner rows
render `[actual / planned]`, while Scene Cards render `N words`. After updating
the assertions to match both views, the full menu paste → undo/redo → live pane
counts → autosave → explicit save → quit workflow passes 1/1 (36.79s). This was
a test expectation correction, not a production count defect. Strict terminal
Clippy, Rust fmt, Python syntax and diff checks pass. Human acceptance and T4
remain open.

Next: commit this coherent analytics/report-test correction, then continue
isolating reproducible production failures, prioritizing retained Beta 1
authoring, data-integrity and pane workflows. Re-run T4 only at a coherent
integration checkpoint and retain all failure diagnostics.

## Additional focused T4 failure classification — 18 December 2026

Two more failed PTY journeys have now been reproduced and corrected in the
harness without changing runtime behavior. The staged SIGHUP recovery test
incorrectly required kernel-default signal termination even though WIDE's
installed handler performs a recovery checkpoint and exits status 0; the test
now requires clean handler exit and still reopens the project to verify both
previous and autosaved draft text before explicit discard. The read-only
external Unicode review left its external-file conflict unresolved, correctly
making a consistent exit backup unavailable; the test now selects the visible
explicit `Exit Anyway` action and the Rust integration assertions still verify
the external text remains byte-for-byte unchanged and the conflict remains
detectable after reopen. Both production PTYs pass (1/1 each). These findings
are harness/interaction expectation corrections, not confirmed data-loss
defects; preserve the original T4 failures in the log.

Latest pushed implementation/test revision: `190d2a80` (Save All external-conflict PTY and handover/register update; application source remains `c8ce75dd`). `06d798d3` adds best-effort SIGHUP/SIGTERM persistence; `7889fa3a` adds a paced production typing/autosave measurement; `ce586729` corrects unrealistic PTY bursts in the timed Write or Die test; later commits update the handover/register with current-source pane, character, snapshot, bulk-authoring, publication, subtree conversion, proofreading, import and plot analytics evidence. The latest sustained typing trace splits end-to-end 58 ms p95 latency into 5 ms handler p95 and 50 ms draw p95; autosave and session-save maxima are 16 ms and 6 ms, respectively. Alpha 164 packages revision `43d316f1` and includes the signal checkpoint, sustained-typing instrumentation and synchronized Write or Die PTY changes, alongside the refreshed limitations note. The latest package is Alpha 164 from `43d316f1`; test-only activity Escape coverage and subsequent documentation postdate that package. No T4 or human acceptance is claimed. Protected untracked `.serena/`, `UAT/` and Python cache paths remain untouched.

## Current-source keybinding and backup regression checkpoint — 18 December 2026

At exact source `c8ce75dd`, `keybinding_manager_assigns_and_dispatches_captured_alt_k_through_the_pty` passes 1/1 (12.94s), demonstrating command assignment via captured terminal input and later dispatch. `production_pty_restores_verified_backup_without_replacing_open_project` passes 1/1 (11.58s), checking restore and preservation of the open project through the production UI. These focused T2 checks do not constitute T4 or human acceptance. Logs: `/tmp/wide-keymap-current.log`, `/tmp/wide-backup-current.log`.

## Current-source scratch quit decision regression — 18 December 2026

`modified_scratch_can_be_saved_discarded_or_cancelled_from_the_quit_workflow`
passes 1/1 (5.29s) at `8d08e0d2`, exercising visible Cancel/preservation, Save
As, and explicit Discard before application exit. This is a targeted production
PTY check, not T4 or human acceptance. Log: `/tmp/wide-scratch-current.log`.

## Current-source B31/B33 regression checkpoint — 18 December 2026

At exact pushed source `c8ce75dd`, the production PTY merge workflow passes
1/1 (22.10s): adjacent Scene selection, explicit metadata-conflict
confirmation, merge, session-local Undo/Redo, Save/Quit/reopen and persisted
result. The populated B33 subtree conversion round-trip passes 1/1 (26.74s),
including nested Sections, preserved identities/content/metadata/associations,
and save/reopen between conversion directions. These are focused T2 checks,
not T4 and not human acceptance. Logs: `/tmp/wide-b31-merge-current.log` and
`/tmp/wide-b33-current.log`.

## Multi-document Save All author workflow — current source

`split_editor_panes_switch_and_save_independent_scenes_in_the_production_pty`
passes 1/1 (24.22s). Through the actual terminal it edits two different Scene
buffers in separate panes, selects/copies in one pane, pastes into the other,
invokes Ctrl+S, then quits/reopens and checks exact persisted contents for
both document identities. This complements the three-pane Save All/undo journey
recorded above; neither test establishes atomic multi-buffer writes. Focused T2
only; human acceptance remains open. Log: `/tmp/wide-multipane-saveall-164.log`.

## Current-source Save All conflict and hierarchical budget verification — 18 December 2026

The production PTY workflow
`save_all_preserves_an_external_conflict_and_saves_other_dirty_panes_in_the_production_pty`
passes 1/1 (26.29s). It edits two separate Scene buffers in registered panes,
externally changes one manuscript file, invokes Save All, verifies that the
external version remains untouched while the other dirty pane is persisted,
then explicitly adopts the saved version and reopens both documents to verify
their exact contents. The paired ordinary two-pane copy/paste/Save All journey
also passes, as does the hierarchical Book→Section→Chapter→Scene budget PTY
(52,000-word target, manual 8,000-word Chapter and Scene override, deterministic
calculated residuals, save/reopen). Strict terminal Clippy, formatting, Python
syntax and diff checks pass. The first two conflict-test attempts exposed only
PTY assertion issues (an all-markers requirement on truncated prompt text and a
wrapped row split by pane borders); after correcting those assertions, the
actual application workflow passed. This is targeted current-source T2/T0
evidence, not an atomic multi-buffer guarantee, T4 or human acceptance. Logs:
`/tmp/wide-saveall-conflict4.log`, `/tmp/wide-saveall-verification.log`,
`/tmp/wide-budget-t3.log`.

## Cross-activity pane Escape regression — source `6231e69c`

The focused Escape regression group passes all 3 production PTY tests: Unicode
inspection, Spell Check and Grammar (18.76s total). Each activity closes its
temporary pane, returns visible focus to the registered author Editor and exits
without changing source text. The Thesaurus workflow group also passes all 5
modes (43.70s), including the new test that focuses the temporary Thesaurus
pane, presses Escape, confirms it is removed and verifies the source manuscript
remains unchanged after reopen. Strict affected-terminal Clippy, Rust formatting,
Python syntax and diff checks pass. These Linux PTY tests are newer than Alpha
164; human Windows Terminal/SSH/tmux retest remains open. Logs:
`/tmp/wide-activity-escape-group.log`, `/tmp/wide-thesaurus-escape-group.log`,
and `/tmp/wide-activity-clippy.log`.

## Spell Check Escape lifecycle regression — source `c2dd7de1`

Added `escape_dismisses_spellcheck_activity_and_returns_to_its_author_pane_through_production_pty`
to cover the previously untested Escape route from a temporary Spell Check
pane. The real terminal PTY passes 1/1 (8.65s): Spell Check closes, focus and
visibility return to the originating editor, the source text remains unchanged,
and the project exits cleanly. Strict affected-terminal Clippy, Rust formatting,
Python syntax and `git diff --check` pass. This test is newer than Alpha 164;
human Windows Terminal/SSH acceptance remains open. Log:
`/tmp/wide-spellcheck-escape.log`.

## Current-source temporary activity-pane Escape regression — 18 December 2026

At current implementation source `c8ce75dd` (included in Alpha 164),
`escape_dismisses_unicode_activity_and_returns_to_author_pane_through_production_pty`
passes 1/1 (5.56s). The production terminal focuses the application-owned
Unicode inspection pane, sends Escape, verifies Pane 2 is removed and the
original registered editor pane is visible/focused, then saves and exits. This
is focused Linux PTY evidence; Windows Terminal/SSH human acceptance remains
open. Log: `/tmp/wide-activity-escape-164.log`.

## Affected-crate T3 regression checkpoint — 18 December 2026

At current revision `e5583653`, the complete `story-storage` crate suite passes
197/197 with four test threads (168.61s), and `story-app` passes 99/99 with
four test threads (69.07s). This covers structural operations, backup/recovery,
project locks, metadata, compilation and application services. There were no
failing or ignored tests in these two affected crates. This is a T3 checkpoint,
not the complete workspace/production-PTY T4 gate. Logs: `/tmp/wide-storage-t3-164.log`
and `/tmp/wide-app-t3-164.log`.

## Alpha UAT 164 package checkpoint — 18 December 2026

Alpha 164 is published at `test-builds/alpha-uat-164-43d316f` from exact
pushed revision `43d316f139174fbd0536f979b4a292652ac77bcf`; launch with
`./test-builds/current-test/run.sh`. The isolated locked workspace release
build, two fresh sample database integrity checks, startup/sample-open/clean
exit, diagnostic sidebar, pane prefix create/restore, forced-termination
diagnostic flush, relocation smoke, and SHA-256 checks passed. Its manifest
clearly records that full T4 was not run and human acceptance is pending.
`current-test` points to Alpha 164. Managed retention now has Alpha 162, 163,
and 164; Alpha 161's writable data was verified before cleanup. Missing old
registered paths were left untouched and reported. Known limitations and the
focused retest list are in the immutable package.

## Alpha UAT 163 package checkpoint

Alpha 163 is published at `test-builds/alpha-uat-163-6d19c8c` from exact
pushed revision `6d19c8c7a017d447701e62a2a2840c08b5e3c775`; launch with
`./test-builds/current-test/run.sh`. Build source was fetched into the
packager's detached worktree and compiled with the locked workspace release
configuration. Generated sample database integrity, immutable checksum
verification before/after relocation, startup/sample-open/clean-exit smoke,
diagnostic-sidebar PTY and prefix-navigation regression passed. The package
records the exact revision and explicitly states that T4 was not run and
human acceptance is pending. `current-test` points to Alpha 163. Safe
retention kept Alpha 161–163; it verified writable data before removing Alpha
160. Existing unmanaged author data was not deleted.

## Unix disconnect/termination persistence checkpoint — current source

The terminal now catches SIGHUP and SIGTERM through signal-safe flags and
handles them in the event loop. Before leaving, it tries to save dirty
manuscript buffers and session recovery; an active Write or Die draft is
checkpointed as a quit. It still writes session recovery if a manuscript save
conflicts, then reports that failure instead of silently claiming a clean
save. Interrupted terminal polling returns to the event loop so the signal
checkpoint can run. This is best-effort signal handling; it does not guarantee
an exit-time backup or protection from SIGKILL/power loss, which still depend
on autosave and periodic verified backups.

Production PTY `production_pty_flushes_dirty_manuscript_on_sighup_and_sigterm`
passes 1/1 (15.25s): it writes unsaved Scene text, sends SIGHUP and SIGTERM in
separate projects, reopens each and checks the exact persisted text and an
empty signal-checkpoint failure list. Strict affected-terminal Clippy with
`-D warnings`, `cargo fmt --all -- --check`, PTY Python syntax and
`git diff --check` pass. This source change is after Alpha 163 and is not in
that immutable package. No T4 or human acceptance is claimed.

Latest GitHub check: #105 has no newer author UAT report; recent comments are
verification updates from this development session. #120 remains the controlling
reduced Beta 1 scope; the reviewed #121 amendments are reflected in the
completion register.

Continue with independently actionable retained author workflows; do not wait
for human acceptance or treat package smoke as T4 or acceptance.

## Current-source production authoring rechecks — commit `7889fa3a`

The production PTY `production_pty_sustained_typing_autosaves_and_reopens_exact_manuscript_text` writes seven Unicode paragraphs (490 characters) at a paced 20-key/s terminal cadence, spans the autosave deadline, sends SIGTERM and verifies exact reopened text. It passed twice (30.26s, 30.52s). The latest trace split 506 input/render samples into end-to-end p95 58 ms/max 84 ms, handler p95 5 ms, draw p95 50 ms, autosave max 16 ms across 11 saves and session-save max 6 ms across 11 saves. These are synthetic debug-terminal measurements, not a release-build, large-project or long-session benchmark. `production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist` passed 1/1 (26.95s), preserving unsaved selection through manuscript/character/scene-metadata editing and exact reopen. `production_pty_picture_insert_imports_and_compiles_managed_image` passed 1/1 in 6.04s, confirming image insertion, managed PNG bytes and EPUB/DOCX archive contents. None of these tests establishes T4 or human acceptance.

The first sustained-typing harness sent input at 1 ms/key and lost synchronization with the rendered editor; the screen showed it was still processing earlier text. A 12 ms/key retry also outpaced the event loop. A paced 50 ms/key production run completed and reopened exact text. A subsequent mismatch (expected 30 paragraphs after reducing the fixture to seven) was a test-fixture error; the corrected regression passes. No manuscript data loss was observed in these attempts. For reproducibility, run `cargo test --offline -p writers-ide-terminal --test pty_smoke production_pty_sustained_typing_autosaves_and_reopens_exact_manuscript_text -- --exact --nocapture`, `cargo test --offline -p writers-ide-terminal --test pty_smoke production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist -- --exact --nocapture`, and `cargo test --offline -p writers-ide-terminal --test pty_smoke production_pty_picture_insert_imports_and_compiles_managed_image -- --exact --nocapture`. Strict affected-terminal Clippy, formatting, Python syntax and diff checks pass for the sustained test commit. Human acceptance remains open; no T4.

## Write or Die PTY timing correction — commit `ce586729`

Inspection of `/tmp/wide-wod-focused-group.log` showed the isolated failure occurred before the two-second Kamikaze idle timer: the harness injected `alpha beta gamma delta` as one PTY write, while only `alpha beta` had rendered. Pacing that input exposed the same harness mistake at test completion, where Ctrl+P, the command name and Enter were sent in one write. The PTY now enters text at 50 ms/key, waits for the command palette to render, then types the completion command. The exact Kamikaze journey passed twice (29.89s and 29.27s), including the grace pause, repeated one-word penalties, resumed writing, re-armed penalty, a second challenge and persistence checks. It measured 77 challenge-draft checkpoints with a 5 ms maximum in both runs. The earlier six-case serial WOD group passed 6/6. These observations classify the intermittently failing automation as unrealistic unsynchronized input; they do not claim human acceptance or exclude every possible WOD defect. Targeted check: `cargo test --offline -p writers-ide-terminal --test pty_smoke write_or_die_kamikaze_applies_repeated_real_inactivity_penalties_in_the_production_pty -- --exact --nocapture`. The test was rerun twice; Python syntax and `git diff --check` pass. No T4.

## Current-source external reference pane recheck

`production_pty_independent_pane_buffers_external_reference_and_focus_workflow` passed 1/1 in 151.56s. The production terminal journey exercised independent manuscript/external-text buffers, pane focus, and reference selection without changing manuscript source. Research Coverage has separate production drill-down tests. Human retest remains open for external read-only behavior, selection and clipboard, research links, cross-pane state and SSH clipboard. Reproduce with `cargo test --offline -p writers-ide-terminal --test pty_smoke production_pty_independent_pane_buffers_external_reference_and_focus_workflow -- --exact --nocapture`; this is a targeted regression, not T4.

## Current-source character authoring workflow recheck

`production_pty_character_authoring_workflow_is_discoverable_and_persistent` passed 1/1 in 38.15s on current source. Starting with an empty cast, the production terminal workflow uses the contextual Characters menu, creates cast members, edits dossiers repeatedly, searches names/aliases, assigns a primary plotline, creates an asymmetric directional relationship, opens the matrix and returns to profiles. Reopen verifies character roles, dossier values, plotline and both directional relationship records. Human acceptance remains open. Exact command: `cargo test --offline -p writers-ide-terminal --test pty_smoke production_pty_character_authoring_workflow_is_discoverable_and_persistent -- --exact --nocapture`.

## Current-source multi-document pane journey

`production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard` passed 1/1 in 132.33s. In the production terminal it reorders two Scenes across Chapters, edits two distinct manuscript buffers in a three-pane layout, opens a peer view of a shared document, performs cross-pane Undo, saves, exits, reopens the layout, and verifies both exact text and persisted order. This covers the current multi-document authoring/Save path; it does not establish atomicity across file writes, full T4 or human acceptance. Exact command: `cargo test --offline -p writers-ide-terminal --test pty_smoke production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard -- --exact --nocapture`.

## Current-source revision snapshot and selective restore

`named_snapshot_compare_and_selective_restore_work_through_the_production_pty` passed 1/1 in 12.95s. Using the visible production interface, it creates named manuscript checkpoints, compares revisions, selectively restores content, reopens the project, and verifies that the restored manuscript is exact and a pre-restore snapshot remains. Exact command: `cargo test --offline -p writers-ide-terminal --test pty_smoke named_snapshot_compare_and_selective_restore_work_through_the_production_pty -- --exact --nocapture`. This is a targeted Linux synthetic workflow; human recovery acceptance and T4 remain open.

## Current-source bulk outline acceptance journey

`bulk_hierarchical_outline_generation_creates_twenty_five_chapters_and_seventy_five_scenes` passed 1/1 in 18.03s. Starting from a new project whose only prior Section is archived, the actual Outline menu/dialogue creates 25 ordered Chapters and 75 ordered Scenes (three per Chapter); after quit/reopen the test verifies exact titles, hierarchy, counts and order for all records. This addresses the reproducible SQLite root-position regression fixture and author-facing discoverability, but remains automated evidence, not human acceptance. Exact command: `cargo test --offline -p writers-ide-terminal --test pty_smoke bulk_hierarchical_outline_generation_creates_twenty_five_chapters_and_seventy_five_scenes -- --exact --nocapture`.

## Current-source populated subtree conversion

`populated_subtree_conversion_round_trips_through_the_production_pty` passed 1/1 in 26.64s. The production Outline UI converts populated nested Sections with Chapters to the approved Chapter/Scene structure and back, with save/reopen between transformations. The test verifies stable identities, topology, prose, synopses, budgets, typed custom/entity metadata and Scene associations. It is targeted Linux evidence; human acceptance of B33 and full T4 remain open. Exact command: `cargo test --offline -p writers-ide-terminal --test pty_smoke populated_subtree_conversion_round_trips_through_the_production_pty -- --exact --nocapture`.

## Current-source publication metadata and compilation

`publish_menu_creates_and_runs_compile_configuration_in_a_real_pty` passed 1/1 in 43.93s. The production terminal creates and runs a profile, edits standard and custom Book metadata, compiles built-in and `<$cover-artist>` substitutions, configures heading visibility separately from TOC inclusion, saves/reopens and verifies persisted values without changing manuscript source. The expanded heading/TOC workflow separately validates Markdown and EPUB output. Human checks of the author publication files, formatting fidelity, Preview and help remain open. Exact command: `cargo test --offline -p writers-ide-terminal --test pty_smoke publish_menu_creates_and_runs_compile_configuration_in_a_real_pty -- --exact --nocapture`; focused only, not T4.

## Current-source spell-check correction workflow

`spell_check_from_review_can_correct_and_reopen_the_open_document` passed 1/1 in 10.06s. It uses the production Review → Spell Check workflow, applies a correction to the active manuscript error, then quits/reopens and verifies persisted text. This complements detailed current-source coverage for suggestion selection, broader document scope, interactive Grammar follow-up and selected-text Thesaurus. Human verification of the approved Word-style workflow and Windows Terminal/SSH behavior remains open. Exact command: `cargo test --offline -p writers-ide-terminal --test pty_smoke spell_check_from_review_can_correct_and_reopen_the_open_document -- --exact --nocapture`.

## Current-source import, authoring and publication workflow

`scrivener_import_to_edit_reopen_and_compile_works_through_the_production_pty` passed 1/1 in 34.97s. It imports a synthetic Scrivener project through the production author UI, edits the resulting manuscript, saves/quits/reopens, and compiles a DOCX whose contents are inspected. No private fixtures were accessed; this does not establish fidelity on the author's real Windows Scrivener project or human acceptance. Exact command: `cargo test --offline -p writers-ide-terminal --test pty_smoke scrivener_import_to_edit_reopen_and_compile_works_through_the_production_pty -- --exact --nocapture`.

## Current-source narrative analytics workflow

`production_pty_analysis_shows_plot_coverage_from_the_author_menu` passed 1/1 in 112.64s. From Analysis, it checks included-scene denominators, overlapping main/subplot assignments and word totals, zero-coverage plotlines, POV/character/location coverage, budgets and custom metadata; it navigates results by keyboard and Enter opens the exact contributing manuscript Scene. The synthetic fixture includes excluded and unassigned Scenes. This is one retained basic analytics journey, not complete #102 coverage or independent reference-data validation; human acceptance and T4 remain open.

## Book metadata, compiler variables and publication UI regression

On the current development source, the production PTY
`publish_menu_creates_and_runs_compile_configuration_in_a_real_pty` passes
1/1 in 45.56s. It edits Book title, author, genre, publication year, subtitle,
and an author-created Book custom field through Tools → Book Metadata; creates
a Markdown publication profile; configures heading visibility independently
from TOC inclusion; compiles built-in and `<$cover-artist>` substitutions;
then reopens the project and verifies the source and values persist. This
complements the Quick Compile DOCX PTY. It is Linux synthetic-project evidence,
not human acceptance or T4.

The first run failed because this older PTY still expected retired
“Outline Item Custom Metadata” and field-editor labels, used a pre-Quick-
Compile inspector index, selected the subtitle instead of Add Custom Field
after publication-year had added another row, and accepted stale output from
earlier screens. The test now follows current displayed controls, waits from
the action's output offset, and waits for explicit save confirmations. No
product behavior was changed. The initial failure outputs were observed during this turn but were overwritten
by the final passing rerun; `/tmp/wide-b52-pty.log` contains the passing run.
This test-only update is after Alpha 162 and is not in that package.

## Research report drill-down and backup verification race — current increment

The Research Coverage result classifier had assigned Scene evidence following
the “Uncited scenes” and “Source coverage” summaries to the default “Evidence
coverage” report. It now keeps those rows with their visible report. A focused
unit regression verifies the uncited Scene, cited Scene and unused source are
grouped correctly. The production Analysis PTY follows the visible category →
report → Tab to results → cited Scene → manuscript workflow and verifies the
reported 2/3 citation coverage, 1/3 uncited scenes and source coverage.

The same focused pane run exposed a real backup race at application exit: a
deferred autosave/session checkpoint could write `.writers-ide/session.json`
while the required exit backup worker was copying and verifying project files.
Scheduled autosave and session writes now wait until the backup worker finishes.
The exact mixed-workspace production PTY passes after this correction; the
three related Research production PTYs also pass together (3/3, 33.88s).
Focused Research unit test passes 1/1; strict terminal Clippy, formatting,
Python syntax and diff checks pass. An earlier grouped run failed at the exit
backup with the session-file conflict above; retain that failure as evidence
for the correction. Implementation and focused PTY regression are pushed as
`aefdbd06d4713adf910661099cb6a15fc57e6024`. No T4 or human acceptance is
claimed. Against this source, the editable three-pane Characters/Scene
Metadata authoring journey passes (1/1, 27.90s), and the independent external
reference journey passes (1/1, 156.25s), including opening/replacing an
external file in the existing pane, cross-pane copy/paste, explicit save,
focus/view changes, and persisted target-document checks. Alpha 161 remains
the latest package; this increment is not yet in a UAT bundle.

## Scene planning metadata and associations — current code

The comprehensive production scene-planning workflow passes (1/1, 308.82s),
including multiline synopsis, Goal and Outcome edits, custom field creation and
management, plotline and character associations, status, saved metadata and
reopen assertions. Its five-minute duration is measured PTY interaction with
multiple dialogues and fixed terminal waits; coverage was not reduced. The
separate selected-Scenes custom-metadata clear/save/reopen workflow passes
(1/1, 17.90s). This strengthens Scene-level evidence but does not establish
Book/Section/Chapter parity, all applicability rules or human acceptance.

## Structural custom metadata author workflow — current code

The production Section/Chapter custom-metadata journey now passes (1/1,
13.99s), covering field creation, value editing, rename, recoverable delete and
restore through the rendered inspector. The structural-metadata Outliner filter
journey passes (1/1, 30.05s). Initial PTY failures came from obsolete expected
panel titles (“Outline Item Custom Metadata” / “Select Outline Custom Field”);
the actual current UI consistently renders “Custom Metadata” / “Select Custom
Field”. Assertions now match the visible labels and retain the interaction and
persistence checks. This remains partial coverage: Book/Scene fields,
applicability combinations, bulk editing and complete cross-view acceptance
remain open.

## Structural subtree conversion — current code

The production PTY `populated_subtree_conversion_round_trips_through_the_production_pty`
passes 1/1 (27.02s). It converts a populated Section to Chapter and back
through the rendered Outline command, saving/reopening between operations and
checking retained hierarchy, prose, metadata, budget and associations. This is
a Linux synthetic-project retest; author acceptance remains open, Scenes stay
leaf nodes for Beta 1, and no full T4 is claimed.

## Fiction/nonfiction workflow integration checks — current code

`cargo test --offline -p writers-ide-terminal --test author_workflows --
--nocapture` passes 4/4 (3.09s). These application/service integration journeys
cover 60-scene fiction ordering/inclusion/edit/reopen/compile, nonfiction
chapter-body drafting without Scenes, Scrivener import/edit/reopen/compile,
and safe recovery extraction. They supplement but do not replace the
production terminal PTYs or author acceptance; EPUB/DOCX assertions remain
conditional on the installed Pandoc toolchain in those service tests.

## Proofreading author workflows — current code

The current-source Spell Check PTY group passes 4/4 (13.22s), including the
visible action controls, non-first suggestion, Ignore All without altering
prose, and broader document scope while review focus remains active. The
production Grammar correction/reopen journey passes 1/1 (19.45s), and selected
text Thesaurus replacement/reopen passes 1/1 (35.39s). These do not establish
human acceptance of the Word-style workflow, terminal input compatibility,
multilingual coverage or full T4.

## Publication and Quick Compile author journeys — current code

The publication heading/TOC production PTY passes (1/1, 21.40s), verifying
profile heading visibility and independent TOC membership through compilation.
The Quick Compile PTY initially failed because its expectation still looked for
“Quick Compile created”; the application correctly reported “Quick Compile
succeeded” and the output path after verifying the file exists. The test now
asserts the actual success message and exact destination, and preserves its
unrecognized-file no-overwrite branch; it passes 1/1 (19.20s). The ordinary
Publish → Compile / Export DOCX PTY now explicitly configures DOCX in the
synthetic Book rather than assuming an obsolete default. It verifies the DOCX
browser route, visible success, and actual manuscript content in the output;
1/1 passes (4.86s). Human publication acceptance and full T4 remain open.

## Publication heading/TOC visibility across hierarchy — current source

Extended the production `production_pty_publication_heading_and_toc_controls_compile_as_configured` author journey. It changes the visible profile defaults to hide Section, Chapter and Scene headings, then sets per-item Show overrides at each hierarchy level and independently omits one Section's TOC entry. After saving, it verifies effective settings, Markdown heading lines, actual EPUB XHTML headings, TOC links and retained manuscript prose. It passes 1/1 (46.30s); no application defect was found in this workflow.

The first expanded run failed because the PTY sent two Escape bytes in one write and proceeded while the profile chooser was still on screen. The captured screen showed the chooser overlay and the outline selection remained on Part Two. The harness now waits for each rendered chooser/close transition before navigating to the Chapter and Scene; the complete route passes. Failure log: `/tmp/wide-publication-heading-matrix.log`; screen evidence: `/tmp/wide-publication-heading-debug.log`; successful run: `/tmp/wide-publication-heading-recheck.log`. This corrects test synchronization only and does not constitute human acceptance of UAT 104-010 or the publication controls. No T4 was run.

## Write or Die author workflow recheck — current code

The first latest serialized `write_or_die` group passed 5/6 (147.05s); its
Kamikaze journey failed once because the screen showed only `alpha beta` when
the two-second inactivity threshold fired. This is a genuine observed input
loss under that run, but the cause is not established. The exact journey passed
three isolated runs and then the complete six-case serial group passed 6/6
(147.38s), including the preceding recovery and early-exit journeys. Opt-in
timing recorded 77 synchronous challenge-draft checkpoints with maxima of 5
and 8 ms in the two traced passes, which does not explain the two-second gap.
Preserve
`/tmp/wide-wod-focused-group.log`, `/tmp/wide-wod-kamikaze-isolated.log`,
`/tmp/wide-wod-kamikaze-repeat.log`, `/tmp/wide-wod-kamikaze-trace.log`, and
`/tmp/wide-wod-group-recheck.log`. The failure is currently non-reproducible;
keep it classified as an unresolved intermittent PTY/application
responsiveness concern, not a confirmed harness-only issue or a closed defect.
Human acceptance remains open and no T4 is claimed.

Other current-source checks still pass individually: target success,
one-minute timeout, early Save/Discard, Hall of Shame, and recovered-draft
append conflict. The new trace measures challenge checkpoint latency only
when `WIDE_RENDER_TRACE` is set; it does not change the normal persistence
schedule.

## Basic illustration insertion — retained Beta 1 workflow check

The existing Insert Picture path passes its focused production PTY workflow:
choose a PNG from the author-facing file browser, enter alternative text,
insert the semantic image reference at the manuscript caret, verify the
managed attachment and undo/persistence behavior, then compile EPUB and DOCX
and verify both output files contain the image. `production_pty_picture_insert_imports_and_compiles_managed_image`
passes 1/1 (6.11s). This is automated synthetic-project evidence only; the
author-facing workflow and visual output remain open for human acceptance.

## Formatting author workflows — retained UAT retest

The two focused production PTYs for the Alpha 132 formatting findings pass:
`existing_inline_formatting_can_be_removed_from_rendered_selection_in_a_real_pty`
verifies removing an existing style from a rendered selection (1/1, 17.60s),
and `active_insertion_formatting_combines_toggles_off_and_persists_in_a_real_pty`
verifies combined insertion styles, toggling off, save and reopen (1/1,
11.59s). This is Linux PTY evidence; author acceptance of Ctrl+I/terminal
behavior and publication rendering remains open.

## Periodic whole-project backup trigger — current increment

Added a production PTY regression for the actual configured periodic backup
deadline. It opens an isolated synthetic project with a five-minute interval,
keeps WIDE running and idle until the scheduler starts and completes its
verified archive, exits, restores the archive into a separate directory, and
checks the exact manuscript text. This covers the timer-to-worker-to-restored
project path rather than only the backup preferences or manual/exit backup
paths.

Verification: `cargo test --offline -p writers-ide-terminal --test pty_smoke production_pty_creates_periodic_backup_during_an_open_authoring_session -- --exact --nocapture` passed (1/1, 302.23 seconds). `cargo fmt --all -- --check`, PTY Python syntax and `git diff --check` pass. This focused T2 run adds no claim about SSH power-loss behavior, backup rotation policy, T4 or human acceptance. The five-minute production wait is an intentional cost of checking the configured default-minimum interval without test-only clock behavior.

## Scrivener author workflow reverified — current source

Re-ran `cargo test --offline -p writers-ide-terminal --test pty_smoke scrivener_import_to_edit_reopen_and_compile_works_through_the_production_pty -- --exact --nocapture` against the packaged source; it passed (1/1, 35.04 seconds). This reproduces the old file-picker focus failure more directly: from File → Import as New Project, the PTY navigates into the synthetic `.scriv` folder, selects its `.scrivx` manifest, moves focus to the filename field, and invokes F5. It verifies the imported Outline opens, edits Chapter and Scene prose, explicitly saves/promotes the temporary project, reopens and checks persisted content, then compiles DOCX. The source fingerprint remains unchanged. Alpha 89 earlier recorded a human pass for basic import/open and responsiveness. This does not close #53/#35 fidelity acceptance for Windows Scrivener projects or real author manuscripts; no private fixtures were read or modified, and no T4 was run.

## Grammar review follows source without taking manuscript focus — current increment

Selecting or accepting a Grammar finding now follows its source in the
originating author pane while leaving keyboard focus in the Grammar review.
The source range uses a transient, buffer-revision-bound diagnostic highlight;
it does not replace the author's cursor or selection. If the source text has
changed since analysis, the stale byte range is not applied and the review
requests a fresh check. The selected finding also supplies the review's
manuscript context. Undo/Redo and command availability resolve to the selected
finding's Scene buffer while Grammar remains focused, rather than a scratch or
review-pane buffer.

Focused unit coverage verifies suggestion persistence, source-buffer
Undo/Redo, source cursor/selection preservation and rendered diagnostic
highlight. The production Grammar PTY applies a correction, advances to the
next finding while review remains focused, saves/reopens, and confirms the
separate Outline remains intact. Targeted verification only; human UAT and
full T4 remain open. The implementation is `cf1263f7`, with handover/register
checkpoint `b462eb55`. Alpha 160 at `test-builds/alpha-uat-160-b462eb5`
includes the change and passed isolated release build, synthetic project
integrity, startup/sample-open/clean-exit, pane-prefix and diagnostic sidebar
smokes, plus SHA-256 verification. Launch with `./test-builds/current-test/run.sh`.
Full T4 and human acceptance remain open. See #33 and #105.

## Grammar Undo/Redo keeps review status synchronized — current increment

Undo/Redo remains available while Grammar stays focused and operates on the
selected finding's Scene buffer. This increment also changes the finding mark
back to Pending when Undo restores the checked source text, and back to
Accepted when Redo restores the recorded replacement. It refreshes the
revision-bound source highlight when the current text matches either state;
unrelated edits that no longer match the finding are not assigned a stale
highlight.

Two focused unit workflows pass, checking source buffer Undo/Redo, reviewer
status transitions, unchanged manuscript cursor/selection, and highlight
rendering. The production Grammar PTY passes (1/1) with Ctrl+Z and Ctrl+Y while
the review remains focused, then advances findings and saves/reopens the final
correction. Strict terminal Clippy, formatting, PTY Python syntax and diff
checks pass. Alpha 160 predates this follow-up; implementation is pushed as
`6d4f245e`. Human UAT and T4 remain open.

## Grammar diagnostic severity in the review pane — 17 December 2026

The review pane now retains and displays each local grammar engine finding's
severity alongside its language and category, and shows the affected source
text instead of exposing internal byte offsets. The Harper finding severity is
carried through both on-demand and background result construction instead of
being dropped before rendering. A terminal UI assertion and the production
Grammar review PTY verify that `en-GB`, configured severity and the affected
text appear with the suggestion; the same workflow applies and persists the correction while
leaving the separate Outline unchanged. The configured-warning unit test and production Grammar PTY pass; formatting,
strict terminal Clippy, Python syntax and diff checks pass. The PTY regression
was updated to match suggestion label and value separately because the narrow
split pane wraps them onto separate rows; the full visible text is still checked. No T4 or
human acceptance is claimed. Rule identifiers are not supplied by the current
engine API, and grammar/language breadth remains incomplete.

## Spell Check keyboard action controls — 17 December 2026

Spell Check now presents its named actions as a keyboard-selectable control
group. Tab/Shift+Tab moves the visible selection; Enter activates that selected
action. The initial selection remains Follow text, preserving the established
Enter-to-follow behavior. Existing direct action keys remain available. The
pane owns this input regardless of the originating workspace, and conventional
Ctrl+I/Tab encoding is treated as Tab only while the Spell Check pane is
focused. The compact control layout preserves room for the active word,
suggestions and error-navigation instructions in a split pane. The production
PTy additionally drives the conventional Shift+Tab escape sequence backwards
to Custom replacement, then returns to Ignore Once with Tab before activation.

Verification: `cargo test --offline -p writers-ide-terminal spell_check -- --nocapture` passes four production PTY journeys (current-document review, Ignore All with no suggestions, non-first suggestion selection, and broader scope/document navigation); the focused Ignore Once state test passes 1/1 and
asserts that the source remains unchanged before Enter activates the selected
control. Warnings-denied terminal Clippy, formatting, PTY Python syntax and
`git diff --check` pass. This is targeted evidence, not T4 or human acceptance.

Human retest remains open: use Tab/Shift+Tab to select actions, verify Enter
activates only the visible action, test suggestions and Ignore Once, and confirm
the Spell Check pane retains focus while source text follows. Retest in
Windows Terminal over SSH/tmux. The broader grammar-engine and language support
requirements under #33 remain incomplete.

## Narrative Analytics production navigation — current increment

The broad #102 production PTY was corrected to navigate the hierarchical
Analysis browser through its actual category and report controls, rather than
assuming flat result rows. Its first rerun exposed a real display-grouping bug:
scene evidence under Location coverage was being assigned to the Transitions
subsection. Location scene rows now remain with their coverage report, while
transition evidence remains under Transitions. A regression unit test covers
both groups. The first PTY rerun also exposed a stale key direction in the
new drill-down assertion (it sent Up from the first result); the corrected
workflow now selects the First-scene heatmap row and drills into its manuscript
source in the production terminal.

Verification: the corrected broad PTY passed (1/1, 105.71 seconds), the focused
location subsection unit test passed (1/1), `cargo fmt --all -- --check`,
`git diff --check`, and Python syntax passed. This is targeted verification,
not T4; human analytics acceptance and denominator/reference-dataset review
remain open.

## Grammar activity Escape lifecycle — current increment

Extended the existing production Grammar/Outline workflow to press Escape while
the temporary Grammar pane is focused. The PTY verifies that the activity pane
is removed, focus returns to the originating manuscript editor, the separate
Outline pane retains its selected item, Grammar can be reopened, and an
explicit grammar correction still updates and persists only the intended
source. The focused production PTY passes (1/1, 25.40 seconds); Python syntax
and diff checks pass. This adds regression evidence without changing
application behavior. Human acceptance and full T4 remain open.

## Spell Check scope instructions — current increment

Replaced the cryptic `B scope`/`B change` labels with an explicit `Change
Scope` action and expanded “N/P docs” to “next/previous document” in the
review notice. Focused unit coverage checks the visible scope command; the
current-document production PTY checks the rendered action and verifies
selection/follow, replacement, undo/redo, save, clean exit and reopened text.
The PTY passes (1/1, 9.25 seconds); the broader-scope production journey also
passes (1/1, 10.94 seconds), checking branch/manuscript scope, next/previous
document navigation, focused review during source edits, and reopened content.
The focused spelling state unit passes (1/1), as do strict terminal Clippy,
formatting, Python syntax and diff checks. The current-document fixture
disables only project exit backup because that independent safety path has its
own production PTYs. Human #33 acceptance and T4 remain open.

## B33 conversion metadata preservation — current increment

A production PTY round-trip for a populated Section exposed a real metadata
loss defect. Chapter-owned typed values lived in `custom_field_owner_value`,
while Scene inspectors read `custom_field_value` and normalized entity-reference
rows. The conversion changed the owner type but did not bridge these stores, so
metadata became invisible when a Chapter became a Scene. The reverse path had
the same representation gap.

The storage conversion now copies all supported scalar and entity-reference
values between those representations in the same transaction as the hierarchy
conversion. It extends field applicability to the new owner type while
preserving the stable field and manuscript item identities. Scene-to-Chapter
retains the archived Scene metadata projection for recovery; converting back
replaces that projection from the active Chapter values.

The new production Linux PTY seeds a nested Section, Chapters with direct
prose, synopses, budgets and custom metadata; converts Section → Chapter through
the rendered Outline menu; checks the child Scene's prose, synopsis, text and
entity-reference metadata; adds a Scene-only field and character/plotline
associations; then converts Chapter → Section through the menu and verifies
identities, ordering, prose, budgets, synopses, both metadata types and
associations after reopening. The round-trip PTY passed (1/1, 26.03 seconds).
Affected `story-storage` conversion tests passed (5/5); the existing empty-item
conversion PTY also passed. Warnings-denied Clippy for `story-storage` and
`writers-ide-terminal`, formatting, Python syntax and `git diff --check` pass.
Alpha 158 was packaged from exact pushed commit `b875c3a0` after locked release
build, generated sample database integrity checks, launch/sample-open/clean-exit,
diagnostic and pane-prefix PTYs, relocation, and checksums. This is automated
evidence only; B33 human UAT and T4 remain open.

## Find and Replace one-shot replacement regression — current increment

Added a production PTY journey for the author-facing Edit → Find and Replace
flow. It enters a search and replacement, invokes the visible Alt+R
**Replace This** action, confirms one-shot replacement closes the panel, then
types at the restored manuscript caret and saves. Reopening the project
confirms the exact text `The fox! waits.`. The one-shot PTY passed (1/1,
12.34 seconds); the adjacent focused group also passed four unit tests and
three production PTYs for pre-search field editing/caret, case controls,
individual-match navigation/skip/apply, and one-shot replacement. No
application code changed. `cargo fmt --all -- --check`, Python syntax, and
`git diff --check` pass. The test and register update are pushed as
`3ec25afb`. This closes a production regression-test gap, not the human
acceptance gate for #43.

The same production suite includes regex capture substitution: from the Edit
menu it toggles Regex mode, previews `(cat)` → `[$1]`, applies the reviewed
replacement, saves, exits and reopens to verify `The [cat] waits.`. The first
run found a stale assertion expecting the old “Replacement Preview” title; the
rendered UI is “Review changes” and shows `Match 1/1`, Original and Proposed
content. The corrected test passes. The expanded Find/Replace filter passes four unit
tests and eleven production PTYs (37.82 seconds for PTY cases). Production
journeys now cover no-match field editing without manuscript mutation,
persisting terms and match options across panel close/reopen, undo after
applying Replace All,
case-insensitive whole-word replacement (`Cat cat cater.` → `DOG DOG cater.`),
author-facing wildcard replacement (`c?t` → `fox`), and reviewed zero-width
Regex replacement (`\b` inserts six boundaries into `The cat waits.`), with
save/reopen verification. The one-shot and invalid-regex fixtures disable exit
backups to isolate editor behavior from the independently tested exit-backup
workflow. Formatting, warnings-denied terminal Clippy, Python syntax and diff
checks pass. These checks do not
establish human acceptance of all wildcard/regex edge cases or
Windows Terminal/SSH/tmux behavior.

The active-match review PTY also passes at the harness's larger 30×180 terminal
size (`WIDE_PTY_DEBUG=1`); the focused group uses the normal 24×80 size.
The no-match PTY also verifies Replace This reports “No match in the current
scene,” keeps the fields open, and leaves the manuscript unchanged.

One expanded group run exposed harness timing coupling under load: burst input
was sent before rendered field updates, causing missing characters in three
PTY cases, and a field-only case sometimes exceeded its 5-second exit wait
while running the unrelated default whole-project exit backup. Those cases
passed individually. The harness now waits for rendered input and option state
before sending dependent keys; all editor-only Find/Replace PTY fixtures disable
exit backup, which is independently covered by dedicated backup PTYs. The
complete focused group then passed 4 unit tests and 11 PTYs. No assertions or
coverage were removed, and no application source was changed.

## Last verified backup status — current increment

File → **Backup Status…** now shows the most recent successful automatic
archive recorded for the open project, its UTC creation time, path and current
file presence/size. It explicitly says the archive was verified when created
and that this status view does not re-verify its contents. The status loader
rejects a symlink or non-regular backup-state file rather than following it.
The production PTY creates a real verified archive and opens the status view
through File, then checks its visible details and cleanly returns to the
project. The focused PTY passed (1/1, 9.18 seconds); backup-policy unit test
rejecting a symlinked state file passed, and the complete focused terminal
backup-filter set passed (8 unit tests + 9 PTYs, 24.06 seconds). Terminal
Clippy with warnings denied, formatting, Python syntax and `git diff --check`
pass. No T4 or human acceptance. The implementation is pushed as `d93c4f76`
and this handover correction as `b0441a24`. Alpha 157 remains the latest
package and does not include Backup Status.

## SSH hangup recovery check — 17 December 2026

Re-ran the existing production PTY regression
`staged_working_project_recovers_autosaved_text_after_sighup` after the
backup-status change. It passed (1/1, 5.01 seconds): typed unsaved prose is
autosaved, the PTY sends SIGHUP, restart offers the recovered draft, and the
test explicitly discards that recovery copy after checking it. This verifies
the application’s autosave/recovery path for a simulated terminal hangup; it
does not claim an exit-time backup can run on SIGHUP, nor does it reproduce an
actual Windows Terminal/SSH disconnect. Human UAT and cross-terminal testing
remain open.

## Failed project-close backup choice regression — current increment

Added a production PTY journey for an unsafe backup destination during File →
Close Project. The test cancels the close and verifies the project remains
open, then repeats the operation, explicitly chooses Close Anyway, exits
cleanly, and reopens the original project to verify its manuscript text. It
also asserts that no archive was written into the unsafe in-project
destination. The focused PTY passed (1/1, 7.57 seconds); `cargo fmt --all
-- --check`, Python syntax compilation and `git diff --check` pass. This is
regression coverage only, not a human acceptance result. No T4 was run.

This test/documentation increment is pushed as `89a9adcd`. The latest
packaged source remains Alpha 157 at `3215e987`; the package does not include
the newer project-switch and close-failure prompt regression cases.

## Project-switch backup recovery choices — current increment

The verified backup gate now distinguishes replacement from closing in its
visible progress and failure prompts: project replacement offers **Open
Anyway** / **Cancel Open**, while explicit close offers **Close Anyway** /
**Cancel Close**. This prevents a failed backup override from appearing to
quit the application when the author actually requested a project switch.

Focused unit coverage checks the transition-specific prompt text. The
production Recent Projects PTY still opens the selected project after showing
the project-switch backup state, restores the original project archive and
checks the saved source text. Strict terminal/storage Clippy, formatting,
Python syntax and diff checks pass. This prompt correction is not included in
Alpha 157, which packages the preceding source `3215e987`; human acceptance,
full T4 and the remaining #70 retention/history/timing requirements remain
open.

## Open/Recent project replacement backup — `3215e987`

Opening a different project through the author-facing Open/Recent routes now
uses the same enabled-by-default verified backup gate as File → Close Project.
This includes clean projects: the prior project is archived before replacement.
Temporary startup projects are excluded. If the backup completes, WIDE opens
the selected project; cancellation retains the current project. An explicit
Close Anyway choice can continue after backup failure. This uses the existing
pending-project path and does not change tutorial/internal project switches.

The production Recent Projects PTY opens a second project, observes the backup
progress state, restores the source archive and verifies its manuscript text;
the existing Close Project and normal-exit PTYs still pass. Focused backup
regressions, format, Python syntax, diff checks and warnings-denied
terminal/storage Clippy passed; no T4 or human acceptance. Backup status is
wired for explicit close, Open/Recent replacement and normal application exit.
Alpha 157 packages exact source `3215e987df8b68438ab59e73da07a8056c4ee530`
at `test-builds/alpha-uat-157-3215e98` and `current-test` points to it. Release
build, generated sample integrity, startup/sample-open/clean-exit, diagnostic
sidebar, pane-prefix and checksums passed. T4 was not run. Tiered retention,
backup history, timed-trigger UAT, mounted destination and broader disconnect
drills remain outstanding.

## Changed-only backup preference — current increment

File → Automatic Backup Preferences now exposes the approved **Create backup
only when project data changed** toggle (default On). When disabled, a due,
close or exit backup creates a fresh verified archive even when its SHA-256
project fingerprint matches the previous backup. This reuses the existing
backup engine and does not change the archive format.

The focused preference unit test verifies the default and persisted Off state;
the production PTY changes periodic interval, retention, destination, normal
exit, project close and changed-only settings through the visible dialog and
reopens the saved configuration. The focused backup test group previously
passed 6 unit/helper and 6 PTY tests. After this change, preference unit and
PTY tests, formatting and warnings-denied terminal/storage Clippy pass. No T4
or human acceptance. Project replacement, tiered retention, backup history,
timed-trigger UAT and cross-platform checks remain open.

## Project-close backup gate — current increment

Explicit **File → Close Project** now waits for a verified whole-project
backup by default, using the same background snapshot and failure choices as
normal application exit. The preference is visible and configurable alongside
the normal-exit setting. Cancellation leaves the project open; an unsafe
destination offers Retry, Close Anyway or Cancel. Successful close returns to
the start screen only after the archive is verified.

Focused production PTY verification passed for project close and normal exit;
both tests restore the generated archive and verify the manuscript text.
The exit failure-choice PTY and preference persistence test passed. Formatting
and warnings-denied Clippy for terminal/storage passed. The first exit PTY
attempt exposed a stale harness prompt expectation; updating the assertion to
the implemented wording resolved it. No full T4 was run; human acceptance is
pending.

Still outstanding under #70: retention is flat-count rather than
tiered; backup history, timed-trigger UAT and
cross-platform verification remain. These are not represented as complete.

## Whole-project backup restoration UI — current implementation increment

Added **File → Restore Project Backup…** and the same command-palette action.
The author selects a regular `.wide.zip` archive, then chooses a new folder.
Restore refuses an existing destination (including symlinks), refuses a path
inside the open project, verifies the restored project by reopening and
validating it, and leaves the active project and source archive untouched.
The storage restore service extracts to a private staging directory, verifies
manifest hashes and project identity/integrity, then atomically publishes the
new project directory.

Verification: production terminal PTY selected a backup from File, confirmed
that an existing destination and sentinel file were preserved, restored into
a new folder, and checked the copied manuscript and attachment plus the
unchanged original and retained archive. Focused test passed
(`production_pty_restores_verified_backup_without_replacing_open_project`,
1/1, 9.72 seconds). `cargo fmt`, Python syntax and `git diff --check` passed.
An earlier focused attempt exposed that the command registry entry was absent
from the File menu's explicit route list; this was fixed and the route is now
covered through the visible menu. Full T4 and human acceptance remain open.
The increment is committed and pushed as `2dfe65c0` (full SHA:
`2dfe65c01672625caf1c5185b0d2eeb4d5740da5`). Alpha 156 packages this workflow.
Targeted terminal Clippy with warnings denied also passed after the final source
correction. Full T4 and human acceptance remain open.

## Periodic whole-project backups — current implementation increment

File → **Automatic Backup Preferences…** now configures periodic backups
(enabled by default, every 15 minutes), destination and managed archive
retention. Empty destination uses a per-project application data folder; a
custom destination must be an absolute path outside the open project. At a due
time WIDE waits for three seconds without terminal input, saves attached dirty
manuscript and assembly buffers, checkpoints the session, and performs the
consistent SQLite online backup and asset copy on a background thread. The
backup service verifies the staged project and archive before publication.
SHA-256 inventory comparison skips unchanged projects. Retention only considers
the exact generated filename pattern for this project and applies only after a
new verified archive is published. Session cursor snapshots and transient
writer/cache files are excluded from backup payloads.

Verification: `cargo test --offline -p writers-ide-terminal backup -- --nocapture`
passed six focused unit/helper tests and three production PTYs (File menu
preferences, manual backup, and restore). The `story-storage` live-writer
online-backup test verifies reopening a backup containing manuscript prose and
an attachment while the source writer lock remains held; archive verification
and no-replace tests pass. Warnings-denied Clippy passed for terminal and
storage. No T4 was run. Human acceptance is pending.

Still outstanding under #70: project-replacement transitions bypass the
explicit Close Project backup gate; tiered 24-hourly/7-daily/4-weekly
retention, backup history and actual timed-trigger
UAT. Current retention is a configurable flat archive count (default 24), not
the proposed tiered policy. Periodic failures are reported in the status line
and retried after one minute. Alpha 156 does not include the periodic scheduler;
package the latest coherent revision at a suitable UAT checkpoint.

## Normal-exit backup gate — `36b2ff98`

Normal application exit now defaults to a verified whole-project backup and
the preference is independently configurable under File → Automatic Backup
Preferences. The same background snapshot/verification path is used. If setup or
archive creation fails, the application remains open and offers Retry, Exit
Anyway or Cancel Exit; Escape during backup cancels exit while allowing the
already-started backup to finish. The explicit Exit Anyway choice is clearly
reported. The destination is still revalidated outside the project. Explicit
File → Close Project is wired to this gate; replacing the current project
through Open/Recent still needs review.

Verification: focused production PTYs cover a verified archive restored
with the expected manuscript content at normal exit, and an unsafe in-project
destination followed by Cancel, Retry, then explicit Exit Anyway without
changing the source manuscript. A focused unit test and PTY verify the on-exit
preference persists. Terminal/storage warnings-denied Clippy, formatting and
diff checks pass. Human acceptance and T4 remain open.

## Consecutive Write or Die session regression — 17 December 2026

Extended the production Kamikaze PTY to finish one challenge and start a
second through Tools in the same terminal process. It verifies the second
challenge has a fresh grace pause and applies its own whole-word penalty; both
challenge records persist with independent results. The test passed (1/1,
27.85 seconds). This closes a test-coverage gap for the reported “subsequent
challenge did nothing” behavior, but does not claim a new application code
change or human acceptance. Alpha 155 remains the latest packaged binary.

## Three-pane manuscript selection restoration regression — 17 December 2026

The production authoring PTY now selects a word inside unsaved manuscript
text before switching from the Editor to Characters and Scene Metadata. It
returns to the Editor, replaces exactly that selection, adds a second passage,
saves, quits and verifies the exact stored prose after reopen. The focused test
passed (`production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist`, 1/1, 23.89s). This adds automated pane-local selection coverage; it does not establish human acceptance or the complete T4 gate. No application source changed.

## Write or Die recovery workflow — current implementation increment

Recovered challenge drafts are now discoverable from **Tools → Review
Challenge Drafts…** and the command palette. The picker hides internal draft
identifiers and offers Save as New Scene, explicit append to the draft's
associated Scene, and confirmed discard. Save as New Scene provides Chapter
selection and an editable title; it persists through the normal scene service
and removes the recovery record only after the manuscript write succeeds.
Startup recovery notices point to the same menu action. Recovery reads and
deletes reject symlinks/non-regular records within the project recovery
directory.

Verification: production PTY opened the Tools command and saved a recovered
draft as a new titled Scene, exited, reopened and verified exact text plus
removal of the recovery file. `cargo test --offline --locked
-p writers-ide-terminal challenge -- --nocapture` passed 10 relevant terminal
unit tests; the three `write_or_die` production PTYs passed. Strict terminal
Clippy, formatting, Python syntax and diff checks pass. This does not verify
all #3 acceptance items or close human acceptance. No T4 was run.

## Targeted authoring workflow verification — 17 December 2026

The production three-pane character/scene-metadata journey exposed stale PTY
inputs rather than an application failure. The test invoked Alt+U for the
Characters menu, although the approved contextual mnemonic is Alt+C, and it
selected the first standard custom metadata entry (Gender) while expecting the
project-defined `company` field. The PTY now follows Alt+C and explicitly moves
to `company`. The complete journey then passed, including profile editing,
metadata assignment, scene association, return to the original manuscript,
save/reopen and persisted-state assertions.

Additional targeted production PTY checks passed for managed picture insertion
and EPUB/DOCX image bytes, the Tools → Write or Die setup, and the character
authoring workflow. The repeated-inactivity Write or Die PTY failed once while
checking the initial draft, then passed unchanged on immediate focused rerun;
this is intermittent timing evidence, not a confirmed app defect, and should
be revisited if it reproduces. Python syntax and `git diff --check` pass. No
application source changed, no T4 was run, and human acceptance remains open.
The corrected PTY journey will be retained as regression coverage. Alpha 153
remains the latest package and does not include this test-only correction.
The harness-only correction is pushed as `adb63898225d00625caa411affebf42ba070a20a`;
Alpha 153 still uses its earlier exact source revision.

## B31 Scene merge Undo/Redo — 17 December 2026

The latest B31 implementation adds a session-local merge checkpoint to the
application service. Ctrl+Z restores all archived source Scenes and the first
Scene's prior prose, metadata, character/plot/event associations and custom
fields. It validates the merged result before rollback and refuses when newer
text, metadata, association, custom-field or inclusion changes are present.
Ctrl+Y reapplies the same confirmed merge after validating that the original
Scene state and order have not changed. Existing snapshots and Removed Scenes
recovery remain the durable route across application restarts.

Verification: three focused `story-app` merge tests pass, including Undo/Redo,
restored order and refusal to overwrite a newer manuscript revision. The
production merge PTY passes through menu selection, conflict confirmation,
Ctrl+Z, Ctrl+Y, save, quit, reopen and persisted merged-result checks. The
complete `story-app` suite passed 99/99; focused terminal structural-undo
command test passed; affected-crate strict Clippy, formatting, Python syntax
and diff checks pass. Alpha 154 is available at
`test-builds/alpha-uat-154-71cd815`, built from exact pushed revision
`71cd8158e1896d0c615605fde65a18d709975c15`. Its isolated locked release build,
synthetic DB checks, launch/sample-open/clean-exit, diagnostics, pane-prefix,
relocation and checksums passed. Full T4 and human acceptance remain open.

## B31 merge failure recovery — 17 December 2026

Commit `d64c62ff` closes a rollback gap in Scene merge. Before this change, a
failure after the surviving Scene's prose was combined could leave changed
metadata or character/plot/story-event/custom-field associations behind; a
later archive failure also ignored errors while restoring already archived
source Scenes. Merge now captures the complete first-Scene state, transactionally
replaces story-event links, and uses compensating recovery for text, metadata,
all association sets and custom values. It reports rollback failures rather
than silently ignoring them, and restores any sources already archived.

Verification: injected application failures after metadata/association writes
and after archiving each exercise complete rollback; the original prose,
metadata, characters, plots, story-event links and custom values remain intact
and both Scenes stay active. The normal adjacent-Scene merge/reopen test passes.
Affected-crate T3: `story-storage` 196/196 and `story-app` 97/97 with four
threads. Production PTY `production_pty_merges_selected_adjacent_scenes_and_persists_the_result`
passes. Warnings-denied Clippy for both crates, formatting and diff checks pass.
The later Alpha 154 increment adds session-local one-step Undo/Redo, described
above; archived Scenes and snapshots remain the recovery route across restart.
Merge scope remains adjacent sibling
Scenes, and human acceptance is still open.

This correction is included in Alpha 153 below. Do not label it human accepted
or fully T4 verified.

## Alpha UAT 153 — 17 December 2026

- Package: `test-builds/alpha-uat-153-aa54fd7`, built from exact pushed source
  `aa54fd7dc4dc217e66fffa6912192f3e7902c980`.
- `test-builds/current-test/run.sh` launches it. Package checksums all verify;
  the manifest records the exact source. Isolated locked release build,
  synthetic sample-project integrity checks, launch/sample-open/clean-exit,
  diagnostics, pane-prefix and relocation smoke tests passed.
- Checklist: `test-builds/alpha-uat-153-aa54fd7/UAT-CHECKLIST.md`, including
  the B31 merge retest appended from `tools/ALPHA_153_UAT_CHECKLIST.md`.
- Full T4 was not run. This is an exploratory Alpha, not a Beta release
  candidate; human acceptance remains pending. Three managed packages remain:
  Alpha 151, 152 and 153. Alpha 150 was removed only after verified writable
  data preservation.

## Historical terminal suite failure classification — 17 December 2026

The remaining cases from the historical 773-pass/16-fail terminal binary run
have now been isolated. `scene_navigation_and_view_switches_keep_unsaved_buffers_independent`,
both `nonfiction_outline` tests, `scene_menu_is_contextual_and_exposes_reversible_scene_actions`,
both `unicode_inspection_` tests, and
`switch_view_search_reuses_the_focused_window_and_restores_its_source` pass in
focused reruns. Three stale expectations were corrected: the nonfiction
Outliner now asserts the established `[actual / planned]` word-budget display;
the Scene metadata test selects End Location at its actual field index and
asserts the picker title; and the pane-reordering test now uses three distinct
Scene buffers instead of treating singleton Scratch views as independent.
That pane test saves before reopen and verifies restored text, cursor, layout
and clean saved state. Its focused rerun passes. `cargo fmt --check`,
`git diff --check` and `cargo check --offline --locked -p writers-ide-terminal
--tests` pass. The historical full-suite failure count is therefore fully
classified and its cases have targeted passing evidence; this is not a new
full T4 run or a release gate.

## Find/Replace occurrence review correction — 17 December 2026

Commit `b22b622a` corrects the Alpha 128-007 individual-match workflow. The
Find/Replace dialog advertised Alt+N and Alt+I, but registered top-level menu
shortcuts were dispatched first, so Alt+N could open Navigate instead of
advancing to the next replacement and Alt+I could open Insert instead of
skipping one occurrence. Dialog-local controls now take precedence while the
dialog is open. Replacement review highlights the current occurrence in both
the original and proposed text and scrolls it into view as the author moves
between matches. Case sensitivity was already implemented as a visible Alt+C
checkbox; no new case behavior was introduced.

Verification: focused terminal tests pass for replacement review, Find/Replace
case toggle and editable fields. A production PTY journey passes through the
real Edit menu, uses Alt+N to reach occurrence 2, Alt+I to skip it, applies the
remaining matches, quits, reopens and verifies exact saved prose. Terminal
test compilation, strict Clippy, formatting and diff checks pass. This is
targeted evidence, not a full T4 run or human acceptance. Alpha 151 remains the
predecessor package; Alpha 152 is now available for author retest.

## Latest pushed and packaged checkpoint

- Latest package: Alpha 155 at `test-builds/alpha-uat-155-5e5af02`, built from
  exact pushed revision `5e5af02d80cee18156b1477481660b4b0f455e8e`.
- Latest source: `5e5af02d` on `origin/master`; it adds the visible Write or
  Die recovery picker, save-as-new-Scene dialogue, associated-Scene append,
  confirmed discard and focused production PTY coverage.
- `test-builds/current-test` points to Alpha 155; launch with
  `./test-builds/current-test/run.sh`.
- Focused checklist: `test-builds/alpha-uat-155-5e5af02/UAT-CHECKLIST.md`
  (source: `tools/ALPHA_155_UAT_CHECKLIST.md`). `BUILD-MANIFEST.md`,
  `VERIFICATION.md`, `KNOWN-LIMITATIONS.md`,
  `UAT-CHECKLIST.md` and `SHA256SUMS` are included. Hash verification passed.
  Isolated locked release build, two synthetic DB integrity checks,
  startup/sample-open/clean-exit, diagnostic-sidebar, pane-prefix, relocation,
  and checksum smokes passed. Full T4 and human acceptance were not run.
- Retained packages: Alpha 153 (`aa54fd7`), Alpha 154 (`71cd815`) and Alpha
  155 (`5e5af02`). Alpha 152 was removed after verified writable-data
  preservation under the three-successful-package policy. Missing historical
  registered package paths were deferred without recreating or deleting them.

## Pane viewport restoration correction — included in Alpha 151

The previously failing `compact_terminal_focus_and_resize_preserve_open_editor_and_reference_state`
identified a real regression: the global Editor viewport-change path was
rebasing scroll for any focused pane, including read-only reference panes, and
maximise/restore followed the caret rather than restoring each pane's saved
scroll position. `PaneStates` now snapshots pane scroll positions when a pane
is maximised, restores them with the layout, and skips one viewport rebase on
the restored frame. Normal resize tracking only follows the caret for editable
authoring panes; reference panes retain their own scroll.

Verification on commit `86df0843`: the compact resize unit test passes;
`split_panes_keep_independent_scroll_positions_through_the_real_view_menu`
passes through production PTY, including independent scroll, maximize/restore,
focus navigation and split actions; strict terminal Clippy and formatting
pass. Alpha 151 was packaged from exact `origin/master`; release build,
synthetic DB integrity, diagnostic and sample-open/clean-exit, pane/prefix,
relocation and checksum smokes passed. The bundle's `SHA256SUMS` recheck passed
after publication, and `current-test` points at Alpha 151. Full T4 was not run.
Before the fix, the production PTY reproduced the defect: pane 1's
visible marker moved from terminal row 2 to row 12 after restore. After the
fix, its rendered row and the peer pane's position remain stable. This is
automated evidence only. Human acceptance remains open. The package script
retained Alpha 149–151; Alpha 148 was removed after its writable data were
verified and preserved. Historical counter records whose bundle paths are
already missing remain in package state and are harmless; they are not deleted
or recreated.

## B31 selected Scene merge

“Merge Selected Scenes…” is available in Outline and the command palette. It
operates on adjacent sibling Scenes in manuscript order, retains the first
Scene identity, joins canonical prose, combines distinct character/plot/event/
custom entity-reference associations, fills missing descriptive metadata
from later Scenes, and sums manual planned word targets. Conflicts require
explicit confirmation to keep the first Scene's value. Conflicting POVs keep
the first POV and retain other characters as Major. Other source records are
archived rather than deleted, and each selected Scene receives a pre-merge
snapshot. A production PTY exposed and fixed a command-mode collision; the
passing journey performs the operation through Outline, saves, quits, reopens,
and verifies prose, associations and archived source identity.

Focused verification: `story-app` 96/96; `story-storage` 196/196; merge
production PTY 1/1; strict affected-crate Clippy; formatting and diff checks.
The full terminal binary suite was run once: 773 passed, 16 failed, 4 ignored
in 700 seconds. Three stale keymap/menu expectation failures were corrected and
their targeted tests now pass. Three more failures were stale expectations
after Scratch exit safeguards and optional Gender metadata were added; the
Scratch, character profile and cast-grouping tests now pass with assertions
that check the current author-facing choices. Subsequent focused work also
fixed and passed the compact resize/maximize regression and corrected stale
live word-count expectations in the direct-prose and manuscript-count tests.
The historical full-suite failure total is not a current result. The guided
tutorial test now passes after it closes the tutorial overlay and Find/Replace
before Compile, relying on the Book's EPUB default. The six formerly
unclassified cases have now been isolated and all pass their focused reruns;
the nonfiction, Scene menu and pane-reordering cases needed stale test
expectations/fixtures updated to match current author-facing behavior. Exact
suite command:
`cargo test --offline --locked -p writers-ide-terminal --bin writers-ide-terminal`.

Known B31 gaps: merge is limited to adjacent same-parent Scenes; one-step
structural undo and merge failure-injection/rollback coverage remain open.
Continue with retained Beta 1 issues rather than treating package completion
as goal completion. Keep T4 and all human acceptance gates open. Do not stage
`.serena/`, `UAT/`, Python caches or author data.

## B31 Scene split — corrective implementation in progress

The retained #120 B31 split workflow now has a discoverable **Edit > Split
Document at Caret or Selection…** command, also available through the command
palette. The current correction follows #89's approved details: without a
selection, the editable default title is `<source title> (continued)`; with a
selection, that passage supplies the editable title and is removed from prose.
The original keeps its identity and the new Scene follows it. Associations and
planning metadata are inherited; explicit word budgets are divided by the
proportional passage word counts, with deterministic residual allocation. The
operation checks the saved source hash and UTF-8 boundary, creates a pre-split
snapshot, and on failure attempts to restore source text and metadata before
archiving the new item. If rollback fails, both records are retained.

Focused evidence: `cargo test --offline --locked -p story-app splitting_a_scene
-- --nocapture` passes 2/2; production journey
`cargo test --offline --locked -p writers-ide-terminal --test pty_smoke
production_pty_splits_a_scene_through_the_edit_menu_and_persists_both_documents
-- --nocapture` passes 1/1, checking actual Edit-menu operation, Save/Quit,
reopen, both document contents and adjacent ordering. Focused terminal/story-app
Clippy, formatting and diff checks pass after the correction. This remains a
partial B31 implementation: merge and one-step structural undo remain
unimplemented; merge metadata/association conflict handling is outstanding.
The preceding caret split implementation is commit `51e7be7c`; the semantics
correction is commit `59c5a8fc` and has been pushed. Alpha 147 packages the
earlier behavior. Alpha 148 packages the corrected behavior and its focused
checklist. Do not stage `.serena/`, `UAT/`, Python caches or user data.

Latest pushed revision is `59c5a8fc`; Alpha UAT 148 is the latest package at
`test-builds/alpha-uat-148-59c5a8f`, and `test-builds/current-test/run.sh`
launches it. Its isolated release build, fresh sample integrity, launcher,
sample-open/clean-exit, diagnostic sidebar, pane regression, prefix create/
restore checks and checksums passed. Full T4 was not run; human acceptance
remains pending.

## Application clipboard OSC 52 correction — current work

The 132-009 production PTY reproduction found that editor `Ctrl+C` updated
WIDE's internal clipboard but did not queue the terminal OSC 52 write. The
read-only reference copy path already did. `copy_selected_text` and
`cut_selected_text` now queue the selected text to the same best-effort OSC 52
bridge. The production PTY selects manuscript text and verifies the exact
OSC 52 payload is emitted; its first run failed before this correction and
passed after it. Internal WIDE clipboard paste remains separate and intact.
This does not establish that Windows Terminal accepts OSC 52 through the
author's SSH configuration, nor change native terminal mouse selection. Human
retest remains necessary. Commit `4b246d64` is pushed; Alpha 146 is packaged
from exact revision `4b246d649a4fd31539795c8ba4804b04478bf675` at
`test-builds/alpha-uat-146-4b246d6`; `test-builds/current-test/run.sh` launches
it. The isolated release build, sample DB integrity (2/2), launch/sample-open/
clean-exit, diagnostic/prefix and checksum checks passed. Full T4 was not run.
Do not stage `.serena/`, `UAT/`, Python caches or author-owned data.

## Write or Die menu discoverability correction — Alpha 145

The latest production PTY check exposed that the registered Write or Die
command was available through the command palette but omitted from the
explicit Tools menu command list. The Tools menu now exposes “Write or Die…”;
the production PTY enters through that menu, opens the labelled setup dialogue,
and starts the challenge. The focused test
`write_or_die_setup_is_discoverable_and_starts_from_the_production_pty` passes.
This preserves the existing palette/Kamikaze journey. Human acceptance remains
open. The correction is commit `aed5ae8d`; Alpha 145 is packaged from exact
revision `09b37dc9d27546e16a7a9fb5b7a747cc8764c5cb` at
`test-builds/alpha-uat-145-09b37dc`; `test-builds/current-test/run.sh` launches
it. The isolated release build, sample DB integrity (2/2), launch/sample-open/
clean-exit, diagnostic, pane-prefix and checksum checks passed. Full T4 was not
run. Managed retention ran only after package verification; Alpha 142 was
removed after its registered data-preservation checks, and unsafe/missing
registered paths were left unchanged. Do not stage `.serena/`, `UAT/`, Python
caches or user-owned data.

Latest pushed source revision: `4b246d649a4fd31539795c8ba4804b04478bf675`.
Alpha UAT 146 is the current packaged candidate.
Alpha UAT 144 (`test-builds/alpha-uat-144-759e850`) was built from this exact
revision; `test-builds/current-test/run.sh` launches it. Release build, sample
project integrity, launch/sample-open/clean-exit, prefix restore/create, pane
regression, diagnostic startup/forced-exit, manifest and checksums passed. Its
checklist heredoc interpolation is guarded by a focused packaging regression.
Full T4 was not run and human acceptance remains open.

## Character relationship matrix scaling — 17 December 2026

Commit `19ff6aa4` removes the dense `character_relationship_pairs`
allocation, which expanded an `n`-character cast into `n²` stored pairs.
Relationship matrix cells now map the selected linear index directly to
source/target indices with checked arithmetic. The renderer builds only the
visible source rows and queries sparse relationship records for those rows,
rather than constructing every row and querying the database for every
character on each redraw. Existing directional relationship storage and
selection semantics are unchanged.

Focused verification passed: `relationship_matrix_maps_large_sparse_cells_without_materializing_pair_rows`
covers up to 10,000-character index space and overflow/empty bounds;
`relationship_matrix_renders_a_large_cast_from_the_visible_sparse_viewport`
now renders 1,000 characters, including a sparse bottom-right relationship
(2.75 seconds for fixture creation and draw in this local test run); the
production `production_pty_character_authoring_workflow_is_discoverable_and_persistent`
passes. Focused terminal Clippy, `cargo fmt --all -- --check` and
`git diff --check` pass. Human acceptance remains open; terminal responsiveness
on the author's Windows Terminal/SSH session has not been measured. The 1,000-member fixture and updated register are committed and pushed in
`371f22c9`. Do not stage `.serena/`, `UAT/`, Python caches, or other
user-owned files.

Recent Character workspace work covers pane-local role/alphabetical/plotline/
custom Enum grouping, alias search, Insert-create, optional Gender metadata,
multiline caret visibility, context-sensitive Alt+C, and directional relationship
semantics/help. Focused unit and production PTY evidence is recorded under #105
and #121. Large-cast acceptance and all human UAT gates remain open.

The committed increment addresses the bounded #105 132-011 basic
illustration requirement in `8adcef56` (pushed). Insert → Picture opens the
existing file browser, accepts PNG/JPEG files, copies them into managed
`attachments/`, requests alt text, and inserts an undoable semantic image
reference. The terminal displays `[Image: alt text]` without the raw path;
placeholder boundaries map to the image syntax. Focused StoryDocument and
terminal tests, Clippy, and a production PTY journey pass. The PTY inserts an
image, saves/quits, reopens the project, and verifies identical image bytes in
EPUB and DOCX. GitHub #105/#67/#84 were updated. No T4 or human acceptance is
claimed. Alpha 143 (`b0f8b1e`) carried that image workflow. Alpha 144 also
contains the Format-menu mnemonic correction in `6d216e98`: Format → Bold,
Italic, Underline and Strikethrough entries now provide working item mnemonics
after Alt+O. The actual Linux PTY test exposed that those menu entries had no
mnemonics despite the documented Alt+O sequence. Tests remove each style from
already formatted rendered text and verify exact saved source. Ctrl+I remains
terminal-dependent because legacy protocols report Tab; the menu route works
and does not consume Tab. The package checklist now instructs the author to
retest this route on Windows Terminal/SSH. A template regression now rejects
unescaped Markdown backticks in its expanded heredoc. Next: continue retained
Beta 1 work. The Write or Die runtime was additionally
exercised through a new real-timer production PTY journey: configured via the
visible dialogue, grace pause observed, repeated exact one-word penalties,
typing resumed before the next tick, penalty re-armed, challenge finished, and
original manuscript verified unchanged. Its challenge record reported one
pause and three words deleted. This focused run passed; human acceptance and
full T4 remain open. Do not stage `.serena/`, `UAT/`, Python caches or
user-owned data.

# Character metadata extension — working checkpoint, 17 December 2026

The current uncommitted increment extends the existing typed custom metadata
infrastructure to Characters for #121. Character-owned values use stable
Character IDs and the existing custom field definitions; there is no parallel
metadata store. Schema migration 70 rebuilds the two owner-constrained tables
while copying their existing rows, and the normal verified pre-upgrade backup
path runs before upgrade. New and existing characters receive applicable
defaults; deleting a character clears its owner values. Enum metadata appears
in the character profile and opens a keyboard value chooser, including Clear
for optional fields. The shared field manager now exposes editing of Enum
choices.

Focused checks passed on the working tree:

- `cargo check -p story-storage -p writers-ide-terminal --tests`
- `cargo test -p story-storage migration_70_preserves_existing_owner_metadata_and_adds_character_scope -- --nocapture`
- `cargo test -p story-storage migration_69_releases_inactive_book_root_positions -- --nocapture`
- `cargo test -p story-storage character_custom_enum_metadata_applies_to_existing_and_new_characters_and_survives_reopen -- --nocapture`
- `cargo test -p writers-ide-terminal --bin writers-ide-terminal character_profile_opens_shared_custom_metadata_editor -- --nocapture`
- `cargo test -p writers-ide-terminal --test pty_smoke production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist -- --nocapture`
- `cargo fmt --all`, `git diff --check`

The three-pane production journey now creates/edits a character categorical
field and verifies the persisted enum after closing and reopening. This is
automated evidence only. No full T4 was run; human acceptance is open. The
complete `story-storage` suite was not repeated after updating its schema-version
expectations; the previous 11 failures were version-number assertions and each
was individually rerun successfully.

Worktree changes are not yet committed/pushed. Do not stage untracked `.serena/`,
`UAT/`, Python caches or author data. Next: finish focused lint and diff checks,
commit/push this metadata increment, then continue #121 virtual cast grouping
and search. Alpha 136 remains the latest immutable UAT until a coherent later
checkpoint is packaged.

# Beta 1 continuation checkpoint — 17 December 2026

## Write or Die implementation checkpoint

The Write or Die author entry point now opens a labelled setup dialogue from
Tools and the command palette. It configures a word goal, minutes, mode, idle
seconds, grace pauses, words per penalty tick, and an optional scene. Kamikaze
penalties now delete a fixed configured number of words per idle tick; the
previous implementation multiplied deletion by the penalty count, causing the
reported accelerating/one-off behaviour. New focused unit coverage verifies
two pauses, repeated ticks, typing reset/re-arm, and fresh state in a second
challenge. A production PTY journey verifies palette discoverability, visible
fields, start and source-manuscript isolation. Targeted verification passed;
human acceptance remains open. Checklist: `tools/ALPHA_136_UAT_CHECKLIST.md`.

Next: continue the retained Beta 1 editor defects, the remaining approved
character workspace amendments (#121), and basic image insertion. Full T4
remains reserved for Beta release preparation.

## Alpha UAT 136 — Write or Die checkpoint

Alpha 136 is packaged at `test-builds/alpha-uat-136-6e82a94` from exact
revision `6e82a944149f205ee0d649c3c2b487fe332ce525`; `test-builds/current-test`
points to it. Launch with:

```sh
./test-builds/current-test/run.sh
```

Focused verification: `kamikaze_uses_two_grace_pauses_and_penalties_are_not_undoable`
passed; existing `writing_challenge_uses_a_separate_buffer_through_the_production_pty`
passed; `write_or_die_setup_is_discoverable_and_starts_from_the_production_pty`
passed. `cargo fmt --check`, affected-terminal Clippy with the two documented
baseline lint allowances, Python harness compilation, `cargo check -p
writers-ide-terminal --tests`, and `git diff --check` passed before commit.
Packaging passed the isolated offline locked release build, synthetic sample
integrity (2/2), startup/sample-open/clean-exit PTY, diagnostic sidebar,
prefix create/restore, forced-termination diagnostic, and package checksum
verification. Full T4 was not run; human acceptance is pending. See the
immutable package `UAT-CHECKLIST.md` for exact Write or Die retests.

## Alpha UAT 135 — packaged three-pane authoring checkpoint

Alpha UAT 135 is packaged at `test-builds/alpha-uat-135-acd604f` from exact
pushed source `acd604fc677482fca911e65667f4f747a46839c1`. The
`test-builds/current-test` symlink points to this bundle. Its immutable
`UAT-CHECKLIST.md` contains the three-pane authoring retest steps.

Package evidence: clean offline locked workspace release build; privacy input
capture tests 3/3; generated sample database integrity 2/2; startup and
sample-open/clean-exit PTY smoke; diagnostics sidebar PTYs; pane prefix
create/restore PTYs; package integrity and SHA-256 checks passed. The first
staged attempt from `f721c47` was not published because the prefix-release
smoke still expected the former quit prompt. Harness correction `acd604f`
now resolves the project-level choice then explicitly keeps the separate
Scratch recovery buffer; the focused test passes both create/restore modes.
The successful second build advanced no prior bundle and applied managed
retention only after verification. This is an exploratory Alpha snapshot, not
a complete T4 run or human acceptance.

Author retest priority: execute the exact layout workflow in the checklist,
especially unsaved text and insertion-point preservation, then save/reopen and
verify the character association. Continue development while UAT is pending.
Next implementation priority: Write or Die (#3 and #105 132-015/016); then
the remaining author-approved character workspace amendments (#121), basic
illustration insertion (#105 132-011), and other retained #120 defects.

## Three-pane authoring workspace (#105 132-013)

Implemented a registered, linked Scene Metadata workspace and corrected inactive
Characters pane rendering. A non-focused Characters pane now keeps its cast
list and selected dossier visible instead of showing the generic “Characters
view” reference placeholder. The Scene Metadata pane follows the focused
manuscript scene, presents the existing scene inspector without a duplicate
Outline tree, and accepts normal Tab/arrow/Enter editing.

Verification: the focused production PTY
`cargo test -p writers-ide-terminal
production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist
-- --nocapture` passed (1/1). It creates the panes through the terminal UI,
creates and edits a character in Pane 2, associates that character from Pane 3,
returns to Pane 1, saves and reopens; storage checks verify the original scene,
character dossier, association, prose and restored pane identities. The
existing three-pane editor/clipboard journey also passed (1/1, 121.20 s).
The focused linked metadata unit test passed (1/1). `cargo check -p
writers-ide-terminal --tests`, affected-terminal Clippy with the two unchanged
baseline lint allowances, `cargo fmt --check`, Python syntax and `git diff
--check` passed. The first attempt embedded this test in the 2-minute legacy
journey and failed at an opaque Goals assertion; the separate test isolated
the interactions. A reopen-only test initially held its own WriterApp lock;
the test now releases that verification handle before launching the terminal.
No full T4 was run. Human acceptance remains open.

Worktree state: changes to `apps/terminal/src/main.rs`, the focused production
PTY harness/tests, this handover and the Beta 1 register are not yet committed
or pushed. Preserve untracked `.serena/`, `UAT/`, and Python cache directories.
Next: commit and push this coherent #132-013 increment, create a verified
exploratory UAT package from the pushed revision, then continue with Write or
Die (#3/#132-015/016), the remaining approved character workspace changes
(#121), basic image insertion (#132-011), and other retained #120 defects.
Alpha 135 is the latest package; Alpha 134 remains a fallback.

## Packaging regression follow-up — explicit Scratch recovery in prefix PTY

The first Alpha 135 package attempt compiled and passed privacy, synthetic
sample, diagnostic-launch and sample-open/clean-exit checks, then failed the
existing `prefix-release-create` production smoke. Its fixture had been
written for the former single Quit prompt and did not resolve the new two-step
project-discard then Scratch-recovery decision. The retained scratch content
was still visible; no project data was lost. The PTY now explicitly discards
only the fixture's project changes, chooses Keep Scratch, and exercises the
existing recovery/reopen path. The focused
`cargo test -p writers-ide-terminal
production_pty_prefix_release_regression_preserves_panes_across_restore_and_close
-- --nocapture` passes (1/1; both create and restore modes). This is a
test-harness expectation update for #132-014, not an application behavior
change. The incomplete first bundle was not published and did not advance the
Alpha counter; the corrected second build succeeded as Alpha 135.

## Previous checkpoint — Alpha UAT 134

## New implementation checkpoint — pane viewport restoration (#105 132-012)

Committed and pushed as `bf654f3` after the scratch quit correction. Session snapshots now retain
each pane's viewport width and height alongside cursor and scroll. When pane
geometry changes, the editor rebases scrolling against the active caret so a
split or terminal resize keeps the manuscript context visible. Older session
snapshots receive safe default geometry values. A production PTY journey now
creates a split, navigates a long document, types and autosaves, saves and
reopens, then verifies the cursor's relative row and visible context after
terminal enlargement and return to 80×24. The existing same-document pane
session test also checks independent viewport dimensions.

Focused command: `cargo test -p writers-ide-terminal
editor_cursor_scrolls_a_long_document_and_tracks_terminal_resizes_in_a_real_pty
-- --nocapture` (1/1 passed). Python harness syntax and formatting checks
passed. The exact run also verified long-document scrolling, bounded autosave,
saved text and clean exit. Human acceptance remains open. This is not a T4
regression. The resize path rebases to keep caret context visible; resizing
does not promise the same absolute scroll offset when line wrapping changes.
The correction is committed and pushed, but not yet packaged; Alpha 134 remains
the fallback.

## New implementation checkpoint — Scratch quit resolution

Corrected #105 132-014 in the current source. When Scratch contains unsaved
text, Quit now offers a distinct **Save Scratch / Keep Scratch / Discard
Scratch / Cancel** decision after the project-level Save or Discard choice.
Saving uses the existing Save Buffer As workflow and rejects project-local
paths; Keep persists the recovery session; explicit discard clears only
unnamed Scratch buffers. Named external buffers are not cleared by the
discard action. A project Discard with Scratch Keep preserves the Scratch
recovery text.

Verification: focused unit test
`cargo test -p writers-ide-terminal quit_confirmation_identifies_dirty_scratch_separately_from_project_edits -- --nocapture`;
production PTYs
`cargo test -p writers-ide-terminal modified_scratch_can_be_saved -- --nocapture`
(2/2, Save As, Cancel, Discard, clean exit) and
`cargo test -p writers-ide-terminal project_save_from_scratch_and_discard_after_autosave_preserve_explicit_state_through_reopen -- --nocapture`
(1/1, project discard with Scratch Keep and reopened recovery). `cargo fmt`,
PTY Python syntax and `cargo check -p writers-ide-terminal --tests` passed;
affected-terminal Clippy passed with the two unchanged baseline lint
allowances. Human acceptance remains open.
The change is not yet packaged; Alpha 134 remains the fallback. Next priority:
investigate and correct #105 132-012 viewport restoration, then proceed with
the mandatory editable three-pane author workflow #105 132-013.

## Authoritative baseline and scope

- Current tested source: `bf654f3` (pushed); latest packaged source remains `7a6c9aa3f2b1521a18bc4cb54ada5bd1c5bc705e`, Alpha 134 at `test-builds/alpha-uat-134-7a6c9aa`; Alpha 133 remains the previous fallback. Focused author retest is in [UAT_134_CHECKLIST.md](UAT_134_CHECKLIST.md), with a broader list inside the package. The worktree has no tracked implementation changes pending; preserve untracked `.serena/`, `UAT/`, and Python cache directories.
- Controlling reduced Beta 1 scope is GitHub #120, supplemented by current author decisions in #105, #121 and #3. The living status matrix is [BETA1_COMPLETION_REGISTER.md](BETA1_COMPLETION_REGISTER.md). Keep implementation, automated verification and human acceptance separate; do not treat an Alpha package or tests as acceptance.
- UAT 133 includes the focused correction for #105 132-007 (repeated dossier edits preserve selected character); focused PTY verification passed. Human retest remains open.
- During this continuation, production PTY coverage exercised applying then removing Bold, Italic, Underline and Strikethrough through the actual Format menu and checked the saved manuscript returns to its original source. The focused PTY test passed. Ctrl+I remains intentionally unrouted on conventional terminals because it is indistinguishable from Tab; the default-keybinding help now identifies the usable Format-menu route and preserves Tab. Human acceptance remains open.
- #105 132-008 active per-pane insertion formatting is implemented: normal keypresses and text insertion apply persistent Bold/Italic/Underline/Strikethrough, combinations, toggling off and destination-caret style. Persisted runs use semantic `<strong>`, `<em>`, `<u>` and `<del>` tags; the projection hides/stylizes these with source-fallback content. Focused terminal unit + PTY save/reopen, story-document projection and Pandoc HTML/DOCX/EPUB/PDF tests pass. Formatting-menu selection toggle and block-quote regressions also pass. `cargo fmt --check`, `cargo check -p writers-ide-terminal --tests`, and affected-crate Clippy pass when allowing two pre-existing baseline lints (`manual_clamp`, `manual_checked_ops`); strict Clippy without those allowances fails on unchanged Alpha 133 lines. Human acceptance remains open.
- #105 131-001 / #128-001 root ordering root cause is reproduced: archived Book-root structural rows retain positions included by `structural_root_position`, while allocation uses active siblings only. Migration 69 changes this to an active-root uniqueness index; it preserves archived rows for recovery. The same fix covers root subtree duplication. Tests cover pre-fix collision, bulk insertion and duplication after archived-position reuse, verified schema-68→69 upgrade backup, and production PTY generation of 25 Chapters × 3 Scenes plus duplication of a populated Part while an archived root row occupies the insertion position; save/reopen checks pass. Full affected `story-storage` T3 passes 194/194 with `--test-threads=4`; the old conversion tests were aligned with approved B33 identity/type semantics. Human test against the reported author workflow remains open.
- No full T4 run has been performed at this checkpoint. Use targeted T0–T2 during authoring; reserve T4 for Beta release preparation.

## Current worktree and immediate work

- Alpha 134 is built from `7a6c9aa3f2b1521a18bc4cb54ada5bd1c5bc705e`; compile, sample-open, clean-exit, diagnostic, prefix, pane, checksum and integrity smoke passed. Package manifest explicitly states full T4 was not run and human acceptance is pending. The complete affected `story-storage` T3 (194/194) and exact formatting/bulk/duplication PTY journeys passed on the source.
- Viewport restoration (#132-012) and scratch Save/Discard/Cancel (#132-014) are committed through `bf654f3`; Alpha 134 remains packaged fallback.
- Next: implement the mandatory editable three-pane workspace (#132-013), then Write or Die (#3/#132-015/016), character-workspace amendments (#121), and basic image insertion (#132-011), preserving #120 scope. Do not wait for human feedback.
- Latest requirements and acceptance detail are in GitHub #105/#120/#121/#3. Fetch full issue comments before beginning each workstream. Do not implement #122, deferred #120 scope, speculative refactors or Scene descendants.
- Human acceptance open for the character workspace, formatting, B33 subtree conversion, multi-pane workflows, Write or Die, compile/import fidelity and all other unaccepted #120 criteria. See the register for dependencies and evidence.

## UAT and safety

Use the safe independent packaging command documented in `docs/UAT_PACKAGING.md` and `./tools/build_latest_uat.sh` at a coherent pushed checkpoint; preserve existing author-owned project data and prior packages. Alpha 134 is the current UAT, with Alpha 133 retained as a fallback. Do not claim full T4 regression unless performed against the exact source revision.

---

# Current checkpoint — Alpha UAT 129 bounded correction (14 December 2026)

This checkpoint is limited to Alpha 128 findings. Alpha 129 will contain focused improvements and explicit residuals; it is not Beta 1 and no full T4 suite is being run. Corrected/implemented paths: Outline menu/palette access to existing 25×3 bulk generation, contextual Outline Ctrl+C/Ctrl+V recursive copy using fresh identities, visible Block Quote rendering, Ctrl+Home/Ctrl+End, explicit Find/Replace case toggle, actual/planned outline budget badges, analytics category/result focus changes, Quick Compile output existence/path confirmation, Book-default compile format, and removal of Tools > Book Metadata duplication. Existing heading/TOC controls and match navigation are retained.

Verified focused runs: terminal tests for formatting, command registry, compile/export defaults, disabled-menu rendering, case toggle, document edges, Quick Compile and budget labels; publication heading/TOC test; storage recursive branch duplication test; production PTY for 25 Chapters × 3 Scenes and Outline subtree copy/paste with persisted reopen checks. `cargo check -p writers-ide-terminal` passed. Full T4 is intentionally not run for this Alpha checkpoint.

Outstanding within this cycle: 128-004/#120 B33 bidirectional descendant kind conversion and 128-009/#89 selection-based split/merge remain unimplemented; they require safe content/identity-preserving operations. 128-001's reported uniqueness failure did not reproduce in the targeted recursive branch-copy test. 128-007 and 128-012 need stronger visible acceptance and human retest. See `tools/ALPHA_129_UAT_CHECKLIST.md` and the package checklist for all 16 dispositions. Human acceptance remains open.

# Current checkpoint — Alpha UAT 128 formatting controls, 14 December 2026

**Alpha 89 retirement:** The obsolete `test-builds/alpha-uat-89-d627096`
directory was removed again on 14 December. Inspection found only a
LibreOffice registry profile, no open process, and no operational source-code
reference capable of allocating/building Alpha 89; numbering is durably at
128, so the next package is 129 or higher. The registry-only copy under
`preserved-uat-data` is retained as the only preserved copy of that LibreOffice
preference. The separate archived UAT diagnostics and reports also remain
untouched. The exact external process that recreated the profile is not
established; if it returns, capture the writer process before deleting it.

Alpha 128 adds author-facing Format-menu operations for Underline,
Strikethrough and multiline Block Quote. Formatting edits preserve canonical
Markdown source and are toggleable; the production editor renderer displays
the semantic styles, including inside a document that contains unsupported
source syntax. A terminal application UI test verifies menu registration,
rendered cell attributes, undo/toggle-off, save and reopen. A projection test
checks quote styling in source fallback. No new PTY test or full T4 was run;
Alpha 128 is exploratory, not a fully regression-verified release.
Human retesting should focus on selection behavior and visual results in the
author’s terminal/font setup, then verify save/reopen and compilation. The
exact package source is `bb1c3c4927ae3302b790c179e8849dd85c496f78`; the
immutable bundle is `test-builds/alpha-uat-128-bb1c3c4`, and
`test-builds/current-test` points to it. The package’s clean offline release
build, synthetic project integrity, checksum, sample open/clean exit, pane and
diagnostic sidebar journeys, and prefix smoke checks passed. Focused feature
tests are recorded in `DEVELOPMENT_STATUS.md` and the package checklist.

The Alpha 127 Bold/Italic correction remains documented below. Unrelated
uncommitted user data (`.serena/`, `UAT/`, and Python cache directories) is
preserved.

# Previous checkpoint — Alpha UAT 127 formatting correction, 14 December 2026

Pushed `bdf937889b974d9653ca4d90d00a4053d024b06c` fixes the pasted/imported
formatting case missed by Alpha 126. Unsupported entity/table syntax remains
unchanged while supported inline styles render with grapheme-accurate source
ranges. `story-document` passes 46/46; focused terminal UI and production PTY
journeys verify Bold/Italic styles, hidden delimiters, save/reopen and canonical
Markdown preservation. A separate production PTY sends actual bracketed
desktop paste containing Bold/Italic Markdown, an entity and a table, verifies
terminal SGR and hidden delimiters, then checks persisted source. Strict
Clippy, formatting, PTY Python syntax and diff checks pass. Alpha UAT 127 is packaged at
`test-builds/alpha-uat-127-bdf9378`; `current-test` points to it. Checksums,
isolated release build, sample DB integrity and package launch/pane/diagnostic
smokes pass. Full T4 and human acceptance are not claimed. The safe retention
run removed verified Alpha 124 after preserving its author data, and removed
Alpha 89 only after identifying its contents as an inspected cache-only
remnant; Alpha 125–127 remain. Next: continue retained Beta 1 work, including
mandatory B33 subtree type conversion. The latest #105 fetch showed no
author comments newer than the Alpha 126 retest request; the correction and
package were recorded there by the implementation session.

# Current checkpoint — Markdown formatting regression, 14 December 2026

Corrected the deserialization default for `editor.rendered_markdown`. The
preferences struct defaults to formatted editing, but this field previously
used a bare Serde boolean default, which is `false` when older project
preference files omit the field. That put such projects into Markdown source
view, so Bold/Italic delimiters appeared in normal authoring. Explicit `false`
still selects the author's Source view. A legacy-config production PTY now
checks that headings/bold/italic render without Markdown delimiters. A focused
terminal UI test also checks the actual Ratatui bold and italic cell modifiers
after applying formatting, plus undo/save behavior. Focused unit tests (2/2),
production PTY (1/1), strict terminal Clippy and formatting/diff checks pass.
No full T4 or human retest is claimed. Latest #105 comments also record
Underline/Strikethrough UI availability and Org block-quote conversion as
separate follow-up requirements; they are not addressed by this default fix.
The correction is packaged as exploratory Alpha UAT 126 from exact pushed
revision `e92ea01288649a0ff909e9a86a5a0a8936da599a` at
`test-builds/alpha-uat-126-e92ea01`; `current-test` points to it. Package
integrity, clean-worktree release build, sample DB integrity, launch/exit,
pane and diagnostic smoke checks pass. Full T4 remains unrun; human
formatting retest is required.

# Current checkpoint — Beta 1 hierarchy conversion safety, 14 December 2026

Section-to-Chapter conversion now rejects a direct Chapter child before
changing the parent. The previous conversion path temporarily replaced the
schema conversion guard with a reduced trigger that omitted this hierarchy
constraint. The focused storage regression confirms a rejected conversion
leaves node kinds, Scene placement and manuscript text unchanged after close
and reopen. Conversion of descendant types is still required by #120; this is
a safety guard, not completion of subtree conversion. Focused tests pass:
conversion cases 2/2, the schema-upgrade conversion case 1/1, the new invalid
subtree rejection 1/1; warnings-denied storage Clippy, formatting and diff
checks pass. Full T4 and human acceptance remain open.

Alpha 89 reappeared after the Alpha 125 checkpoint as an incomplete directory
containing only the LibreOffice registry preferences file. Its SHA-256 matched
the separately preserved copy exactly. It was not a registered package and
the packaging script stages the requested Alpha number rather than recreating
89; no live process referencing 89 was found. The precise process that
recreated the file is unknown. The verified duplicate was removed again; if
it returns, capture the creating process before cleanup. The package retention
code only deletes a recognised old cache-only remnant after a successful
package; it is not the source of the directory.

# Previous checkpoint — Alpha UAT 125 and Beta 1 scope #120, 14 December 2026

Follow-on B33 increment: Section↔Chapter conversion now changes an owned
SectionBody/ChapterBody kind in the same SQLite transaction as the node kind,
while preserving the content-unit ID, text bytes, target budget, stable node ID
and typed custom-field value. It reinstates the schema conversion guards before
commit, and rollback protects failed conversions. Targeted storage conversion
tests (4/4), the Outline conversion-menu journey (1/1), terminal/storage/app
strict Clippy, and formatting pass. This is a partial B33 correction, not
subtree or Scene conversion completion. The existing conversion path still
does not perform the required descendant type mapping; safe rejection and
full Section/Chapter/Scene subtree transformations remain outstanding.

Issue #120 is the controlling Beta 1 scope. Deferred items are excluded from
implementation priority; B33 subtree promotion/demotion with descendant type
conversion remains mandatory. The current code increment makes new Scratch
requests reuse one stable unnamed buffer identity, preserves its text when
reopened, and clears it in place only after the existing discard flow. Old
UUID-keyed recovery buffers are left intact. Targeted unit tests (2/2) and the
production scratch/editor PTY journey (1/1) pass, along with formatting,
Python syntax and diff checks. Alpha 125 is now packaged from pushed commit
`f77f66b7b0c242d29e040f8752b08fe457bbc5a8` at
`test-builds/alpha-uat-125-f77f66b`; `current-test` points to it. The isolated
locked release build, generated sample DB integrity, SHA-256 verification,
chooser/sample-open/clean-exit PTY, pane-navigation diagnostic, and pane
create/restore smoke checks passed. Full T4 was not run; human acceptance is
pending. Managed packages are Alphas 123–125. Alpha 89's incomplete remnant
contained one LibreOffice registry file whose SHA-256 matched its preserved
copy exactly; the redundant directory and stale package-state entry were
removed after Alpha 125 verification. No process was using it at inspection;
its earlier recreation source is unverified. B33 subtree type conversion is
still outstanding; resume that retained Beta 1 requirement next, with no
recursive Scene development beyond fixing any release-blocking safety defect.

# Current checkpoint — Alpha UAT 124 delivery, 14 December 2026

Author priority for this checkpoint: stop feature work and deliver Alpha 124;
do not run full T4. GitHub connector review confirms today's #105 findings:
Chapter→Scene conversion fails; a singleton scratch buffer is required
(multiple/hidden scratch entries were observed); Quick Compile needs
configurable per-Book defaults exposed in Book metadata and must create the
project-name output in the project folder without overwriting unrelated files.
These remain outstanding and are added to Alpha 124's retest checklist. #105
also records human passes for focused-pane Open File destination, remembered
external-file directory, and external reference-buffer closure.

All three outstanding targeted PTY journeys pass after correcting Scene
movement to use the first adjacent valid outline container rather than
preferring a same-type container: collapsed-destination movement, non-primary
Outline insertion, and Scene movement between Chapter/Section parents in both
directions. Exact output is retained in `/tmp/alpha124-targeted-final2.log`.
The last full T4 on `78c8e0b` failed in production PTY (175 passed, 18 failed,
1 ignored). No T4 is run for this alpha by author instruction; focused passes
do not imply a complete T4.

Alpha UAT 124 is built from pushed commit `5e0605447dbb81bd0c2323edb89cb5621232f99f` at `test-builds/alpha-uat-124-5e06054`. Release build, sample DB integrity, checksums, chooser/sample-open/clean-exit, prefix and diagnostic-sidebar package smokes passed; `current-test` points to Alpha 124. No T4 was run; the manifest records this. Managed retention removed Alpha 121 only after preserving its mutable project/preferences data under `test-builds/preserved-uat-data/alpha-uat-121-15ef061`; Alpha 122–124 remain. Alpha 89 is incomplete/unmanaged and was left untouched. Human acceptance remains open.

# Prior checkpoint — cross-parent Scene movement, 14 December 2026

Working implementation extends #111/#114 Shift+Up/Down movement across the
first/last child boundary of any Scene parent. It walks the mixed outline
container order, rejects candidate destinations inside the moved Scene's own
subtree, uses the existing validated move services, then expands the
destination and retains selection. The same destination-parent index avoids
reloading the full outline for every candidate. Scene movement stays within
the current mixed parent when a sibling is available; only a boundary move
changes parents.

Production PTY evidence on the working tree: recursive Scene-parent
reorder/round-trip 3/3; Chapter↔Section Scene parent journey 1/1; mixed
structural Earlier/Later 2/2; Section↔Chapter movement 1/1; populated-Part
Chapter movement 1/1. Terminal all-target Clippy with warnings denied, Rust
formatting, PTY harness Python syntax and diff checks pass. These are targeted
T2/T0 checks; no T3/T4 or human acceptance is claimed. The first retest caught
stale test expectations (parent-boundary no-op and old status capitalization);
the tests now assert the implemented visible and persisted outcomes.

The latest packaged candidate remains Alpha UAT 123 from `ed880e3`; it does
not contain this working change. After the next implementation checkpoint,
package the committed source for author retest. Refresh #111/#114 with the
commit and test evidence. Continue on the remaining v1.0 requirements; do not
close the human acceptance gate.

## Previous checkpoint — recursive Scene-parent movement, 14 December 2026

Latest pushed revision: `311de7c53f920ed8bfe93bd791112cce74f8768f`.
Scene movement now obtains mixed siblings using the full Book, structural, or
Scene parent identity. The former optional-structural-parent helper conflated
Scene-parent children with Book-level nodes. In the terminal operation, this
could select the wrong siblings and send a nested Scene move to Book. The
current implementation routes moves to the same authoritative parent and
expands that parent chain before restoring selection.

Verification on this source: production PTY reorders a Scene around a Section
under a Scene, checks the selected row and exact persisted mixed positions,
quits/reopens, and confirms parent identities and prose (1/1). Scene movement
between Chapter parents passes (1/1); the existing Chapter/Section
cross-parent Scene movement passes (1/1). Terminal all-target Clippy with
warnings denied, `cargo fmt --all -- --check`, PTY harness `py_compile`, and
`git diff --check` pass. No full T3/T4 was run. Human Windows Terminal/SSH
acceptance remains open. Alpha UAT 122 (`70f09c4`) does not include this fix.

Remaining limitation: Shift+Up/Down at the first/last child of a Scene parent
currently gives a safe no-op. The common hierarchy requirement to cross from
that boundary into an adjacent valid parent still needs implementation and
author-facing verification. Use Outline > Move To for explicit relocation in
the meantime. Next, continue with remaining cross-parent hierarchy behavior
and then the still-open manuscript authoring and release requirements; do not
claim #111/#114 completion or human acceptance.

## Current checkpoint — recursive custom-metadata filters, 14 December 2026

Latest pushed source is `2123332` (`fix(metadata): follow recursive scene
ancestry in filters`). Saved custom-metadata scene queries used a CTE that
walked structural `parent_id` edges but stopped at structural nodes attached
through `parent_scene_id`. A Section or Chapter field therefore failed to
filter its descendant scenes when the hierarchy crossed through a Scene.
The shared owner-scope query now traverses both edge kinds with cycle-safe
deduplication; the Book owner path remains project-wide.

The production Outline PTY creates a saved Section Theme query and filters a
Scene → Section → Chapter → Scene branch. It verifies the nested rows are
visible, the matching count is correct, unrelated branches are excluded, and
the query still returns the nested Scene after reopening. The new test first
failed against current source, showing three matches and omitting the nested
match; it now passes (1/1). `story-storage` T3 passes 187/187; strict
warnings-denied Clippy for storage/terminal, formatting, Python syntax and
diff checks pass. Human acceptance and full T4 remain open.

Alpha UAT 122 is checksum-verified at
`test-builds/alpha-uat-122-70f09c4`, built from `70f09c4`; it predates this
fix. `current-test` points to Alpha 122. The exact UAT 108 populated-Part
movement regression is pushed as `0176f18`; it passes the production PTY but
also postdates Alpha 122. #105/#102/#114/#111/#109/#112/#115/#53/#93 were
checked on 14 December. #119 and #116 remain deferred to V2.0. The author
must retest nested metadata filtering and cross-parent movement in a later
UAT package; do not claim human acceptance.

## Current checkpoint — Alpha UAT 122 and populated cross-parent movement

Latest pushed source before this test-only increment is `70f09c4`
(`test(budgets): cover recursive scene author workflow`). Alpha UAT 122 was
built from that exact commit in a detached worktree and checksum-verified at
`test-builds/alpha-uat-122-70f09c4`. The release build, freshly generated
synthetic sample projects, sample database integrity checks, chooser/open/clean
exit smoke, diagnostic PTYs, and pane-prefix create/restore journeys passed.
`current-test` points to Alpha 122. No full T4 was run; the package is a
targeted-verification snapshot, not a release candidate.

The latest issue comments on #105/#102/#114/#111/#109/#112/#115/#53/#93 were
checked on 14 December. The cross-parent author report (#111: Chapter Thirteen
between populated Parts One and Two containing Chapters Fourteen–Twenty) is
now reproduced by a new production PTY workflow. It moves the populated
Chapter subtree into the visible first position of Part Two, reverses the
move, saves/quits/reopens, and verifies hierarchy, all existing destination
chapter order, scene identity and prose. The targeted PTY passes 1/1; terminal
all-target warnings-denied Clippy, formatting, Python syntax and diff checks
pass. This confirms this exact Linux PTY workflow on the tested source; human
terminal acceptance remains open. Next: commit/push the regression and update
#111, then continue an independently actionable v1.0 implementation item.

Alpha 89's leftover incomplete directory contained only the LibreOffice
profile file whose SHA-256 matched its separately preserved copy. Following
the author's explicit cleanup instruction, the leftover fragment was removed;
the preserved profile and all other UAT evidence remain untouched. The
packager retained the three latest verified managed builds and deferred
cleanup of incomplete or missing historical registrations.

## Current checkpoint — recursive word budgets, 14 December 2026

Latest pushed implementation is `68492ba`. Storage recalculation now descends
through Scene owners as well as Sections and Chapters, preserving manual
overrides and recursively redistributing calculated targets. Analysis >
Structure & budgets aggregates placed prose through complete Scene/structural
ancestry, lists unplaced Scenes separately from Book totals, and retains
indented descendant allocations under Word budgets rather than Structural
distribution.

On `68492ba`, storage T3 passes 187/187 (128.44 s), four focused storage budget
tests pass, the terminal recursive report unit passes 1/1, and the recursive
hierarchy production Analysis PTY passes 1/1. Warnings-denied Clippy for
storage/terminal, formatting, PTY Python syntax and diff checks pass. A small
follow-up is now uncommitted: the production budget-editing PTY additionally
sets a Scene-level manual target through the Outline menu, verifies its nested
Scene and sibling residual allocations (2,000/2,000/6,000), saves, quits,
reopens and confirms modes and targets. That focused PTY passes 1/1 (44.47 s);
terminal all-target warnings-denied Clippy, formatting, Python syntax and diff
checks pass. No T4, UAT package or human acceptance is claimed.

GitHub was checked on 14 December, including comments and current bodies for
#105/#102/#114/#79/#117/#111/#112/#115/#109/#106. No new author requirement was
found after the preceding checkpoint. #119 is explicitly deferred to V2.0 and
must not be implemented for Beta 1. Next: commit the Scene-level author-workflow
regression and concise status updates, then continue the v1.0 backlog. Full
T4 and human acceptance remain open. Preserve `.serena/`, `UAT/`, and Python
cache directories.

## Current checkpoint — 14 December 2026

Latest pushed implementation is `0436dc8` (recursive hierarchy import).
Scrivener import now tracks every imported outline identity through the shared
`OutlineParent` model, allowing explicitly mapped Scenes at Book level and
Section/Chapter/Scene descendants beneath Scene parents. All outline item
types share a mixed-sibling position sequence during import. The mapping
validator accepts the approved recursive parent matrix and still rejects
skipped or non-manuscript parents.

Verification: new app integration test imports Book Scene → Section → Chapter
→ Scene plus a Scene sibling, compiles in mixed hierarchy order, closes and
reopens, then verifies parent identities and prose. `story-app` passes 92/92,
`story-import` 47/47, and the existing production Scrivener import PTY passes
1/1 (30.96 s). Warnings-denied Clippy for import/app/terminal, formatting,
Python syntax and diff checks pass. The prior recursive Scene-root removal
checkpoint `3321286` passed storage 186/186 and its author-menu recovery PTY
1/1. No full T4, UAT package or human acceptance is claimed.

Issue #53 was reread; its latest author note remains the December 11 import
checkpoint. #114 recursive imports into mixed Scene ancestry now have
automated coverage; human UAT and broader import fidelity remain open.

## Prior checkpoint — 14 December 2026

Latest pushed implementation was `3321286` (scene-root recursive removal under
#114).
The prior `archive_scene` path handled the selected Scene only, so the storage
guard rejected deletion when that Scene had child Scenes or structural
descendants. Migration 67 records the removed root and complete descendant
membership, previous Scene statuses and owned prose-document archive states.
It archives deepest-first and restores parent-first in one transaction,
rejecting recovery if the descendant identities changed. The parent word
budget is recalculated on both removal and restore. Existing leaf Scene
recovery is unchanged.

Verification: production PTY for Outline > Delete on a populated Scene root,
compile omission, Removed Scenes > Restore, and persisted identities/prose
after reopen passed 1/1 (50.99 s). `cargo test --offline --locked -p story-storage`
passes 186/186 (146.39 s), including migration-67 backup,
mixed subtree archive/restore/redo, changed-descendant conflict and existing
structural-promotion recovery. The first T3 run caught a stale assertion
expecting schema 66; that test now expects 67 and the clean full T3 passes.
Warnings-denied Clippy for storage/terminal, formatting, PTY Python syntax and
diff checks pass. No full T4, UAT package or human acceptance is claimed.

GitHub was refreshed for #105, #109, #111, #112, #114, #115 and #102; no newer
author comments were found beyond the entries already reflected below. #114
downstream import/compiler/analytics/budget parity remains open. Preserve
`.serena/`, `UAT/`, and Python cache directories.

Verification on `884ac55`: focused recursive bulk storage and production PTY
passes, existing 20 Chapters × 3 Scenes PTY passes, and affected T3 passes
(`story-storage` 177/177, `story-app` 91/91). On `8b8d101`, storage T3 passes
178/178; a focused test
reproduced nested duplicate parent loss before the fix, then verifies mixed
sibling order, Book-level distinction, and reopen integrity; two production
PTY duplicate journeys pass. Strict Clippy, format, PTY Python syntax and diff
checks pass. Full T4 and human acceptance are not claimed. Remaining #114
duplication work: copy all descendants of a Scene and include Scene-parent
descendants when duplicating a structural subtree; also archive/restore,
import and downstream parity. Do not stage `.serena/`, `UAT/`, or Python
cache directories.

## Author-facing word-budget verification

On the current source, production PTY
`production_pty_hierarchical_word_budget_editing_persists_author_allocations`
passes 1/1 (29.27 seconds). It drives the terminal workflow, saves and
reopens, then verifies a 52,000-word Section allocation, one 8,000-word
manual Chapter target, and exact deterministic 3,667/3,666 residual targets
across the other twelve Chapters. Combined with storage T3 172/172, this is
automated evidence for the implemented basic budget path, not human
acceptance of all hierarchical budgeting rules.

## Verification update — affected storage T3

`cargo test --offline --locked -p story-storage` passed 172/172 on committed
revision `ac4fabb` (111.38 seconds). This covers the recent budget redo
correction and storage regressions. Full workspace T4 was not run. Next
architectural priority remains #114: current Scene placement is still
structural-container-only, so Scene-parent nesting has not been delivered.

## Current implementation checkpoint — budget redo lifecycle

The working increment completes #105 recovery-budget handling: redo of a
recoverable structural subtree deletion recalculates the former parent budget
transactionally. Focused regression confirms archive/restore/redo allocation
changes and preservation of the Scene prose. Verification: focused storage
test 1/1, warnings-denied storage Clippy, `cargo fmt --all -- --check`, and
`git diff --check` pass. This is not a full storage T3/T4 or author acceptance.
Latest #105/#111/#114 comments were checked; #114 arbitrary Scene parenting
and human hierarchy acceptance remain open.

Next: commit and push this bounded correction, then continue the next
independently actionable authoring defect from the open issue backlog. Keep
the T4 failures from the 5db75b4 baseline accurately recorded; do not claim
full release regression.

## 14 December 2026 — current implementation checkpoint

Latest pushed implementation: `b6a5d58` (`fix(budgets): recalculate on subtree recovery`). Recoverable Scene, empty structural, and populated structural subtree archive/restore recalculate parent allocations transactionally. Changed Scene targets become Manual/Unallocated as appropriate and unrelated edits retain allocation mode. The affected storage T3 passed 171/171 on `715ef97`; the populated-subtree follow-up passed focused storage recovery tests, strict storage Clippy, formatting and diff checks. No full workspace T4 or UAT package claimed.

The prior pushed hierarchy checkpoint also offers all active structural destinations in Move To, expands collapsed destinations and appends moved branches after the full mixed sibling list. Human acceptance remains open.

Latest author comments were checked on #105, #111, #112, #113, #114, #117,
#79, #108, #115 and #61. #114 remains incomplete because Scenes cannot yet
parent other manuscript items. Human UAT remains open. Do not stage local
environment data (`.serena/`, `UAT/`, Python cache directories).

Latest author comments were checked on #105, #111, #112, #113, #114, #117,
#79 and #108. #114 explicitly remains incomplete because Scenes are still leaf
items in the current model. #106's mnemonic rendering has existing current-
source automated evidence but still needs human retest. #107's project-title
bracketed paste was already corrected and covered on a prior pushed revision;
Windows Terminal/SSH acceptance is still outstanding. Do not stage local
environment data (`.serena/`, `UAT/`, Python cache directories).

## 13 December 2026 — one outline row for container-owned prose

Addressed Alpha 121 #105's report that structural containers appeared twice
(for example, `The Circus` and `The Circus prose`). Active SectionBody and
ChapterBody records remain stable content units and retain their text,
identity, inclusion, buffers, compilation and recovery behavior, but are no
longer rendered as separate child rows beneath their owning Section or
Chapter. The owner row now labels `own prose`, carries its own-prose exclusion
state, and Enter opens the existing continuous/direct prose view. This keeps
container text and child scenes while presenting one logical hierarchy item.

The Outline menu exposes **Move Own Prose to Removed…** on a container that
has an active body. Restore remains available from Removed Prose Documents;
archive/restore returns selection to the owning row. Returning to Outline
from a SectionBody buffer also restores its Section identity. A production
PTY verifies single rows, opening Section and Chapter prose, return navigation,
the recoverable action and unchanged Section/Chapter/Scene content after
reopen and compile. Targeted unit and PTY checks pass, including the existing
non-fiction section removal/rehome journeys. Human acceptance remains open;
no full T4 or UAT package is claimed.

## 13 December 2026 — discoverable external reference closing

Alpha 121 UAT could not find a way to close an external read-only file in a
pane. The existing `window.close-buffer` implementation already safely
closes the focused buffer while preserving the pane, so no second close path
was added. Added a contextual **File > Close External Reference** menu action
that delegates to the existing close-buffer workflow and is shown only when
the focused pane displays an external-text buffer. The existing Buffer menu
commands remain unchanged; misuse from the palette gives an explanatory
message instead of closing an unrelated document.

The production pane-buffer journey now opens the File menu while Pane 2 shows
the second external reference, invokes Close External Reference, verifies
Pane 2 remains and returns to scratch, and verifies Pane 1's manuscript is
unchanged. Focused menu-context test and production PTY pass (1/1, 142.47 s);
formatting, warnings-denied terminal Clippy, Python syntax, and diff checks
pass. The focused test also verifies that invoking this palette command while
a manuscript is focused leaves that document open and reports the context
requirement. No T4 or UAT package is claimed. Human acceptance remains open.

## 13 December 2026 — remember the external reference directory

Addressed #105's report that each Open Text File starts from the original
home directory. WIDE now records the parent directory only after a file has
been successfully opened, begins subsequent Open Text File dialogs there,
and falls back to the current home directory if that remembered location no
longer exists. The session preference survives project replacement and
return to the startup screen; it is not persisted between application runs.
Focused unit assertions cover successful remembrance and missing-directory
fallback. The production two-reference PTY still passes (1/1, 138.20 s),
including replacement in Pane 2, preserving Pane 1, clipboard transfer, and
save/reopen. Formatting and warnings-denied terminal Clippy pass.

A nested-folder PTY extension was inconclusive: its simulated F3 path-entry
sequence did not complete the browser transition, so it is not counted as
passing production evidence or as a product defect. Direct state behavior
is covered by the focused test; a visible nested-folder UAT remains desirable.
Latest #105 comments were reread; Windows Terminal/SSH human retest remains
open.

## 13 December 2026 — dirty scratch and clean Save→Quit verification

Latest GitHub issue updates were checked before this increment. The newest
#105 findings remain the Alpha 121 external-file origin-pane failure and the
Save Project→Quit prompt report; #105 also retains unresolved author UAT for
publication heading discoverability, container-owned prose presentation,
external-file closing/navigation, and imported paragraph styling. No new
author finding superseded the current work.

Extended the production pane-buffer journey to distinguish unsaved scratch
text from project edits. Quit now states how many dirty scratch buffers are
outside the manuscript, explains that Save Project does not insert them into
the manuscript, and describes Keep Work recovery. A focused test verifies
Cancel preserves exact scratch text and dirty state. The production PTY now
creates dirty scratch through View > Split side-by-side, accounts for stable
pane IDs that are not reused, confirms Save Project leaves that scratch
separate, cancels Quit, explicitly discards the scratch buffer, then saves
and quits a clean project without a redundant prompt.

Verification: focused unit test passed (1/1); production pane-buffer PTY
passed (1/1, 129.77 s); `cargo fmt --all -- --check`, warnings-denied terminal
Clippy, Python PTY syntax compilation, and `git diff --check` passed. Two
earlier PTY attempts exposed only a test assumption: pane IDs were not
reusable, and a row-wise matcher considered only the first pane in a row.
The corrected workflow passed. No T4 or UAT package is claimed. Windows
Terminal/SSH acceptance remains open.

## 13 December 2026 — Alpha 121 pane-target and Save→Quit follow-up

Reviewed the latest #105 updates across the current issue backlog. Alpha 121
reports: opening a second external text file from Pane 2 replaced Pane 1's
view; and File > Save Project followed immediately by Quit prompted again.
The external-file browser now records the invoking PaneId, restores only that
still-registered and laid-out pane when confirming the selection, and refuses
to redirect to another pane if the origin disappeared. A focused unit journey
simulates focus changing while the modal browser is open and verifies the
external file returns to the pane that launched it. Existing Linux PTY
coverage verifies Open Text File from a focused pane, independent sibling
content, read-only behavior and clipboard use; exact Alpha 121 Windows
Terminal/SSH behavior still needs human retest.

Extended the production multi-pane author workflow to explicitly choose File
> Save Project, confirm saved/clean indicators, then send Quit without any
intervening author changes. It exits without another prompt, after exercising
separate manuscript, Outline, pristine scratch and read-only external views.
The workflow passed (1/1, 100.47 s). Dirty scratch remains protected: its
existing close path requires an explicit discard, and this change does not
suppress a legitimate unsaved-data warning. Focused external-text unit test,
terminal strict Clippy, formatting, PTY Python syntax and diff checks pass.
No T4 rerun; human acceptance remains open.

## 13 December 2026 — imported publication heading controls and EPUB verification

Latest #105 Alpha 121 human UAT still reports internal headings in an imported
Italian Scrivener EPUB and could not discover the approved heading controls.
The profile editor exposed Section/Chapter/Scene and TOC controls but omitted
two compiler settings already present in the canonical `CompilePresentation`:
legacy imported Group titles and Front/Back Matter titles. Added both as named
options to the existing Publish > Publication Headings and Contents profile
editor; this reuses the existing saved publication profile and compiler model.

Expanded the existing production PTY journey to operate those controls from
the menu, save, and reopen the settings. The same configured heading/TOC
presentation is compiled as real EPUB; the test inspects XHTML, confirming the
hidden Section heading is absent from heading elements while its TOC link and
prose remain, and that an item-level Show override renders in EPUB. Added
CompileIR coverage for hidden legacy “Manuscript” Group and “Title Page” matter
titles while preserving body prose. Targeted production PTY passes (1/1,
19.16 s), CompileIR unit passes (1/1), strict terminal Clippy, formatting,
Python syntax and diff checks pass. No T4 rerun; the first EPUB assertion was
corrected because it mistakenly treated a valid TOC label as a rendered body
heading. Alpha 121 human acceptance remains open, including reproduction with
the author's imported project and the reported monospaced first paragraph.

Latest author comments were checked on #79, #83, #102, #105, #106, #112,
#114 and #117. The #105 scratch-buffer hypothesis remains unconfirmed by Linux
PTY; its dedicated test is green. Do not modify private UAT projects or
diagnostics. Working-tree environment data (`.serena/`, `UAT/`, Python cache
directories) remain untracked and must not be staged or removed.

## 13 December 2026 — current verified checkpoint

Latest pushed source: `cc41f114fb3415d7f536cf291dade0c8397a09c2`.
Full serial T4 passed on this exact revision: 1,445 passed, 0 failed, 5
ignored; all 180 production PTYs passed (one protected private-manuscript
fixture remains intentionally ignored). Log: `/tmp/wide-t4-cc41f11.log`.
Formatting and warnings-denied terminal Clippy also passed. The integrated
Search → Scene Cards → Outline workflow now retains the matched Scene 05
selection instead of restoring stale pane context. Human acceptance remains
open; the successful T4 is evidence, not completion of Beta 1.

## 13 December 2026 — approved Unwrap Paragraph workflow

UAT 104-015 had already superseded hard reflow with **Unwrap Paragraph** for
cleaning imported fixed-width text. The Format menu, contextual help and
current keybinding/menu references now use the approved label and behavior;
the historical command ID remains stable for custom keymaps. The operation
joins soft-wrapped lines but preserves blank paragraphs, explicit Markdown
breaks, headings, lists, tables, fenced/indented code, punctuation, and
discretionary hyphens. Unit tests cover both the edge cases and a multi-
paragraph selection with undo. A production PTY opens Format > Unwrap
Paragraph on imported wrapped prose, verifies rendered indentation, saves,
quits, and confirms the persisted text after reopening.

Verification passed: the two focused terminal unit tests, the production
Format-menu PTY (1/1, 6.04 s), warnings-denied terminal Clippy, workspace
format check, PTY Python syntax, and `git diff --check`. T4 has not been rerun
after this bounded increment; human acceptance remains open. Latest author
clarifications were reviewed through #105/#106/#112/#114 and the relevant
editor requirements in #81. **The Alpha 89 cleanup deferral below is
superseded:** its profile-only package remnant was removed on 14 December
2026. Do not restore or rebuild that historical package; keep the separate
archived UAT evidence and preserved LibreOffice profile.

The current outstanding work should be selected from current code and the
latest accepted requirements rather than copied from older UAT snapshots;
several issues in the investigation plan have since been implemented (for
example, New Folder now has a cancellable name dialogue, and typed custom
metadata supports structural owners). The initial sandboxed GitHub request
failed, but issue-list/comment retrieval succeeded with authorized access.
Historical instruction, superseded 14 December 2026: Alpha 89 was retired and
its profile-only package remnant removed. See the current checkpoint at the
top of this handover.

Follow-up: latest #105 comment (Alpha 121) raised a hypothesis that a pristine
scratch pane may falsely mark a project unsaved. The production PTY journey
`production_pty_independent_pane_buffers_external_reference_and_focus_workflow`
now asserts that splitting in an empty scratch buffer does not render
`buffers UNSAVED`, and that Save clears the manuscript dirty indicator while
the scratch/external view remains clean. It passes on this source (1/1,
91.93 s). Current code creates scratch buffers with `dirty = false`; no product
failure reproduced. This is automated Linux PTY evidence only; human terminal
acceptance remains distinct.

## 13 December 2026 — prior T4 triage (historical)

The full T4 run on `4236336e0f9f9868e91fa6eb4022c4249887e0b8` passed the
workspace crates preceding the terminal and reached 762 passing terminal unit
tests, then stopped on `outline_and_card_presentation_share_selection_order_and_scene_actions`.
The failing test wrote `state.workspace = Editor` to simulate a stale global
workspace mirror. In the current implementation, `AppState` dereferences
workspace access to the focused `PaneState`; the assignment changed the actual
focused pane to Editor. The test therefore expected a Cards-to-Outline toggle
after it had changed the active pane to Editor. Removed that invalid setup,
retained the real Cards toggle assertions, and the focused test passes. This
was an obsolete regression-test assumption, not a reproduced application
defect. The failed T4 log is `/tmp/wide-t4-4236336-unsandboxed.log`; PTY tests
did not run because Cargo stopped at the terminal unit failure. Repeat T4 on
the next exact pushed revision to reach and verify the production PTY suite.

## 13 December 2026 — PTY checks wait for visible author state

Two more T4 failures were traced to acceptance-check defects, not application behavior. Dirty Find navigated to and rendered the target scene; the test stopped because it expected the internal scope token `all` while the screen says `All scenes`. It now uses the documented terminal-safe F4 scope cycle and checks the rendered label, then completes save/quit/reopen assertions (PTY passes). Unicode activity Escape did close its temporary pane, but the test considered an intermediate full-screen clear sufficient evidence and immediately sampled an empty frame while the application was still running. It now waits until Pane 1 · Editor is rendered/focused before asserting Pane 2 is absent; the production PTY passes. No functional assertions were removed. These are targeted test corrections; the full T4 baseline remains the failing exact revision and requires a later integrated rerun.

## 13 December 2026 — plotline membership preservation

The previously failing production PTY `selected_scenes_share_plotline_membership_through_the_production_pty` reproduced a storage error. A selected scene already had one plotline at 60% explicit word attribution under Overlap; bulk membership editing rejected the unchanged membership because it revalidated that valid pre-existing allocation as a complete 100% AuthorShares allocation. `set_scene_plotline_membership` now skips writes/validation for unchanged membership, preserving the role and share; changed memberships retain existing validation. Storage regression and full production PTY (visible chooser, two selected scenes, save, clean exit, reopen and verify both associations plus untouched third scene) pass. Formatting, Python harness syntax, diff checks and warnings-denied Clippy for story-storage and terminal pass. This is a targeted fix, not a complete T4 rerun; full T4 on 5db75b4 remains failed (151/29/1) and the outstanding list is below.

## 13 December 2026 — T4 failure triage and focused-pane correction

Full T4 was executed on exact committed revision `5db75b43d5890e7aadeaabe97755276e979af0d5`. Formatting and strict workspace Clippy passed. Workspace tests passed except production PTY: 151 passed, 29 failed, 1 ignored (approximately 59m 48s). The complete log is `/tmp/wide-t4-5db75b4-unsandboxed.log`; this is not a passing T4.

Confirmed corrections since that run: (1) registered command labels and `view.cards` toggle routing now use the focused pane workspace rather than a stale `AppState.workspace` mirror; unit coverage reproduces the stale-mirror case. (2) Delete from a selected Scene Cards chapter now switches that same focused pane to Outline before invoking recoverable removal; focused unit test passes. (3) Pane-local outline selection is used for Delete and structural-removal validation. (4) PTY assumptions were updated where rendered evidence showed current behavior: Book root replaces the former Top level label; planning fixture now uses the manual-target API; Scene Cards assertions check the unified per-item cards rather than the superseded Included/Excluded groups. Targeted chapter-removal PTYs (3), duplication PTYs (3), sorting PTYs (2), Move To PTY (1), planning-columns PTY (1), and last-Scene-Cards-pane workflow (1) pass.

The 29 T4 failures remain open pending targeted diagnosis: `cancelling_populated_chapter_removal_preserves_hierarchy_and_prose_in_a_real_pty`, `continuous_outline_edits_ordered_source_buffers_and_explicitly_switches_to_outline`, `delayed_and_missing_cursor_reports_do_not_terminate_on_workspace_resize`, `escape_dismisses_unicode_activity_and_returns_to_author_pane_through_production_pty`, `first_run_tutorial_navigation_and_resume_work_through_a_real_pty`, `last_scene_cards_pane_can_return_to_interactive_outline_in_a_real_pty` (now passes after current expectation corrections), `outline_duplicate_copies_a_structural_branch_through_the_production_pty`, `outline_duplicate_preserves_scene_content_metadata_and_exclusion_through_the_pty`, `outline_item_conversion_preserves_identity_through_the_production_pty`, `outliner_planning_columns_are_selectable_rendered_and_restored_in_production_pty` (now passes after fixture correction), `populated_chapter_removal_can_rehome_scenes_to_a_selected_chapter_in_a_real_pty`, `populated_chapter_removal_retains_scenes_through_the_real_terminal_workflow`, `populated_chapter_subtree_deletion_is_recoverable_through_a_real_pty`, `production_pty_analysis_compares_document_readability_and_drills_down`, `production_pty_analysis_shows_plot_coverage_from_the_author_menu`, `production_pty_analysis_shows_scene_purpose_coverage_and_drilldown`, `production_pty_find_navigates_away_from_dirty_focused_manuscript_without_data_loss`, `production_pty_independent_pane_buffers_external_reference_and_focus_workflow`, `project_dictionary_addition_persists_and_suppresses_findings_in_the_production_pty`, `removed_scenes_remain_pane_local_across_restart_in_a_real_pty`, `returning_from_search_restores_all_outline_items_in_a_real_pty`, `review_menu_exposes_spellcheck_and_grammar_actions_in_a_real_pty`, `scene_rows_can_be_sorted_by_custom_numeric_metadata_in_a_real_pty` (now passes after fixture correction), `scene_rows_can_be_sorted_by_planned_words_and_restore_without_reordering` (now passes after fixture correction), `selected_scenes_share_plotline_membership_through_the_production_pty`, `structural_move_to_reparents_a_chapter_branch_through_the_production_pty` (now passes after corrected Book-root expectation), `structural_undo_and_redo_work_from_outline_in_a_real_pty`, and `unicode_review_inspects_external_text_without_adopting_it_through_the_production_pty`. The corrected focused tests pass, but a full T4 rerun remains due at an integrated checkpoint.

At the time of the baseline these were uncommitted; the pane command-routing and storage corrections have since been committed and pushed. Current local edits are PTY expectation/render-wait corrections and this handover update. Do not package until committed. Next: continue focused T2 triage, run terminal strict Clippy/format/diff checks, then commit and push. Human acceptance remains open.

## 13 December 2026 — Alpha UAT 121 packaged

Alpha 121 is immutable at `test-builds/alpha-uat-121-15ef061`, built from
pushed source `15ef061c475a775b5457b21bf79bac8267a23872`. The independent
packager completed its isolated offline workspace release build, generated
and integrity-checked two synthetic samples, verified bundle checksums and
relocation, and passed launch/sample-open/clean-exit, pane create/restore and
diagnostic-sidebar PTY smokes. `current-test` points to Alpha 121. Full T4 was
not run; the candidate is exploratory and human acceptance is pending. The
immutable packaged checklist is supplemented by
[`ALPHA_UAT_121_ADDENDUM.md`](ALPHA_UAT_121_ADDENDUM.md) for the recent
Outliner corrections.

Retention left managed Alpha 119–121. Cleanup removed Alpha 118 only after
verified author-data preservation. The incomplete Alpha 89 directory and
registered-but-missing historic paths were not touched; packaging reported
cleanup deferred. No manuscript fixture was included or modified.

## 13 December 2026 — structural metadata with multiline synopses

The production Section/Chapter custom-metadata journey now seeds multiline
synopses (including a blank paragraph) on both container types before testing
the normal Tab/Down/Enter path into Custom Metadata. It creates/edits values,
manages the field and verifies persistence after reopening. The PTY passes
(1/1, 13.62 s), guarding against the synopsis row offset hiding the field
selection. Human acceptance, full T4 and remaining metadata requirements
remain open.

## 13 December 2026 — hierarchy collapse discoverability

Section/Chapter selected-item details now show the existing Left/Right
collapse/expand controls, matching the Book-root guidance. The existing
production Book-root journey now checks both visible instructions while it
creates a direct Book Scene, moves a Chapter to Book root, and collapses and
expands Book and Section. It passes (1/1, 13.63 s). This addresses
discoverability in current source; Alpha 110 human acceptance remains open.
Formatting, Python harness compilation and warnings-denied terminal Clippy
pass. No full T4 is claimed.

## 13 December 2026 — Outliner synopsis field alignment

Scene synopsis paragraphs now render without flattening, matching the existing
structural-item behaviour. The Selected Outline Item panel maps keyboard focus
to the rendered field label rather than assuming fixed line numbers, so
multiline synopses do not move the highlight away from Purpose, Goal, Outcome,
Custom Metadata or other later fields. Focused renderer tests pass for scene
and structural synopsis layout. The structural synopsis production PTY journey
passes (2.52 s); terminal warnings-denied Clippy and formatting pass. This is
targeted automated evidence only; no T4 or human acceptance is claimed. Next:
continue exercising complete outline, edit, persistence and compile author
workflows, fixing shared usability defects as found.

## 13 December 2026 — latest increment

The first serial full T4 attempt on `e4a8236` passed formatting and strict
workspace Clippy, then exposed two test-environment/fixture issues before
reaching PTYs. `story-ollama` needs loopback socket permission: its focused test
failed in the sandbox and passed when rerun with local socket access. The
`story-pipeline` test `compile_ir_omits_unplaced_scenes_until_they_join_a_chapter`
left `position = Some(0)` while calling the scene unplaced, contradicting the
approved direct Book-level scene rule; the fixture now uses `None`, then sets a
position when moved into a Chapter. Its focused rerun passes. The affected
crate's strict Clippy and formatting pass. Exact initial test log:
`/tmp/wide-t4-e4a8236-rerun.log` (historical failure retained). Latest source
changes are not yet committed; run full serial T4 after pushing the fixture
correction and updated handover.

## 13 December 2026 — latest increment

**Current work:** prioritize complete author workflows over additional
standalone analytics. The latest verified source before this increment was
`2677770`. The pushed `cd16d99` increment fixes Scene Status routing for
prose-document inclusion drill-down. Focused unit and production PTY tests now
pass; the PTY follows an excluded Endnotes result into its exact document and
reopens the project to verify content and inclusion persistence. No T4 or
human acceptance is claimed.

The production three-pane Outline/editor/clipboard/reopen journey also passes
(122.31 s). Its previously failing check expected stale status-message wording;
the real destination move and rendered success message were correct, so the PTY
now checks the observed message and still proceeds through pane-identity and
persistence assertions. The Book-metadata/publication compile PTY passes
(39.91 s), including variable substitution, headings/TOC, unchanged source and
reopened metadata. Formatting, strict terminal Clippy and harness syntax pass.

Additional targeted production PTYs pass for new fiction project creation,
writing and reopen; empty-project outlining and inline entity association
(72.76 s); interactive spelling correction; Research note creation;
long-document scrolling/resizing; Find/Replace; and DOCX compilation. These
tests had stale expectations for the default Scene Cards workspace and current
scene-insertion prompt; after confirming current UI behavior, they now exercise
the named File action and contextual insertion wording. No operation checks
were weakened. These additional test/harness corrections are committed in
`2677770` and pushed. Snapshot capture/compare/restore, outline insertion
shortcuts, rendered tab indentation, spelling suggestion choice, research note
creation, editor resize/scroll, Find/Replace and DOCX compilation pass as
targeted production PTYs. Run the prescribed serial full T4 gate against
`2677770` after the follow-up PTY expectation updates are committed.

**Next:** continue with direct novel-planning, manuscript editing/revision and
proofreading journeys; fix shared workflow defects discovered there. The
authoring/compile tests are targeted evidence, not a complete T4 run or human
acceptance. Run T4 at an integrated release checkpoint.

## 13 December 2026 — Alpha UAT 120 frozen from pushed source

Alpha 120 is immutable at `be338649f9f4138557a36f79e52035393a6b9074` in
`test-builds/alpha-uat-120-be33864`; `current-test` points to it. Its isolated
offline release build, synthetic sample databases, checksums/relocation,
startup/open/clean-exit, diagnostic sidebar, pane keyboard-prefix and packaged
regressions passed. Manifest correctly classifies it as exploratory, with no
full T4 or human acceptance. The package checklist omitted the newly added
Book publication fields; [the Alpha 120 Book metadata addendum](ALPHA_UAT_120_BOOK_METADATA_ADDENDUM.md)
provides the exact supplemental human retest. The reusable packaging template
now includes that workflow in subsequent packages.

Retention leaves managed Alphas 118–120. The residual Alpha 89 directory held
only one LibreOffice settings file; its SHA-256 matched the preserved copy, so
the redundant package remnant was removed. Its preserved settings and archived
diagnostic evidence remain in `test-builds/preserved-uat-data` and
`test-builds/archive/preserved-uat-data`.

## 13 December 2026 — #115 standard Book variable aliases

The shared compiler now resolves the project’s existing Genre field and the
observed `<$project-title>` / `<$authorname>` aliases in addition to the
existing `<$projecttitle>`, `<$author>`/`<$fullname>`, and custom Book-field
syntax. The production Publish PTY now edits Title, Author and Genre through
the Book inspector, creates `cover-artist`, compiles all four Book variables,
and verifies saved values and unchanged source after reopening. The exact PTY
passes (1/1, 35.50 s); focused story-document resolver and story-app Book
metadata tests pass (1 each); workspace all-target check, strict Clippy,
formatting and harness syntax pass. Built-in Subtitle, publication date,
publisher, ISBN and legal text do not yet have dedicated fields; authors can
use the existing typed Book custom metadata fields and same-name variables.
Human acceptance remains open; no T4 is claimed.

## 13 December 2026 — #105/#115 editable Book publication details

Extended the existing Book-root inspector so Title, Author and Genre are
editable alongside the Book word target and custom metadata. The storage
operation updates the existing project record and portable `project.toml`;
no parallel metadata store was introduced. The production Publish-menu PTY
edits all three fields, creates Book custom metadata, compiles the variable,
and verifies all fields and manuscript content after reopening. Its first run
found that the generic modal path ignored text edits; Book-field input now uses
the shared single-line editor, including selection/cut/paste and Esc cancel.
The rerun passes (1/1, 35.40 s); storage persistence test passes (1/1), terminal
check and strict Clippy pass, as do formatting/Python syntax/diff checks.
Human acceptance and Windows terminal input remain open; no T4 is claimed.

## 13 December 2026 — #115 Tools entry to Book metadata

Added Tools > Book Metadata… to focus the selectable Book root's existing
Outline metadata inspector in the current pane. It reuses the shared Outline
and Book custom-field owner rather than creating a second metadata editor. The
production Compile Configuration PTY now enters through this Tools route,
creates and edits `cover-artist`, configures heading/contents visibility,
compiles the Markdown profile and checks source/metadata persistence after
reopen (1/1, 32.65 s). Strict terminal Clippy and formatting checks remain
pending. Linux PTY only; Windows Terminal/SSH and human acceptance remain open.

## 13 December 2026 — #105 hierarchical budget rounding author journey

Expanded the production Outliner word-budget PTY from three to thirteen
Chapters. Through the author menu it sets a 52,000-word Book/Section target
and an 8,000-word manual Chapter target, then reopens the project and verifies
the remaining 12 calculated Chapters split deterministically into eight at
3,667 and four at 3,666, totalling exactly 52,000. Targeted PTY passes (1/1,
27.72 s); strict terminal Clippy and final formatting checks are pending. No
full T4 or human acceptance is claimed.

## 13 December 2026 — #105/#115 Book metadata compile acceptance journey

Extended the production Publish-menu PTY so it creates a Book-scoped
`cover-artist` field through the selectable Book root inspector, edits its
value, configures heading and contents visibility, and compiles the saved
Markdown profile. The test verifies `<$cover-artist>` becomes the Book value,
publication visibility rules are applied, and canonical source plus Book
metadata survive close/reopen. Targeted PTY passed (1/1, 34.20 s); formatting,
strict terminal Clippy, Python harness syntax and diff checks pass. This
strengthens coverage of existing behavior; Windows Terminal/SSH and human
acceptance remain open. No full T4 is claimed.

## 13 December 2026 — #102 plotline progression by outline container

Plots and subplots now has a navigable Outline progression subsection. It
groups scenes by their actual placement parent and distinguishes Section,
Chapter, direct Book-level and unplaced scenes. Per-container denominators,
plotline presence/absence and contributing Scene rows use current scene
placement and text counts; no act titles are inferred. Focused calculation
tests cover all four placement cases. The production Analysis PTY fixture
includes both a Chapter and Section and passes (1/1, 111.13 s). Formatting,
strict terminal Clippy, PTY Python syntax and diff checks pass. No T4 or human
acceptance is claimed.

## 13 December 2026 — #102 selected-passage readability

Opening Analysis > Writing Progress from a selected manuscript passage now
captures that passage in the focused pane and adds a Selected passage group to
Linguistic Analysis. The group uses the source document's effective language
and explicitly identifies the captured snapshot and source. Continuous
selections spanning documents are analyzed only if their sources are all
manuscript buffers; mixed language is reported as unsupported rather than
combining formulae. Scratch and external-text selections are excluded. The
snapshot is cleared when the pane leaves Analytics and is not duplicated in
the persisted session. Verification: readability unit tests (7/7), capture
unit test (1/1), production menu/editor PTY author journey (1/1, 7.67 s),
terminal all-target Clippy with warnings denied, formatting, PTY Python syntax
and diff checks passed. No T4 or human acceptance. The broader #102 scope
remains open, including saved report definitions, additional language
algorithms and report configuration/export completeness.

## 13 December 2026 — UAT retention verified

After Alpha 119 publication, the corrected retention helper verified and
preserved changing mutable-data snapshots from older managed packages, then
removed those older bundles. `test-builds` now has only managed Alphas 117,
118 and 119; `current-test` points to verified Alpha 119. Existing preserved
files were not overwritten. The incomplete Alpha 89 directory contained only
one LibreOffice registry file; its matching copy and SHA-256 record were
already present in `preserved-uat-data`, with no manuscript, UAT report,
diagnostic, binary or project sample. Alpha 89 was removed after that check.
The three-package target is met. Alpha 119 is exploratory: no full T4 or
human acceptance.

## 13 December 2026 — #102 chapter-scoped readability

Linguistic Analysis now aggregates readability separately for each Chapter and
effective language. Documents inherit into every containing Chapter, including
through nested Sections; Chapter prose and descendant Scene prose are included
without merging different language formulae. The report lists its source
documents, and selecting a Chapter source opens the exact manuscript Scene or
prose document. Focused hierarchy/language unit tests, resolver identity
tests and the production Analysis PTY pass. T4 and human acceptance remain
open; selection-level comparisons and additional language algorithms remain.

## 13 December 2026 — Alpha UAT 119 and retention repair

Alpha UAT 119 is packaged from exact pushed source `6000061b1e5c96cf4a4b785362145a7309ac48b5` at `test-builds/alpha-uat-119-6000061`; `current-test` points to it. The clean offline release build, fresh synthetic sample database checks, checksums and relocation, launch/open/clean-exit smoke, pane-prefix regressions and diagnostic sidebar production PTY passed. No T4 or human acceptance was run. The package includes #102 per-document and per-Chapter language-grouped readability, Scene Purpose SVG, conflict profiles, alt-text diagnostics and heading analysis; its manifest/checklist contains evidence and known limits.

Automatic retention initially deferred old bundles because preservation compared a filtered copy with an unfiltered digest. The corrected helper uses the same filtered inventory for both sides and preserves changed states as immutable hash-named snapshots without overwriting earlier copies. The focused packaging-state suite passes (13 passed, 1 skipped because Alpha 107 was already retired); real-bundle retention then removed older managed Alphas only after verified preservation. Alpha 89's sole LibreOffice registry file matched its prior preserved copy and was removed; see the retention checkpoint above.

## 13 December 2026 — #102 Scene Purpose chart export

Analysis > Export Report now offers an SVG Scene Purpose distribution chart.
It includes the active-manuscript-scene denominator, unspecified scenes and
an explicit one-purpose-per-scene rule. The chart is generated from the
existing Scene Purpose report and shared accessible SVG renderer. A focused
calculation test and production Analysis PTY verify category totals, the
denominator, the author-menu route and exported file content. T4 and human
acceptance remain open; broader configurable analytics remain incomplete.

## 13 December 2026 — #102 per-document readability drill-down

Linguistic Analysis now reports readability measures for each manuscript
Scene and prose document, tagged with that document's effective language, in
addition to the existing language-grouped manuscript report. Results retain
unsupported-language and short-sample explanations and end in a source row
that opens the exact document. Calculations use currently loaded text.
Focused calculation and identity-resolution unit tests and a production
Analysis PTY journey pass. Other language algorithms, selection-level
comparison, saved report definitions, full T4 and human acceptance remain
open; #102 is still partial.

## 13 December 2026 — #102 Research Coverage

Analysis now summarizes explicit scene-to-research `Cites` links, reports the
active-scene denominator and uncited scenes, lists source coverage including
unused research items, and provides canonical scene-result drill-down.
Unrelated `Related` links are not counted as evidence citations; source
associations may overlap. A focused unit test and production Analysis-menu
PTY verify overlapping citations, uncited scenes, unused sources and opening
the contributing manuscript scene. T4 and human acceptance remain open.

## 13 December 2026 — #102 issue status and scene drill-down

Analysis now adds an Issues category only when the project contains tracked
issues. It reports status counts with issue denominators, identifies each
issue's linked-scene count, calls out unlinked issues, and emits canonical
scene-result rows for linked records. Storage and application services now
expose linked scene identities/titles, reusing the existing `scene_issue`
relation. A focused calculation test and production Analysis-menu PTY verify
status, linked scene, and Enter drill-down to the correct document. This does
not complete metadata completeness, saved reports, or full #102 scope.

## 13 December 2026 — Alpha UAT 118 packaged

Alpha UAT 118 is frozen from pushed commit
`c4e8dec470706340d147a946fe178bcd0e153ae6` at
`test-builds/alpha-uat-118-c4e8dec` (`./test-builds/current-test/run.sh`).
The isolated release build, generated sample database checks, checksums,
startup/sample-open/clean-exit smoke, pane regression and diagnostic-sidebar
journeys passed. This is exploratory: no complete T4 was run and human
acceptance remains pending. The package includes the #102 Figures and Objects
semantic image/table inventory. Cleanup was deferred for old packages whose
preserved author-data checksums did not match; alpha 89 is incomplete and was
left untouched. Do not treat the retention target as met until those data
preservation discrepancies are resolved safely.

## 13 December 2026 — #102 Figures and Objects semantic inventory

The Analysis browser now has a Figures and Objects category. It counts
semantic Markdown image references and table blocks across scene and prose
buffers, identifies contributing documents, and states that equations are not
classified by the current semantic model. A focused calculation/navigation
unit test and a production author-menu PTY fixture verify positive image/table
counts. This does not provide caption/asset metadata analysis, equations,
cross-reference analysis, configurable reports, full T4 or human acceptance.
The focused figure/table PTY (1/1, 3.03 s), existing comprehensive Analysis
menu PTY (1/1, 96.83 s), two unit tests, formatting, Python syntax and strict
terminal Clippy passed. No full T4 was run. Image alt-text coverage and
missing-alt diagnostics have since been added; captions, managed asset
metadata, equations, cross-reference analysis, configurable reports, full T4
and human acceptance remain outstanding.

## 13 December 2026 — #102 Topics and Themes from author metadata

Scene-applicable Enum fields named for topics or themes now appear in their
own navigable Topics and Themes report branch; other Enum fields remain in
Content Composition. This is independent of fiction/non-fiction Book type and
uses the same custom metadata store. Allowed/unused values, unclassified
scenes, denominators, actual words and contributing scene titles are shown.
Focused category-selection unit tests and the production Analysis-menu PTY
verify both branches. No T4 or human acceptance is claimed; broader topic
modeling, configurable reports, and remaining #102 work remain open.

## 13 December 2026 — #102 metadata-driven content composition

The Analytics browser now exposes Content Composition when scene-applicable
Enum metadata exists, regardless of the Book type. It reports each field's
allowed values, including categories with zero scenes, plus unclassified scenes, per-field
scene/word denominators and contributing scene titles. Counts use live loaded
prose buffers without saving. Focused calculation tests and the production
Analysis-menu PTY verify category navigation and a three-scene synthetic
fixture. This is a first non-fiction composition report, not full #102 scope;
topic/evidence/object analysis, saved report configuration, drill-down,
human acceptance and T4 remain outstanding.

## 13 December 2026 — #102 hierarchical word-budget SVG export

Analysis > Export Report now offers an actual-versus-planned words SVG using
the existing hierarchical word-budget report. It preserves Book/container/
scene nesting, distinguishes manual and calculated targets, clamps the visual
bar at the target while labeling overruns, and omits rows without a positive
target. Export calculations use loaded unsaved scene and prose buffers without
writing them. Focused unit tests verify hierarchy, overrun, unallocated targets
and live-buffer freshness; the production author-menu PTY verifies Book,
Chapter and Scene output. T4 and human acceptance remain open; #102 is partial.

## 13 December 2026 — #102 POV distribution SVG export

Analysis > Export Report now includes an accessible POV distribution SVG. It
shows each POV character and a separate no-recorded-POV category, states the
all-scene denominator, and explains that multiple POV assignments can overlap.
Focused calculation and production-menu PTY checks verify custom labels,
overlap totals and unassigned scenes. No T4 or human acceptance is claimed;
the broader hierarchical analytics, drill-down and configurable reports
remain incomplete.

## 13 December 2026 — #102 location coverage SVG export

Analysis > Export Report now includes a location-coverage SVG. It reports
per-location scene coverage and explicitly includes scenes with no location;
the description warns that locations overlap when scenes use more than one.
The chart shares the accessible escaped SVG renderer. A focused calculation
test and the production Analysis menu PTY verify assigned and unassigned
scenes, denominators and the generated file. No T4 or human acceptance is
claimed; the broader hierarchical analytics, drill-down and configurable
reports remain incomplete.

## 13 December 2026 — #102 character coverage SVG export

Analysis > Export Report now also offers an accessible character-coverage SVG.
It uses the all-manuscript-scene denominator, retains defined characters with
zero appearances, and discloses that associations overlap. A shared SVG chart
renderer handles labels and accessible descriptions with XML escaping. A
focused unit test and the production author-menu PTY verify overlapping
characters, an absent character, the visible format choice and the generated
file. The menu PTY journey also retains scene-status and plotline exports.
Focused tests pass; no T4 or human acceptance is claimed. The hierarchical
analytics browser, drill-down and remaining #102 report requirements remain
open.

## 13 December 2026 — #102 plotline coverage SVG export

Analysis > Export Report now offers a second SVG visualization for plotline
coverage. It lists defined plotlines (including unused ones), uses all active
manuscript scenes as its denominator, calls out overlapping associations, and
escapes author-provided names in SVG text. Its separate filename avoids
colliding with scene-status SVG exports and both retain no-overwrite synced
publication. A calculation/escaping/zero-scene unit test and the production
Analysis menu PTY verify the generated chart, selected format, denominator,
overlap statement and coverage values. The PTY fixture assigns both plotlines
to two of three scenes, so their percentages total 133.3% and confirm overlap
is represented rather than normalized away. The original `Analysis SVG exported`
confirmation and chart remain unchanged. Formatting, strict terminal Clippy,
PTY Python syntax and diff checks pass. No T4 or human acceptance is claimed;
saved configurable reports and wider #102 chart coverage remain outstanding.

## 13 December 2026 — #102 Swedish LIX report

Linguistic Analysis now recognizes Swedish (`sv`/`sv-SE`) separately from
English and unsupported languages. Swedish results use LIX (mean words per
sentence plus the percentage of words longer than six letters), show the
sample size and short-sample warning, and do not present English syllable
estimates or English formulae. The PTY fixture uses an English sample and
native Swedish and French sentences with matching document-language
assignments, and verifies all three visible report paths. Its first rerun
exposed a stale English count expectation after that assignment; the rendered
report correctly showed two English words and the expectation now reflects the
fixture. Swedish formula unit and
author-menu production PTY tests pass, as do formatting, terminal strict
Clippy, PTY harness syntax and diff checks. #102 remains partial; no T4 or
human acceptance is claimed. Alpha 117 predates this work.

## 13 December 2026 — #79 stale-count journey rerun

The production authoring journey covering Edit > Paste, Outline/Cards scene and
ancestor word counts, undo/redo, autosave, explicit Save, session reopen and
exact persisted prose now passes on current source (1/1, 33.38 s). Its first
rerun failed because the PTY waited for an outline row before enlarging the
restored 24-row terminal; the captured screen already showed correct counts.
The harness now resizes before its readiness assertion; count, save and exact
content checks are unchanged. Current-source automation passes; human retest
remains open under #79.

## 13 December 2026 — #102 SVG scene-status chart export

Export Report now includes a standalone, accessible SVG scene-status bar chart
with configured status labels, counts, percentages and an explicit denominator.
Status text is XML-escaped; report publication retains the existing synced,
non-overwriting path. Focused calculation/escaping/empty-project unit test and
the author-menu production PTY export workflow pass. The PTY initially caught
a selector wraparound bound still fixed at five after adding the sixth format;
that dispatch bound is corrected. Broader analytical SVGs, saved report
builders, T4 and human acceptance remain outstanding.

## 13 December 2026 — Alpha UAT 117 packaged; continued development

Alpha UAT 117 is an immutable exploratory package from pushed commit
`bb19013be4d19c531bfa6d6104558af616800f42` at
`test-builds/alpha-uat-117-bb19013` (`./test-builds/current-test/run.sh`). The
isolated release build, sample integrity, checksums/relocation, launch/sample
open/clean exit, pane regression and diagnostic-sidebar PTY checks passed.
Language-aware English readability analysis is included. Full T4 was not run;
human acceptance is pending. Package cleanup remains safety-deferred where
prior bundles contain unverified author data. Independent packaging remains
`./tools/build_latest_uat.sh`. Continue #102 beyond this package.

# Development handover

## 13 December 2026 — English readability analysis

Analysis now calculates deterministic English Flesch Reading Ease,
Flesch–Kincaid, Gunning Fog, Coleman–Liau, ARI, LIX and (when there are at
least 30 sentences) SMOG measures. It groups text by each scene/prose
document's effective language, uses currently loaded buffer text, includes
excluded active manuscript content, labels the syllable estimate, warns when
the sample is under 100 words or three sentences, and reports an explicit
unsupported-language result rather than applying English formulas. The new
Linguistic Analysis category is navigable from the production Analytics
browser. Two calculation tests, an unsaved-buffer/language-override test and
the targeted Analysis PTY journey pass. English syllabification is heuristic;
non-English algorithms, selection/chapter-level comparison and configurable
target reading level remain outstanding under #102. No T4 or human acceptance
is claimed.

## 13 December 2026 — Alpha 115 structural insertion shortcut correction

The repeated Alpha115 failure is addressed in the application's active
contextual Outline/Cards bindings: Alt+Insert creates a Chapter and
Alt+Shift+Insert creates a Section; Insert continues to create a Scene.
Shift+Insert is no longer a structural binding, preserving its terminal paste
role. Both xterm modified-Insert sequences are sent as actual bytes through
the production terminal PTY, and the workflow verifies creation in both
Outline and Scene Cards, rendered selection and persisted hierarchy. The
Windows Terminal/SSH transport and human acceptance remain open; the Linux
PTY is not represented as host-terminal evidence. Menu creation is unchanged.

## 13 December 2026 — Analysis Export Report format selector

The Analysis menu follows the approved single **Export Report…** action and
opens a keyboard-operated format selector for CSV, TSV, Markdown, plain text
and HTML. Tabular formats write UTF-8 Category/Result tables; the text and
HTML formats preserve the same category/result hierarchy. HTML values are
escaped and line breaks retained. All formats use synced, non-overwriting
file publication. The production Analysis PTY selects all five formats from
the visible menu, reads each generated file and checks its saved-coverage
result. HTML uses the project's configured language tag, escapes values, and
preserves line breaks. TSV and HTML escaping tests, the PTY journey,
warnings-denied terminal Clippy, formatting, harness syntax and diff checks
pass. SVG chart export, the report builder and saved-definition workflows
remain incomplete under #102. No T4 or human acceptance is claimed.

## 13 December 2026 — saved narrative coverage is navigable in Analysis

Saved coverage rules now accept all evaluator-supported dimensions:
characters, plotlines, POV, locations and events. Coverage result rows include
the matching scene titles, use the existing scene-result navigation, and are
grouped under Analysis > Writing activity > Writing progress. The production
Analysis PTY creates a saved character rule, verifies its PASS result and both
contributing scenes, exports the report, then continues through character
interaction analysis. The first PTY run exposed an old assertion that assumed
character-pair ordering; the report showed both names, the shared scene and the
correct relationship, so the assertion now checks those semantics without
requiring an order. Targeted PTY, the two coverage/grouping unit tests, strict
terminal Clippy, formatting, PTY Python syntax and diff checks pass. #102
remains partial; this is not T4 or human acceptance.

## 13 December 2026 — custom metadata Analysis lists contributing Scenes

Scene-owned custom metadata value distributions now include the contributing
Scene rows, which enter the existing identity-guarded manuscript navigation.
Book, Section and Chapter value denominators and distributions retain their
existing grouping and are not flattened into scene values. The focused test
verifies the applicable owner denominator, a populated scene value, its
contributor row and exact SceneId resolution. The production Analysis PTY
creates a scene field and verifies its value and scene name in the visible
report. Both focused tests pass; strict Clippy, format, PTY syntax and diff
checks are being recorded at this checkpoint. #102 remains partial; no T4 or
human acceptance is claimed.

## 13 December 2026 — character interaction reports identify shared scenes

Character interaction summaries now list every scene contributing to each
shared-scene count. The rows belong to the Interactions branch and use the
same duplicate-title-safe scene resolver as other Analysis results. A focused
unit test verifies a shared scene's stable identity; the production Analysis
PTY visits Coverage, participation, Interactions, and Timeline and confirms
the visible contributing scene. Formatting, warnings-denied terminal Clippy,
PTY harness syntax and diff checks pass. One initial PTY assertion expected
the full count string in a narrow split result pane; the visible summary is
clipped, so the test now asserts its visible label and scene evidence. No
application behavior was changed to accommodate that terminal-width limit.
This is not T4 or human acceptance; #102 remains incomplete.

## 13 December 2026 — #102 chronology findings navigate to both scenes

Each emitted uncertain chronology pair now includes two ordinary `Scene`
result rows. The shared Analysis Enter action resolves each boundary by its
unique current title, retaining the existing refusal to guess on duplicate
titles. A focused test creates overlapping story-time intervals and verifies
both exact scene identities. The production Analysis browser regression passes
(1/1, 11.30 s); format, warnings-denied terminal Clippy, PTY harness syntax and
diff checks pass. This is targeted automated evidence only, not T4 or human
acceptance. Alpha 116 is the latest immutable UAT package; these later source
changes are not in it. Continue the remaining #102 requirements and v1.0 work.

## 13 December 2026 — #102 subplot-gap boundaries are navigable

Plotline progression-gap results now expose both boundary scenes as
individual `Scene` rows. Enter uses the existing unique-title-safe result
resolver, so ambiguous titles are not guessed. A focused test creates a
subplot separated by three scenes and verifies both rows resolve to their
actual stable scene IDs. The production Analysis PTY journey still passes
(1/1, 11.98 s). Workspace formatting, warnings-denied terminal Clippy, PTY
harness syntax and `git diff --check` pass. This is targeted automated
evidence, not T4 or human acceptance. Continue the remaining #102 analysis
requirements and broader v1.0 authoring work.

## 13 December 2026 — Alpha UAT 116 packaged; continued development checkpoint

Exploratory Alpha UAT 116 was built and verified from pushed revision
`b6d4b6524aad4d81630009b4bc351a02569d8326` and is available at
`test-builds/alpha-uat-116-b6d4b65` (`./test-builds/current-test/run.sh`). The
isolated locked release build, sample integrity, checksums before/after
relocation, startup/sample-open/clean-exit, pane regression, diagnostic PTY,
and checksum verification passed. The package is not a T4 release candidate;
full workspace/PTY regression and author acceptance remain open. It contains
the focused #102 scene-length, plot, location, status, POV, budget and
character-timeline results and drill-down improvements recorded below.

Retention cleanup was inspected but deferred: preserved Alpha environments
contain author-created recent-project settings, tutorial state and diagnostic
captures; several saved-preservation checksums do not match. No package or
preserved data was deleted. The independent packaging procedure remains
`./tools/build_latest_uat.sh`; launch via `./test-builds/current-test/run.sh`.

Current implementation continues #102 and the v1.0 backlog. GitHub API access
failed during this checkpoint, so no later comments on #105/#106/#112/#114
could be verified; no implementation decision is based on unseen updates.
Automated targeted evidence is not human acceptance. Preserve the Alpha 110
human failure/retest gates and the broader Beta 1 requirements.

## 13 December 2026 — character absence boundaries are navigable

Character Timeline longest-gap results now include separate scene rows for
both boundaries of the reported absence. They remain grouped under Timeline,
are visible by scrolling the results pane, and use the duplicate-title-safe
scene resolver. The timeline unit test and production Analysis PTY verify the
calculation, grouping, and visible endpoint scenes; resolver identity tests,
strict terminal Clippy, formatting, PTY syntax and diff checks pass. Human
acceptance and the remaining #102 requirements are open.

## 13 December 2026 — character timeline first/last rows resolve to scenes

Analysis character-timeline `First:` and `Last:` result rows now resolve to
their manuscript scenes through the shared unique-title guard. Focused tests
verify both endpoints and reject a duplicate-title match; the existing
production Analysis PTY renders and navigates the Timeline report. Formatting,
strict terminal Clippy and diff checks pass. The timeline report's automated
calculation and presentation are covered, but human acceptance and the wider
#102 report requirements remain open.

## 13 December 2026 — location coverage identifies its scenes

Location-coverage summaries now list the scenes associated with each location
and explicitly list scenes with no location assignment. These scene rows use
the shared duplicate-title-safe Analysis result navigation. A focused
calculation test and production Analysis PTY verify the coverage rows and
visible scene names; strict terminal Clippy, formatting, PTY syntax and diff
checks pass. No T4 or human acceptance is claimed.

## 13 December 2026 — hierarchical budget results identify scene rows

The hierarchical word-budget report now labels scene-level allocations as
`Scene · title`, making those rows navigable through the existing Enter result
action. The target retains actual/planned counts and manual/calculated state;
the label change adds identity without changing allocation behavior. The
budget calculation unit test and production Analysis PTY verify the scene
allocation appears in the report; strict terminal Clippy, formatting, PTY
syntax and diff checks pass. No T4 or human acceptance is claimed.

## 13 December 2026 — POV distribution identifies contributing scenes

Each character's POV-distribution row now lists its contributing scenes, and
the no-recorded-POV row lists scenes without a POV assignment. These rows use
the shared Analysis scene resolver for Enter navigation. The POV calculation
unit test and production Analysis PTY verify the counts and rendered scenes;
strict terminal Clippy, formatting, PTY Python syntax and diff checks pass. No
T4 or human acceptance is claimed. Continue report drill-down and the remaining
Beta 1 requirements.

## 13 December 2026 — status reports drill down to scenes

Scene-status summaries now list the scenes counted under each configured
status. Enter uses the shared scene-result resolver, so the report can open the
contributing manuscript item and duplicate scene titles remain an explicit
ambiguity. The production Analysis PTY checks the rendered status counts and
all three scene rows; the status calculation unit test passes. Together with
the plotline and location route drill-downs, this increment makes those
summary families navigable to their scene evidence. Human acceptance and
complete #102/Beta 1 coverage remain open.

## 13 December 2026 — location-transition results drill down to scenes

Location transition routes now list their contributing manuscript scene or
scenes. The same stable-title resolution used by plotline results lets Enter
open the unique matching scene and refuses ambiguous titles. The Locations >
Transitions calculation and browser regression check that these rows remain
inside the Transitions subcategory; the production Analysis PTY verifies a
visible Harbor-to-Archive route and its Second scene contributor. Focused unit
and PTY tests, strict terminal Clippy, formatting, PTY Python syntax and diff
checks pass. No T4 or human acceptance is claimed; #102 remains incomplete.

## 13 December 2026 — Analysis plotline results drill down to scenes

The Plotline coverage report now lists the contributing manuscript scenes
under each plotline and names unassigned scenes under the unassigned count.
Enter on an individual scene row resolves its unique current scene title and
opens that manuscript item; ambiguous duplicate titles return an explicit
error instead of opening an arbitrary scene. The production Analysis PTY
checks the rendered contributing-scene rows. Focused plot-coverage and
scene-target identity unit tests, the production Analysis PTY, strict terminal
Clippy, formatting, PTY Python syntax and diff checks pass. No T4 or human
acceptance is claimed; #102 remains incomplete.

## 13 December 2026 — objective scene-length analytics

Issue #102 now adds objective scene-length results to Structure & budgets:
manuscript scene count, mean, median, shortest and longest scene, and empty
scene count. Calculations use the current analytics dataset's actual word
counts and state explicitly that they are not language-dependent readability
or pacing judgments. The report appears under a dedicated Scene lengths
subcategory.

The analytics browser previously created duplicate subcategory nodes when one
report family appeared before and after other rows. Categories now merge into
one child in first-seen order, with regression coverage for the non-contiguous
word-budget rows. Verification: scene-length and subsection unit tests pass;
the production Analysis PTY verifies the visible scene-length report; strict
terminal Clippy, formatting, PTY Python syntax and `git diff --check` pass. No
T4, UAT package, or human acceptance is claimed. Continue the remaining #102
reports and Beta 1 backlog; human acceptance of analytics is still open.

## 13 December 2026 — Analysis reports location transitions

Issue #102's Locations branch now separates changes within each scene from
changes between adjacent manuscript scenes. Reports use the existing start/end
location fields and canonical scene order, identify denominators, and count
unassigned endpoints separately rather than treating them as named locations.
The split-pane labels are compact enough to remain readable in the production
terminal.

Focused evidence: a calculation test covers two within-scene routes, a
between-scene route, unchanged locations and unassigned boundaries. The
production Analysis PTY expands Locations > Transitions and verifies actual
zero-change and unassigned counts in its three-scene fixture. Both tests pass;
strict terminal Clippy, workspace format, PTY harness syntax and diff checks
pass. No T4 or human acceptance claimed. Remaining #102 analysis/report scope
is still open.

## 13 December 2026 — Analysis reports character appearance timelines

Issue #102's Character branch now includes first/last manuscript appearance
and longest internal absence for every defined character, including characters
with no recorded presence. Calculations use canonical manuscript scene order;
POV, major, minor and off-camera associations count as presence, while
Mentioned-only links are explicitly excluded. Results are compact in a split
terminal pane and retain first/last and gap endpoints on separate lines.

Focused evidence: deterministic calculation test covers off-camera presence,
mentioned-only records, absent characters and an internal one-scene gap; the
production Analysis PTY creates a synthetic novel with overlapping character
appearances, expands Characters > Timeline, verifies the rendered results,
continues through CSV export and heatmap drill-down. Both targeted tests pass;
strict terminal Clippy, workspace formatting, PTY Python syntax and diff checks
pass. No T4 or human acceptance is claimed. The remaining #102 report families,
configurable definitions, series timelines and export formats remain open.

## 13 December 2026 — pane maximise/restore retains independent editor viewports

The production split-pane workflow exposed a real Alpha 110 defect: drawing a
resized focused editor pane called `ensure_editor_cursor_visible()`, which
overwrote a deliberately scrolled pane-local viewport during maximise/restore.
Rendering now updates editor dimensions without mutating the saved scroll
position; normal editor movement continues to keep the caret visible. The
production PTY sends the approved physical `Ctrl+\\`, release, `M` sequence to
maximise and restore two independently scrolled views and verifies both
rendered marker rows return to their exact prior locations.

Focused verification: `cargo test -p writers-ide-terminal --test pty_smoke
split_panes_keep_independent_scroll_positions_through_the_real_view_menu
-- --exact --nocapture` passed (1/1, 22.90 s); workspace formatting,
warnings-denied terminal Clippy, PTY Python syntax and `git diff --check` pass.
This is automated evidence only; Alpha 110's pane-maximise human acceptance
remains open. No T4 suite or new UAT package was produced. Continue with the
remaining Beta 1 analytics and author-workflow requirements.

## 13 December 2026 — Analytics browser now has expandable report branches

The existing Analysis category/results browser now supports pane-local,
expandable subcategories. Right expands a selected category; Left collapses the
branch or returns from a subcategory to its parent. Up/Down navigates the
outline; PageUp/PageDown scrolls the selected result set. Character reports are
split into Coverage, Scene participation and Interactions; plot reports into
Plotline coverage and Progression gaps; structural budgets and writing
activity likewise receive report subcategories. Selecting a subcategory filters
the right-hand results while parent selection retains the complete category.
Expansion state belongs to each pane and is included in session restoration.

Focused evidence: hierarchy/result grouping unit test, session-restoration unit
test, and production Analysis PTY (1/1, 22.93s) that expands Characters,
selects Scene participation, verifies the filtered heatmap results, collapses
the branch and continues navigating other reports. Strict terminal Clippy,
formatting, Python syntax and diff checks pass. No T4 or human acceptance is
claimed; #102 still needs broader report coverage, drill-down, saved report
definitions and acceptance.

## 12 December 2026 — character analytics now gives percentages and denominators

Character coverage previously showed counts but did not state each character's
share of scenes or scene words. The report now displays both percentages using
the manuscript-wide scene and word denominators, retains role counts, marks
zero-coverage characters as 0.0%, and reports the share of scenes without
character associations. Percentages explicitly overlap when a scene has
multiple character associations; zero denominators display `n/a`.

Focused verification: character coverage unit test (1/1) and production
Analysis PTY (1/1, 7.47s) pass, with the PTY asserting the visible character
coverage report. Strict terminal Clippy, formatting, Python syntax and diff
checks pass. No T4 or human acceptance is claimed. Continue #102 hierarchical
navigation, additional analysis coverage and drill-down work.

## 12 December 2026 — publication heading/contents workflow made discoverable and verified

A production PTY journey found that `compile.publication-presentation` and
`compile.selected-item-presentation` were registered but absent from the
curated Publish and Outline menus. Added the profile controls to Publish and
the selected-item override to Outline. The PTY now edits a named profile from
Publish, suppresses Section and Scene headings, preserves Chapter headings,
enables the contents page, then sets one selected Scene to Show while omitting
that Scene from the TOC. It compiles Markdown and verifies the real output:
hidden Section heading with a TOC entry, visible Chapter heading, visible
per-item Scene override without a TOC entry, and unchanged Book metadata
substitution. Existing unit coverage confirms immediate save and reopen of
profile settings.

Verification: production PTY `publish_menu_creates_and_runs_compile_configuration_in_a_real_pty` passed (1/1, 30.12s); menu registry/visibility unit tests passed (1 each); targeted publication persistence test passed (1/1); strict terminal Clippy, formatting, Python syntax and diff checks pass. This is automated evidence only; Alpha 110 human acceptance remains failed pending retest. No full T4 was run.

## 12 December 2026 — empty-project outline shortcut regression aligned with approved presentation

The empty-fiction production PTY journey for chapter/section/scene shortcuts
was failing before it reached the shortcut assertions because a shared helper
still required the superseded separate Included/Excluded Scene Cards layout.
Updated the helper to require the current unified `Outline · Scene Cards`
presentation instead. This preserves the actual keyboard checks in both Scene
Cards and Outline and keeps the rejected split inclusion layout from silently
becoming the test contract again.

Focused T2: `cargo test -p writers-ide-terminal --test pty_smoke outline_insertion_shortcuts_work_in_cards_and_outline_from_an_empty_fiction_project -- --exact --nocapture` passed (1/1, 9.21s). Python syntax, workspace formatting and `git diff --check` pass. This is a test-contract correction, not a product-code change or human acceptance. Continue with remaining Beta 1 author workflows.

## 12 December 2026 — Alpha 115 exploratory UAT checkpoint

Packaged the exact pushed source revision
`f0d01ff65dbd1404067886b8dc2d84fc53026bc5` as
`test-builds/alpha-uat-115-f0d01ff`; `test-builds/current-test` points to it.
Run `test-builds/alpha-uat-115-f0d01ff/run.sh` to launch. The package was built
from an isolated source archive with fresh committed synthetic fixtures. The
build, sample database checks, startup chooser, sample opening, clean exit,
diagnostic launcher, Ctrl+Backslash pane create/restore journeys, manifest and
checksum verification passed. This is an exploratory snapshot; full T4 and
human acceptance have not been completed.

The bundle includes the location analytics report, Analysis CSV export, Book
metadata variable compile path, and the updated paragraph indentation PTY
expectation. Alpha 110's human rejection remains open pending author retest of
Book-root insertion/collapse, structural metadata, budget allocation, compact
mnemonic labels and visible paragraph indentation. The complete generated
checklist is in the bundle's `UAT-CHECKLIST.md`.

Post-publication retention succeeded without deleting any package. Alpha 111
and 112 cleanup remains deferred because their preserved author-data copies
fail checksum verification; Alpha 89 is incomplete and remains unmanaged.
Missing historical registry paths are reported without action. Do not bypass
these safeguards or remove those directories until their contents are
independently verified.

## 12 December 2026 — paragraph indentation PTY acceptance repair

The focused Format-menu PTY previously proved that Indent Paragraph dispatched
and saved, but its storage assertion expected a literal tab. That contradicted
the implementation's nonbreaking-space representation, which avoids Markdown
code-block semantics. The test now compares actual rendered terminal columns
before and after the menu operation and requires a four-column shift; after
Save/Quit it verifies the four nonbreaking spaces persisted. The stale tab
expectation is corrected.

The production PTY passes (1/1), along with formatting and harness syntax
checks. The existing renderer unit check also verifies displacement, unindent,
reopen and compiled Markdown semantics. This addresses automated evidence for
the reported formatting defect; Alpha 110 human acceptance remains failed and
requires retest. No full T4 was run.

## 12 December 2026 — location coverage analysis

The Analysis browser now includes a Locations category. It reports each
defined location's distinct scene count and associated scene-word count against
explicit manuscript-scene and total-scene-word denominators, plus scenes with
no location. A scene with the same start and end location counts once. The
production PTY checks a shared Harbor across two scenes, a defined but unused
location, the unassigned scene, and visible denominators. The initial PTY
expectation exposed text clipping in the narrow result pane; report headers
were shortened to keep both denominators visible, then the PTY passed. The
focused unit and production PTY pass, as do strict terminal Clippy, formatting,
Python syntax and diff checks. No T4; remaining analytics work is still open.

## 12 December 2026 — Book metadata compile substitution acceptance

The existing production Publish > Compile Configuration journey now seeds a
Book-scoped `cover-artist` custom field, places `<$cover-artist>` in manuscript
prose, runs the Markdown compile through the author menus, and verifies the
output contains `Alfred Artist` and no unresolved token. It also reopens the
project and confirms the canonical manuscript still contains the original
token. The production PTY passes, as do strict terminal Clippy, formatting and
diff checks. This verifies the core #115 workflow automatically; human UAT
remains necessary.

## 12 December 2026 — Beta analytics location coverage

Added scene and word coverage by location to the navigable Analytics reports.
The report uses the existing analysis dataset and location registry, counts
each location at most once per scene even when it is both start and end, and
states both denominators plus scenes without locations. The production PTY
checks shared, unused and unassigned cases and confirms that the split-pane
labels remain visible. Focused unit and PTY (1 each), strict terminal Clippy,
formatting, harness syntax and diff checks pass. This is an incremental #102
capability; comprehensive analytics, hierarchical subcategories, saved report
definitions and human acceptance remain open.

## 12 December 2026 — Analysis CSV export checkpoint (working tree)

Analysis now has an author-facing **Export Analysis Report as CSV…** menu
command. It writes the full current analytics report as UTF-8 CSV beneath the
project's `exports/` directory, quotes commas/quotes/newlines, uses a
non-overwriting temporary-file publication, and syncs the file and directory.
A production PTY exposed that command registration alone did not make the
command visible; adding it to the Analysis common menu entries fixed the
workflow. The corrected PTY opens Analytics from the author menu, exports,
reads the file back, and verifies the plotline coverage row.

Verification: CSV escaping unit test (1), production PTY export workflow (1),
format check, terminal all-target Clippy with warnings denied, Python harness
syntax and diff checks pass. This is targeted verification, not T4. CSV export
currently exports all report rows as Category/Result; it
does not yet provide configurable/saved report definitions or CSV field
schemas. No human acceptance is implied.

## 12 December 2026 — Stale-focus recovery input guard

Pane recovery previously selected a registered fallback pane, but the normal
render loop could perform that repair before the next key reached `handle()`.
The handler's stale-identity check alone therefore did not prove that the next
physical key would be discarded. `PaneStates` now records a one-key guard when
it repairs stale runtime focus; the input dispatcher consumes that key before
command or editor routing. An explicit focus operation clears the guard. This
prevents a character intended for a missing pane from being applied to the
fallback document, while preserving ordinary pane-close focus behavior.

The regression now draws after injecting stale focus, then sends the edit key
through the real dispatcher and verifies neither document changes. The pane
registry test also verifies one-shot guard consumption and explicit-focus
clearing. Both targeted tests pass. No T4 was run and human acceptance remains
open.

## 12 December 2026 — Analysis category browser checkpoint

After the Alpha 114 packaging follow-up, Analysis now presents a navigable
category list and selected report results instead of one flat report. The
category selection is held in the current pane's selected-item state, and
switching into Analysis resets that view's selection and scroll without
changing manuscript selection. Categories cover Overview, scene status, POV,
characters, plots/subplots, structure/budgets, custom metadata, chronology and
writing activity. Up/Down selects categories; PageUp/PageDown scrolls report
results. Existing calculation rows remain the data source, including explicit
denominators and overlapping-association semantics.

Evidence: the `analytics_browser_groups_report_rows_without_losing_category_content`
unit test passes; the production PTY journey navigates through status, POV,
character, plot, budget and custom-metadata categories and checks the rendered
results; `cargo clippy -p writers-ide-terminal --all-targets -- -D warnings`,
formatting, Python syntax and diff checks pass. No T4 was run and human
acceptance remains open. The GitHub API was unavailable when trying to read or
update #102. This is a partial #102 implementation: expandable subcategories,
drill-down to contributing manuscript items, configurable/saved reports and
CSV export are still required. Existing flat calculations and reporting
coverage must be preserved while those are added.

Analysis result rows are now keyboard selectable in the result pane. Enter on
a per-scene Character Heatmap row opens that scene in the same focused pane;
the result is resolved only when exactly one current scene title matches, and
ambiguous duplicate titles are rejected rather than opening an arbitrary
document. Aggregate rows give a clear no-direct-target message. The production
PTY journey now navigates report categories, selects the First scene heatmap
row, opens it, and checks its manuscript prose. Focused analytics unit tests
(9), the production Analysis PTY, strict terminal Clippy, formatting and diff
checks pass. This remains a partial analytics workflow, not completion of
#102's subcategories, report configuration/export or broader drill-down.

## 12 December 2026 — Alpha 114 and safe retention follow-up

Alpha 114 is the current exploratory UAT snapshot, built from exact pushed
revision `57c6efb6222a0d62224161670f5047770f5a3194`. Its immutable bundle is
`test-builds/alpha-uat-114-57c6efb`, and `test-builds/current-test` resolves to
that bundle. Manifest/checksum verification and the package's targeted build,
startup, sample-project and pane smoke evidence passed. This was not a full T4
run; human acceptance is pending.

Post-publication retention initially reported a checksum mismatch while
preserving mutable data from Alpha 111. No package was deleted. This indicates
that existing author data may have changed during preservation or differs from
an earlier preservation copy; its cause is not established. The retention
helper now treats an unverifiable preservation copy as deferred cleanup,
retains that source package and reports the reason instead of failing the
already verified package or risking data loss. Alpha 111–114 therefore remain
present until safe preservation can be verified. Alpha 89 remains unmanaged.
The package-state regression suite passes (13 pass, one skip because its
historical Alpha 107 fixture was retired under retention; fresh generated
fixtures are exercised by package smoke verification). Do not manually delete
the deferred Alpha 111 package or alter its preservation data without
establishing their contents.

## Alpha 110 follow-up — Book-root author workflow

The latest author clarifications on #105, #106, #112 and #114 were reviewed.
The scope remains a single Book root, direct Book children and the approved
Section/Chapter/Scene parent matrix; multi-book/series outlining remains
deferred. The report that Book-level insertion/movement and Book/Section
collapse were unusable is now covered by a production PTY journey that selects
the Book, inserts a direct Scene from the Outline menu, moves a Chapter to the
Book root with Move To, collapses/expands the Book and Section, then saves,
quits and verifies the persisted parent identities. The test also caught and
prevented a duplicate Outline row for a positioned Book Scene: such scenes are
rendered under Book children and are no longer repeated by the legacy
unplaced-scene fallback.

The new journey and the prior Book/Section insertion workflow pass. This is
automated production-terminal evidence; Alpha 110's human rejection remains
valid pending author retest. Menu mnemonic presentation and actual rendered
indentation already have focused checks from earlier increments. Structural
metadata has existing shared typed-owner and Book/Section/Chapter persistence
coverage, but the alpha report's inspector discoverability and metadata filter/
report acceptance still need an author-facing production workflow. Latest
GitHub comments confirmed these requirements and hierarchy boundaries.

Follow-up implementation now presents custom values directly in the Book,
Section and Chapter inspector rows and aligns the selected detail row with its
editor command. The synopsis summary keeps multiline text in one logical field
row, preventing it from shifting the custom metadata control out of focus.
A second production PTY creates separate author-defined fields from the Section
and Chapter inspectors, edits both values, checks the displayed values, then
reopens the project and verifies owner-scoped definitions and values. This
journey passes. The Outliner renders applicable structural values in its custom
columns. Saved Scene Queries now accept Book, Section and Chapter fields and
match scenes through the applicable structural owner ancestry; the production
PTY creates a Section-scoped query, applies it through the Outline menu, and
checks both matching descendants and an unrelated branch. This workflow and
the storage query/reopen tests pass. Analysis now reports custom-field set and
unset counts and value distributions per applicable owner type, with explicit
denominators; a production Analysis PTY verifies the author-facing report and
a focused test verifies a Chapter-only denominator. The hierarchical analytics
browser and analytics drill-down remain outstanding. Structural fields can now
be renamed, recoverably removed and restored from the selected-item inspector;
the production PTY exercises that full lifecycle for a Section field and
verifies the renamed value after reopening.

**Current implementation revision:** `7732c18` (`master` / `origin/master`,
12 Dec 2026). Structural query filtering, typed metadata coverage reporting,
and structural field create/edit/rename/archive/restore are pushed. Attempts to
post the corresponding #112/#102 evidence failed because GitHub API access was
unavailable; retry when connectivity returns.
Alpha 113 is packaged from earlier exact revision
`01d70b6` at
`test-builds/alpha-uat-113-01d70b6`; `current-test` points to it. Package
integrity, synthetic database checks, startup/sample-open/clean-exit, pane and
diagnostic smoke checks passed. Targeted hierarchy/budget PTY, focused #102
tests, strict Clippy, formatting and diff checks pass. Full T4 was not run and
human acceptance is open. Alpha 112 is preserved as a prior immutable package.

## Follow-on #105 — Book target dialogue and editable numeric field

The new production PTY hierarchy workflow reproduced a user-facing gap that
storage tests could not catch: Outline > Set Planned Words rejected the
selected Book, although the save handler already supported Book targets. The
prompt now accepts Book as well as Section/Chapter and reads the existing Book
target. The same workflow found that mode `Q` numeric prompts bypassed the
single-line field editor, making Ctrl+A, cursor movement and clipboard editing
unavailable. Planned-word entry now routes through the shared single-line
editor, retaining Enter to save and Esc to cancel.

The production PTY creates a Book, Section and three Chapters, sets a 52,000
Book and Section budget, overrides Chapter 1 to 8,000 using Ctrl+A replacement,
then explicitly saves/quits and reopens. It verifies the manual target and
22,000 calculated targets on the other two Chapters. First runs exposed the
Book rejection and append-only input; the corrected end-to-end journey passes.
Strict terminal Clippy, formatting, harness syntax and diff checks pass; the
existing storage equal-distribution/remainder test is also rerun for this
increment. Alpha 112 predates this fix. No T4 was run. Human acceptance remains
open.

The next packaging checklist template now includes Book/Section/Chapter budget
editing, Ctrl+A input replacement, compact colored top-level mnemonics,
independent heading/TOC compilation checks, and status/POV/budget analytics.
Alpha 112 remains immutable with its earlier checklist.

## 12 December 2026 — Alpha UAT 113

The independent packager fetched and built exact pushed source
`01d70b6e3a0adc803f18dfcdfddc7bef4b3ef58c`. Clean isolated workspace release
build completed in 4m15s. Sample DB integrity, checksum/relocation, launch and
sample open/clean exit, pane prefix and production diagnostic sidebar smoke all
passed. The immutable checklist now adds the #105 Book/Section/Chapter budget
journey, Ctrl+A text replacement in the budget dialogue, compact top-level
mnemonics, independent heading/TOC output and visible status/POV/budget
analytics checks. No full T4 or human acceptance is claimed. Retention kept
Alpha 111–113 and removed Alpha 110 only after successful package verification;
incomplete Alpha 89 and unavailable registered paths were left untouched.

## 12 December 2026 — Alpha 110 corrective implementation checkpoint

The post-Alpha 110 correction is committed and pushed as `be8bb60`, based on
`3548546`. The
selectable Book root now has visible Outline-menu guidance for creating direct
children, moving items to Book root, and collapsing/expanding the Book. Root
collapse is pane-local and restored with the workspace; Section collapse is
also covered. Direct Book-level Scene creation/compile, Section/Chapter
creation, and branch movement to Book root have targeted terminal tests.

The existing typed custom-field system and hierarchical budget implementation
from `3548546` were verified in this checkpoint: all 44 `story-document` tests
and 87 `story-app` tests pass. The focused Outline workflow creates an
author-defined Book field applicable to Book/Section/Chapter, edits the Book
value through the Outline inspector, and verifies all three owner values after
reopen. Scene values remain supported by the same owner-scoped infrastructure.

The publication profile dialogue exposes separate Section/Chapter/Scene heading
visibility and TOC inclusion; selected-item overrides remain independent. Its
focused workflow persists settings across reopen. Menu roots now omit redundant
Alt labels and color the effective mnemonic (including the `o` in Format).
Paragraph indentation now renders as actual four-cell horizontal displacement,
survives reopening, and is present in compiled Markdown. The Spell Check footer
also names its action keys when a short pane clips the detailed controls.

Verification: `story-document` 44/44; `story-app` 87/87; focused terminal
Book-root insertion, Book/Section collapse and session restore, branch Move To,
rendered indentation/save/reopen/compile, publication visibility/TOC, custom
metadata, and shared-document undo/view-state tests pass. Production PTY
`production_pty_structural_insert_preserves_unfocused_outline_selection` passes
after separating its pre-move insertion-order assertion from the subsequent
Move Item Earlier assertion. Strict affected-target Clippy, formatting and
`git diff --check` pass. No full T4 run or UAT package was performed. Human
acceptance remains open.

The same production workflow now also reproduces the exact wrong-target
scenario with a synthetic manuscript in Pane 1 and two external sources:
from Pane 2 it opens the second file, verifies Pane 2 now displays that file,
Pane 1 still displays the original manuscript, and no third pane exists.
It then copies the external text across panes and verifies persistence after
reopening. This targeted T2 journey passed (1/1, 137.76 s). The test locates
the fixture through the browser's displayed selection and does not rely on
private UAT files. This establishes the route on Linux PTY, not the author's
Windows Terminal/SSH environment.

GitHub comment reads for #105, #106, #112 and #114 were attempted but
`api.github.com` was unreachable. This increment was checked against the
author-provided Alpha 110 requirements and checked-in approved decisions. Do
not claim the latest remote comments were reconciled. Previously recorded
full-terminal-suite failures have not been rerun as a complete suite; retain
that limitation for the next coherent T4 checkpoint.

Alpha UAT 111 was subsequently packaged and verified from exact pushed source
`a6e60bf7e7435fbb85826b6ada36c6e6702b4e92` at
`test-builds/alpha-uat-111-a6e60bf`; `current-test` points to it and the
managed successful packages are 109–111. Isolated offline release build,
sample database integrity, checksums before/after relocation, launch/sample
open/clean exit, pane-prefix create/restore and diagnostic-sidebar PTY smoke
passed. The package is exploratory: T4 was not run and human acceptance is
pending. Its checklist includes Book-root hierarchy, movement, insertion,
metadata, indentation, publication, and UAT 104 regression retests. It clearly
marks hierarchical analytics/drill-down/configurable reports/CSV as
outstanding. Alpha 108 was removed only after Alpha 111 passed verification;
incomplete Alpha 89 and missing historical registration paths were left
untouched by the safe retention manager.

## Next actions

Continue approved Beta 1 work under #102 and the remaining authoring backlog.
Repeat human acceptance for all
Alpha 110 findings, especially operations inside migrated projects and
publication output fidelity. Do not implement the future #118 Repeat Last
Command/macro suggestion without its separate approval.

## Follow-on #112/#68 correction after Alpha 111

The first Outliner-column acceptance regression after Alpha 111 showed that
custom fields could be edited on the Book, Section and Chapter, but the Book
row rendered only its title and structural rows rendered only planned
words/synopsis. The Outline projection now resolves owner-scoped typed custom
values for Book, Section and Chapter rows, including aggregate Custom Metadata
and individual custom-field columns. It reuses the existing custom-field
applicability/value service. The focused workflow creates a
Book/Section/Chapter-applicable field and edits Book, Section and Chapter
values through the Outline custom-metadata selector, then reopens the project
and asserts each value in the rendered Outliner projection. The initial test failed
on the Book row and exposed the missing render branch; after correction, the
targeted test and warnings-denied terminal Clippy, formatting and diff checks
pass. The correction is pushed as `3170b73`. No PTY/T4 or new package was run
for this follow-up; human acceptance
remains open. Custom metadata filtering and analytics across structural owners
remain incomplete and are not claimed as implemented by this correction.

## Follow-on #102 — scene status distribution

The Analytics report now includes per-status scene counts and percentages, with
an explicit denominator and project-configured status labels. This is a
read-only calculation; the production Analytics menu journey verifies the
rendered report alongside the existing plot/character overlap metrics. A
focused test checks exact 1/3 counts, 33.3% rounding, and the empty-manuscript
case. Targeted production PTY and unit tests, warnings-denied terminal Clippy,
formatting and diff checks pass. The hierarchical analytical browser,
structural statistics, configurable report definitions, exports and full #102
scope remain outstanding. No T4 or package was run for this increment.

Follow-on #102 adds a read-only POV distribution: each POV character's scene
count/percentage and scenes without a recorded POV, with a stated all-scene
denominator and deterministic one-decimal rounding. Unit tests cover two POV
characters, an unassigned scene, and the empty project. The production Analytics
menu PTY checks the rendered figures. Targeted tests, strict terminal Clippy,
formatting and diff checks pass. Hierarchical browsing, drill-down,
configurable reports and export remain outstanding; no T4 or new package was
run.

## Follow-on #102 — hierarchical word-budget progress

The author-facing Analytics report now includes a Book-to-structure progress
tree. It aggregates actual prose words from scene documents and structural prose
units through their owning Section/Chapter ancestors, then compares each level
with the existing manual or calculated allocation. Book totals include both
direct Book-level Scenes and prose nested below containers. Unsaved scene and
prose-unit counts use the currently displayed editor buffers. The feature uses
existing structural placement and word-budget services; it does not create a
second budget model.

Verification: a focused unit workflow creates a Book, Section, Chapter, two
Scenes at different levels, assigns manual and calculated targets, saves text,
and checks exact aggregate counts and allocation labels. The production
Analysis > Writing Progress PTY journey now also asserts visible Book,
Chapter and Scene budget rows alongside plot, character, status and POV
coverage. Both tests, strict terminal Clippy, formatting and diff checks pass.
This is report coverage only; the hierarchical analytics browser, scene
drill-down, configurable reports and CSV export remain outstanding. Full T4
and human acceptance have not been performed.

## 12 December 2026 — Alpha UAT 112

The independently generated Alpha 112 bundle was built by
`tools/build_latest_uat.sh` from pushed source `a42426654e6848bf6f560f9bd54a66afd8ca2380`.
The cold isolated release build took 5m38s; packaged launch/sample-open/clean
exit, checksums before/after relocation, sample database integrity, pane-prefix
and diagnostic-sidebar PTY smoke all passed. It is an exploratory snapshot,
not a T4-verified release or human-accepted build. The package procedure safely
retained the three most recent successful bundles and deferred deletion of the
incomplete Alpha 89 and unavailable historical paths. Its checklist has no
specific word-budget/menu-mnemonic/heading-output steps, noted for the next
package checklist revision.

The attempt to fetch new comments on #105, #106, #112 and #114 again failed
because `api.github.com` was unreachable; the public issue pages were also
unavailable to the browser tool. This increment follows the author-provided
Alpha 110 requirements and repository-approved decisions; remote comment
reconciliation remains pending connectivity.

## Follow-on work after Alpha 110 — outline and publication UAT corrections

The current uncommitted increment addresses three Alpha 110 findings and the
approved publication controls: Book-root expand/collapse is now per-pane state
included in session restoration, and the Outline cache key includes that state
(the stale projection was why collapsing appeared ineffective). Publication
profiles now expose named controls for Section/Chapter/Scene heading defaults
and the independent contents page; a selected Section, Chapter or Scene can
override heading visibility (Inherit/Show/Hide) and TOC inclusion. Profile
updates use validated atomic writes. The menu bar keeps its Alt bindings but
uses compact labels and highlights the effective mnemonic in blue. Paragraph
indentation now uses non-breaking spaces to avoid Markdown interpreting a
leading tab/four-space run as code; a TestBackend assertion checks the actual
four-cell horizontal displacement and save/reopen. Root collapse is tested
through the terminal key handler and workspace restoration.

Targeted tests completed so far: publication controls, Book root
collapse/session restore, existing Chapter collapse, existing menu layout and
paragraph rendered columns/save-reopen. `story-document` full-crate tests are
running; no full T4 was started. Human acceptance for all new behavior remains
open. Alpha 110 predates this increment and must not be represented as
containing these changes. GitHub API reads failed with a network connectivity
error in this session, so newer issue comments were unavailable beyond the
author-provided UAT 110 message.

Next: complete the paragraph compile/output check; run affected terminal and
app tests plus strict Clippy/formatting; review root insertion/movement through
the menu and direct key routes; commit and push this correction set. Then
continue the approved Beta 1 work, with comprehensive hierarchical analytics
under #102 as the next large feature workstream. Full T4 and final human
acceptance remain release gates.

## Follow-on implementation — typed structural metadata, word budgets, compiler variables

Work in progress from Alpha 110 adds schema 62 custom metadata ownership for
Book, Section, Chapter and Scene, and schema 63 hierarchical word-budget modes.
Typed custom values now share the existing custom-field definitions and
applicability system. The Outliner selected-item panel can edit custom
metadata for the selected structural owner; custom fields can apply to
multiple structural entity kinds. Numeric Outliner presentation sorting now
reorders Scene rows within their existing mixed-hierarchy slots without
changing canonical manuscript order. The focused View menu derives its
Scene-Cards/Outline toggle label from the registered focused pane.

Book custom metadata is loaded into the existing compile metadata context.
`<$field-name>` variables resolve from that canonical Book metadata during
compilation; an app-level test confirms the source is not mutated and the
value survives reopen. Hierarchical budget calculation preserves manual
allocations, equally distributes the remaining integer budget deterministically,
recalculates descendants, and reports over-allocation in its result summary.
The selected Book/Section/Chapter/Scene target controls identify manual,
calculated and unallocated values.

Verification at this checkpoint: `cargo test -p story-storage` passes 166/166;
`cargo test -p story-app` passes 87/87. Focused story-document compiler
variable test passes. Its full 42-test crate run had one unrelated transient
failure: a test could not execute its freshly created Pandoc mock (`ETXTBSY`);
the same test passed on isolated rerun, and the full document crate has not
been repeated. Terminal's focused pane-context test passes; production PTY
custom Outliner-column persistence and custom numeric sorting pass. Strict
Clippy for core, storage, document, app and terminal, formatting, Python
syntax and `git diff --check` pass. Full T4 was not run.

Migration-test fixtures now remove schema-62/63 additions before replaying
historical migrations. This corrected the initial 7 storage failures caused
by duplicate budget columns and missing archive fixtures; the complete storage
suite is green after the correction. These are test-fixture changes, not a
change to project migration behavior. No new UAT package was created here.

Next implementation priorities remain the approved v1.0 scope: complete
hierarchical word-budget author workflows and persistence through all
structural operations; add independent per-item publication heading and TOC
controls using existing compile/profile infrastructure; then complete the
hierarchical analytics browser and report requirements under #102. Remaining
T4 release verification and human UAT acceptance are still open.

## Current checkpoint — 12 December 2026 (Alpha 110 packaged)

Alpha UAT 110 has been built and verified from exact pushed source revision
`d2abde6b5afb2725612764f70610cc22d354369f`. Package:
`test-builds/alpha-uat-110-d2abde6`; launch with
`./test-builds/current-test/run.sh` (`current-test` resolves to Alpha 110).
Its manifest, verification record, author checklist and known limitations are
inside the package. Locked release build, sample DB integrity, package hashes,
startup/sample-open/clean-exit, pane create/restore and diagnostic-sidebar
smoke checks passed before and after relocation. Full T4 was not run; the
earlier terminal unit result of 682 passed, 21 failed, 4 ignored remains
unclassified as a whole and was not rerun at this packaged revision. Alpha 110
is exploratory; human acceptance is pending. For its new bulk outlining
workflow, use Outline > Insert Multiple Items, set Quantity to 20 and Scenes
per chapter to 3, then verify names, order and parentage after reopening.

Retention is now verified: managed successful packages are exactly Alpha 108,
109 and 110; `test-builds/current-test` points at 110. The old incomplete
Alpha 89 bundle was inspected and removed only after its sole unique
LibreOffice profile file was checksum-copied to
`test-builds/preserved-uat-data/retired-uat-preferences-and-diagnostics/`.
Its preserved file hashes are recorded in `PRESERVED-SHA256.json`.
Author-created data from Alpha 105 and
106 remains under `preserved-uat-data`. No package or author data was pruned
to make room for the successful build.

Bulk hierarchical creation (#109) is implemented and verified by storage and
production PTY tests. Continue the approved v1.0 backlog with typed custom
metadata at every structural level (#112, #68), hierarchical word budgets
(#105), canonical Book metadata/compiler substitution (#115), publication
heading/TOC controls (#105, #93), and remaining analytics (#102). Keep all
human acceptance gates open. Do not describe Alpha 110 as Beta-ready or as a
full regression pass.

### Pushed follow-on — transactional bulk Chapter/Scene generation (`c911ffa`)

The next #109 increment adds an optional Scenes-per-Chapter count and Scene
name pattern to Outline > Insert Multiple Items. One operation can create 20
numbered Chapters with three Scenes each. Storage prepares all empty Scene
files, inserts the Chapter hierarchy and 60 placed Scenes in one SQLite
transaction, and removes prepared files on a failed validation/write. The
production PTY opens the author-facing dialogue, generates 20 × 3, saves and
quits; reopened storage verifies each Chapter, its three ordered Scenes and
parent identity. Focused storage test passes; full story-storage suite 164/164
and story-app suite 86/86 pass. The prior single-level bulk-insert PTY and unit
test also pass. Strict Clippy, formatting, Python syntax and diff checks pass.
Committed and pushed to `origin/master`; it is not yet included in a UAT
package or human-tested. Alpha 109 remains immutable and is based on the
previous revision. Package a later checkpoint when the normal interval or a
coherent UAT milestone is reached.

## Implementation checkpoint — 12 December 2026 (Alpha 109 source)

Implementation commit `72e037ccd533eac70d1643b0a7176e8ebe06fbf8` is pushed to
`origin/master`. It completes the approved #105/#111/#113/#114 hierarchy steps
and adds the focused-pane wrong-document safeguard requested during this
checkpoint. Schema 61 stores active Book-level Scenes in the same positional
space as root Sections and Chapters; no placement row still means genuinely
unplaced. Structural containers can contain prose and children, Sections can
nest under Chapters, and Scenes remain leaves. Storage, app, Outline and
compiler ordering retain stable identities and canonical text. The terminal
renders one selectable Book root and directly creates Book-level Scenes.
Cross-parent movement retains descendants, direct prose, metadata and Scene
identity. Scene Cards now show one hierarchy with per-item inclusion state.

The focused identity guard repairs an invalid registered-pane ID, displays the
recovery, and discards the key event which encountered the invalid ID. A
two-document test verifies neither the missing pane's buffer nor the fallback
buffer receives that event. Switching from an editor to Outline selects its
structural context (or a direct Book Scene). Unfocused Outline refresh now
prefers its stable selection key when row positions change, retaining the
matching scroll anchor. Tests that assumed pre-Book-root row counts or a
privileged Pane 1 have been updated to the approved model.

Evidence completed in this increment: storage 163/163; app 86/86; the targeted
compiler interleaving test; terminal regressions for stale-focus suppression,
outline context/selection, independent outline refresh, hierarchy expansion,
conversion, unified Scene Cards and Book-root rendering; production PTY
journeys for Book-root creation/save/reopen, populated Chapter movement across
Sections, Section movement across Chapters, mixed root sibling ordering, and
Scene movement between Chapter and Section all passed on the current worktree.
The production PTY harness was corrected to navigate from the newly selected
Book root and to assert only the moved subtree visible in the viewport; the
storage assertions still verify descendants and content after reopen. Format,
check, strict Clippy for affected crates, Python syntax and diff checks pass.
Full T4 has not been run.

A full terminal unit suite earlier in this increment reported 682 passed, 21
failed and 4 ignored. The first targeted review confirmed that several failures
were stale expectations for Book-root row counts, Chapter→Section compatibility,
unified Scene Cards and Pane 1's equal lifecycle; those relevant tests have
since been corrected and individually pass. Other failures remain
unclassified. The package known-limitations file records the full list and
clearly states that the 21-result run has not been repeated at the final
revision. Do not describe this as a full green regression.

Alpha UAT 109 was subsequently packaged from exact source
`11209c81257c20df2479f671a2c3ad67e77f162b`; its verification evidence and
package limitations are in the immutable bundle. Human UAT 109 acceptance is
open.

Latest pushed revision: `11209c8` (documentation checkpoint for packaged
Alpha 109); feature implementation revision: `72e037c`.
Earlier, `046c40a` added `fingerprint_source_tree_with_limits`, which caps
loose Scrivener source trees at 100,000 files, 200,000 total entries,
nesting depth 256, and 2 GiB, enforcing declared file sizes and bytes actually
read. Focused regressions reject file-count, entry-count, depth and total-byte
overages. `story-import` passes 47/47, strict all-target Clippy, formatting and
diff checks. The change is pushed, but no full T4, UAT package or human
acceptance has occurred.

Latest pushed commits: `3c6515f` (bounded import reads), `0b47ddf`
(Keybinding Manager grouping), `c705cad`
(file-browser clipboard paste), `b4d4288` (discoverable Keybinding Manager
shortcut assignment), `62d9660` (explicit,
cancellable Save As folder creation) and
`5f16d40` (mixed Section/Chapter sibling movement). Their
production PTY journeys and adjacent hierarchy journeys pass; strict terminal
Clippy, formatting and diff checks passed at the time of each commit. No T4
suite, UAT package or human retest has been performed for these changes.

Pushed increment `3c6515f` addresses #117 archive-import resource limits: source
files are capped at 512 MiB; ZIP archives at 100,000 entries, 256 MiB per
expanded member, 2 GiB total expanded data, and a 2,000:1 maximum compression
ratio. ZIP preflight checks the central directory before parsing; member reads
also enforce a streaming byte limit instead of trusting declared size. Bounded
file readers cover imported manuscript bytes and Scrivener XML/text helpers.
The entire `story-import` crate passes 45/45 tests, strict all-target Clippy,
formatting and diff checks. Evidence is on #117 comment `7640621829`; no
production UAT or T4 was run. Continue with the remaining P0 pane and approved
hierarchy work.

The #108 Keybinding Manager discoverability correction is committed as
`b4d4288`:
Enter/Right starts assignment, the capture panel displays chord/context and
save/cancel instructions, and title-case search accepts shifted characters.
Verification is green: five focused manager unit tests, two manager-related
production PTYs, and the explicit full search → select New Chapter → assign
Alt+K → invoke → create → save → reopen workflow; strict Clippy, formatting and
diff checks pass. The keyboard test is Linux PTY evidence only; Windows
Terminal/SSH delivery and human acceptance remain open. No UAT package or T4
run was produced. Do not treat this correction as resolving the author's
original standard-shortcut transport failure. Evidence was posted to #108 in
comment `7639872888`.

A follow-on for #108 groups command search results by derived task
group and fixes the command taxonomy so Outline commands appear under
Manuscript Structure instead of Other Commands. Group headings are skipped by
arrow selection. The production keybinding PTY verifies title-case search,
visible group, assigning and dispatching Alt+K for New Chapter, and save/reopen;
five manager unit tests and both manager-related PTYs pass, with strict Clippy,
formatting and diff checks. It was pushed as `0b47ddf`; evidence is recorded in
#108 comment `7640289044`. It does not change defaults or resolve the author's
host-terminal shortcut failure.

Commit `c705cad` corrects #107 by routing bracketed `Event::Paste` into whichever
file-browser text field is focused, including New Project title, folder name
and path; it maintains the same selection/cursor editing state as typed input
and updates the implicit project-folder name when the title changes. A
production PTY sends the actual bracketed-paste sequence into the New Project
title after Ctrl+A, completes creation and Save As, then reopens the project to
verify exact title, book type and scene prose. The existing typed-title create
and write workflow also passes. Targeted Clippy, formatting and diff checks
pass. Evidence is recorded on #107 and #105 (comments `7640062735` and
`7640063042`). Windows Terminal host clipboard behavior and human acceptance
remain unverified. Continue with the next open authoring blocker.

The latest issue review covered current open issues and the new UAT/approved
clarifications on #105, #108, #111, #113, #114 and #117, alongside #31 and
#77. The 8 December hierarchy, word-budget, custom metadata/compiler-variable
and heading/TOC decisions remain authoritative. #113's apparent missing scenes
were found under a collapsed Chapter Two; no data loss was confirmed. The
wrong-parent/selection report remains open. New Folder (UAT104-001/108-008)
and chapter-shortcut author failures remain human acceptance gates.

## Pushed checkpoint — safe Save As folder creation (`62d9660`)

Issue #105 UAT104-001/108-008 reported Alt+N immediately creating a directory
from the project-name field, conflating the folder and project names. Alt+N now
opens a separate folder-name dialogue; Enter creates the named directory,
Escape cancels without filesystem changes, and invalid/colliding names remain
visible without overwriting. Save As retains its original project name while
the author selects the new directory. Production PTY verifies cancellation,
no pre-confirmation mutation, explicit creation, navigation and a copied
project that reopens with its manuscript intact. The new journey and existing
populated Save As PTY pass; warnings-denied terminal Clippy, fmt and diff
checks pass. No T4, package or human acceptance. The author retest remains
open.

## Pushed checkpoint — mixed-type outline movement (`5f16d40`)

Outliner Move Earlier/Later now handles mixed structural types among siblings
(for example, moving a root Chapter past a Section), while cross-parent moves
continue to target the next structural item of the same type. This avoids
selecting an intervening container as the destination when moving a Chapter
between Parts. Production PTY coverage verifies visible order in both
directions, then saves/quits and checks persisted order. The new mixed-type
journey and existing Chapter-across-Sections and Section-across-Chapters PTY
journeys pass (3/3). Warnings-denied terminal Clippy, formatting and diff
checks pass. No full T4, package or human acceptance was performed. The initial
simple type-filter removal caused the existing Chapter-across-Sections PTY to
fail, so it was corrected before this checkpoint.

## Current local checkpoint — Section/Chapter conversion with Scenes

The approved hierarchy permits both Sections and Chapters to own Scenes. The
old conversion guard still rejected Chapter→Section conversion whenever
Scenes were attached. Schema 60 replaces the SQLite guards and the storage
validation now allows conversion between these two compatible containers,
while continuing to reject conversion to Group when Scenes exist. Scene
placement, stable identity, and scene text are retained. Duplicating a Section
subtree now also copies its directly attached Scenes; the regression covers
both Section-owned and nested Chapter-owned Scene text. A production terminal
PTY verifies the Section Scene has a new identity, survives close/reopen, and
appears in the duplicated compile output. The upgrade test
recreates the schema-59 trigger, opens through the migration, and checks
conversion and parent identity. The affected `story-storage` crate passed
161/161 before the duplication correction; that correction's focused test,
warnings-denied Clippy, `cargo check`, formatting, and `git diff --check` pass.
No T4, package, or human acceptance was performed.

Latest prior pushed source is `4139222`; the current Scrivener-import correction
is not yet committed. Next, commit and push this bounded migration, then continue the
approved hierarchy work: direct Book children and selectable Book root,
mixed Scene/Section/Chapter sibling ordering, import/analytics/budget
propagation, and their production authoring workflows. The schema-60
migration is an implementation correction, not human UAT acceptance.

Additional local follow-up: project-template validation/export previously
required Scene parents to be Chapters and rejected Sections beneath Chapters.
The existing template save/restore flow now accepts the approved hierarchy and
round-trips a Scene under a nested Section without copying source prose. The
focused story-app test and all 38 story-core tests pass; strict Clippy, checks,
formatting and diff checks pass. No full story-app suite or human acceptance
was performed for this final change.

Scrivener import had the same old parent assumptions in both plan validation
and execution. It now permits Section→Section/Chapter and Scene→Section/Chapter.
A synthetic import workflow verifies Chapter→Section→Scene compile order and
parent after reopening. The focused app test passes; `story-import` passes
43/43; strict Clippy, checks, formatting and diff checks pass. Direct Book-root
Scenes remain unsupported pending selectable Book-root work. No human
acceptance was performed.

## Previous pushed revision — `8550484`

The latest source is pushed to `origin/master`. After schema 59 enabled
Section-parented Scenes, `8550484` extends storage movement, Outline
Move Earlier/Later and Move Scene To to valid Section and Chapter parents. The
production Shift+Down/Shift+Up journey moves a populated scene from Chapter to
Section and back, verifies each rendered destination and reopens the project to
check parent, stable scene identity and prose. Existing collapsed-Chapter
movement and selection/expansion regressions pass. A storage rule test, direct
Section-scene publication IR test, warnings-denied Clippy, formatting and
affected-crate checks pass. No T4, UAT package, or human acceptance.

Remaining hierarchy blockers include a real selectable Book root and direct
Book scene placement, interleaved scene/structural sibling order, cross-parent
Section movement boundaries beyond current covered cases, and consistent
import, budgets, analytics, templates and compilation behavior. The legacy
`chapter_id` field currently carries Section parent IDs. Continue #114/#113
without reinterpreting unplaced scenes as Book-root scenes or changing their
existing compile/inclusion behavior implicitly.

## Historical pushed revision — `232b459`

Commits through `232b459` are pushed to `origin/master`. The preceding schema
58 work permits Sections beneath Chapters and supports structural cross-parent
Section/Chapter movement. `232b459` adds a production PTY which moves a populated
Section subtree between Chapter parents in both directions and verifies its
IDs, sibling ordering, nested Chapter/Scene, and prose after save/reopen. Its
initial failure was an overstrict small-viewport assertion; persisted order was
correct, and the corrected PTY passes (1/1).

## Implemented checkpoint — Scenes directly beneath Sections (`8252a9c`)

The approved parent matrix allows Scenes beneath Sections as well as Chapters.
The schema-59 migration now permits placement rows under either structural
type. Storage validates the same types; ordinary Insert now treats a selected
Section as the destination instead of silently creating an unplaced Scene;
recursive Outline rendering shows Section-owned Scenes. The first production
PTY run caught the old Insert handler still producing an unplaced Scene. That
actual workflow was corrected. Current focused evidence: storage parent
identity/persistence test 1/1, recursive Outline rendering test 1/1, and the
production empty-project keyboard workflow creates a Scene beneath its selected
Section and persists that parent on reopen (1/1). Formatting, terminal
`cargo check`, and warnings-denied Clippy across story-storage and terminal
all targets pass. This does not yet provide root Book scene semantics, mixed
Scene/Section/Chapter sibling ordering, scene boundary movement across parent
types, or full compile/analytics/import coverage. `SceneRecord.chapter_id` is
still the legacy public field carrying this generalized parent identity and
should be reconciled as part of the remaining hierarchy migration. No T4 or
human acceptance was performed.

The current code extends this checkpoint as described above. Preserve
`.serena/` and `UAT/`; never stage or remove them.

## Implemented checkpoint — Scene movement across populated parent boundaries (`8550484`)

After `8252a9c`, scene Move Earlier/Later traverses scene-bearing Sections and
Chapters in manuscript order, preserving the existing behavior of crossing an
empty Chapter while avoiding empty Sections becoming accidental destinations.
Explicit Move Scene To now lists both Sections and Chapters. Storage move and
deleted-scene restoration accept either valid parent type. A production PTY
moves a populated scene Chapter → Section → Chapter and verifies rendered
placement during movement plus stable identity/prose/parent after reopen. The
existing collapsed-destination Chapter PTY and focused selection/expansion
unit pass. The storage placement rule and publication-IR grouping of a direct
Section Scene also pass. Warnings-denied Clippy, formatting and checks pass for
storage, application and terminal crates. No T4 or human acceptance was run.

Remaining: Move Earlier/Later currently crosses between scene-bearing Sections
and Chapters; a Section with no scene is reached using Move Scene To. Direct
Book-root scene semantics, mixed structural/document sibling positions, and
the broader #114 import/analytics/budget/template behavior remain open. The
legacy public `chapter_id` name still carries structural parent identity.
Commit and push this increment, then continue toward explicit Book-root and
canonical parent/order support; do not change unplaced-scene publication
semantics implicitly.

## Historical checkpoint — 11 December 2026, nested outline Sections

Latest pushed source is `3d01a42`. The local increment implements the approved
Chapter → Section hierarchy edge. Migration 58 replaces the old blanket
chapter-parent prohibition with a rule allowing Section children only and
updates structural type-conversion validation. Application creation and Move To
use the selected context; recursive Outline rendering places container prose
before scenes/descendants. Production PTY shortcut workflow and Outline
row-order unit test pass; storage structural tests pass (12/12). The full
storage run showed two stale assertions against the superseded Chapter-child
rule; both tests were updated, but the entire crate was not rerun afterward.
Formatting and terminal compilation passed before final focused edits; rerun
format, Clippy and the PTY workflow after the final changes. No full T4 run.

Remaining from the approved hierarchy: Book root identity/direct Book Scenes,
Scenes under Sections, a unified ordering position for mixed Scene/Section/
Chapter siblings, and consistent hierarchy handling in import, budget,
analytics and compile. The original #113 insertion-parent UAT is still not
reproduced. Human acceptance is open. `.serena/` and `UAT/` are untracked
author/tool data and must remain untouched.

## Current local checkpoint — 11 December 2026, #111 cross-parent chapter move

Latest pushed checkpoint remains `18788ba`. A further local increment enables
Outline Move Earlier/Later to cross parent boundaries for structural nodes of
the same type. It uses recursive manuscript order, reparents the selected
subtree to the adjacent item's parent, inserts before/after deterministically,
expands the destination path in the focused Outline and retains the selected
stable ID. Unit test:
`outline_chapter_earlier_later_crosses_section_boundaries_and_reverses`.
Production PTY:
`outline_move_earlier_later_crosses_sections_and_persists_through_the_pty`,
which drives Shift+Down/Shift+Up, checks rendered ordering and verifies parent,
child scene identity and prose after reopening. It passed. The related
collapsed-destination production PTY and existing within-parent
create/move/rename regression also passed. Formatting, Python syntax, diff
checks and warnings-denied terminal Clippy passed. No full T4 was run.

This covers Chapter -> Section cross-parent moves in both directions; Section
and Scene cross-parent movements, the approved full parent/type matrix, and
human UAT remain open. Current storage rejects Section children of Chapter
and scene placements outside Chapters, which conflicts with the latest
approved #105 hierarchy clarification. Do not claim #111/#113 complete.
Changes are uncommitted; remove only the locally generated Python `__pycache__`
before staging. Keep `.serena/` and `UAT/` untouched.

## Current checkpoint — 11 December 2026, nested outline movement

Latest pushed source is `66e569a` (pane focus/restore invariants). A local
follow-up addresses UAT 108 #111/#113 movement behavior. Review the new test
`moving_a_scene_into_a_collapsed_outline_branch_keeps_it_visible_in_the_production_pty`.
Its first run reproduced a related failure: cross-chapter movement relied on
the list order of structural records even though `position` is only sibling
relative, so nested chapters with equal positions could be treated as the last
chapter. The correction derives recursive outline order, moves the scene to
the actual adjacent chapter, expands that chapter's ancestors in the focused
Outline pane, and restores selection. The targeted production PTY now passes;
it checks visible placement, clean exit, saved parent identity and manuscript
prose after reopen. The existing structural Move To PTY passes, as does the
focused state test for selected-scene visibility. Formatting, Python syntax,
diff checks and warnings-denied terminal Clippy pass. Full T4 was not run.

The exact British Brinkmanship project and `debug-*.jsonl` requested in #113
were not found in the retained Alpha 108 package at the documented path. The
new synthetic journey confirms a related movement/order cause, but does not
prove that the author's original incorrect insertion parent had the same cause.
Scene storage still constrains placements to chapters; direct Book/Section
placement from the latest approved hierarchy decision is not implemented.
This correction is local/uncommitted and should be reviewed, committed and
pushed before the next change. `UAT/` and `.serena/` remain author/tool data and
must not be staged or removed.

## Current checkpoint — 11 December 2026, #117 focus/restore invariant

Latest source includes local changes for the #117 P0 stale-focus failure. The
`PaneStates` focus ID is private; all production focus updates use the checked
registry method. Focused-pane removal selects a surviving registered pane
before removing it, and the final registered pane cannot be removed. Session
restore now installs a nonempty, unique pane set with a valid interim focus
atomically, before applying the validated persisted focus. Targeted evidence:
terminal `cargo check` passed; `cargo fmt --all -- --check` passed;
`cargo test --offline --locked -p writers-ide-terminal pane_registry::tests`
passed 18/18; and
`selected_additional_pane_tracks_stable_identity_across_reorder_and_close`
passed 1/1. Warnings-denied terminal Clippy passed. Full T4 was not run.
Implementation completeness: stale identity is now guarded at focus, close and
restore boundaries; verification completeness: targeted checks only; human
acceptance: not performed. Commit `b2d339c` is pushed; the follow-up atomic
restore change is local and uncommitted. Author data directories `UAT/` and
`.serena/` are untracked and must remain untouched.

Next: finish review of this diff, run the focused terminal Clippy check, commit
and push this increment, then continue the next actionable #117/P0 or approved
outlining workflow defect. Do not claim #79 migration complete: the primary /
secondary compatibility consumers and broad independent-pane acceptance work
remain. Latest available UAT is Alpha 108; no newer UAT issue update was found
in the GitHub issue search performed on 11 December.

## Current work checkpoint — Alpha 108 preparation, 7 December 2026

Latest pushed source is `caeb0b47160fd9b111344f74994a3c2a5bdb3567`
(`caeb0b4`). This increment improves interactive spelling review, reports
plotline and character coverage in Analysis > Writing Progress, and updates
safe UAT retention. Alpha 108 is not yet built. Three targeted spelling PTYs,
three focused calculation/UI unit tests, 13 package-state tests, formatting,
Python syntax, shell syntax and diff checks passed. The full T4 suite was not
run and must not be described as passing.

The package retention policy keeps the latest three verified successful Alpha
packages, updates `current-test` only to a verified package, then prunes old
managed bundles. It preserves edited projects and unique diagnostic evidence,
but skips unchanged reproducible sample projects and excludes known caches.
The existing `current-test` directory has been inspected: its only project is
an empty “Sample Novel” shell with no manuscript, scenes or outline. Its
preferences include tutorial progress. The environment safety reviewer
rejected replacing the protected real directory; it remains untouched and the
Alpha 108 package command now fails early until the reference can be migrated
safely. Historical preserved projects were confirmed fixture-identical and
removed; unique compressed diagnostic logs and WIDE preference/state files
remain (2.9 MB total). Alpha 89 is an incomplete cache-only directory, not a
verified package, and must only be removed after a successful new package.

Next actions: obtain a safe migration of the inspected current-test directory
while retaining its preferences;
repoint it to verified Alpha 107; build Alpha 108 from the pushed commit;
verify the manifest, checksums and launcher; then retain only Alphas 106–108,
remove the inspected Alpha 89 cache, and record exact package evidence. Human
acceptance remains open. Alpha 108 will be exploratory; no full T4 is planned.

## Current checkpoint — Alpha 107, 7 December 2026

Latest frozen UAT package is Alpha 107 from
`3b6cd8367c703ee4044f0b7de5508247db67c5ce`.
Alpha 107 is frozen at that revision in
`test-builds/alpha-uat-107-3b6cd83/`; launch with
`./test-builds/alpha-uat-107-3b6cd83/run.sh`. Packaging used a clean isolated
Git worktree and locked offline release build. Fresh synthetic sample database
integrity, checksum verification before/after relocation, startup/sample-open/
clean-exit, pane create/restore, diagnostic-sidebar and production diagnostic
journeys passed. The package checklist template no longer performs shell
expansion; the malformed Alpha 106 instruction is preserved in that immutable
package and corrected in Alpha 107. Full T4 was not run; this is exploratory,
not release verification. Human acceptance is pending.

Recent source evidence: Alt+E top-level Edit menu dispatch was corrected and
verified in unit and Linux production PTY tests. The inactive Outline stable
selection/viewport mapping was corrected for row shifts and verified by a
two-Outline production workflow including save/reopen. The exact Alpha 104
Editor + Grammar + Outline trigger is still not reproduced. The earlier
three-pane PTY failure was a confirmed harness synchronization defect: after
Select All, the test waited only for text that was already present, then sent
the next menu operation before the first Enter had completed. Its arrows
therefore arrived after the menu closed. The test now waits for the distinct
visible Select All completion message and reports the actual resized 60×180
screen. The full production three-pane journey passed 1/1 in 120.63 seconds,
including cross-pane clipboard, reorganization, shared-buffer undo and
save/reopen. This is a harness correction, not an application change.
Windows Terminal/SSH shortcut delivery and human acceptance remain open.

The latest pushed source after Alpha 107 is `95a1395`. `a40a484` reconciled the
7 December author workflow extension into `KNOWN_ISSUES.md`; `6ea1b14` fixes
UAT 104-007's inline association-edit loss. The character
and plotline association handlers cleared their pending editor models before
opening inline creation. They now preserve pending role/membership edits,
immediately associate the new entity, restore the editor when prior changes
exist, and distinguish outer Cancel (discard pending edits while preserving
the explicit new association). The no-pending-change path keeps its existing
one-step behavior. Explicit weighted plotline allocations are now validated
transactionally when membership changes would leave an incomplete allocation.

Targeted production evidence: inline character save/cancel and plotline
membership PTYs pass 2/2; existing character and plotline bulk-create PTYs
pass 2/2; existing bulk participation PTY passes 1/1. Storage weighted-share
rollback and terminal scene-menu regressions pass. The first affected-crate
unit checkpoint completed with 686 passed, 4 failed, 4 ignored. Root causes
and targeted reruns: stale generated keybinding reference/inventory were
regenerated and the proposal consistency test passes; the View menu inventory
test now includes the already-present Save Scene Query action; the menu-anchor
test now uses a width that displays effective shortcuts; and incomplete
weighted plotline membership is rejected and preserved. All four failing
tests pass individually after correction. Do not claim a rerun of the full
unit suite. Strict affected-crate Clippy, formatting, PTY Python syntax and
diff checks pass.

Commit `c42f409` begins #102 with plotline scene/associated-word coverage in
Analysis > Writing Progress. It includes every defined plotline, even those
without appearances, states scene and scene-word denominators, counts
unassigned scenes and labels overlap. The calculation unit and author-menu
production PTY pass. This is not the approved hierarchical browser, drill-down,
configurable reports or exports.

Commit `f6adecf` adds a #105-018 regression: a production PTY workflow opens
Arrival in an Editor pane, creates an independent Outline pane selecting
Later, opens Grammar Check in a third pane, applies a correction, and verifies
the unfocused Outline remains selected on Later. It saves, quits and checks
both persisted documents. The exact human trigger for UAT104-018 remains
unknown, so this is representative evidence, not closure or human acceptance.

Commit `95a1395` changes the character participation chooser's `P` label to
`POV`. A focused production PTY cycles an unassigned character through all
roles, verifies the visible `[POV]` label, saves and reopens to confirm the
stored role. The targeted PTY passed 1/1; strict terminal Clippy, format,
Python syntax and diff checks pass. Human retest is still required.

Current uncommitted #102 increment adds compact character coverage to Analysis
> Writing Progress: scene and word counts, POV/participation counts, defined
characters with no appearances, and scenes without characters. Rows are
placed in the initial viewport and the author-facing PTY verifies the rendered
report. Unit and production PTY checks pass; configurable/hierarchical reports,
drill-down and human acceptance remain outstanding.

Commit `2ea667e` completes the #105-014 Keybinding Manager correction:
it distinguishes
"no direct shortcut" from the registered menu route for commands. It derives
routes from the menu registry, reports a mnemonic only when unique within that
menu, and labels arrow/Enter navigation where no unique mnemonic exists. The
Show Source route is now `Alt+V`, release, `s`; Compile / Export is `Alt+P`,
release, `e`, resolving its conflict with Compile. Unit tests verify displayed
routes and dispatch. Production PTY opens Keybinding Manager from Tools,
inspects the Compile / Export route, then uses the advertised sequence to open
the destination browser. The proposed Standard profile is not activated.

Exact UAT 104-018 remains unresolved; the new Editor + Grammar + Outline
production journey is regression coverage for the reported pane combination,
not proof of the original trigger. Continue with remaining UAT 104
formatting/proofreading defects and #102 reporting in bounded increments.

The 7 December author workflow extension has been reconciled into the existing
requirements register in `KNOWN_ISSUES.md`, mapped to current owners (#69,
#70, #38, #42, #11, #19, #102, #7, #73, #93 and the existing UX/workflow
issues). It adds traceability, not a priority change or parallel subsystem.
Implementation, automated evidence and human acceptance are explicitly
separated there. Continue with the Post-UAT 104 corrective sequence below.

Next: commit this #102 character coverage increment and its evidence, then
continue remaining UAT 104 keyboard, formatting/proofreading defects and #102
reporting in bounded increments.
104-018 needs a concrete author trigger; retain it as an open acceptance gate
and do not block independent work. Use targeted T0–T3 checks; routine full T4
remains deferred under the author's policy.
Preserve the untracked author-owned `UAT/` and test cache directories; do not
stage them. Do not modify frozen UAT packages.

## Current checkpoint — exploratory Alpha 105 plus verified source correction, 7 December 2026

Current pushed source is `c45464c` (Alt mnemonic correction); the next
uncommitted increment remaps selection and viewport anchors for unfocused
Outline panes during refresh. Alpha 105 remains frozen at its earlier source
revision.

Latest package is `test-builds/alpha-uat-105-595fc4f/`, frozen from pushed
revision `595fc4fbb1d4aeb47b34f9beb1bb1e80b973a4f1`; launch with
`./test-builds/alpha-uat-105-595fc4f/run.sh`. Its clean isolated workspace
release build, freshly generated sample DB integrity, package checksums,
startup/sample-open/clean-exit, pane-prefix, and production diagnostic-sidebar
smokes passed. No T4 was run; human acceptance remains pending. See the
package manifest, verification record and limitations. Managed retention
completed only after publication verification; missing/incomplete historic
paths were deferred untouched.

Commit `595fc4f` fixes Alpha 104 UAT-019 activity ownership: Unicode
Inspection and Grammar Settings now use the common temporary language-tool
activity lifecycle. Central Escape retires only a focused temporary activity,
returns to its recorded author pane, and retains dirty unbacked activity text.
Nested Unicode preview/spelling chooser states receive Escape first. It also
fixes command-palette false positives: exact query terms search help text,
while fuzzy subsequences search compact command IDs. Targeted tests pass:

- Activity Escape unit and production Unicode pane-dismissal PTY; author pane
  survives and reopened manuscript text is unchanged.
- Existing Unicode preview/cancel/apply production PTY.
- Existing Spell Check origin-close production PTY and Grammar Settings
  persistence unit test.
- Command Palette snippet-filter unit regression.
- Alt+E now resolves through the typed Edit-menu command. Unit coverage checks
  menu defaults and dispatch; the production PTY sends ESC then `e`, confirms
  the visible Edit menu, and continues through its existing actions. This
  verifies Linux xterm-compatible input only; Windows Terminal/SSH remains
  subject to human UAT.
- The unfocused Outline correction remaps stable row selection and viewport
  anchors for every registered Outline pane during refresh. A focused PTY
  creates two Outline panes, selects Later in the unfocused pane, creates and
  moves a scene in the other pane, then verifies Later stays selected before
  refocusing. Save/reopen verifies the resulting manuscript order and original
  texts.
- Terminal all-target warnings-denied Clippy, formatting, PTY Python syntax,
  and `git diff --check`.

No full T4 was run. The exact 104-018 Editor + Grammar + Outline trigger is
still unreproduced. The stale-row-index mechanism is confirmed and corrected
by the two-Outline journey; consider the finding partially implemented pending
exact reproduction and human acceptance. A separate full three-pane PTY run
failed after 105.61 seconds at Edit > Copy Selection: the menu did not open,
and execution stopped before its row-shift assertion. Its cause and relation
to the mnemonic correction are unestablished; retain the failure diagnostic.
Historical Alpha 105 note (superseded by the Alpha 115 amendment): the author
had not approved the then-proposed Alt+Insert replacement. Alpha 115 now uses
Alt+Insert for Chapter and Alt+Shift+Insert for Section; Linux PTY verifies
actual modified-Insert event dispatch. Windows Terminal/SSH delivery and
human acceptance remain unverified. Do not treat the Linux PTY as that host
acceptance. Continue P1 keybinding visibility, inline-entity, formatting and
proofreading findings before #102 analytics. Preserve the
untracked author-owned `UAT/` directory; do not stage or inspect its contents
without need. No private fixture is part of Alpha 105.
Preserve the untracked author-owned `UAT/` directory; do not stage or inspect
its contents without need. No private fixture is part of Alpha 105.

## Current checkpoint — 7 December 2026, exploratory Alpha 104

Alpha 104 is frozen at pushed revision
`c03a713183d6359399f17b076ac87ad0301a832b` in
`test-builds/alpha-uat-104-c03a713/`; launch with
`./test-builds/alpha-uat-104-c03a713/run.sh`. The clean, isolated locked
workspace release build passed. The package's two generated sample databases
passed SQLite integrity checks; immutable SHA-256 checks passed before and
after relocation and again against the published bundle. Production package
smokes passed before and after relocation: startup chooser, sample open, clean
exit, pane create/restore, and diagnostic sidebar. An independent post-build
check also passed SHA-256 verification and the bundle chooser/open/clean-exit
smoke. No T4 suite was run. This is an exploratory snapshot, not a fully
regression-verified release; human acceptance remains pending. The package
manifest and limitations report are the source of its exact evidence and known
defects.

Alpha 104 includes the pushed #68 work from `98b0e76` through `c03a713`:
typed custom scene-metadata sorting in Outline and Scene Cards; named custom
metadata columns in both views; persisted per-pane column configuration;
visible selected-row feedback in the column and sort choosers; and a production
workflow that saves a custom column in a named view, hides it, reapplies the
view through menus, and verifies restoration after reopening. Focused PTY
evidence is recorded below; broader metadata applicability and remaining #68
requirements are still open.

## Post-UAT 104 targeted corrections (current working tree)

Latest UAT comments were reviewed on #105 and owner issues #79, #31, #102,
#55 and #33. Alpha 104 confirms hierarchy collapse/movement and initial
Scrivener import-to-EPUB workflows, but these bounded passes do not establish
broader acceptance.

Two activity views were incorrectly opened as author-owned reference panes:
Grammar Settings and Unicode Inspection. They now use the shared
`review-language-tools` temporary activity lifecycle, like Grammar Check and
Spell Check. The common dispatcher handles Escape for a focused temporary
activity, retires only that pane, returns to its recorded author pane, and
keeps dirty unbacked text visible by converting its pane to author-owned.
Nested Unicode normalization previews and spelling chooser states still get
their first Escape for the preview/chooser; a subsequent Escape dismisses the
activity. Targeted unit tests, the production Unicode Escape PTY, the existing
Unicode normalize/cancel/apply PTY, and Grammar Settings persistence test pass.

Command Palette fuzzy matching was also over-broad: subsequence matching
searched long help text and concatenated aliases, causing unrelated commands
to appear for `snippet`. Exact words still search command help, but fuzzy
matching is now limited to compact command IDs. The palette registry/action
PTY-backed unit test passes and asserts snippet results contain no unrelated
commands.

Formatting, PTY Python syntax, `git diff --check` and warnings-denied terminal
Clippy pass. No full T4 was run. The focused #79 concern that an unfocused
Outliner changes view/presentation state has not been reproduced or resolved;
the activity-return regression asserts author Outline selection, scroll,
identity and title remain unchanged. Chapter shortcut delivery in Windows
Terminal/SSH and Alt+E mnemonic delivery remain unverified beyond Linux PTY.
Issue #102's hierarchical analytics remains actionable and is behind these
P0/P1 corrections. Alpha 104 remains immutable; package the next candidate
from a committed revision for human retest.

Package numbering remains monotonic at 104; the managed retention list now
keeps the latest three successful packages. No private regression corpus or
author manuscript is included. Continue with visible outlining/metadata
functionality, targeted T0–T3 verification, and the current no-routine-T4
policy. The latest historical T4 diagnostics remain in ignored local file
`test-reports/alpha97-t4-e1d4606-20261206.txt`; its failures are not being
reinvestigated absent a reproducible application/data-integrity defect.

Latest application-code revision is `c00ced4`; commits after it are
documentation-only and pushed. The next outlining implementation item is the
still-incomplete #68 typed custom-field applicability for chapters and
applicable manuscript documents. Scene definitions, values, queries, sorting
and columns currently work through the established scene metadata model. Any
extension must reuse that typed schema and author workflow rather than add a
parallel temporary metadata system. Keep #44/#68/#55 human acceptance open.

## Current source after Alpha 104 — synopsis display follow-up

The selected outline inspector previously collapsed structural chapter and
section synopsis paragraphs into one line. Current source now renders the
synopsis with paragraph separators intact. The focused unit test
`structural_synopsis_detail_preserves_paragraph_boundaries` and production
80×24 PTY test
`structural_synopsis_paragraphs_remain_visible_in_the_outline_inspector` pass.
The PTY inspects the rendered panel and requires a blank row between the
paragraphs. Formatting, PTY Python syntax, diff checks, and warnings-denied
terminal Clippy pass. This correction is after Alpha 104 and needs a later
package for human UAT.

Additional current-source PTY checks confirm Alpha 96 paths: structural
chapter/section shortcuts dispatch from real terminal input and persist after
reopen (1/1, 11.44 s); scene synopsis editing preserves multiline paragraphs
through reopening (1/1, 15.25 s); Purpose, Goal and Outcome editing persist
through the authoring workflow (1/1, 47.42 s). These Linux tests do not verify
Windows Terminal-over-SSH delivery and do not close human acceptance. Re-run
any case with `cargo test --offline --locked -p writers-ide-terminal --test
pty_smoke <test_name> -- --exact --nocapture`. No T4 was run.

## Current checkpoint — 7 December 2026, Alpha 103 and custom outline sorting

Per the updated author policy, exploratory Alpha 97 was already historical and
the durable monotonic package counter was 102. The next number was therefore
used without overwriting history: Alpha 103 is frozen at exact pushed revision
`1f2cf2fa0eb09b780514c3c8e5839be301102cc1` in
`test-builds/alpha-uat-103-1f2cf2f/`; launch with
`./test-builds/alpha-uat-103-1f2cf2f/run.sh`. Its isolated locked workspace
release build, diagnostic capture tests (3/3), generated sample SQLite
integrity checks, immutable SHA-256 checks, startup/sample-open/clean-exit,
pane prefix create/restore and production diagnostic-sidebar PTY smokes passed.
No T4 was run. The package is exploratory; human acceptance remains pending.
The package records the historical Alpha 97 T4 failure diagnostics and
unverified author workflows. Retention kept managed 101–103 and removed 100
after verified user-data preservation; incomplete or missing unmanaged paths
were deferred untouched.

Two successive #68 increments extend custom metadata in the Outliner. The
first was committed/pushed as `98b0e76`: Outline and Scene Cards can sort rows by active scalar scene
fields, using one bulk storage query per scene group. Numeric, Boolean,
date/text and configured enum order are typed; unset values sort first; only
presentation order changes. Its focused storage/comparator tests and custom
numeric sorting PTY pass (1/1, 26.38 s), including both views, reopen
restoration, and unchanged canonical positions/metadata.

The second increment was committed/pushed as `5e53199`; the column selector
offers named columns for each active custom field, alongside the existing
aggregate Custom Metadata column. Values render in the chosen columns in both
Outline and Scene Cards; widths, order and visibility use the existing
per-pane configuration and restore after reopening. The expanded production
PTY passed (1/1, 26.10 s). The existing
Planning preset PTY (1/1, 124.23 s) and aggregate custom-metadata PTY (1/1,
266.94 s) also passed, protecting prior presentation behavior. Initial
attempts at the new PTY exposed harness expectation defects:
one passed a bytes object instead of a one-item tuple, and another expected a
checkbox line although the UI had moved its selected item out of the visible
slice and reported success in its status line. The harness now checks that
user-visible success confirmation and the rendered scene value; the final
workflow passed. No product defect was established by these attempts.

Storage and terminal targeted tests, warnings-denied relevant-crate Clippy,
terminal `cargo check`, formatting, PTY Python syntax and diff checks pass.
The column picker originally rendered its scroll index as a top offset without
showing which row was selected. Pushed `cc28810` gives Outliner Columns and
Sort Scene Rows a shared visible selection marker with a bounded viewport.
Production PTYs assert the selected row is highlighted before applying;
custom column and custom sort journeys passed (1/1, 25.57 s and 26.23 s). A
first rerun exposed a harness-only Python syntax error from a non-ASCII bytes
literal; the marker is now UTF-8 encoded explicitly. The current uncommitted
addition extends the custom-column PTY to save a named view containing that
field, hide the column, reapply the view through the menu and verify it returns;
reopen also retains the active pane configuration. This author journey passed
1/1 in 91.49 s. A focused unit test round-trips the stable field identity in a
named view's column, width and sort. These changes are not in Alpha 103. Next:
finish verification, commit/push, update #68 and continue typed metadata
applicability and remaining outlining requirements. Do not run T4 during
routine Alpha work; reserve full regression for Beta preparation.

## Historical checkpoint — Alpha 102 input diagnostic relay (superseded)

Human UAT reported Shift+Insert failure, while Linux PTY currently passes the
common xterm sequence; host/SSH bytes remain unknown. The diagnostic relay was
extended to record only allowlisted Insert/Shift+Insert/Ctrl+Shift+Insert
sequences, including common xterm and CSI-u forms. It still drops all normal
characters and bracketed-paste content. `tools/test_pane_navigation_diagnostic.py`
passes 3/3 (allowlist, privacy, retained Ctrl+Backslash). The Alpha package
checklist will provide the command; CI and the next UAT packager run this
focused test. Its first version attempted an AF_UNIX datagram send; the
restricted test environment returned `EPERM`, so it now uses an injected
capture socket and does not depend on network/socket permissions. At that
checkpoint no binding had changed; the subsequent Alpha 115 correction above
supersedes that decision. Pushed as `97ecdc5`; Python tests
pass 3/3, as do Python syntax, shell syntax and diff checks. The new CI step
and full package procedure were not run locally; the package job will exercise
the test on the next UAT. Next: continue #68/#55 metadata and outliner work.
Do not initiate T4; preserve the historical failure log and human acceptance
gates.

## Current checkpoint — 7 December 2026, multi-condition saved scene queries

The saved-query dialogue now collects multiple conditions before saving; the
existing storage service evaluates all conditions together. Authors can add
another condition or save after each filter. A production PTY creates and
applies character-only, plotline-only and combined character-plus-plotline
queries; distinct fixture scenes prove that each individual query matches two
scenes while the combined query matches only the scene satisfying both. It
reopens the project and verifies all ten query results. Focused PTY passed
1/1 in 317.88 s. A prior attempt failed in the Python test helper before the
second condition was exercised (`bytes` was incorrectly treated as `str`);
the conversion was corrected and the same PTY passed. This was a harness
defect, not a demonstrated application failure. Storage saved-query coverage,
terminal test-target compilation, warnings-denied Clippy, formatting, PTY
Python syntax and diff checks pass. Full T4 is intentionally deferred under the
author's revised Alpha testing policy; historical T4 failures and diagnostics
remain in `test-reports/alpha97-t4-e1d4606-20261206.txt`. Human acceptance is
open. Continue #68 typed metadata applicability and query management using the
existing metadata/query model. Do not stage `UAT/` or Python caches.

After `e3e0c66`, the focused production outlining group
`cargo test --offline -p writers-ide-terminal --test pty_smoke selected_scenes_
-- --nocapture` passed 11/11 in 79.19 s. This verifies selected-scene planned
word targets, POV, status, participation, locations, multiline synopsis,
plotline, custom metadata clearing and association, and Purpose/Goal/Outcome
editing. The filter selected this related 11-test group, not the full PTY
suite. It confirms automated workflows for several Alpha 96 blockers; the
author's reported human failure still requires retest and remains open.

The Alpha 96 “empty Outline” coverage was previously misleading: its fixture
pre-created a chapter and scene. The production PTY now starts with a
completely empty fiction project, asserts the rendered first-item instructions,
creates the first chapter via Outline and first scene via Insert, then creates
and associates POV, participant, locations and plotline without leaving the
selected scene. Close/reopen verifies the scene and associations. It passes
1/1 in 68.06 s. The first attempt matched obsolete “Enter creates” wording;
captured output showed the application correctly waiting at “New scene in
selected chapter · enter a title”. The harness now checks that rendered prompt.
This corrects acceptance coverage; it does not establish new product behavior.
Human acceptance remains open.

Two focused current-source clipboard journeys also passed: bracketed desktop
paste of multiline prose persisted through close/reopen (1/1, 2.91 s), and
copy from an external read-only text pane plus a different manuscript document
into a third manuscript document passed (1/1, 26.44 s), preserving both source
documents. These Linux PTY results do not verify the author's Windows
Terminal-over-SSH clipboard path.

## Saved-query implementation history — 7 December 2026

## Alpha 102 package checkpoint — 7 December 2026

The safe packaging script published Alpha 102 from exact pushed commit
`dc726a09dbdd45e137adc36c5ac0a715ac35ba7a` at
`test-builds/alpha-uat-102-dc726a0/`; launch with
`./test-builds/alpha-uat-102-dc726a0/run.sh`. Its isolated locked release
build, two synthetic sample database integrity checks, checksums, startup,
sample open/clean exit, pane-prefix create/restore and diagnostic-sidebar
smokes passed. Full T4 was not run; the package is exploratory. The package's
copied `KNOWN-LIMITATIONS.md` predates the compound-query feature and
incorrectly says query composition is incomplete. The package itself remains
unchanged; source `tools/UAT_KNOWN_LIMITATIONS.md` has been corrected for the
next bundle. The accurate T2 evidence for Alpha 102 is in `VERIFICATION.md` and
the preceding checkpoint above. Retention kept managed packages 100–102;
missing and incomplete registered paths were deferred without deletion. No
private manuscript fixtures were packaged.

Pushed `07d2c7d` introduced exact Boolean, integer and decimal filters;
`bf30607` adds numeric comparison operators (`>=`, `<=`, `!=`, `>`, `<`, `=`)
to the existing integer/decimal saved-query flow; `bfb7740` changes enum
metadata queries to exact-choice matching, and the current follow-up replaces
enum text entry with a keyboard-accessible list of defined choices. An
unmarked number still means equality. Text, long-text and date/time remain
contains-matched. Invalid values leave the prompt open with an explanation.
The production PTY creates and applies status, character, plotline, location,
prose-text, custom-text, Boolean and integer filters, checks each selected
query by its visible name, then reopens and verifies all eight earlier results
(1/1, 224.54 s). The expanded follow-up PTY creates and applies nine queries,
including an exact enum choice and a `>40` integer comparison against a stored
value of 42, then verifies their persisted results after reopen (1/1, 265.65
s). The focused numeric parser unit test passed (1/1); formatting, terminal
warnings-denied Clippy, terminal test-target compile, Python syntax and diff
checks pass.
Exact reproduction: `cargo test --offline -p writers-ide-terminal --test
pty_smoke saved_scene_status_query_is_created_and_applied_through_production_menus
-- --exact --nocapture`.
The prior PTY had been able to select the wrong query yet pass because all
fixture filters returned the same scene; the harness now paces and verifies
the visible selection. These were test-coverage/index defects, not demonstrated
product failures. Full T4 was not run. These follow-ups are not in Alpha 101.
The expanded PTY took 265.65 seconds. It uses 220 ms event-loop drains after
navigation and bounded screen-state polls; this is expensive but no failure
was observed. The separate ignored neighbor log documents the historical
serial/parallel test-performance investigation. Next: continue #68 typed
metadata applicability on structural documents and advanced query workflows,
reusing the existing metadata architecture. Human acceptance remains open.

## Current checkpoint — 7 December 2026

Exploratory Alpha 101 is frozen at `a5e30db50c579b54a96aab1e714d3d940b463c70`
in `test-builds/alpha-uat-101-a5e30db/`; launch with
`./test-builds/alpha-uat-101-a5e30db/run.sh`. Its isolated locked release
build, sample DB integrity, checksums, launch/sample-open/clean-exit, pane
create/restore, and diagnostic-sidebar smokes passed. It includes the five
saved-query criteria and the truthful save-state behavior. The exact-source
save-state PTY passed; all-five-query PTY passed on ancestor `be1d7c6`, not
rerun on this package revision. Full T4 was not run. Package 101 retained the
latest three verified managed builds (99–101); incomplete/unavailable older
directories were deferred without deletion. Its copied limitations document
did not yet describe the five criteria accurately; a documentation correction
is being prepared for the next package rather than modifying this frozen
bundle. Alpha 101's limitations text is not authoritative for those five
filters; this handover and manifest record them. Numbering is already at 101,
so the requested Alpha 97 is historical;
do not overwrite or recreate it.

The saved-scene-query production PTY is committed as `be1d7c6`; it verifies
status, character, plot, location and text filters, Outline/Scene Cards parity,
and reopened results (1/1, 116.70 s). A new targeted production journey now
checks that chapter/scene creation and autosaved prose remain correctly marked
until explicit Project Save, then verifies the hierarchy and exact prose after
reopening. It passes (1/1, 14.70 s). The first attempt exposed an inaccurate
test prompt expectation (`Enter creates` for the scene); the application
actually displays `New scene in selected chapter · enter a title`, and the
assertion was corrected without changing product behaviour. This does not
independently establish the older Alpha 89 human report; Windows/SSH acceptance
remains open. This PTY and handover checkpoint is committed and pushed as
`a5e30db`. Reproduce it with `cargo test --offline -p writers-ide-terminal --test pty_smoke production_project_save_indicator_tracks_structural_changes_and_autosaved_prose -- --exact --nocapture`.
Next: correct the copied Alpha limitations, then continue #68 typed metadata
applicability using the approved shared field model. No full T4 was run, per
the current Alpha policy.

## Current continuation — 7 December 2026

Commit `7e1ba2d` adds an author-facing saved-scene-query workflow using the
existing query service: View > Save Scene Query… asks for a name and status,
and the Outline saved-query filter applies it. Production PTY plus reopened-
project assertions pass (1/1, 22.35 s); an extended PTY also verifies the
active query filters both Outline and Scene Cards after switching views
(1/1, 23.42 s). Strict terminal Clippy, formatting,
Python harness syntax and diff checks pass. No T4 was run. Alpha 100 is
packaged from exact pushed revision `7e1ba2d75822e7c99db2e1df045ba737cb1f02a3`
in `test-builds/alpha-uat-100-7e1ba2d/`; launch with
`./test-builds/alpha-uat-100-7e1ba2d/run.sh`. Package build, sample, checksum,
launch/exit and pane/diagnostic smokes passed. Human acceptance remains open.
Next: continue incomplete #68 outlining, starting with typed metadata
applicability for structural nodes. Commit `be1d7c6` extends the query dialogue
to create status, character, plotline, location and text filters; its production PTY covers all five,
cross-view filtering and reopened stored results (1/1, 116.70 s). The test
exposed and fixed a mode collision with project Quit. Strict Clippy, formatting,
Python syntax and diff checks pass. Alpha 100 is frozen at `7e1ba2d` and
contains only the status-filter version; the five-criteria expansion is current
source but not yet in a package. Reuse the approved field architecture rather
than adding a parallel store. Never stage user-owned `UAT/` or Python caches.

## Latest checkpoint — 7 December 2026, Alpha 100

Alpha 100 is frozen at `7e1ba2d75822e7c99db2e1df045ba737cb1f02a3` in
`test-builds/alpha-uat-100-7e1ba2d/`; launch with
`./test-builds/alpha-uat-100-7e1ba2d/run.sh`. Its isolated offline release
build, two generated sample SQLite integrity checks, immutable checksums,
startup/sample-open/clean-exit, pane prefix create/restore regression, and
production diagnostic-sidebar PTY all passed before and after bundle
relocation. The saved scene-query production PTY also passed on this revision.
Full T4 was not run. Alpha 100 is exploratory, not release-verified; human
acceptance is pending. Packaging retained 98, 99 and 100; it safely removed
managed package 97 after preserving its data, and deferred incomplete/missing
older registered paths. The exact manifest and verification record are in the
bundle.

## Bounded PTY failure investigation — 7 December 2026

No complete regression was running at this checkpoint; the active verification
was the focused Outliner workflow. The retained Alpha 97 T4 record is
`test-reports/alpha97-t4-e1d4606-20261206.txt`: 126 PTYs passed, four failed,
one protected-corpus PTY was ignored. All four failures passed individually
on `e1d4606`; this does not prove a harness-only cause or current-source
success. No manuscript loss or persistence failure was reported.

Inspected the production PTY harness without rerunning T4. Each test uses
`pty.fork`, a unique temporary project/home and isolated XDG/TMP/multiplexer
directories; `atexit` and signal cleanup terminate the process group, wait,
escalate to SIGKILL if needed, reap the child and close the PTY. The only
literal sleeps found are 50 ms child-cleanup polling and a one-second
intentional interrupt probe; menu navigation waits for rendered state, with a
220 ms per-arrow event-loop read. These are inspection findings, not proof
that cleanup or timing caused the historical flakes. The four retained
reproduction commands are:

```sh
cargo test --offline -p writers-ide-terminal --test pty_smoke insert_date_time_and_file_work_through_the_real_insert_menu -- --exact --nocapture
cargo test --offline -p writers-ide-terminal --test pty_smoke outline_scope_and_scene_search_are_independent_through_a_real_pty_restart -- --exact --nocapture
cargo test --offline -p writers-ide-terminal --test pty_smoke production_pty_secondary_research_workspace_keeps_independent_editor_contexts -- --exact --nocapture
cargo test --offline -p writers-ide-terminal --test pty_smoke scene_rename_from_the_context_menu_is_editable_and_persistent_in_a_real_pty -- --exact --nocapture
```

Prior run commands and complete diagnostics are retained in the Alpha 97
failure record. Classification remains intermittent PTY/menu synchronization
or harness timing, root cause unproven. No assertions were weakened and no
additional full suite was started. A current-source serial group ran those
four targets plus their immediate alphabetic predecessors: all four historical
targets passed. One predecessor, the long scene metadata workflow, failed on a
stale expected success string (`Saved 2 character participations`) although
the production handler reports `Saved character participation for 1 scene
(2 associations)`. Updating this assertion to require the actual one-scene
scope and two associations fixed the false negative; its exact rerun passed
1/1 and completed the existing reopened-database role assertions (266.91 s).
The detailed bounded log is ignored local file
`test-reports/pty-neighbor-investigation-20261207.md`; the test-only correction
is committed as `2e519c2`. The historical serial `--test-threads=1`
T4 policy is retained because the four-worker sample does not establish
full-suite parallel safety; routine Alpha work uses targeted T0–T2.

Latest implementation after Alpha 98: named Outliner views can now save and
restore each pane's visible columns, widths, presentation sort and saved-query
filter. Views are kept in a validated project-managed JSON file; they can be
replaced by name and are selectable through the Outline menu. A production
PTY test saves a Planning view, exits, reopens, applies it from the menu and
checks rendered fields, saved-query filtering and custom Synopsis width
(1/1, 124.12 s). The journey clears the filter after reopen before applying
the saved view, then verifies the non-matching scene is hidden. Commit
`82c4dc8` is pushed. Strict terminal all-target Clippy, formatting, Python
harness syntax and diff checks passed before this extra assertion; the extended
PTY passes. No full T4 was run. Human acceptance remains open. Continue with
typed metadata applicability on structural nodes under #68, reusing the
approved metadata architecture; do not create a temporary parallel store. The
saved-view filtering assertion is committed in `6697985`.

Alpha 98 is frozen at `e6d085f37c99313e076ba40c4043122ecc5f0b60` in
`test-builds/alpha-uat-98-e6d085f/`. Launch with
`./test-builds/alpha-uat-98-e6d085f/run.sh`. The isolated offline release
build, generated sample SQLite integrity, immutable checksums, startup/sample
open/clean exit, pane create/restore regression, and production diagnostic
sidebar PTY all passed before and after relocation. Full T4 was not run; this
is an exploratory snapshot, and human acceptance is pending. Exact evidence
and change list are in the package manifest, verification record, and known
limitations. Safe retention kept the latest three managed packages and
removed Alpha 95 only after its recognized package-data preservation check;
unmanaged/incomplete or missing registered paths were left untouched.

The Alpha policy now permits packaging a committed revision after compilation,
package-integrity verification, and basic smoke tests without waiting for full
T4. Do not describe an exploratory package as regression-complete. Run focused
T0–T2 checks during changes, T3 at workstream checkpoints, and reserve T4 for
substantial integration/Beta preparation. Continue implementation immediately
after packaging; do not wait for human UAT.

Next implementation: continue #55/#68 author-facing outlining. Named saved
views now have focused production PTY coverage. Remaining work includes
applicable typed metadata on structural nodes (using the approved metadata
model rather than a temporary parallel store), plus broader filter/sort/bulk
workflows and consistency across Outline and Scene Cards. Keep the standard
planning workflow usable without schema configuration. Alpha 96's human
acceptance failure remains open; do not infer author acceptance from these
focused PTYs.

After Alpha 98, commit `53818a1` extended the existing
presentation-only scene sorter with Planned words, Synopsis and POV character.
It uses one lightweight batch metadata projection only for these added sort
modes; older title/status/actual-word modes keep their existing lightweight
keys. The projection does not read/count manuscript files. The planned-word
production PTY navigates the actual Outline menu, verifies Outline and Scene
Cards order, saves/reopens and verifies saved scene positions remain unchanged
(1/1, 26.65 s). The previously reported chapter/section insertion key routes
were also rerun via their focused production PTYs on Linux and passed; Windows
Terminal over SSH remains author-unverified. Strict Storage/App/Terminal
Clippy, format, Python harness syntax and diff checks pass. Continue the approved
metadata/outlining workflow; do not package this increment until a later
coherent checkpoint. No full T4 run.

Commit `5bde91b` adds the batch metadata projection so sorting does not read
prose files or issue a query per scene. Commit `508fce7` adds configurable
per-pane metadata column widths using the same session persistence model; its
production PTY verifies actual truncation and restoration. Neither commit is
in Alpha 98. Human acceptance remains open.

## Latest implementation checkpoint — 6 December 2026

Work after `6cd6251` adds configurable metadata-column order. The existing
Outliner Columns dialogue now uses Left/Right to move the highlighted visible
column; the dialogue list and rendered metadata follow that order in both
Outline and Scene Cards. Hidden columns remain out of the visible order;
inclusion remains fixed and always shown. Production
PTY verified changing Synopsis to precede Planned words, the rendered row,
Scene Cards, and saved workspace restoration (1/1, 37.21 s). Human acceptance
and width customization remain open. Warnings-denied terminal Clippy, format,
harness syntax and diff checks pass. No full T4 was run. This change is now
committed/pushed as the latest checkpoint; Alpha 97 predates it.

Commits `f2abb25`, `3075853`, `07813f7` and `fffa0c5` are pushed. The existing Outline custom-value
editor applies one validated typed value to the selected scene set; value clearing and
explicit empty values use the same batch scope. The Storage operations are
transactional, retain entity-reference validation and roll back if a selected
scene identity is missing. A targeted Storage test passes for multiline text
persistence, no change to an unselected scene, and all-or-nothing assignment
and clear rollback. Production PTY passed for typed assignment (47.78 s) and
clearing (15.77 s): each selected two of three scenes and checked reopened
values while the unselected scene remained unchanged. The assignment journey
edited Purpose/Goal/Outcome and a custom Long Text field. Its first attempt
failed only because the reopen assertion expected a
second paragraph the test did not enter; the assertion was corrected. Strict
Clippy for Storage/App/Terminal, relevant terminal compilation, format check,
Python harness syntax and `git diff --check` pass. No full T4 run was performed,
per the current Alpha development policy. Alpha 97 predates these increments.
Human acceptance remains open.

The Long Text custom-field editor now uses the existing multiline synopsis
overlay; Enter inserts paragraphs, bracketed paste preserves newlines, Ctrl+S
saves, and Esc cancels. The production PTY verifies a two-paragraph custom
value across two selected scenes after reopen (1/1, 47.56 s).

Next: continue the remaining approved
#55/#68 outlining metadata workflow (bulk status/inclusion consistency and
remaining applicable scene associations/metadata), using targeted persistence
tests and PTY journeys. Preserve user-owned untracked `UAT/` and Python cache
directories; do not stage them. Do not run full T4 routinely or generate a new
Alpha package until a coherent checkpoint is reached.

## Current checkpoint — 6 December 2026, Alpha 97 exploratory package

- The current local outlining increment generalizes the bulk scene-entity
  chooser and adds named `Outline > Set Start Location…` and `Set End
  Location…` actions for selected scene(s). Both use existing location records
  and update selected scene fields transactionally; a missing scene or
  location cannot partially apply a batch. Production PTY selects two of
  three scenes, assigns both locations, quits/reopens, verifies both fields on
  the selected scenes and confirms the third is unchanged (1/1, 22.49 s).
  Storage coverage passes for both fields, clearing and invalid identities
  (1/1). The refactored shared POV chooser also passes its production PTY
  (1/1, 13.78 s). Format, diff, terminal test compilation and warnings-denied
  Clippy for Storage/App/Terminal pass. These changes are not yet committed;
  Alpha 97 predates them. Human acceptance remains open.
- Current local increment adds `Outline > Set POV Character…` for the focused
  selected scene(s). It reuses the project character list and a navigable
  selector; Storage updates all selected scene POV references in one
  transaction after validating the character and every scene identity. The
  production PTY selects two of three scenes, chooses Mara Vale, quits/reopens,
  and verifies both references while the third remains unset (1/1, 13.72 s).
  Storage transaction tests cover assignment, clear, empty input, missing
  scene rollback and missing character rejection (1/1). Terminal test-target
  compilation, formatting, diff checks and warnings-denied Clippy for the
  affected crates pass. This code is not yet committed; broader multi-field
  bulk metadata editing and human acceptance remain open.
- After the frozen Alpha 97 package, local source adds bulk assignment/clearing
  of a planned-word target to the scenes selected in the focused Outline.
  The new named `Outline > Set Planned Words…` action uses the existing scene
  model; Storage applies the batch in one immediate transaction and rolls the
  whole update back if a selected identity is missing. A production PTY
  selects two of three scenes, assigns 750, exits, reopens, and verifies the
  two values plus the untouched third scene (1/1, 13.29 s). Storage tests cover
  success, clearing, empty selection and rollback on a missing identity (1/1).
  The existing bulk status/inclusion PTY also passes (1/1, 12.97 s). A first
  PTY attempt found the action omitted from the explicit Outline menu despite
  registry registration; the menu projection was corrected and the journey
  then passed. Formatting, diff checks, terminal test-target check, and
  warnings-denied Clippy for storage/app/terminal all pass. This adds one
  planning field only; broader bulk editing and human acceptance remain open.
- The shared PTY harness now waits for rendered menu-category changes rather
  than queuing fixed Right-arrow bursts, and waits for the ready authoring pane
  before sending F10 in its Insert workflow. It does not change assertions or
  claim to explain every intermittent T4 failure. Its focused failing journeys
  passed previously; there has been no full rerun, per the revised Alpha test
  policy.
- Alpha 97 is published at `test-builds/alpha-uat-97-c94c38f/`, from pushed
  revision `c94c38f6238f70af7f0a4c3ce957781b798c63e7`. Launch with
  `./test-builds/alpha-uat-97-c94c38f/run.sh`. The package verifier and
  immutable SHA-256 checks pass. Isolated offline release build, synthetic
  sample DB integrity, startup/sample-open/clean-exit smoke, pane prefix
  create/restore regression, and production diagnostic-sidebar PTY workflow
  passed before and after bundle relocation. This is exploratory; no full T4
  or human acceptance is claimed. See the package's
  `BUILD-MANIFEST.md`, `VERIFICATION.md` and `KNOWN-LIMITATIONS.md`.
- Safe retention now shows managed Alpha 95, 96 and 97. Historical incomplete
  Alpha 89 is unmanaged and preserved. Missing old registered packages 88 and
  90–94 were deferred and untouched. No user-owned `UAT/` or `current-test/`
  data was modified.
- User policy now explicitly permits exploratory Alpha packages without a
  passing T4 suite. Routine development must not rerun full T4; retain T4 for
  Beta preparation and justified cross-cutting integration checkpoints. Alpha
  manifests must identify exact known failures and unverified functionality.
- Latest coherent pushed application revision before the packaging-policy
  increment: `e1d460676f1d9ae42b206bf1bb802e5c9f9fe4c3`. The working tree has
  uncommitted PTY harness synchronization edits; they are excluded from the
  package unless separately committed. Do not discard them.
- Two T4 runs on `e1d4606` did not pass. Run 2 completed with 126 PTYs passing,
  4 failing, 1 ignored; terminal units 685 passing, 0 failing, 4 ignored.
  Failures: `insert_date_time_and_file_work_through_the_real_insert_menu`,
  `outline_scope_and_scene_search_are_independent_through_a_real_pty_restart`,
  `production_pty_secondary_research_workspace_keeps_independent_editor_contexts`,
  and `scene_rename_from_the_context_menu_is_editable_and_persistent_in_a_real_pty`.
  Each passed individually on the same revision. Evidence suggests PTY timing
  or input synchronization, but no root cause is proven. Do not label T4 as
  passed. User has asked to stop investigating intermittent failures absent a
  reproduced application defect or credible data-integrity risk.
- First-run and menu timing synchronization improvements remain uncommitted in
  `apps/terminal/tests/pty_smoke.py`; Python syntax and `git diff --check` pass.
  Focused retests passed for the insert-menu workflow, outline scope, secondary
  research pane and scene rename before the most recent interrupted targeted
  rerun. No Rust implementation change is in that working diff.
- Alpha 96's human outlining rejection remains unresolved at the acceptance
  level. The targeted repairs in `754d40a`/`a612be5` plus issue-test correction
  `e1d4606` have focused evidence, but require human retest. Do not wait for
  that retest before functional development.
- Next: package Alpha 97 from the latest pushed revision with compile, package
  integrity and package smoke only; do not run T4. Then continue approved
  outlining functionality (metadata filtering, presentation sorting and bulk
  editing) with focused T0–T2 checks. Preserve user-owned `UAT/`, `__pycache__`
  and all private fixture content.
- Commit `754d40a` is pushed with the initial corrections: terminal
  `Event::Paste` edits multiline Synopsis and text prompts; Goal/Outcome fields
  use modes distinct from buffer-close prompts; association dialogues create
  and immediately link a POV character, participant, location or plotline;
  custom metadata opens a custom-only picker; and the empty Outline renders
  creation bindings and menu guidance. It also changes Esc after opening an
  item from Outline/Scene Cards to return to that view.
- Targeted evidence on `754d40a`: `cargo check --offline -p
  writers-ide-terminal --tests`, warnings-denied terminal all-target Clippy,
  formatting, Python syntax and diff checks pass. Production PTYs pass for
  empty-project entity creation and persisted associations (1/1, 86.65 s),
  multiline synopsis/Goal/Outcome/custom metadata and save/reopen (1/1,
  276.97 s), real Insert/Shift+Insert/Ctrl+Shift+Insert input from empty Outline
  and Scene Cards (1/1, 8.24 s), bracketed desktop paste and persistence (1/1,
  2.91 s), and editor-to-origin Outline Esc return (1/1, 10.01 s). Rendered
  empty-outline and custom-only picker unit tests pass.
- The last full T4 attempt on `86b7281` had 3 PTY failures and 1 ignored test;
  therefore do not package from that revision. Failures were the welcome
  dialog setup in `production_menu_authoring_workflow`, menu navigation in
  `removed_outline_filters_and_named_restore_actions`, and the writing
  challenge palette journey. Reproduce and fix these without weakening
  coverage, then run T4 on one committed revision before packaging Alpha 97.
- A T4 attempt on `754d40a` exposed a deterministic terminal-unit regression:
  generic history inference also returned from directly opened chapter prose.
  That run stopped at the failing test. The local correction now ties return to
  Enter from an Outline and restores the originating pane's selection and
  scroll. The targeted return and direct-open idle-Escape unit tests plus the
  production Outline PTY pass. This correction is uncommitted; run T4 on its
  pushed revision before Alpha 97.
- Preserve untracked user-owned `UAT/` and Python `__pycache__/` directories.
  Do not stage private manuscript or package data. Human acceptance remains
  open for all Alpha 96 findings.

## Previous checkpoint — 6 December 2026, Alpha 95 and T4 regression repair

- Alpha 95 remains the latest package and is exploratory. The next UAT must
  pass the complete T4 workspace and production PTY regression on its exact
  committed revision; do not package or describe a smoke-only snapshot as fully
  regression-verified.
- The full T4 run on `f2bafb0` found 14 PTY failures. Targeted reproduction
  showed stale screen-label/menu assumptions in several tests, incorrect
  scene selection in split Cards and pane workflows, and an Escape expectation
  that contradicted the approved idle-Escape behavior. Those workflows now use
  explicit selection and named menus, assert rendered effects and persistence,
  and pass individually. One production defect was fixed: Spell Check's
  dictionary-add confirmation was overwritten by result refresh; the notice is
  now restored after refresh. Focused spell-check tests and dictionary PTY
  verification pass.
- Latest targeted evidence: split Outline/Cards independent-pane workflow,
  four populated-chapter removal journeys, outline structural undo/redo,
  last Scene Cards return, clean project opening, live manuscript counts,
  external-reference/independent-pane workflow, Scrivener import/edit/reopen/
  compile, spell correction, Ignore All, and project dictionary add/recheck all
  pass their relevant PTY cases. Formatting, Python syntax, terminal strict
  Clippy, and 10 spelling unit tests pass. **Full T4 has not yet been rerun**;
  the next action is to record this checkpoint, commit/push it, then run T4 on
  that exact revision. Package the next Alpha only if the full run passes.

## Previous checkpoint — 6 December 2026, Alpha 95 and outlining increment

- Latest implementation commit: `69e768d` (presentation-only scene sorting),
  pushed to `origin/master`. Its first T4 attempt passed formatting and
  workspace Clippy and ran workspace unit targets, but stopped before
  integration/PTy targets because the keymap proposal reference drifted after
  adding the new command. The review-only reference and registry inventory are
  regenerated and their consistency test now passes. Full T4 must be rerun on
  the updated commit before the next UAT package.
- Alpha 95 is at `test-builds/alpha-uat-95-6bbf035/`; launch
  with `./test-builds/alpha-uat-95-6bbf035/run.sh`. It passed package build,
  smoke and checksum verification, but is an exploratory snapshot, not full T4
  or human acceptance. Alpha 94 is likewise exploratory; previously working
  functionality has not all been reverified against that exact revision.
- The author requires the next UAT package to follow a full T4 workspace and
  production PTY regression on its exact source revision. Do not label Alpha 94
  or 95 fully regression-verified releases.
- Managed packages now retain verified Alphas 93–95. Alpha 92 was pruned only
  after verified writable-data preservation. Missing Alpha 88/90 registry
  paths and incomplete Alpha 89 remain deferred and preserved.
- Commit `69e768d` adds pane-local scene row sorting by
  title, configured status or actual word count, available by a named Outline
  menu action and shared by Outline/Scene Cards. Saved hierarchy/order is
  unchanged and sort choice is session-persisted. Production PTY verifies the
  visible chooser, both presentations, close/reopen and persisted original
  scene positions (1/1, ~36 s). Focused Outline units pass 47/47, related
  Outliner column/filter PTYs pass 3/3, strict terminal Clippy passes. The first
  PTY run exposed a missing explicit menu projection; a later assertion was
  corrected to verify actual positions rather than creation-timestamp ordering.
  The full T4 rerun is pending. The only current generated-reference changes
  update the review-only keymap inventory for the new unbound menu command;
  no proposed keymap was activated.
- Current outlining coverage includes structural multiline synopses and
  planned-word targets; persisted Compact/Planning/Progress columns; saved
  typed-query filters; presentation sorting; Scene Cards metadata; individual
  and bulk status/inclusion; character, plot, location, chronology and custom
  metadata editing. Remaining approved work includes broader bulk metadata
  editing and complete novel-planning journeys. Human UAT remains open.
- Continue with targeted T0–T2 checks, T3 at an outlining checkpoint, then run
  T4 before packaging. Preserve untracked `UAT/` and Python `__pycache__/`
  directories. Do not stage private manuscript material.

## Historical checkpoint notes (superseded by the current checkpoint below)

### Previous checkpoint — 6 December 2026

- Current local change adds `Outline > Filter Outline by Saved Query…`, reusing
  existing typed saved-query definitions. The chosen query ID is pane-local,
  session-persisted, and applied to the same hierarchy in Outline and Scene
  Cards; matching scene branches retain their ancestors, while stored
  placements/order remain unchanged. New production PTY journey verifies
  selection, filtering, Scene Cards parity, close/reopen persistence and
  unchanged storage relationships (1/1, 33.35 s). Focused Outline units pass
  45/45, terminal test-target check, strict Clippy, formatting and diff checks
  pass. Planning metadata columns also render in Scene Cards, including
  structural synopsis/target and scene POV, plot, location, chronology and
  custom fields; its PTY passes (1/1, 32.82 s). No full T4 run. These follow-up
  changes are not committed yet.
- Current local outlining increment adds per-pane Compact, Planning and
  Progress Outliner column presets plus optional synopsis, planned words,
  character, POV, plot, location, chronology and custom-metadata values.
  Column choices are included in workspace session snapshots and render from
  the same hierarchy source in Outline/Scene Cards. Inclusion remains visible.
  A production PTY journey selects Planning, inspects rendered planning values,
  closes/reopens, and confirms they remain visible; this passed 1/1 (26.88 s).
  The focused Outline unit group passes 45/45. `cargo check` and warnings-denied
  terminal Clippy pass; formatting and diff checks pass. One initial PTY failure
  was a stale test-screen size after resize, corrected in the harness. Existing
  list rows remain width-constrained; the Selected Outline Item panel shows the
  complete selected synopsis. Filtering, sorting and bulk metadata editing are
  still incomplete. The increment is committed and pushed as `4410f78`.
- Alpha UAT 93 has been built from pushed revision
  `4410f7858f3d788ca1db9c12efeb07db07af9434` at
  `test-builds/alpha-uat-93-4410f78/`. Its checksums and bundle verify, and
  build, synthetic sample, startup/sample-open/clean-exit, sidebar, and prefix
  smoke checks passed. Its automatic retention initially encountered a stale
  missing Alpha 88 registry entry and incomplete Alpha 89 bundle. The fix is
  pushed as `8e27bac`; retention now safely keeps verified Alphas 91–93,
  preserves Alpha 90 writable data before pruning its bundle, and defers the
  missing/incomplete paths. Alpha 89 remains untouched and is listed as
  unmanaged/preserved. Alpha 93 remains checksum-verified. This is not full T4
  or human acceptance.
- Latest pushed outlining source is `4410f78` (`feat(outline): add persisted
  planning column presets`). The synopsis/target implementation began at
  `9ff013d` (`feat(outline): edit and persist structural synopses`).
- Latest pushed source is `8e27bac` (`fix(release): defer stale UAT registry paths safely`);
  source changes after Alpha 93 have not been packaged. `e89d52d` is also pushed
  and handles incomplete historical bundle classification.
- Alpha UAT 92 is immutable at `test-builds/alpha-uat-92-1e4071c/`; launch:
  `./test-builds/alpha-uat-92-1e4071c/run.sh`. It passed isolated release
  build, startup/sample-open/clean-exit smoke, pane/session checks, integrity
  and checksums. It does not contain the current outlining edits and is not a
  full regression result or human acceptance.
- The pushed outline increment stores synopses and planned word targets on
  structural nodes, provides multiline synopsis editing
  for scenes/chapters/sections, gives the selected-item panel keyboard focus
  and vertical scroll in both active and reference Outlines, and preserves
  structural synopses when duplicating branches.
- Verification on `9ff013d`: `cargo check --offline -p story-storage -p story-app
  -p writers-ide-terminal --tests`; strict targeted Clippy passed after two
  style corrections; storage `structural_` filter passed 12/12; production
  PTY `scene_custom_metadata_is_visible_in_the_production_outline_pty` passed
  1/1 in 241.68 s, including multiline scene/chapter synopsis edits, metadata
  workflows, Save/Quit and reopen assertions; formatting and diff checks pass.
- Outliner configurable columns/presets are now available. Metadata filters,
  presentation sorting and bulk metadata editing remain incomplete (#55/#68/#77).
  The synopsis field is currently
  persisted through schema migration 57. Human acceptance remains open.
- Next: continue completing the Outliner/Scene Cards workflow, prioritizing
  metadata filters, presentation-only sorting and bulk metadata editing before the next
  outlining checkpoint;
  do not stage user-owned untracked `UAT/`, Python `__pycache__/` directories,
  or any private manuscript data. After a coherent verified outline increment,
  commit/push and package the next Alpha from the committed revision.
- UAT packaging is available independently through
  `tools/build_latest_uat.sh`; its durable counter is at 92 and retains the
  three latest verified packages. Unsafe historical symlinks are never followed
  or removed; the retention correction is in progress. Never remove user data
  from unmanaged dirs.

- Branch `master`; `86d7a9c` is the latest pushed implementation checkpoint.
- This checkpoint changes focus validation and session checkpointing to read
  cursor, selection, scroll, narrowing, extra cursors and workspace state from
  registered pane records, instead of routing focused-pane values through the
  implicit `AppState` dereference.
- Targeted verification: focus transition unit (1/1), shared-document
  narrowing/session restore unit (1/1), restored-pane production PTY journey
  (1/1, 26.21 s), and pane restore/close production PTY journey (1/1, 20.39 s).
  Terminal test-target check, warnings-denied all-target Clippy, formatting and
  diff checks pass. No T3/T4 suite was warranted for these bounded changes.
- The #79 migration is incomplete: the `AppState` focused-pane dereference,
  legacy primary/secondary session deserialization, and other implicit state
  access remain. Human UAT remains open. Preserve untracked user-owned `UAT/`
  and `apps/terminal/tests/__pycache__/`.
- `active_scene()` now reads workspace and selected row from the focused
  registered pane explicitly. Search subset and independent registered-search
  pane tests pass (1/1 each); terminal test-target check and strict Clippy pass.
- For Editor panes, `active_scene()` now prefers the scene ID in the stable
  buffer key over a potentially stale outline index. The regression test
  deliberately gives a focused editor a stale row index and confirms the
  buffer's scene identity wins. That test and cached-document refocus test pass
  (1/1 each); the production three-pane author workflow passes (1/1, 142.65 s).
  Test-target check, strict Clippy, formatting and diff checks pass.
- Non-scene Editor buffers (including Scratch and external text) now resolve
  to no scene instead of falling back to an unrelated global scene selection.
  Regression tests for Scratch isolation and stale-index identity pass; the
  external-text read-only production PTY passes (1/1, 24.74 s). Terminal
  test-target check, strict Clippy, formatting and diff checks pass. Current
  uncommitted source and this handover/status update are this narrow follow-up.
- The implementation distinguishes the generic empty `manuscript-editor`
  placeholder (which retains its existing selected-scene fallback) from other
  non-scene Editor sources. Scratch-isolation plus stale-index tests pass
  (2/2); production external-text read-only PTY passes (1/1, 24.74 s). Check,
  strict Clippy, formatting and diff checks pass.
- Next: continue replacing implicit focused-pane reads/writes in persistence
  and active-view paths with direct pane/buffer ownership, adding affected
  author-workflow coverage. Use T0–T5 according to changed scope.

## 6 December 2026 — pane focus validation reads registered pane state

`focus_manual_pane` now obtains the previous workspace from the focused pane
record and validates the target pane's cursor, selection, extra cursors and
narrowing directly against the target buffer. It no longer validates those
values through implicit `AppState` focused-pane dereference. The focused-pane
transition unit passes (1/1), and the production PTY journey
`restored_pane_focus_uses_loaded_buffers_without_reloading_changed_files_in_a_real_pty`
passes (1/1, 26.21 s). Terminal test-target check, warnings-denied all-target
Clippy, formatting and diff checks pass. This is a bounded #79 state ownership
step; the global focused-pane facade and remaining primary-pane assumptions
still require migration, and human acceptance remains open.

## 6 December 2026 — viewport follow resolves the buffer-owning pane explicitly

`update_editor_scroll_to_cursor_for_buffer` now resolves the focused pane ID,
checks that its workspace and stable buffer identity match the requested
document, reads that pane's viewport/cursor/scroll/narrowing state, and writes
the resulting scroll position back to that pane. It no longer accesses those
values through the AppState focused-pane dereference. This keeps scrolling tied
to the actual displayed buffer and avoids a focus-state mismatch. The
focused-pane viewport unit passes (1/1); the production long-document resize
PTY passes (1/1, 11.73 s), as does the independent split-scroll PTY (1/1,
20.56 s). Terminal check, warnings-denied all-target Clippy, formatting and
diff checks pass. This is another bounded #79 state-ownership step, not full
migration or human acceptance.

## 6 December 2026 — undo/redo clamps only its owning pane view

Changed `clamp_focused_editor_view_after_text_change` to resolve the focused
registered pane directly and clamp that pane's cursor, text selection, extra
cursors and narrowing against the shared buffer revision. It no longer uses
`mem::take` on `AppState`'s focused-pane dereference and then copies values back
into the same PaneState. Shared document history remains in `DocumentBuffer`;
peer pane view state is untouched. The three targeted shared-document
undo/redo tests pass, including selection remapping and independent cursor and
narrowing. The production three-pane author journey passes (1/1, 141.13 s),
exercising cross-pane editing/undo, outline changes, clipboard, save and reopen.
Terminal check, warnings-denied all-target Clippy, formatting and diff checks
pass. This removes one state-migration path; the broader #79 migration and
human acceptance remain open.

## 6 December 2026 — targeted pane and project-open journeys on `d430d04`

After pushing the split state-checkpoint cleanup, ran additional production
terminal journeys on that exact revision: `production_pty_secondary_research_workspace_keeps_independent_editor_contexts`
(1/1, 38.82 s) and
`production_pty_independent_pane_buffers_external_reference_and_focus_workflow`
(1/1, 114.15 s). The latter exercises external read-only text in an existing
pane, internal clipboard copy/paste into a manuscript, focus cycling, switching
that pane to Outline without reverting to the old buffer, and persisted
manuscript content. The legacy Scenes/Outline focus test and split interactive
Outline/editor journey also passed (2.77 s and 67.88 s). These are targeted
T2 observations, not a T4 full regression or human acceptance. Also ran the
P0 project-open acceptance case
`clean_startup_open_activates_the_selected_manuscript_without_redundant_confirmation`
(1/1, 4.11 s): it opens a populated synthetic project through the startup
chooser and file browser, checks that the rendered outline has a selected item
and does not show the superseded Included/Excluded layout, opens the selected
scene, then verifies source text and chapter identity persist. This is
automated evidence for the specific UAT ambiguity only; human retest remains
needed. Continue with the next bounded #79 state-ownership correction and keep
UAT acceptance open.

## 6 December 2026 — Split no longer checkpoints view state into its focused pane

Removed the split path's redundant copy-back of cursor, scroll, text selection,
narrowing, extra cursors, workspace and selected row into the currently focused
`PaneState`. Those values already resolve through the focused-pane facade and
are owned by that pane; the copies were a leftover synchronization pattern.
Split still records the selected outline identity needed for later navigation
and carries the initial selection into the newly created pane as before. The
exact reported legacy Scenes pane production PTY passes (1/1, 2.77 s), and the
split interactive Outline/editor author journey passes (1/1, 67.88 s), including
reorganization, independent editing and persisted state. Formatting and diff
checks pass. This removes one redundant state-transfer site, not the remaining
focused-pane facade; human acceptance remains open.

## 6 December 2026 — Reference Library list and scroll state use explicit pane access

Extended the reader-state migration from `ea47e3f`: the Reference Library's
selected row and content scroll offset now also resolve through the focused
registered pane in input, rendering, opening, removal and navigation. This
removes implicit `selected`/`scroll` routing from the Reference Library paths;
the shared `AppState` dereference facade remains elsewhere and is still an
architectural migration dependency. `reading_panes_restore_independent_document_and_navigation_state`
passes (1/1), as does the production Research menu/note PTY (1/1, 12.12 s).
Terminal `cargo check --tests`, warnings-denied all-target Clippy, formatting
and diff checks pass. Human acceptance remains open. Next: continue migrating
remaining active-view state and add coverage for functional independent reader
panes across focus changes before moving to the next pane type.

## 6 December 2026 — Reference Library navigation state uses explicit pane access

Continued the bounded #79 focused-view migration: Reference Library reading
offset, reading/list focus, passage-selection anchor and active/removed-list
state are now accessed through the registered focused pane rather than
`AppState`'s implicit `Deref` field routing. Session persistence already stores
these values per pane and remains unchanged. Focused regression results:
`reading_panes_restore_independent_document_and_navigation_state` (1/1),
`reading_render_styles_notes_and_ignores_stale_annotations` (1/1), and
`production_pty_contextual_research_menu_creates_a_persistent_note` (1/1,
12.19 s). Terminal `cargo check --tests`, warnings-denied all-target Clippy,
formatting and diff checks pass. The first filtered test command used
`--exact` without the module-qualified name and selected zero tests; it was
correctly rerun without `--exact`. This is not removal of the focused-pane
compatibility facade or human acceptance. Next: continue the pane-state
migration and inspect reader lifecycle across view replacement and restored
peer panes.

## 6 December 2026 — Reference Library identity resolved from its pane

Removed implicit `AppState`-to-focused-`PaneState` access for the current
Reference Library document identity. Opening, reading, annotating, bookmarking,
removing, rendering and reference commands now resolve/set that ID through the
focused pane. The four `reading_` unit tests pass, including independent
Reference pane restoration/rendering; production Research contextual-menu and
persistent-note PTY passes (1/1, 12.05 s). Terminal check, strict all-target
Clippy, formatting and diff checks pass. Reading cursor/selection fields remain
pane-local but are still being migrated away from implicit field access. Next:
continue the bounded view-state migration, then verify independent Reference
pane interaction and exact remaining #79 journeys.

## 6 December 2026 — explicit focused-pane Search scope access

Moved scene-search result assignment and clearing to direct registered-pane
access in symbol search, command search, named-query selection and project-wide
search. These five production paths no longer access pane-local
`scene_search_ids` through the AppState dereference façade. The terminal unit
group filtered by `search` passes 18/18, including independent Search-pane
contexts and search/Outline restoration. Formatting, terminal check,
warnings-denied all-target Clippy and diff checks are being run for this slice.
No PTY path changed; the full terminal/workspace suites were not rerun. Next:
continue removing implicit pane-state access in coherent groups without
changing the reviewed author behavior.

## 6 December 2026 — explicit focused-pane Outline scope access

Removed implicit `AppState`-to-`PaneState` dereference from Outline narrowing
restoration, hoist/widen command availability, and widen execution. These paths
now resolve the registered focused pane directly, making scope state ownership
visible at the use site without changing the `Deref` transition elsewhere.
`outline_scopes_and_scene_search_keep_peer_views_across_restore` and
`narrowed_outline_and_split_layout_restore_after_restart` pass (2/2). The
production PTY
`closing_spellcheck_origin_retires_activity_through_the_production_pty` was
also rerun at `a8a33d7` and passes (1/1, 10.26 s), confirming
application-owned Spell Check cleanup when its author origin closes. Formatting,
terminal test compilation and focused strict Clippy pass. This is a bounded
#79 state-routing increment, not removal of the remaining focused-pane façade
or human acceptance. Next: continue replacing implicit view-state access in
production paths, and keep checking registered-pane identity and author-facing
workflows.

## 6 December 2026 — production PTY latency probe connected to regression suite

Added a Linux production-terminal PTY test around the existing synthetic
`latency-probe`. It creates an isolated one-scene manuscript, records 60
insert/backspace cycles, 60 rendered navigation events, handler/draw times and
autosave/session persistence timings, then verifies clean exit and that all
measurement series are present. Two debug/test-profile runs passed after
correcting harness sequencing (one initial run exposed that the harness sent
Quit before queued arrows had drained): input-to-visible edit p50 51.8–54.1 ms
/ p95 58.3–68.6 ms; navigation input-to-render p50 50.4 ms / p95 52.2–53.3 ms;
handler p95 14.6–15.1 ms and draw p95 38.4–38.8 ms. Optimized release-profile
run passed in 3.80 s: edit p50 6.23 ms / p95 6.24 ms; navigation input-to-render
p50 4.95 ms / p95 9.16 ms; handler p95 2.36 ms and draw p95 6.80 ms. Release
autosave sample was 14.8 ms; only one save occurred in this short fixture. The
measurements use a tiny synthetic manuscript, so they do not establish
large-project or sustained-session performance. The release result does not
justify a speculative event-loop optimization; benchmark a larger real
authoring journey if that workload becomes a reported issue. The prior
1/2/4/8-worker sample and serial-only full-suite policy remain in
`DEVELOPMENT.md` and `AGENTS.md`; the sample does not prove full-suite
concurrency safety. Continue #79/#88 using targeted regression tiers.

## 6 December 2026 — viewport geometry is pane-owned

Moved the editor viewport width, height and last rendered rectangle from the
application facade into `PaneState`, alongside each pane's cursor, selection
and scroll. This removes another focused-view presentation singleton without
changing the recursive layout or its coordinate calculation. The focused-pane
unit regression verifies two views retain different viewport dimensions and
rectangles across focus changes. The long-document resize PTY passes (1/1,
11.24 s); the split-pane independent-scroll PTY passes (1/1, 20.70 s).
Terminal compilation, focused unit, strict all-target Clippy, formatting and
diff checks pass. Commit `7822905` is pushed. Human #79 acceptance remains
open; the wider pane migration is incomplete.

## 6 December 2026 — production PTY coverage for diagnostics focus changes

Added a production terminal journey for Compile Diagnostics → Next → Next →
Previous. It opens the first scene through Outline, then checks that each
command opens the correct manuscript source after focus has moved, while both
original manuscript files remain unchanged. Linux PTY test passes (1/1,
13.46 s). This closes the T2 coverage gap for the diagnostics navigation
correction in `0c29ac5`; it does not claim human acceptance. Formatting,
strict all-target Clippy and diff checks are being rerun for this test-only
follow-up.

## 6 December 2026 — restore saved hashes and keep diagnostic navigation with results

The terminal crate checkpoint initially exposed ten failures. Restored active
scene and chapter-prose buffers were seeded without the persisted content
hash, so their first subsequent Save correctly looked like an external-change
conflict. Session restoration now reinstates the exact hash returned by the
storage load. Compile Next/Previous now keep their result index on the stable
diagnostics pane while opening findings in the manuscript editor. Open-scope
search from an unsaved assembly draft maps the finding back into that draft's
buffer, preserving its identity and dirty text. Updated stale tests to mutate
modern pane-local session fields and assert current spelling UI labels and
focused-buffer saved state. Regenerated the keybinding inventory after the
command registry changed. The affected terminal target passes at four workers:
679 passed, 0 failed, 4 ignored (285.05 s). Focused affected tests passed;
formatting, diff checks and terminal all-target Clippy with warnings denied
pass. Human UAT remains required; no UAT package was produced.

## 6 December 2026 — Series browsing context follows its pane

Commit `68b2c2f` moves the active Series root, reference/removed-book view
flags, and reference rows from the `AppState` facade into `PaneState`.
Initial and switched projects seed the focused pane's Series root. A regression
opens two panes with different Series contexts and verifies each survives
focus changes. The focused test and all 11 `series_` unit tests pass; terminal
strict Clippy, formatting and diff checks pass. No dispatch or render path
changed, so this is T0–T1 rather than a PTY change. The broader #79 migration
and human acceptance remain open.

## 6 December 2026 — navigation history follows its pane

Commit `c051cf5` moves workspace back/forward history and manuscript
previous/next location bookmarks onto `PaneState`. A registered-pane focus
switch regression and existing bidirectional location/find-return regressions
pass (3/3); terminal check, strict all-target Clippy, fmt and diff checks pass.
Command dispatch did not change, so no additional PTY run was made for this
state-ownership increment.

## 6 December 2026 — revision and result navigation is pane-owned

Commit `c7945c6` moves snapshot/revision context, selected hunk, proposal
review rows/index/active flag and compile-diagnostic navigation index into
`PaneState`. Two panes retain independent review cursors through focus
changes. The focused pane-state regression plus revision hunk, proposal-row
and compile-diagnostic regressions pass (4/4); terminal check, strict
all-target Clippy, formatting and diff checks pass. No PTY suite was run for
this in-memory ownership migration.

## 6 December 2026 — search results and query context are pane-owned

Commit `31313ec` moves project-search hits, manuscript match locations, visible
result rows, current-match index and saved-query identity onto `PaneState`.
Two registered Search panes now retain independent result sets and indices
when focus changes. This context remains transient and is not restored after
project restart, matching the pre-existing persistence behaviour. Verification:
12 matching terminal unit tests and 5 matching production PTY journeys pass
(61.8 s); terminal check, warnings-denied all-target Clippy, fmt and diff
checks pass. Full workspace/PTy regression was not repeated for this bounded
state migration.

## 6 December 2026 — planning-board interaction state is pane-owned

Commit `805158a` moves planning-board identity, viewport bounds, mouse hit
area, drag gesture and connector selection from the focused `AppState` facade
into each registered `PaneState`. New sessions serialise board identity and
viewport with each pane; legacy global board fields remain readable and migrate
to the focused restored pane. A targeted round-trip test covers two panes with
different boards and viewports and the legacy migration. All five
`planning_board_` unit tests pass; terminal `cargo check`, warnings-denied
all-target Clippy, formatting and diff checks pass. No PTY or full-workspace
run was needed for this pane-local state/session boundary.

Forward-compatibility review for #103: the pane/buffer architecture leaves a
future seam for semantic theme inputs and an optional capability-gated asset
renderer, but rendering is still concentrated in `main.rs`, uses scattered
Ratatui colour literals, and has no centralized terminal-capability model.
Keep manuscript buffers free of presentation escapes and preserve semantic
assets/text fallbacks. No v1.1 visual refactor or dependency is introduced in
v1.0. Review recorded on #103.

## 6 December 2026 — explicit Save revalidates sources before baseline publication

Explicit project Save now rechecks the complete managed-file inventory and
hashes, plus the external SQLite revision, after staging the new generation
and immediately before publishing its manifest. If an attachment changes or
another DB connection commits during staging, Save rejects the candidate,
retains the previous manifest/source versions, and removes the unpublished
generation and temporary manifest. Deterministic race-hook tests cover both
cases. The final `story-storage` suite passes (147/147); focused cases pass
(2/2), warnings-denied storage Clippy, formatting and diff checks pass. This
narrows but does not eliminate the race after final validation and before
manifest rename; multi-file Save is not claimed atomic. Continue broader
terminal Save/Discard and recovery workflows (#38/#70).

## 6 December 2026 — keep reading and assembly identities pane-local in new sessions

New snapshots no longer serialize legacy global `reading_document`,
`reading_offset` or `assembly_draft` fields; each pane's view/source record is
authoritative. Deserialization remains compatible with older snapshots.
The modern shared-view session round-trip and legacy pane-session migration
tests pass (2/2), as do formatting, strict terminal Clippy and diff checks.
No PTY run was warranted. The test binary rebuild took 63 seconds for this
schema-only change, as recorded for test-tier planning.

## Previous checkpoint — 6 December 2026, before pane focus and checkpointing increments

- Branch `master`; latest committed implementation is `68b2c2f`, pushed to
  `origin/master`.
- Latest verification: all 11 `series_` terminal unit tests pass; strict
  terminal Clippy, formatting and diff checks pass. Earlier pane-state
  checkpoint tests remain as recorded below.
  At `31313ec`, 12 matching search unit tests and 5 production PTY journeys
  passed (61.8 s); planning/revision/search pane state changes are recorded in
  commits `805158a`, `31313ec`, and `c7945c6`.
- Latest broad evidence remains storage 147/147 at `e4c3508`; no full workspace/
  PTY run since `f753c0d`. Alpha UAT 90 remains the latest package from
  `59d47b3`.
- #79 remains active: board, search, revision/review, diagnostic and navigation
  histories are now pane-owned, but the broader shared-buffer/equal-pane
  architecture and author workflows are incomplete. Search/review context is
  still transient across restart, consistent with prior behaviour.
- #38/#70 persistence/recovery remain active; human acceptance is open. #103
  remains post-v1.0 with forward-compatibility constraints recorded in #103
  and this handover.
- Follow T0–T5 in `AGENTS.md`/`docs/DEVELOPMENT.md`; avoid repeating the
  2,446-second full PTY run after bounded changes. Leave untracked `UAT/` and
  `apps/terminal/tests/__pycache__/` untouched.
- Next: inspect remaining global event/view state for pane ownership, then
  continue an actionable Save/recovery case in #38/#70. Do not package UAT
  from these state-only commits.

## 6 December 2026 — omit global selected scene from new pane sessions

Modern session snapshots no longer write top-level `selected_scene`; the
focused pane's stable selection is authoritative. The optional field remains
readable for legacy sessions. Shared-pane view-state restoration and legacy
pane-session migration tests pass (2/2), as do formatting, warnings-denied
terminal Clippy and diff checks. No PTY run was warranted for this serialized
field boundary. The old terminal test target required a 66-second rebuild for
the focused change; this supports targeted T0–T5 test selection, not reduced
coverage.

## 6 December 2026 — stop writing the legacy global workspace field

New pane-based session snapshots now omit the top-level `workspace` label;
older session values remain readable as a fallback when pane records are
absent. The shared-document view-state round-trip asserts the field is absent
while preserving independent cursor/narrowing/focus. That test and the
maximized legacy-session restore test pass (2/2), along with format, strict
terminal Clippy and diff checks. T0–T1 only; no PTY rerun was warranted for
this session serialization change. Continue retiring compatibility state
only when legacy reads and pane-authoritative restoration remain covered.

## 6 December 2026 — session files stop writing a global active manuscript ID

New session JSON no longer writes top-level `editing_scene` or
`editing_content_unit`; stable per-pane `source_key` records are authoritative.
Serde still reads the old fields for pre-pane session migration. The shared
document/two-view restore test now asserts both fields are absent and verifies
independent narrowing, cursor positions and focused pane after reopening.
That test and two legacy session restoration tests pass (3/3); formatting,
terminal warnings-denied all-target Clippy and diff checks pass. This is a
serialization-only #79 increment; no PTY run was needed. The broad pane
migration and human acceptance remain open.

## 6 December 2026 — Spell Check pane-origin closure regression reproduced

Ran the existing exact production Linux PTY journey
`closing_spellcheck_origin_retires_activity_through_the_production_pty`
against the current terminal executable. It passed (1/1, 10.28 s): the test
opens a populated project, invokes Spell Check, follows a finding while the
checker remains active, closes the originating manuscript pane, and verifies
the temporary review pane is retired without changing source text. This
confirms the recorded stale-pane failure is covered and currently passes in
this Linux path; it is not Windows Terminal UAT or full #33 acceptance.

## 6 December 2026 — use cross-platform exclusive project locks

Storage now uses `fs2` for non-blocking exclusive project locks on supported
platforms instead of rejecting all non-Unix platforms. The process-local
shared lock registry and explicit release are retained. The focused lock
suite passes (3/3), including a second process being denied access and
reopening after release; warnings-denied storage Clippy, formatting and diff
checks pass. The complete `story-storage` crate suite passes (145/145); the
crate also cross-compiles for `x86_64-pc-windows-gnu`. Native Windows/macOS
runtime verification remains outstanding. The wider v1.0 persistence and
author-acceptance gates remain open.

## 6 December 2026 — spelling review surfaces selected-error context

The active Spell Check pane now identifies the selected finding as “Error N
of M”, reports how many remain, and names the current misspelling. The selected
result row displays its source sentence plus whether suggestions are available
or how to request them; the existing explicit correction, ignore, dictionary,
scope and close actions remain. Focused review/ignore unit regressions pass
(2/2), and the production broader-scope Spell Check → follow source → Save
Project PTY passes (1/1, 12.43 s), with rendered “remaining” and dictionary
reason checked. Formatting, terminal check, warnings-denied all-target Clippy,
Python harness syntax and diff checks pass. This improves review context but
does not implement eager suggestions or complete #33’s Word-style controls;
human acceptance remains open. Continue with a separately bounded #33 or
other v1.0 task using T0–T5 regression tiers.

## 6 December 2026 — remove duplicate legacy reference-pane toggle

Removed the obsolete “Hide or Show Reference Panes” View command and its
`reference-toggle` dispatcher route. Pane visibility is controlled by the
approved pane/layout commands; generic `window.maximize` remains the supported
maximise/restore interaction. The session restoration regression now exercises
that generic command, and registry/menu assertions keep the obsolete route
absent. Targeted tests pass (3/3): maximised layout/session restore, View-menu
applicability, and curated menu/registry inventory. The production split
Outline/editor View-menu journey passes (1/1, 73.56 s). Formatting, terminal
crate check, warnings-denied all-target terminal Clippy and diff checks pass.
This bounded command/menu correction does not close #79 human acceptance.
Continue the pane acceptance and v1.0 backlog under the repository T0–T5
policy; do not repeat the 2,446-second complete PTY suite for this change.

## 6 December 2026 — #79 retire the inert reference-layout preference

Removed the registered `view.reference-layout` palette command and its
`ReferenceLayout` application/session state. Source tracing showed it only
updated a saved preference and render-context key; no pane geometry code read
the value. Recursive `PaneLayout` remains authoritative. Old session JSON
containing `reference_layout` is accepted as an unknown legacy field and
ignored; current session JSON does not write it. The existing swap/maximise/
restore migration regression now includes the old field, and registry checks
assert the obsolete command is absent while both approved split commands
remain registered.

Focused session and menu-registry tests pass (2/2); the production
View-menu Outline/editor split PTY passes (1/1, 55.45 s), confirming the
interactive Outline and split workflow remains. Terminal crate check,
warnings-denied all-target Clippy, formatting and diff checks pass. T0–T2 only;
full workspace/PTY and human #79/#83 acceptance remain open.

## 6 December 2026 — #88 preserve the plain-text syntax hint on ordinary edits

Continuous rendering now updates its syntax hint conservatively for common
line edits: a known plain buffer stays known-plain through edits that add no
Markdown trigger bytes, while typing a trigger switches the hint to true.
Bulk or unknown mutations continue to invalidate the hint. Production typing,
Backspace, Delete, line joins and Enter use this bounded edit path. When
narrowing is off, those operations also avoid joining the entire document just
to update passage offsets; narrowed-passage edits retain their existing
full-text offset calculation.

Focused unit evidence covers hint preservation and Markdown activation,
100,000-row visible rendering, invalidation, narrowed-passage edit/reopen, and
rendered-editor navigation. An AppState regression exercises ordinary
Insert/Backspace/Delete/Enter handlers on a 10,000-line source and verifies the
plain hint survives. The production Outline-to-continuous-editor PTY passes
(1/1, 18.34 s), including editing and save/reopen. Debug-profile helper
timings: initial scan 31.56 ms, cached ten-row rendering 0.62 ms, and three
ordinary edit redraws 0.15–0.17 ms (previously 27.55–28.07 ms after each
edit). This is not a release build or end-to-end typing benchmark. T0–T2
passed: terminal crate check, warnings-denied all-target Clippy, formatting,
and diff checks. Full workspace/PTY regression was not repeated under the
tiered policy; human acceptance remains open. A subsequent optimized test
profile run of the same 100,000-row helper measured 1.51 ms initial scan,
0.115 ms cached render, and 13–21 µs for the three ordinary edit redraws. This
is still not a full packaged-app typing benchmark.

## 6 December 2026 — #79 stop serializing legacy visibility state

New session snapshots no longer serialize `secondary_panes_hidden`, which is
retained only as a read-compatible migration input for older sessions. The
existing migration test still covers `secondary_panes_hidden=true`; the
shared-view session test now also verifies the field is absent from newly
written JSON. Both focused tests pass (2/2). This removes a stale serialized
state path without changing current pane layout or old-session recovery.
Human acceptance remains open. Verification follows T0–T1; no production PTY
or full suite was needed for this serialization-only boundary.

## 6 December 2026 — #88 continuous view avoids full projections for plain text

Semantic formatting in continuous view initially regressed the 100,000-row
viewport case from the earlier 213.63 µs measurement to 1.84 s because it
projected the entire plain-text document and materialized every display line.
The continuous renderer now caches a conservative per-buffer Markdown-syntax
hint, skips semantic projection for ordinary text, and slices only visible
rows. The large synthetic viewport measures 28.30–29.38 ms for the initial
syntax scan and 0.25–0.67 ms for rendering its 10 visible rows once the hint is
cached; the combined first pass is about 28.55–30.05 ms. The plain-text case
asserts that no full semantic projection is built. The hint is invalidated with
text edits, and a regression verifies a plain buffer switches to semantic
rendering when edited to contain Markdown. This avoids the 1.84 s
full-projection regression. The test also measures three redraws after editing
the last row: 27.55–28.07 ms each in the Cargo test profile, because the
invalidated hint scans all 100,000 rows again. The release profile has not been
benchmarked; repeated large-buffer edit cost in a packaged build remains an
open performance check.

Verification: the cache/invalidation unit 1/1, continuous-view units 2/2, and
production Outline-to-continuous-editor PTY 1/1 (18.31 s) pass. The PTY verifies
rendered bold/italic scene and direct prose while saving/reopening unchanged
canonical Markdown. The first two post-change PTY attempts failed because the
harness queued Ctrl+/ immediately after Escape; a full input/render interval
now separates the two physical actions and the exact journey passes. Terminal
all-target Clippy with warnings denied, fmt, Python harness syntax, and diff
checks pass. T0–T2 only; no full suite rerun.

## 6 December 2026 — #88 continuous editing renders semantic formatting

The continuous manuscript editor now uses each source buffer's cached semantic
render projection, so bold/italic delimiters are hidden in rendered mode and
formatting is styled without changing canonical Markdown. Cursor and selection
ranges are mapped through each projection. Source mode still displays the
authored delimiters. A row-count guard falls back to source text if a future
projection changes line boundaries, preserving source-row identity.

Evidence: focused continuous-view unit tests 2/2 passed (including a 100,000-row
viewport case); the production Outline-to-continuous-editor PTY passed 1/1 in
18.00 s and verified formatted scene/direct prose, editing and persisted
canonical Markdown after reopening. The first PTY attempt failed at the
workflow-level assertion; the rerun passed, and no cause is claimed for the
first failure. Terminal all-target Clippy with warnings denied, formatting,
Python harness syntax and diff checks passed. This is Linux automation only;
human acceptance remains open. The full workspace and complete PTY suite were
not rerun under the tiered regression policy.

## 6 December 2026 — #79 external-text Escape preserves pane focus

The production pane-buffer PTY reproduced a remaining idle-Escape violation:
the focused read-only external-text handler advanced focus to another pane.
The normative #79 acceptance rule says idle Escape must preserve focus, view,
buffer and selection; explicit pane commands and mouse clicks change focus.
Removed only that implicit focus advance. The same production PTY now sends
Escape twice while Pane 2 displays an external file, verifies Pane 2 remains
focused with the same buffer, then continues the existing external selection,
cross-pane clipboard, save/reopen and pane-view workflow. Baseline failed at
the new focus assertion; after the correction it passes (1/1, 114.58 s).
Formatting, Python syntax, `git diff --check`, and terminal all-target
warnings-denied Clippy pass. Linux PTY evidence only; author and Windows
Terminal acceptance remain open. Next: continue #79 shared-pane lifecycle and
input-routing acceptance, then other v1.0 workstreams. Use T0–T5 selection;
do not rerun the 2,446-second full PTY suite for this bounded handler change.

## 6 December 2026 — #79 production mouse-focus view and outline selection round-trip

Extended the three-pane production PTY to reproduce the reported case directly:
Pane 3 switches from Scene Two to Outline, selects Chapter Six, a focus-only
mouse click moves to Pane 1 and back, then the test verifies Pane 3 is still an
Outline with Chapter Six selected before explicitly returning it to Editor.
The journey passes (1/1, 140.31 s), including the existing edit/autosave,
clipboard, save and session-reopen checks. Two earlier attempts exposed test
harness mistakes rather than application defects: one assumed equal pane
widths, and another clicked on an outline row, legitimately selecting that
row. The final helper derives the pane rectangle and clicks its title area so
the test isolates focus from selection. No app behavior changed in this
checkpoint. This is automated Linux evidence only; #79 human UAT and Windows
Terminal acceptance remain open. Next: continue remaining #79 focus/input and
state ownership acceptance, then return to other v1.0 workstreams. Regression
execution follows T0–T5; the full PTY suite is not repeated for this bounded
journey change.

## 6 December 2026 — #79 removes implicit Outline return on Escape

Applied the author-approved #79 amendment: opening a manuscript item from the
Outline no longer creates a hidden return context, and Escape with no transient
operation no longer switches the pane back to Outline. Removed the
`PaneReturnContext` type, pane field, Escape dispatch and cleanup paths. The
normative KEY-08 now limits “return to invoking view” to cancelled transient
dialogues and states that idle Escape preserves pane/view/buffer state. Focused
unit tests pass (2/2), including explicit view switching after repeated Escape;
the production continuous-Outline PTY passes (1/1, 20.75 s) with idle Escape
preserving the manuscript editor and the View menu explicitly restoring the
Outline. Terminal all-target strict Clippy, formatting, Python syntax and diff
checks pass. This is automated Linux evidence only; #79 human and Windows
Terminal acceptance remain open. Next: continue the remaining equal-pane focus,
view-switch and buffer-lifecycle acceptance cases. Regression policy: select
T0–T5 by affected scope, without full-suite reruns for each bounded change.

## 6 December 2026 — #88 continuous deletion has only grouped undo history

Continuous cross-document Delete Selection and Cut no longer create or pop a
plain snapshot on the focused source buffer; the shared replacement operation
owns the grouped history entry. A unit regression verifies both source stacks
contain exactly one grouped snapshot, one Undo restores both sources and leaves
no residual undo entries. The production Outline PTY now exercises Edit >
Delete Selection, grouped Undo, and an additional Undo while confirming both
manuscript passages remain intact. Focused unit and PTY pass (1/1 each; PTY
9.91 s), terminal all-target warnings-denied Clippy, formatting, Python syntax
and diff checks pass. An initial PTY assertion expected a transient status
message that the normal autosave footer replaced; it was corrected to assert
the rendered manuscript state. No content loss or atomic Save All guarantee is
claimed. Next: continue #79/#88, especially save/recovery and pane-state
acceptance, using T0–T5. Human acceptance remains open.

## 6 December 2026 — #88 replacement touches only selected source documents

Continuous selection replacement now stages text only for the ordered source
documents between the selection endpoints; an unrelated later source need not
be loaded. The renderer-neutral replacement service validates document IDs,
UTF-8 offsets and order directly instead of building a complete projection
before editing. A terminal regression unloads an unrelated later source and
still verifies grouped replacement, undo and redo. All 42 `story-document`
tests passed; the terminal grouped-replacement unit test and production
continuous-edit PTY passed (1/1, 6.63 s); strict warnings-denied Clippy for
both affected crates, formatting and diff checks pass. This is allocation
avoidance by scope; no end-to-end performance claim is made. Save All remains
sequential and non-atomic. Next: continue #79/#88 using T0–T5 and preserve the
human acceptance gates.

## 6 December 2026 — Find navigation preserves a dirty source buffer

Removed the block that prevented Find from opening a result in another scene
while the focused scene was dirty. The registered source buffer remains dirty
and intact; ordinary Save persists it after navigation. A focused unit test
and a production PTY journey verify opening the correct target, preserving the
source edit, saving both documents, and reopening them without content loss.
The PTY passes (1/1, 4.83 s); the focused unit test passes. The first PTY
fixture used a case-sensitive query against lowercase text, and the corrected
author journey explicitly closes Find before Save. #79 remains open; human
acceptance is pending. Next: continue the remaining pane and editing acceptance
criteria using the T0–T5 policy. After commit `dc7cd11`, the adjacent no-
function-key authoring PTY also passed (1/1, 13.64 s).

## 6 December 2026 — #88 selection copy stays source-local

Cross-document copy no longer joins every participating source buffer and
constructs a complete `ContinuousProjection`. It orders the stable source
positions, extracts just the selected byte ranges directly from each source's
line buffer, skips empty selected documents, and preserves paragraph breaks
between copied source chunks. UTF-8/grapheme ranges, reverse selection, empty
intermediate sources, and same-document selection are compared against the
existing projection as an oracle. The focused equivalence and dirty-container
tests pass, as does the production cross-source select/copy/edit/undo/save/
reopen PTY journey. Terminal all-target strict Clippy, formatting and diff
checks pass. This optimizes clipboard extraction but does not alter grouped
multi-buffer history or sequential Save All guarantees. Next: continue #79/#88
acceptance work using T0–T5 tiers.

## 6 December 2026 — #79 focused Outline opens in its pane with peer state intact

Extended the production pane-buffer PTY journey to reproduce the reported
multi-pane context: Pane 1 holds a read-only external reference, Pane 2 is an
Outline, and Pane 3 holds unsaved scratch text. Enter on the selected Later
scene opens that exact scene in Pane 2; the external buffer and dirty scratch
remain visible and unchanged. The test then explicitly discards the scratch
and closes Pane 3, verifying the remaining Outline survives. The first attempt
had an incorrect assertion expecting Arrival after selecting Later; screen
evidence showed the application had opened Later correctly. A second attempt
exposed a harness focus assumption after Pane 3 close, fixed by explicitly
focusing Pane 1 as the original workflow required. Final production journey
passes (1/1, 113.01 s); all-target terminal strict Clippy, formatting and diff
checks pass. This is Linux PTY automation; #79 human UAT and Windows Terminal
acceptance remain open. Next: continue the shared-pane migration and exact
UAT acceptance cases.

## 6 December 2026 — #88 continuous render latency follow-up

The first viewport-only renderer reduced styled output to visible rows but still
rebuilt a full `ContinuousProjection` on every draw. Replaced that render-path
projection with source line-count offsets and direct lookup of only visible
rows; anchor byte offsets are mapped directly over source lines rather than
joining a full source string. Editing, selection mapping and canonical source
buffers remain source-owned. The synthetic 100,000-row/10-row-viewport case
takes 213.63 µs in the latest local run, down from 48.06 ms immediately before
viewport-only rendering. This measures render-helper work, not end-to-end typing
latency. Focused render/offset, dirty-container, cross-source replace and
recovery/conflict tests pass, as does the production continuous edit/undo/save/
reopen PTY journey. Terminal all-target strict Clippy, formatting and diff
checks pass. Next: continue #88/#79 work and measure other realistic authoring
paths; retain the T0–T5 regression policy and human acceptance gate.

## 6 December 2026 — #88 grouped-save conflict recovery

A new failure-path regression replaces text across chapter prose and a scene,
then externally changes the scene before Save All. The prose document (earlier
in deterministic identity order) is saved; the externally changed scene is
preserved and its WIDE buffer remains dirty. Session restart keeps the saved
prose and external scene baseline intact and exposes the intended scene edit in
a recovered-manuscript buffer with a recovery notice. This confirms partial
Save All behavior is surfaced and recoverable; it does **not** provide atomic
multi-file writes. The focused test and terminal strict Clippy, formatting and
diff checks pass. Next: continue #88/#79 pane and author workflow coverage and
keep partial-write limits visible until persistence architecture can guarantee
stronger semantics.

## 6 December 2026 — #88 viewport-bounded continuous rendering

The continuous projection now materializes styled Ratatui lines only for the
visible row window and automatically positions that window to keep its source
cursor visible. Active and inactive panes use their own viewport height and
scroll; ordinary Paragraph scrolling is disabled for these already-windowed
rows. A synthetic 10,000-row measurement emitted ten visible rows in 9.64 ms
in the local test environment. The focused rendering/selection, cross-source
replace/recovery unit tests and production edit/undo/save/reopen PTY pass;
terminal strict Clippy, format and diff checks pass. This does not make
projection construction viewport-lazy: row metadata is still rebuilt by
scanning the full source text each draw, so repeat the measurement with larger
multi-document manuscripts and optimize if measured latency warrants it.
Next: test independent scroll restoration and long-document editor navigation,
then continue remaining #79/#88 acceptance criteria.

## 6 December 2026 — #88 unsaved multi-source recovery verified

A focused recovery regression now performs an unsaved cross-source replacement,
checkpoints the session, reopens the project, and verifies the canonical
content-unit and scene files remain at their saved originals while two distinct
recovered-manuscript buffers retain their changed text and the recovery notice
is shown. The targeted test passes. This validates text preservation through
the existing session recovery format; the grouped undo transaction itself is
not persisted, and conflict behavior for multi-source Save All remains a
separate limitation. Next work: measure and bound continuous-view redraw for
large synthetic manuscripts, then continue #88 author workflow and pane
acceptance coverage.

## 6 December 2026 — #88 grouped replacement interleaving verification

Verification now includes a later independent edit in one source while a
cross-document replacement group remains pending. Undo refuses the group
without mutating either source until the later edit is undone; the next group
undo/redo then restores/applies both sources together. The same production PTY
journey verifies Shift+Arrow selection, internal copy, replacement, one-step
Undo of both documents, and subsequent edit/Save/reopen. Focused unit and PTY
tests pass, along with strict terminal Clippy, formatting and diff checks.
Group history remains in-memory and Save All remains a sequence of journalled
document writes rather than an atomic multi-file transaction. Next: verify
recovery after restart/save conflict and measure/optimize large continuous-view
rendering. #88 human acceptance remains open.

## 6 December 2026 — #88 cross-source replacement with grouped undo

Cross-source selection can now be replaced, cut, pasted over, or replaced by
ordinary typing. The operation prepares source-local text changes first, marks
each affected shared buffer dirty, and records one shared history group. Undo
and redo apply the group only when it is at the top of every participating
document's history; if another edit prevents a safe all-document step, WIDE
refuses without changing buffers. A regression checks source content, one-step
undo/redo and Save All persistence. Production PTY now sends the full
Shift+Down/Shift+Right selection, Ctrl+C, replacement, one Ctrl+Z restoring
both source documents, then continues editing/saving/reopening with content
integrity. Focused unit and PTY tests pass, as do terminal all-target strict
Clippy, formatting and diff checks. This establishes in-memory grouped undo,
not atomic filesystem writes: a Save All failure can still require recovery of
individually journalled files, and group history is session-local. The next
entry verifies later-edit interleaving refusal; recovery and reopening and
large continuous-view profiling remain outstanding. #88 human acceptance
remains open.

## 6 December 2026 — #88 cross-source selection projection

The continuous pane now represents a selection anchor as stable document ID
plus source byte offset. Shift+Arrow crossing a source boundary preserves that
anchor; selection rendering and the local clipboard map the range over each
source buffer while excluding synthetic boundary labels. A populated synthetic
chapter regression checks copied text and highlighted spans in both documents.
Production PTY coverage sends Shift+Down and Ctrl+C, then edits/saves/reopens
and confirms the scene changed while source prose did not. Focused case passed;
the 3-test continuous-filtered unit subset passed; PTY journey 1/1 passed;
terminal strict Clippy, formatting and diff checks passed. A first test run
revealed that its prose fixture had a title but empty body, which was corrected
and retested. Cross-source cut/delete, replace/paste and transactional
multi-buffer undo/redo remain unsafe/unimplemented because history is currently
per document; implement that group semantics before editing multiple sources
with one selection. Scroll/large-book performance, semantic Markdown and human
acceptance also remain open. Next step: implement a document-group edit history
for cross-source replace and prove atomic undo/redo, Save All, crash recovery
and session restoration across the affected buffers.

## 6 December 2026 — #88 cross-document selection and copy

Continuous panes now retain a source-identity/byte-offset selection anchor when
Shift+Arrow crosses a source boundary. The transient projection maps that
selection back to per-document ranges for rendering and WIDE's existing local
clipboard; boundary labels remain excluded. Opening a continuous view clears
the old document's selection/scroll so it cannot contaminate the new context.
A synthetic regression verifies source-local text, copied content and visible
selection on both sides of the boundary. The production PTY workflow sends the
actual Shift+Down and Ctrl+C sequences, then edits, saves, returns to Outline,
reopens and verifies source-specific persistence. Relevant unit tests, the
continuous-filtered unit subset (3 passed), the PTY journey (1 passed), strict
terminal Clippy, formatting and diff checks pass. Cross-document cut/delete,
replacement/paste, shared transactional undo, scroll/large-book performance
and semantic Markdown rendering remain incomplete. Do not imply #88 is
complete. Next, design safe multi-buffer edit history for a single cross-source
replacement and verify Save All/recovery across the affected documents.

## 6 December 2026 — #88 live continuous-edit projection checkpoint

The terminal now opens a populated chapter/section as a transient ordered view
over its existing shared scene and prose buffers. Boundary rows are
non-editable; moving across a boundary switches the pane's source identity and
keeps edits in that source buffer. Existing dirty buffers are reused, and the
source list is restored with the pane session. A production PTY journey opens
the outline, edits across prose/scene sources, saves, returns to the outline,
reopens the project and verifies only the intended source changed. The terminal
unit suite passed 665 tests (4 ignored) at four workers; the focused projection
render test passed, terminal all-target Clippy with warnings denied, formatting
and diff checks passed. One strict Clippy finding in the new renderer was fixed
and the focused test/checks rerun. This is partial #88 implementation, not
complete continuous editing: cross-document selection, clipboard, deletion,
replacement and semantic rendered-Markdown editing remain outstanding. Review
large-manuscript render cost before expanding this path. Uncommitted source is
limited to `main.rs`, `pane_registry.rs` and the continuous-edit PTY test; keep
the user-owned `UAT/` and Python cache untracked and untouched. Next: implement
source-aware cross-document selection/edit operations with Save All and undo
coverage, then profile viewport rendering on a synthetic large manuscript.

## 5 December 2026 — #88 grapheme-aware projection coordinates

`ContinuousProjection` now maps terminal grapheme-column positions to
document-local UTF-8 offsets and maps valid source offsets back to visible
projection coordinates. This is needed for composed characters and emoji;
synthetic inter-document boundary rows remain non-editable. Focused regression
covers round trips, a combining grapheme, an emoji, boundary rows, and
rejection of an offset inside a grapheme. `cargo fmt --all -- --check`, the
focused `story-document` test, and `git diff --check` pass. This is still
mapping infrastructure: the production editor does not yet render or edit a
continuous multi-document view. Next: bind the projection to loaded shared
buffers, then add source-aware caret/edit routing and a production PTY
save/reopen journey.

## 5 December 2026 — #88 ordered source descriptors

`story-app::WriterApp::list_manuscript_documents` now returns the stable scene
and direct-prose identities in outline order for a selected structural node or
the whole outline, using metadata-only storage queries. It keeps excluded text
visible to the author and excludes unplaced scenes from the manuscript-order
projection. A focused application test verifies ordering and identities.
Formatting, affected-crate strict Clippy and the focused test pass. This is
source enumeration groundwork, not continuous editing: the production terminal
still opens its separate assembly-draft buffer and has not connected these
descriptors to the shared editor buffers. Next #88 step: construct a transient
projection from the live document buffers and route caret/edit operations to
the mapped source identity without persisting a concatenated replacement.

## 5 December 2026 — #103 v1.1 presentation forward-compatibility

Reviewed the author-created TideMail-inspired presentation issue against the
current code and approved constraints. It remains post-v1.0: no Ratatui
replacement, theme refactor, graphics protocol, or new dependency is justified
now. The pane/shared-buffer model is compatible with future semantic themes and
optional image rendering if render inputs remain separate from pane and buffer
state, and graphics remain capability-gated with text/alt fallback. Current
future-facing debt is the concentrated renderer, scattered literal colors, and
absence of centralized terminal capability detection. These do not block v1.0.
The assessment is recorded in [issue #103](https://github.com/rdearman/WritersIDE/issues/103#issuecomment-7447483789).
In touched v1.0 rendering code, avoid unnecessary new literal styling and
preserve semantic asset references; this is a guardrail, not visual-work scope.

## 5 December 2026 — outdated pane status hint corrected

The generic non-editor workspace footer no longer advertises Tab/Shift+Tab as
pane/view navigation. It now displays the approved Ctrl+Backslash followed by
Tab/pane number, and mouse focus. Evidence: focused terminal unit test 1/1,
format check and `git diff --check`. This only repairs the hint; #79 remains
open for the broader architecture and human acceptance.

## 5 December 2026 — tiered verification and bounded PTY benchmark

- Adopted the T0–T5 policy in root `AGENTS.md`, `docs/DEVELOPMENT.md` and the
  UAT build guide. Full workspace/PTy regression is a deliberate T4 checkpoint,
  not an automatic rerun after each bounded implementation change. CI now runs
  format, Clippy, unit/binary tests and author-workflow tests on ordinary pushes;
  full workspace regression remains available through manual workflow dispatch.
- A representative set of eight production PTY journeys took 326.49 s serial,
  168.56 s at two concurrent isolated processes, and 120.44 s at four. A second
  four-worker wave passed in 118.89 s. At eight workers, seven passed and the
  fiction project-creation/save journey failed while in destination selection;
  it passed alone in 34.31 s and in both four-worker waves. Do not use eight
  workers; the sample supports four as a ceiling but does not prove full-suite
  parallel safety. Full release regression remains serial pending a dedicated
  complete-suite concurrency checkpoint.
- Slowest sample journeys were the three-pane workflow (118.56–122.31 s) and
  independent pane/reference workflow (84.19–88.57 s). The PTY harness's
  `read_for` uses `select` and returns on input; the 50 ms sleep is child cleanup
  polling and the 1 s sleep is an intentional signal interruption probe. The
  remaining long waits are event-state timeouts or deliberate application
  behavior. No safe fixed-delay removal was established. Each journey currently
  creates isolated project/home state and starts a real terminal process, which
  is necessary for persistence and isolation assertions.
- On the full run, 121 PTY tests passed and one private-fixture test was
  ignored; it took 2446.27 s serially. The failed eight-worker benchmark case
  was one occurrence, not suppressed; its isolated and repeated four-worker
  runs passed. Automated verification does not replace human acceptance.
- The workspace non-PTY unit/binary command passed 1101 tests (4 ignored) both
  serially and at four threads. Summed crate-reported execution was 621.5 s
  serial versus 392.0 s at four threads. The socket-binding Ollama test needed
  the local permission grant. Fast CI now uses four threads for this tier; the
  full workspace/PTy release gate remains serial.
- Current checkpoint `53df5f8`: `cargo fmt --all -- --check`, CI YAML parsing,
  `git diff --check`, and `cargo clippy --offline --workspace --all-targets --
  -D warnings` pass. The four-thread workspace unit/binary run completed with
  1101 passed and 4 ignored after granting only the loopback socket permission
  required by the Ollama test.
- Next: continue the active v1.0 backlog using T0–T2 for bounded work and T3/T4
  at coherent checkpoints. Preserve serial T4 until full-suite concurrency is
  verified. Existing data handover and unfinished #79/#88 work remain active.

## 5 December 2026 — full workspace regression and session-layout recovery

- Ran `cargo test --locked --workspace -- --test-threads=1` on source
  `21d7072`. All workspace crate test binaries reached before the failure
  passed, including the terminal's 662 unit tests, four author-workflow tests
  and diagnostics. The production
  PTY suite reached 120 passed, 1 failed, 1 ignored: a pane-ID recovery case
  exposed that opening the restored document could create a provisional
  one-pane layout before rejecting the saved layout, leaving other restored
  panes registered but outside the visible tree.
- Cleared that provisional layout before applying restored geometry, so an
  invalid or absent saved layout is rebuilt from all restored pane records.
  The previously failing `remapped_pane_identities_survive_split_close_and_hidden_draft_recovery_in_a_real_pty`
  now passes, as does the paired restored-focus PTY. Four related session
  restore unit tests pass. Terminal all-target Clippy with warnings denied,
  workspace formatting and `git diff --check` pass.
- The workspace run is **not recorded as fully passing**: the full PTY suite
  itself is not recorded as fully passing because its run preceded the fix.
  After the fix, the complete production PTY suite passed **121, 0 failed, 1
  ignored** in 2446.27 seconds; the ignored case needs the author's protected
  local corpus. Human UAT remains separate and open. Re-run the workspace
  command at the next broad integration checkpoint.
- #103 was re-read: it remains an explicit post-v1.0 visual-presentation
  enhancement. Preserve the current Ratatui/shared-buffer direction; future
  semantic theme inputs, reusable render components, centralized terminal
  capability detection and capability-gated inline images with textual
  fallback remain considerations only. No #103 implementation or dependency
  was introduced. Assessment: https://github.com/rdearman/WritersIDE/issues/103#issuecomment-7440874285.
- Next: commit/push this focused #79 restore correction with the test evidence,
  then continue the active v1.0 backlog. #88's continuous-edit projection is
  only a library foundation and remains to be integrated into production panes.

## 5 December 2026 — continuous editing projection foundation

- Added `story_document::continuous_edit` as a renderer-neutral, transient
  projection over borrowed source descriptors and ordered stable document IDs.
  Text rows reference the original source allocations;
  boundaries are explicit non-editable rows. Position mapping and
  cross-document selection resolve to document-local UTF-8 ranges. A
  cross-document copy omits synthetic boundary labels and does not copy an
  empty boundary-only range. Replacement updates selected source documents
  while retaining every document identity and the unselected end-document
  suffix.
- This is a library foundation only. The terminal still uses its legacy
  assembly-draft workflow, which is a separate editable concatenation and does
  **not** satisfy #88. No menu, editor, pane, persistence or production author
  workflow was changed by this increment. Do not present it as continuous
  editing being implemented or verified end to end.
- Verification: full `story-document` suite **41 passed, 0 failed**;
  warnings-denied `story-document` all-target Clippy, workspace formatting
  check and `git diff --check` passed. Production PTY, complete workspace
  regression and human acceptance were not run for this renderer-neutral
  utility.
- Latest pushed source revision for this increment: `2e03927` (projection
  feature introduced at `f106766`); boundary-only copy regression fix:
  `4d932fc`.
- #103 remains post-v1.0. Its recorded forward-compatibility notes remain the
  guidance: keep presentation semantic and outside pane/buffer state, preserve
  text fallbacks for future capability-gated images, and avoid visual/theme
  work in v1.0. No #103 implementation was added.
- Next for #88: connect the projection to shared per-document buffers and a
  registered editor pane, then verify visible non-editable boundaries,
  cross-document selection/editing, peer-pane synchronisation and persistence
  through production PTY workflows. Retain the library tests as mapping-level
  regression coverage.

## 5 December 2026 — production pane and proofing workflows

- On source `46f7772`, production PTYs passed: `production_pty_legacy_scenes_sidebar_is_a_numbered_focusable_outline_pane`; `production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard`; `split_editor_panes_switch_and_save_independent_scenes_in_the_production_pty`; `shared_buffer_peer_can_reposition_caret_and_delete_through_the_production_pty`; `production_pty_independent_pane_buffers_external_reference_and_focus_workflow`; `closing_spellcheck_origin_retires_activity_through_the_production_pty`; `spell_check_broader_scope_and_save_project_keep_review_focus_and_document_identity`; and `grammar_review_can_correct_and_reopen_a_scene_through_the_production_pty` (8/8).
- This verifies rendered/input/persistence paths in the real terminal harness for these workflows. Human UAT remains outstanding; it is not a #79 acceptance claim. No candidate package was produced.
- The current pane architecture has a shared stable-identity buffer store and per-pane view state; active-buffer accessors are test-only. Continue other approved v1.0 work while preserving these passed PTYs as regression gates.

## 5 December 2026 — correction to workspace migration assumption

- `AppState` does not store a second workspace value. Its `Deref` and
  `DerefMut` implementations resolve legacy workspace field syntax directly
  to the currently focused `PaneState`. Therefore, the four commits adding
  `focused_pane_workspace()` wrappers and “stale global facade” tests did not
  establish a pane migration; their test setup mutated the focused pane through
  `Deref`. Those commits were reverted in `f3b571a`, and the Rust source is
  identical to `6238529`.
- The earlier claim below that `AppState.workspace` mirrored pane context is
  incorrect. Do not refactor this alias as if it were duplicate state. The
  `DocumentBuffers.active_id` field, `activate`, active-buffer dereference and
  test convenience accessors are guarded by `cfg(test)`; they are not part of
  the production binary. Production buffer operations use explicit identities.
  These shims may still mask mistakes in unit tests, so exercise affected
  workflows through production PTY tests; do not characterize them as runtime
  coupling or plan a production-facade removal that has already happened.
- `focus_manual_pane` also contained a stale comment and a no-op assignment to
  `self.workspace` immediately after changing `PaneStates.focused_id`. Because
  the assignment dereferences to the newly focused pane, it only wrote that
  pane's existing workspace back to itself. The no-op and misleading comment
  have been removed; pane-local cursor/selection behavior remains unchanged.
- The remaining #79 review should focus on actual production paths such as
  focused pane identity changes, per-pane buffer source selection, temporary
  view lifecycles, and renderer/input behavior. `DocumentBuffers.active_id`
  removal is not production work; retire its test-only compatibility shims
  only if they prevent useful regressions from exposing wrong-target behavior.
- The retained real behavior change is session restoration precedence at
  `6238529`, verified with the terminal suite (662 passed, 4 ignored). The
  subsequent redundant wrapper commits were reverted. Human UAT remains open.
- Correction posted on [issue #79](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7444461134).

## 5 December 2026 — session restoration follows focused pane records

- When a session contains stable pane-view records, restoration now chooses
  the focused pane's workspace and selection. Legacy top-level workspace and
  selected-scene metadata remains a fallback only for pre-registry sessions.
  A regression mutates those legacy values to disagree with the saved focused
  Outline pane and confirms the correct scene remains selected after reopen.
- Verification: full terminal binary suite **662 passed, 0 failed, 4
  ignored**; the targeted pane identity restore test passed (1/1), related
  session restore tests passed (4/4), strict terminal all-target Clippy,
  formatting and diff checks passed. Human acceptance and full workspace
  regression remain open.
- This is a focused #79 state-ownership correction. It does not complete the
  migration. `DocumentBuffers.active_id` is test-only at this checkpoint; the
  source ownership statement in the correction above supersedes earlier
  references to it as a production facade. No UAT package was produced.
- #103 remains deferred to v1.1; no visual/theme or terminal-image work was
  introduced in this v1.0 pane change.

## 5 December 2026 — runtime focus has one owner

- `PaneStates.focused_id` is now the only runtime focused-pane identity.
  `PaneLayout` retains recursive geometry and pane numbering only; its old
  serialized focus value is read once at session/named-layout migration
  boundaries for backward compatibility and is no longer written.
- Focus cycling, pane-number selection, split/close/maximise/resize, mouse
  geometry, drawing, saved layouts and session restoration now pass or update
  the registered pane identity explicitly. Rejected focus leaves the current
  registry focus unchanged. Legacy duplicate-ID restoration uses the old
  layout leaf to disambiguate records, rather than trusting a colliding
  session-level identity.
- Verification at `019508a`: terminal binary suite **662 passed, 0 failed,
  4 ignored**; production named-layout menu PTY passed (1/1), and the
  three-pane Outline/editor/clipboard PTY passed during this migration slice
  (1/1). Terminal all-target Clippy with warnings denied, formatting and diff
  checks pass. Full workspace tests and human UAT remain open.
- #79 remains in progress. Workspace and view fields reached through the
  `AppState` dereference are pane-local, not duplicated global fields. The
  `DocumentBuffers.active_id` facade is test-only. The claims in this
  historical checkpoint about an active production editor-buffer facade are
  superseded by the correction above; do not treat field syntax itself as
  duplicated ownership.
- #103 remains deferred to v1.1. Its future presentation seams are semantic
  style inputs, reusable render components, capability detection and
  capability-gated inline images with text fallback; no related refactor was
  included in this v1.0 change.
- Next at this historical checkpoint: continue auditing runtime pane
  lifecycle, context, and rendered/interactive view parity, then verify
  cross-pane editing, focus, session restore and production PTY workflows.
  Latest committed revision at this historical checkpoint: `019508a`.

## 5 December 2026 — saved layouts retain registered panes

- The full terminal suite exposed a valid saved-layout case that the previous
  registry invariant rejected: loading a one-pane saved layout while a second
  author pane is open must not delete that pane or its view state. Runtime
  validation now requires all active and maximised-restore layout leaves to
  reference registered pane IDs, while allowing other registered panes to be
  dormant under the selected named layout. Loading the saved two-pane layout
  restores the retained panes.
- Verification: terminal binary suite **667 passed, 0 failed, 4 ignored**;
  production three-pane Outline/editor/clipboard PTY passed (1/1); terminal
  all-target Clippy with warnings denied, formatting and diff checks pass.
  The saved-layout regression was then extended to type into pane 2's dirty
  scratch buffer, load a one-pane layout, and restore the split layout; the
  text, dirty state, registration and pane identity survive. That updated
  test passes individually, with strict Clippy, formatting and diff checks.
  On `1604090`, the production shared-buffer peer-edit PTY workflow also
  passed (1/1), including persisted editing through peer panes.
  Full-workspace regression and human acceptance remain open. The original
  full-suite run caught this invariant mismatch; the focused saved-layout
  workflow and pane-registry tests pass after correction.
- This is an incremental #79 correction, not completion: one registry and
  stable pane identities are preserved; hidden pane cleanup is not inferred
  from focus or layout selection. Next: continue the approved buffer/view
  ownership migration and author workflows. Latest verified source commit:
  `da6c4b9`; no new UAT package was produced.
- #103 remains deferred until post-v1.0. Its future-safe seams are semantic
  style/theme inputs to reusable render components and capability-gated inline
  images with text/alt fallbacks. Keep presentation outside pane, buffer and
  application state; retain Ratatui and avoid a speculative v1.0 theme or
  capability refactor. The renderer currently has scattered color literals
  and no centralized terminal-capability model.

## 5 December 2026 — remove privileged pane constructor terminology

- `PaneState::primary()` is now `PaneState::new(pane_id)`. Identity is
  explicit at construction; the homogeneous registry's initial pane still
  receives the first stable identity, 1. Runtime behaviour is unchanged.
- Verification: 116 pane-filtered tests and the registered-startup-pane test
  passed; terminal all-target strict Clippy, formatting and diff checks pass.
  No PTY rerun was needed for this constructor-only refactor.
- Current source commit before this slice: `31ce54b`; this change is pending a
  commit. Next #79 task remains removal of residual state-identity ambiguity
  and completion of integrated author workflows. Do not remove historical
  session fields needed for one-way compatibility without migration evidence.

## 5 December 2026 — construct layouts from registered pane identities

- Follow-up #79 slice removes two remaining runtime assumptions that a layout
  starts at pane ID 1. Added `PaneLayout::single(registered_id)` and used it
  when reconstructing retained pane trees and bootstrapping the Outline pane.
  New split numbering still assigns the first live pane slot 1 and subsequent
  panes stable slots; pane identity is no longer rewritten as a side effect.
- Verification: custom-ID layout and allocation overflow unit tests passed;
  narrow-layout restore, new-project registered pane, non-primary Outline
  bootstrap tests passed (4/4); production legacy Scenes/Outline bootstrap PTY
  passed (1/1); terminal all-target strict Clippy, formatting and diff checks
  passed. Full terminal suite from `d9c2a31` passed 664/0/4 ignored; rerun the
  full suite at the next integration checkpoint, not after this small slice.
- Latest pane identity commit `d9c2a31`; current source change is not yet
  committed. Continue #79 by removing remaining implicit/duplicated document
  context only where ownership is explicit and tests can preserve behavior.

## 5 December 2026 — runtime layout identity removed from pane state

- Continuing #79, deleted `PaneState.layout_id`, `for_layout`, and the runtime
  allocation/reconciliation paths that depended on a second identity. The
  recursive layout now contains registered stable `pane_id` values only.
- Legacy sessions retain a deserialize-only `PaneViewSnapshot.layout_id`
  field. A one-way restore-boundary mapper translates old active and
  maximised layout trees to registered pane IDs; malformed or ambiguous maps
  use the existing stale-layout recovery path. New session snapshots omit
  `layout_id`.
- Focused pane tests: 114 passed. The production three-pane Outline/editor/
  clipboard PTY and independent manuscript/external-reference focus/copy PTY
  each passed (1/1). The full terminal binary suite passed: 664 passed, 0
  failed, 4 ignored. One stale named-layout test fixture failed on the first
  full run because it deliberately made its layout ID differ from registered
  pane identity; the fixture was updated to use the new stable-ID contract and
  that test passed on focused rerun. Strict terminal Clippy, formatting and
  diff checks passed on the final tree. Latest verified/pushed commit:
  `d9c2a31` (`refactor(panes): remove runtime layout compatibility IDs`).
- Remaining #79 work: remove `AppState`'s implicit focused-editor facade and
  duplicated active document identity incrementally; verify shared-document
  undo/redo, multiple dirty buffers, Save All/autosave/conflict/recovery, and
  full author workflows. The migration is incomplete and human acceptance is
  open.
- The latest available frozen UAT at this checkpoint is Alpha 90 from
  `59d47b3` at `test-builds/alpha-uat-90-59d47b3`; all six listed SHA-256
  entries verify. It predates `d9c2a31`, remains unchanged, and no UAT 91 has
  been generated.

## 5 December 2026 — remove runtime layout-ID lookups from pane operations

- The current #79 slice uses registered `pane_id` values for renderer lookup,
  focused external-reference geometry, scene/content opening, close, review
  return, session layout validation, and named-layout save/restore. New panes
  receive their registry ID when added to the recursive tree. Rendering and
  routing no longer translate those leaves through `PaneState.layout_id`.
- `PaneState.layout_id` itself is still present for session restoration and
  identity normalization. This is not the completed migration. Next, move the
  legacy mapping to the one-way session decoding boundary, then delete the
  live field and compatibility lookup helpers. Preserve old-session recovery,
  named layouts, maximised restore trees and source-key reconnection.
- Verification: terminal binary suite **665 passed, 0 failed, 4 ignored**;
  production PTY journeys passed for three-pane Outline/editor/clipboard
  (1/1) and independent manuscript/external-reference focus and copy workflow
  (1/1); terminal all-target Clippy with warnings denied, formatting, and
  `git diff --check` passed. These results cover this source tree; they do not
  establish full-workspace verification or human acceptance. Human acceptance
  remains open. #103 remains a post-v1.0 visual issue; the
  forward-compatibility assessment is recorded in #103 and below. Keep styling
  semantic and avoid adding a capability/image dependency during v1.0 work.

## 5 December 2026 — pane operations validate layout identity first

- Pane lifecycle and ordering operations now require an active recursive
  layout to reconcile with registered pane identities. Temporary-pane cleanup
  closes layout leaves by stable pane ID, and pane reorder resolves the
  focused pane directly from the registry. Invalid/unregistered leaves are
  rejected without changing the layout or focus.
- Verification: new atomic invalid-layout regression passed; temporary pane
  replacement, origin cleanup, pane reorder/save-restore tests passed (4/4);
  production Spell Check activity-close PTY passed (1/1); terminal
  warnings-denied Clippy, formatting and diff checks passed. The full terminal
  unit suite result immediately before this increment was 664 passed/0 failed/
  4 ignored; it has not been rerun after these targeted changes.
- Next: move restored layout-ID mapping into the session migration boundary,
  then remove `PaneState.layout_id` as live state. Keep named layouts,
  maximised restore trees, temporary activity cleanup and the production
  multi-pane save/reopen workflow covered.

## 5 December 2026 — normalise layout IDs before replacing pane views

- The complete terminal unit rerun exposed one remaining migration-order bug:
  `open_pane_buffer` replaced a pane's legacy `layout_id` before normalising
  the layout tree, losing the mapping needed to reconcile that leaf. It now
  normalises active and maximised trees before any pane replacement and sends
  the registered pane identity to the common focus path. The split/review
  tests were updated to assert pane IDs after migration, rather than obsolete
  geometry IDs.
- Final full terminal unit run on the working tree: **664 passed, 0 failed,
  4 ignored** (668 total). The affected production Spell Check activity-close
  PTY passed (1/1); terminal all-target Clippy with warnings denied,
  formatting and diff checks passed. This is automated verification, not
  human acceptance or full-workspace verification.
- Next: continue moving legacy ID handling into the one-way session boundary;
  remove `PaneState.layout_id` from runtime state only after session restore,
  named layouts, temporary activities, pane close and restore all operate on
  stable pane IDs. Preserve the existing production workflow tests.

## 5 December 2026 — remove remaining focus-time layout-ID translations

- Follow-up to `40a08f1`: active focus callers in Outline setup, review return,
  source-buffer navigation, spelling and reference workflows now use each
  registered pane's stable identity directly. Those routes no longer pass a
  legacy geometry ID as their focus target. `PaneState.layout_id` is still
  consumed by other runtime paths as well as session/layout compatibility; it
  has not yet been removed from runtime state.
- Focused Spell Check navigation/source-origin tests (2/2), pane identity
  reuse (1/1), and the production PTY for closing a Spell Check activity while
  preserving author panes (1/1) passed. Terminal all-target strict Clippy,
  formatting and diff checks passed. Full workspace suite has not been rerun.
- This remains an incremental migration: `PaneState.layout_id`, the
  `AppState` focused-view façade, and session compatibility fields still
  exist. Next remove runtime `layout_id` ownership by moving legacy mapping
  into the one-way session migration boundary, then replace remaining primary
  or secondary assumptions with direct stable IDs and verify workspace
  save/restore and production multi-pane workflows.

## 5 December 2026 — focus routing now uses registered pane identity

- The current working #79 increment removes `layout_id` translation from the
  central focus operation and the editor/source-buffer focus helpers. Layout
  identities are normalised before focus, then only registered `pane_id`
  values are accepted by the focus path. Reopening an already-present author
  view now uses the same focus operation as other panes. Named-layout tests
  were updated to exercise the stable-ID contract after legacy-tree
  normalisation.
- Targeted pane identity, pane reuse, named-layout restoration and the
  production numbered/focusable Outline PTY passed. Terminal all-target
  warnings-denied Clippy, formatting and `git diff --check` passed. The full
  workspace suite was not rerun for this increment; human acceptance remains
  open. Runtime `layout_id` storage and the focused `AppState` facade remain
  subsequent #79 work.
- #103 was checked against its current issue text: it is explicitly post-v1.0,
  retains Ratatui/shared buffers, and calls for semantic themes and
  capability-gated optional image rendering with textual fallback. Existing
  handover/status notes record the actual compatibility gap (literal colors
  and no central terminal capability model). No #103 implementation is in
  scope now; avoid new scattered style literals when touching rendering.

Next: commit and push this focus-routing increment, then continue eliminating
runtime `layout_id` and implicit focused-pane state without changing accepted
interaction behavior.

## 5 December 2026 — layout creation and named layouts use pane identity

- Current working changes make the fallback layout builder use registered
  pane IDs directly, normalize already-live trees before operations that need
  a common layout, and reconnect named layouts to current registered pane
  identities. This removes geometry-only identity from the active operation
  paths while keeping serialized legacy IDs available for migration.
- The exact `ca09a32` terminal unit suite passed: 664 passed, 0 failed, 4
  ignored. This follows a prior run that exposed stale geometry-ID assertions;
  the regressions now assert stable registered pane identities. The former
  Scenes/Outline production PTY also passes. Terminal all-target
  warnings-denied Clippy, formatting and diff checks pass. Full workspace/PTy
  verification and human acceptance remain open.
- Next: remove runtime `layout_id`
  storage while retaining one-way deserialization/session migration. Do not
  claim #79 completion or build UAT from this partial checkpoint.

## 5 December 2026 — pane and layout IDs unified for new panes

- Newly created split panes and the restored Outline pane now use the same
  stable numeric identity in `PaneState.pane_id` and the recursive layout
  leaf. Allocation also considers legacy `layout_id` values, including when
  allocation state is restored or a pane is pushed, so migration-era IDs
  cannot collide. Existing restored legacy panes may still have distinct
  identities; optional `layout_id` compatibility remains to be removed in
  subsequent #79 increments.
- Regression coverage verifies custom-ID splits, allocation beyond both
  identity spaces, repeated split/close/reuse, and Outline bootstrap from a
  legacy root identity. Focused terminal unit tests passed, as did the
  production PTY for the numbered, focusable Outline sidebar. Terminal
  all-target Clippy with warnings denied, formatting, and `git diff --check`
  passed. Full-suite verification and human acceptance remain open.
- The follow-up was pushed as `46a681a`; it normalizes legacy restored `layout_id` values
  to registered pane IDs in both active and maximised restore trees, only when
  all mappings validate; otherwise the saved trees remain untouched for the
  existing recovery path. Two migration unit tests and the three-pane
  production outline/editor/clipboard author journey passed.
- #103 was reviewed against this work: no v1.1 presentation implementation is
  included. Continue to retain semantic asset fallbacks and avoid adding new
  scattered style decisions while touching rendering; theme abstractions and
  terminal graphics remain deferred.
- Next: commit and push the verified restoration normalization, then simplify
  `ensure_manual_pane_layout` and remove runtime reads of optional `layout_id`
  while retaining one-way session migration. Preserve fallback/recovery
  behaviour and rerun production multi-pane save/reopen workflows.

## 5 December 2026 — create the pane tree with the project

- `AppState::new` now begins with its existing registered Pane 1 represented
  by the default recursive `PaneLayout` leaf. Numbered focus no longer needs a
  special one-pane route in ordinary project sessions. When a saved session
  exists, restoration first discards this provisional tree, restores/migrates
  pane records, then adopts a valid saved layout or builds a safe fallback
  layout from retained pane views. Damaged saved layouts therefore do not
  leave a layout-less working workspace. No-session startup keeps the initial
  one-pane tree.
- Added a constructor invariant test. Full terminal unit suite passed: 660
  passed, 4 ignored. The full PTY run reported 119 passed, 2 failed, 1 ignored;
  the failures were investigated: the split Outline save-status timing case
  passed on isolated rerun and its Rust-level reopen/content assertions had
  not been reached in the failed run; the nested GNU Screen/tmux case failed
  only because sandbox socket creation was denied, then passed unchanged with
  normal local PTY permissions. The production Outline PTY also passed.
  Formatting, `git diff --check`, and terminal strict Clippy passed before this
  startup-tree increment; rerun these checks after any further edits.
- Next: continue eliminating optional `layout_id` indirection and ensure each
  `PaneState.pane_id` is the same stable identity used by its layout leaf.
  Human UAT remains open; do not treat this automated checkpoint as #79
  acceptance.

## 5 December 2026 — make pane order the only swap state

- Removed the live `reference_swapped` flag. The recursive pane layout is the
  authoritative record of spatial order; save/restore tests now assert that
  actual order survives maximisation and session reopening. Older session
  JSON may contain `reference_swapped`; Serde safely ignores this obsolete
  field, and new sessions do not write it.
- The focused `maximize_and_legacy_reference_visibility_restore_from_session`
  and `session_restore_keeps_narrowing_local_when_shared_document_views_differ`
  tests passed. Terminal all-target strict Clippy, workspace formatting and
  `git diff --check` passed. Full workspace/PTy regression and human acceptance
  remain open.
- This removes one duplicate pane-order representation. Next: continue the
  #79 migration by reconciling `PaneState.pane_id` and `layout_id`, then remove
  optional legacy layout construction so all active panes are registered in
  the authoritative layout from creation.

## 5 December 2026 — replace hidden-reference state with pane maximisation

- Removed the live `secondary_panes_hidden` state and its root/secondary
  input/focus gating. The old Reference Toggle now focuses the authoring pane
  and uses the common maximise/restore operation, which retains the complete
  layout in `restore_pane_layout` instead of hiding panes through a separate
  rendering path. Ctrl+Tab, where received, now cycles visible panes through
  the common focus path. Status hints and input checks use visible layout
  geometry.
- Old session files with `secondary_panes_hidden=true` are migrated into the
  maximised recursive layout representation. New sessions write the legacy
  field as false and persist pane visibility through the actual layout.
  `maximize_and_legacy_reference_visibility_restore_from_session` passed,
  including the legacy snapshot migration. Formatting, terminal all-target
  warnings-denied Clippy and diff checks passed.
- This removes one live primary/secondary compatibility mechanism; the
  session field remains solely for one-way migration. Full workspace/PTy
  regression and human acceptance remain open. Next: commit/push this bounded
  migration, then continue removing remaining duplicated layout/reference
  state and complete #79 author workflows.

## 5 December 2026 — shared Reading Library buffers

- Removed extracted reference text from `PaneState`. Read-only Reading Library
  content now lives in the existing `DocumentBuffers` store, keyed by stable
  `ReadingId`; each pane retains its own reading offset, selection anchor,
  focus and active/removed-list state. Multiple panes referencing one item
  therefore resolve the same buffer while keeping independent navigation.
  Thesaurus fallback text uses a pane-scoped transient reading buffer.
- Session restore reloads these shared buffers from the authoritative local
  Reading Library records and clamps invalid UTF-8 cursor/selection offsets.
  Repeated pane references are deduplicated before loading, so large read-only
  source text is not cloned once per pane during restore.
  The existing Reading regression filter passed (4/4), including three panes,
  two different references, two views of the same reference, and legacy
  session migration. `cargo check`, formatting, terminal all-target Clippy
  with warnings denied and `git diff --check` passed.
- Full workspace/PTy regression and human acceptance remain open; no UAT
  package was created. Next: commit/push this buffer ownership increment and
  continue the remaining #79 editor/view ownership migration.

## 5 December 2026 — pane-local Reading Library state

- Continued #79 by moving Reading Library document identity, extracted text,
  byte offset, reading/list focus, selection anchor and removed-list state into
  each registered `PaneState`. Session snapshots persist these fields per
  pane and restore each pane's source document independently; legacy snapshots
  without per-pane view records still migrate their single reading context to
  the focused pane.
- Added `reading_panes_restore_independent_document_and_navigation_state`,
  which creates two references in distinct panes, saves/reopens the project,
  and verifies both document identities, content, offsets, selection anchors,
  reading focus and list mode. It also verifies migration from the old
  top-level single-reading-document session fields when per-pane view records
  already exist. The focused test passed; the four-test `reading_` unit-test
  filter passed (4/4). Formatting, terminal all-target Clippy with warnings
  denied, and `git diff --check` passed.
- Full workspace/PTy regression has not been rerun for this migration, and no
  human acceptance or new UAT package is claimed. Next: commit/push this
  pane-local state migration, then continue the remaining #79 state ownership
  gaps.

## 5 December 2026 — workspace regression and clipboard PTY correction

- Exact pushed source `aedc102` passed the locked workspace run through all
  unit, author-workflow and diagnostics tests: terminal 658 passed/4 ignored;
  four author workflows passed; diagnostics passed; all other crate and CLI
  integration suites passed. The first sandboxed run stopped only because the
  Ollama test server could not bind loopback; the unchanged escalated run
  completed the suite but reported 120/121 production PTYs passing, with one
  clipboard test failure and one protected-corpus PTY ignored.
- Root cause of that failure was the test setup, not a production regression:
  it opened the external file in the only pane, then attempted to prove a
  cross-pane paste. The screen correctly showed Pane 1 as the external view
  and no manuscript peer. The harness had only checked for the external text
  anywhere on screen, then exited successfully. It did not verify destination
  focus or visible pasted text.
- The PTY now explicitly creates and verifies Pane 2, opens the external file
  there while keeping the destination manuscript in Pane 1, asserts prefix +
  Tab focus, checks the first external paste inside Pane 1, then checks a mouse
  selection paste there as well. The corrected focused PTY passed (1/1).
  Formatting, terminal all-target Clippy with warnings denied, Python syntax
  and diff checks passed. The entire 122-PTY suite has not been rerun after
  this harness-only correction; retain that distinction.
- Next: commit/push the corrected regression and status record. Continue the
  #79 migration from the remaining explicit pane-state/focus issues; no human
  acceptance or new UAT package is claimed.

## 5 December 2026 — focused external-file reuse regression

- The latest terminal unit run on the current working tree passed: 658 passed,
  4 ignored. This includes the corrected focused-pane external-file tests.
  The tests now explicitly split before opening a reference into Pane 2, and
  assert that opening a file already displayed by a peer reuses the focused
  pane, shares the same read-only buffer, and preserves the replaced dirty
  scratch buffer for session recovery.
- Production PTY `production_pty_independent_pane_buffers_external_reference_and_focus_workflow`
  passed (1/1, 85.24s). Terminal formatting and all-target Clippy with warnings
  denied passed. These checks do not establish full workspace verification or
  human acceptance. No UAT package was built.
- Only GitHub issue access is currently unavailable: `gh issue view 79` failed
  to connect to `api.github.com`. The previously reviewed #79/#33 requirements
  remain recorded below. Retry issue updates when connectivity returns.
- Next #79 work: continue removing the implicit `AppState` focused-pane
  `Deref` facade and redundant workspace/document identity, incrementally, with
  production workflow coverage. Preserve all passed independent-pane and
  external-reference behavior. Human UAT remains open.

## 5 December 2026 — external-file pane switching

- A second focused #79 correction makes Open Text File switch the currently
  focused pane even when the same external buffer is already visible in a
  peer pane. The panes may share the single read-only external buffer; no
  third pane is created and focus is not redirected. Replacing a dirty scratch
  view does not delete its document-owned buffer. Keep Work checkpoints that
  detached scratch buffer for recovery.
- Production verification passed: the actual terminal workflow opens an
  external file in one pane, types unsaved scratch text in another, opens the
  already-loaded file in that focused pane, switches back to the exact scratch
  text, returns to the shared reference, verifies read-only source integrity,
  and confirms Keep Work persisted the scratch recovery copy. Existing
  external-text/clipboard PTY and the Spell Check origin-close PTY also passed.
  Formatting, Python syntax, terminal strict all-target Clippy and diff checks
  passed. Full workspace regression has not been rerun on these changes.
- Latest pushed revision before this increment: `d0eb05f`. Commit and push this
  focused-buffer correction, then continue the remaining #79 shared-state
  migration. Escape-idle, open-from-dirty-context and independent selection
  acceptance are still required; do not treat these passing PTYs as human
  acceptance.

## 5 December 2026 — temporary pane origin lifecycle

- Current working changes extend `PaneOwnership::ApplicationTemporary` with a
  serde-defaulted optional origin pane identity. Tool panes now inherit the
  originating author pane when one temporary activity replaces another.
  Closing an author pane retires only temporary panes associated with that
  origin; unrelated author panes remain. Dirty unbacked temporary buffers are
  detached and retained as author-owned rather than discarded. Old session
  ownership records without the origin field still deserialize.
- Targeted verification passed: origin-pane cleanup unit test, legacy session
  ownership deserialization test, Spell Check origin-close production PTY, and
  existing spell-check correction/reopen production PTY. Formatting, terminal
  strict all-target Clippy, Python syntax and diff checks passed. The full
  workspace suite has not been rerun for this working change. The last full
  workspace evidence remains commit `3dc1291`.
- Issue #103 remains a v1.1-only presentation concern; the assessment is
  recorded in the issue and development status. No theme, terminal graphics,
  dependency or presentation refactor was started.
- Next: commit/push this bounded #79/#33 lifecycle correction after final
  checks. Continue the remaining #79 state-ownership migration (focused-pane
  compatibility façade and legacy reference visibility/focus state), then
  address remaining integrity work. Human acceptance remains open.

## 5 December 2026 — focused pane and presentation follow-up

- Latest pushed revision is `3dc1291`. The complete offline locked workspace
  regression passed: 656 terminal unit tests passed (4 ignored), all 4 author
  workflows and the diagnostics PTY passed, 120 production PTYs passed, and
  1 protected-private-corpus PTY was ignored because its local path was not
  supplied. Other workspace unit, integration and doc tests passed. Workspace
  warnings-denied Clippy, formatting and diff checks passed. The implementation
  separates pane selection rebasing from document-owned undo history. It now
  uses left/right grapheme boundary affinities and an indexed retained-text
  lookup, avoiding both selection bleed into inserted formatting delimiters
  and quadratic scans over large changed regions. A 5,000-grapheme replacement
  boundary test and the shared-buffer undo/redo selection test pass.
- The first PTY run showed a harness sampling race: it read pane output
  immediately after a menu closed. The test now
  waits for the expected Outline content to render; the focused production
  PTY passes, and the corrected case passed in the complete suite. This is a
  test timing correction, not evidence of a user-visible Outline defect.
- Issue #103 is post-v1.0 and compatible with retaining Ratatui, stable
  document buffers and equal panes. Current presentation remains tightly
  located in `main.rs`, uses literal Ratatui colors, and has no semantic theme
  tokens or centralized terminal capability model. Do not begin #103 now. A
  future theme should be injected as semantic styling into render components;
  optional terminal graphics belong in a capability-gated renderer adapter
  with semantic text/image placeholders preserved for limited terminals and
  SSH. Never put terminal escape sequences into manuscript content. See
  `docs/DEVELOPMENT_STATUS.md` for the concise assessment and exact test state.
- Next: continue #79's remaining explicit state-ownership migration. The
  current code still includes `AppState`'s focused-pane dereference façade and
  legacy reference visibility/focus state; do not infer completion from the
  green full suite. Choose a bounded production-behavior migration with tests,
  preserve passing author journeys, and run focused tests before the next full
  exact-revision suite. #103 is recorded on its issue and in
  `DEVELOPMENT_STATUS.md`; do not implement it before v1.0. Human acceptance
  remains pending.

## 5 December 2026 — resumed checkpoint

- Repository branch is `master`; current committed `HEAD` is `a1e82e0`
  (`origin/master` updated). Since `f753c0d`, `ab22b9e` removed cursor and
  selection checkpoints from document-owned undo/redo history; `dff558a`
  aligns focused workspace dispatch with the registered pane; `a1e82e0` adds
  rendered Outline and Down-key dispatch coverage. Shared-buffer undo/redo,
  stable buffer identity, Outline focus/render/navigation, production PTYs for
  independent pane/editor/reference use, three-pane Outline/editor/clipboard,
  split editors, and numbered Outline pass. Formatting, terminal strict
  all-target Clippy and `git diff --check` pass. Four author-workflow tests
  passed on `ab22b9e`; no full workspace rerun has been done on `a1e82e0`.
- The preceding full offline locked workspace suite passed on `f753c0d`:
  1,234 passed, 5 ignored; 653 terminal units, 4 author workflows, 1
  diagnostics test and 120 PTYs passed, with other crate and doc tests passing.
  Workspace Clippy and formatting also passed there. The protected
  ArrowMaking PTY was ignored because its fixture variable was not set. The
  initial sandboxed Ollama loopback bind failed; the unchanged elevated rerun
  passed.
- Alpha UAT 90 remains the latest package at
  `test-builds/alpha-uat-90-59d47b3`; its manifest and SHA-256 list verified,
  but it predates `f753c0d`, `ab22b9e`, `dff558a` and `a1e82e0`. Alpha 88–90
  and untracked UAT data
  remain preserved. No new package was built for this focused change.
- Latest #79 read includes the author's 30 November regression: after closing
  surrounding panes, a surviving spell-check pane can show manuscript content
  with stale spell-check interaction/status; switching explicitly to
  Manuscript restores scrolling. Keep this as an exact acceptance journey; the
  current change does not fix or claim to fix it. #70's rolling backup policy
  remains outstanding beyond the already tested staged recovery/checkpoint.
- Full offline locked workspace suite passed on `f753c0d` (1,234 passed,
  5 ignored; 653 terminal unit, 4 author-workflow, 1
  diagnostics and 120 PTY passed), workspace Clippy with `-D warnings`,
  formatting, and `git diff --check`. The first sandboxed run stopped because
  the Ollama localhost test could not bind a socket; the identical full run
  with loopback permission passed. The private ArrowMaking PTY remained
  ignored because its protected fixture variable was not set. Tests do not
  constitute human acceptance.
- Alpha UAT 90 completed successfully at
  `test-builds/alpha-uat-90-59d47b3`, frozen from `59d47b3`. Its manifest,
  launcher and all immutable-file checksums verified. Alpha 88–90
  are retained and were not modified. These later implementation commits are not in
  Alpha 90; no newer UAT was built at this checkpoint. `UAT/` and the Python
  `__pycache__` remain untracked and were excluded from commits.
- GitHub issue REST review succeeded through the Git credential helper even
  though `gh auth status` reports a stale configured token and browser issue
  reading is unavailable. Latest reviewed amendments confirm: #68's typed,
  many-to-many metadata and schema requirements; #84/#85 optional object
  labels, generated content, references and numbering; #88 continuous
  multi-document editing with collections deferred to v1.1; #89 transactional
  split/merge/group/ungroup; and #93 native import of supported fields with
  explicit diagnostics for unsupported fields. #83 still requires production
  menu/keymap implementation, and the proposed Standard defaults remain
  unapproved. The open backlog has 99 issues including explicitly deferred
  v1.1/v2 issues; do not treat all open issues as v1.0 work.
- Next: continue #79 by removing remaining active-buffer/primary-secondary
  compatibility state and completing equal-pane shared-buffer workflows.
  In particular, audit live routing/geometry (legacy session migration fields
  are read-only compatibility data) and reproduce the proofing-pane closure
  scenario through production PTY paths. The current undo correction removes
  pane-local view fields from document history but does not yet eliminate the
  AppState cursor/selection façade or the remaining legacy reference controls.
  Then address the remaining integrity items (managed-asset conflict races,
  partial multi-buffer saves and recovery drills), #83 production menu/keymap
  routes, #88 continuous shared-buffer editing, and the approved v1.0 scope in
  priority order. Issue #79 and #44/#76/#77/#83 human-acceptance gates remain
  open.

## Current checkpoint

WIDE is **not Beta 1**. See the dated checkpoint above for the latest exact
revision, full regression result and package status. The active priorities are
pane state and project recovery (#38/#63/#69/#70/#79).

Quit offers **Keep Work (k)**: it checkpoints recoverable buffers and leaves
working files and temporary projects in place without advancing the explicit
Save. Dirty scene/prose buffers reopen as separate copies; unattached dirty
buffers block this route. A failed session checkpoint keeps WIDE open.
If project inspection fails, a restricted quit prompt offers Keep Work or
Cancel; Save and Discard are disabled there. Close/project replacement still
block on inspection failure. The inspection-failure and three Keep Work units,
formatting and strict terminal all-target Clippy passed for this change.
Production PTY coverage for the restricted prompt remains outstanding.

The isolated full `f1cc8e4` regression passed formatting, strict workspace
Clippy, 643 terminal units (4 ignored), and 118 PTYs (1 ignored), but one
external-Unicode-review PTY failed: Save rejected an external edit and there
was no safe quit choice. The new Keep Work route passes that production PTY.
A new production PTY also triggers an autosave conflict, waits for checkpoint,
kills its own child, reopens and reads the recovered copy without changing the
external file. Forty persistence units, 20 quit-filtered units, the existing
Save/Discard PTY, formatting and strict terminal all-target Clippy passed.
An isolated full regression of `578d37c` is running in
`files/integration-578d37c`, with output in `files/workspace-full-578d37c.log`
under this session's state directory. This newer change requires its own full
regression and human acceptance; do not package `f1cc8e4` as a passing
integration milestone.

Session checkpoints now retain each dirty scene and direct-prose buffer as an
independent unsaved recovery copy. On reopening, **Buffer > Switch Buffer**
lists the copies by original title when available. They are never automatically
applied to the manuscript; compare and reconcile them with current documents.
This also preserves the copies when a manuscript file was changed externally.
A checkpoint can lag edits, fail or be lost with a discarded temporary project;
autosave failure feedback still warns that edits may be lost on crash. Session
size, memory use and checkpoint latency increase with dirty manuscript size.
Recovery guidance now precedes other status text and is retained when the
startup chooser replaces the initial message. The recovery conflict/startup
message regression, formatting and strict terminal all-target Clippy passed;
visibility is now covered by the crash/reopen PTY.
Thirty-six persistence units, two session-checkpoint units, formatting and
strict terminal all-target Clippy passed. A separate removed-scene regression
also confirms that the recovery copy remains available. A missing manuscript
file can still prevent session restoration before copies are exposed; preserve
the session file and project for recovery. Broader crash/PTY drills, missing-file
recovery, full exact-revision regression and human acceptance remain
outstanding (#70/#79). Next exercise missing-file recovery and implement direct
conflict resolution without replacing either version.

Project Save now verifies the complete previous explicit generation before
flushing dirty buffers and again before publishing a new baseline. Missing,
unreadable or corrupt baseline files block Save with recovery guidance.
Preserve the project and recover from a known good backup; automatic baseline
repair is not implemented. This streams file hashes but scans the baseline
twice and may delay Save for large projects. External changes can race the
checks; failures after preflight can still partially flush working documents.
The storage baseline suite (13), terminal persistence suite (34), formatting
and strict storage/terminal all-target Clippy passed. Full regression of this
revision and human acceptance remain outstanding.

Session restoration now validates both active and maximized-window restore
layouts for valid split ratios, unique pane identities and the four-pane limit.
Invalid layouts are skipped with author-visible feedback; document buffers are
not discarded. This does not diagnose the Alpha 82 pane-focus report. Fifteen
pane-layout units, active/maximized invalid-session and existing valid-session
restoration regressions, formatting and strict terminal all-target Clippy
passed. The `f1cc8e4` full regression failure and subsequent targeted fix are recorded
above; this newer revision needs its own full regression before packaging.

Quit now checkpoints the session before leaving the event loop. If that
checkpoint fails, the application stays open and warns that Save or Discard
may already have changed working state. Temporary-project Discard publishes a
staged, synced deletion marker only after the checkpoint succeeds. If removal
from Recent Projects succeeds but marker publication fails, the project remains
on disk but may no longer be listed. A directory-sync and marker-cleanup
failure requires preserving the project before restart. The marker does not
make multi-document persistence atomic.

The preceding quit milestone passed 33 project-persistence units, 17 quit-filtered units,
strict terminal all-target Clippy and the production PTY project Save/Discard
and no-function-key authoring journeys. A full exact-revision regression is
still required; the last full successful revision remains `59d47b3`. The
working tree also contains an unrelated historical status edit and untracked
UAT and Python cache directories, which must not be committed or removed.
Next: commit and push this milestone, run the complete regression on the
newer exact revision, and package only a
passing exact revision. Continue with
atomic/recoverable multi-document saves and independent pane state; human UAT
and the unresolved Alpha 82 pane-focus report remain open (#76/#77/#79).

An isolated full regression of `10a8125` finished with 118 PTY passes,
one failure and one ignored test. The failing run ended with Morning selected
below Chapter Seven while the harness only moved down. The corrected test
first navigates to Chapter Six and then down to Chapter Seven; the complete
scene-cards journey now passes individually. This is a harness correction,
not evidence that the author-reported Alpha 82 pane regression is fixed.
Opening an already-selected project validates its session before asking to
discard the current workspace. The replacement-browser workflow still asks
about the current project before a destination is selected.
Focusing the only pane no longer incorrectly calls a scratch or reference view
“manuscript” in the status message.
Newly saved sessions carry their project identity; foreign sessions and
unreadable or malformed session files return explicit errors before restoration.
Sessions containing an empty recovered buffer line array are also rejected
before modifying the workspace; otherwise editor cursor clamping can panic.
Duplicate or unsupported recovery-buffer identities are rejected as well,
instead of silently overwriting or ignoring recovered text. Newer session
formats introducing additional buffer types require explicit compatibility.
When an older session has scratch text only in pane-view data, nonempty text
is recovered as unsaved rather than silently treated as a saved buffer,
including in unfocused panes.
Session checkpoints also validate an existing changed session before replacing
it, preserving malformed or foreign recovery files and reporting failures even
from focus-mode and split-ratio controls. After observing a session, a SHA-256
revision check also blocks overwriting its external modification or deletion.
After staging and syncing a checkpoint, the previous file is rechecked before
publication; failed staging files are cleaned up. Changes before observation
and the remaining final check/rename race are not protected. Hashing and
rechecking large checkpoints may add latency. An unchanged, already validated
previous session is not reparsed on each checkpoint.
For a foreign or malformed session, preserve and move the reported `.writers-ide/session.json`
file before reopening; it may contain recoverable scratch text. Older sessions
without an identity remain compatible but their provenance cannot be verified.
Project Save
and Discard now refuse missing or externally modified managed reading
sources, reporting the reference title; no file or explicit baseline is
overwritten on those failures. Other unmanaged or untracked project assets do
not yet have equivalent external-change detection, and the check does not
eliminate concurrent modification races.
Explicit project Save now checks manuscript and reference integrity and dirty
scene/prose buffer revisions before flushing any dirty document. Detectable
pre-existing conflicts leave the buffers and baseline intact; errors after
preflight can still produce partial working-state saves, and checks race with
external writers. Independent Save All still saves non-conflicting documents.
An assembly draft and its independently edited scene now also block project
Save before either buffer is flushed; save or resolve them individually.
Malformed assembly boundaries are likewise detected before unrelated dirty
documents are flushed. Project Save also preflights stale assembly scene
revisions and divergent overlapping drafts; overlapping drafts proposing
identical scene text can still be saved.
Missing or malformed explicit-save manifests now block Save before dirty
buffers are flushed. If a manifest is missing while saved generations remain,
baseline initialization also stops instead of deleting those generations.
Preserve the project and recover from a known good backup; automatic baseline
reconstruction is not implemented.
Quit-after-save failure now warns that some working changes may already be
written instead of incorrectly promising the manuscript was untouched.
Autosave failure feedback likewise warns that some documents may already have
been written and identifies Ctrl+Q as the quit route.
Save As now preflights and checkpoints dirty assembly drafts as well as
scene/prose buffers before copying, so assembly edits are included in the
copy's explicit Save. Cancelling leaves the source's explicit baseline
unchanged. Session snapshots already include loaded assembly buffers as
transient recovery; that is not equivalent to committing their scene edits.
Low-level project switch and close paths now reject dirty assembly buffers as
well as dirty scene/prose.
Discard now checkpoints the session before restoring the explicit baseline
and updates it afterwards, instead of deleting the session file. A session
conflict blocks Discard before project state changes; if its final checkpoint
fails, feedback explicitly says the project was already discarded. A temporary
project cannot be discarded while scratch buffers remain unsaved: save them
outside the project or explicitly discard those buffers first.
Project Save and Save As also reject unattached dirty buffers before flushing
other documents; independent Save All retains its partial-success behaviour.
During an active isolated writing challenge, Ctrl+S now checkpoints the
challenge draft rather than trying to save the project or opening Save As.
This does not make the legacy assembly draft a shared continuous editor.
Close, quit and project replacement now compare all project-owned files with
the explicit Save when the fast dirty check is clean. External additions,
deletions and edits require confirmation, and inspection failures block the
transition. Files are hashed in bounded memory but a large project can delay
the transition. The cached on-screen indicator still tracks only database,
selected configuration and manifest metadata; external asset edits can leave
`[SAVED]` displayed until a transition (#38/#42/#70). This check does not
identify which asset changed or prevent explicitly discarding an external
asset edit; external writers can still race it. Close, quit and selected
project replacement warn that Discard may erase externally changed files;
the warning precedes the destination name so it remains visible at 48 columns.
The manifest metadata check detects missing files and ordinary size/mtime
changes; it is not a content-integrity check against same-size modifications
with a preserved timestamp.
SQLite commits made through another connection while the project is open now
invalidate the clean status and block project Save, Discard and Git restore.
The guard begins when the database connection opens and is reset after an
internal restore. It cannot identify external changes made before opening,
detect in-place database corruption outside SQLite, or close the race between
checking and writing. On Unix, replacing the open database file is also
detected by device and inode; other platforms currently only validate that
the database path remains a regular file.
Starting a tutorial from the disposable startup project now first copies its
working state and explicit baseline into a recoverable staged project. Tutorial
exit can return to it after restarting instead of referencing a deleted
temporary directory (#41). The staging copy is not an explicit Save.
Pane retirement now clears obsolete cursor, selection and return state when
the last temporary pane becomes an author Outline. Its regression reproduced
an unexpected Outline return before the fix.
Use `git log -1` for the
checkpoint's actual commit. The
Standard proposal is **not activated or approved**.

When focus returns to a shared editor view whose cursor, selection or narrowed
range was left outside text shortened in another pane, it is clamped before
editing. Valid view state remains independent; mapping positions through edits
and comprehensive peer-view behaviour still need work.
Opening an already-loaded scene or prose document no longer clones its entire
buffer and undo history or joins its text unnecessarily. Cached buffer identity,
text and undo history remain authoritative; performance on large projects
still requires production measurement.
Focused shared-scene detection now uses the pane's scene and loaded buffer,
not the legacy flag that opening another scene clears. Legacy session
migration retains its old flag semantics until that path can be retired.

Save Buffer As now requires a destination outside the active project, including
through directory symlinks. Project Discard refuses while a loaded legacy
scratch buffer names a project-local file; Save Buffer As outside the project
first. This conservative restriction includes otherwise unmanaged project
subdirectories because temporary-project cleanup may remove the entire tree.
Already-closed legacy scratch files are not tracked by this guard; protect
them manually before discarding or removing a temporary project. A missing
scratch parent no longer blocks Discard; other directory inspection errors do.

Pane resizing now reports its limit instead of claiming a divider moved.
For valid saved ratios beyond the normal resize range, an outward resize no
longer moves the divider in the opposite direction; inward resizing remains
available. Layout and production-handler regressions cover both cases.

Ctrl+Backslash followed by G/R invokes the existing focused-pane grow/reduce
commands; the prefix help and generated keymap inventory now show the route.
The regression checks geometry, focus, buffer identity, shifted input and
unavailability without a split. S/L and the general swap dialogue remain open.

The configured menu bridge no longer falls back to the production menu's
unrelated mnemonic after the normal sequence timeout. The bridge retains its
opener only while the matching menu remains open; other configured sequences
retain their timeout. An automated regression covers delayed shifted input.

The permanent Analysis menu now contains the existing Writing Progress
dashboard, preserving its `writing.stats` command ID. The menu is reachable
through normal menu navigation and configurable as `menu.analysis`; the
proposed Alt+Y binding is **not activated**. The menu bar omits shortcut labels
when necessary to fit category names, then falls back to a compact prompt at
smaller widths. Dashboard accuracy with live unsaved buffers and the remaining
approved reports are not established beyond the counts described below.

Writing Progress now uses loaded shared scene and prose buffers for its word
total, and saved counts for unopened documents; scratch buffers are excluded.
The total includes excluded scenes and prose documents and is labelled
accordingly. Chapter progress now includes chapter-body prose and scenes,
uses chapter titles, distinguishes missing and zero document targets, and
reports over-target percentages without truncation. Failed
dataset/content-unit reads report Analysis unavailable rather than an empty
report. Section/front/back matter are included in the overall total but not
chapter rows. Other Analysis data, derived target semantics and long-running
live refresh behaviour remain unverified.

Writing sessions started from a prose document now use project-wide scene and
prose counts, including unsaved loaded buffers, even when scenes also exist.
On a final-count or persistence failure the session remains active for retry
instead of recording a fabricated zero delta. Per-document prose session scope
and other writing-goal/report semantics remain incomplete.

Scene and prose buffers now normalise CRLF to internal LF on opening,
restoration and reload, while retaining the raw disk hash for conflict checks.
Save and Keep My Changes write the configured line ending; unrelated lone
carriage returns and trailing empty paragraphs are preserved. Tests cover
both document kinds, restart and conflict recovery. Audit saved-source byte
offsets used by search, mentions and proofreading for CRLF-to-buffer mapping;
full PTY and human acceptance are still outstanding. Unicode inspection now
uses canonical LF for non-external manuscript snapshots and includes all
loaded shared buffers, so findings in unopened CRLF documents navigate to
the correct editor position without ignoring unsaved hidden views. External
versions remain separate and are not silently adopted. Find-panel and legacy
search now use editor-normalised offsets for unopened CRLF documents; indexed
mentions translate validated raw offsets, and location history resolves
against canonical LF text. Replacement continues to use its original source.
Saved bookmarks and temporary marks also resolve unopened CRLF documents
against canonical LF, including passages occurring more than once. Broader
spelling checks now compare unopened scene and prose sources as canonical LF;
an automated workflow navigates to and corrects an unopened scene while
leaving its saved file untouched until Save. Indexed-mention preview now
maps validated saved offsets into the editor and refuses externally changed
files. Mention highlighting now maps validated raw offsets to canonical
editor text, caching saved source and CRLF positions per buffer to avoid
reading the manuscript file on every redraw. The cache is invalidated on
edits or a changed saved hash, evicted with the existing four-buffer render
LRU and included in cached-memory diagnostics. Cached source and line-ending
offsets are shared when a buffer is cloned. Legacy mention-jump validates its quote and
disk hash, rejects dirty buffers, and uses grapheme-aware canonical
coordinates. Grammar and other saved-offset consumers require separate review;
external changes after a highlight cache is populated are detected by the
normal external-change workflow, not by each redraw.
Entity-mention results also skip loaded buffers whose saved hashes no longer
match disk. Find and indexed-mention results retain a text fingerprint and
refuse navigation if their source changes; rerun the search. An assembly
snapshot differing from its underlying scene is also refused rather than
selecting the wrong passage. Already-loaded sources are hashed once per
navigation; unopened sources are checked again after loading to catch changes
during the transition. This is not the #88 continuous editor.
Scoped replacement undo refreshes every affected loaded scene buffer, not
only the focused one. Replacement now separates raw disk rollback snapshots
from editor text, writes loaded buffers using configured line endings and
preserves unopened-source endings. Before replacing a dirty single-scene
buffer it creates a labelled snapshot of the unsaved text. When a write fails,
replace and undo now inspect the failed scene as well as earlier writes and
retain the recovery record even after apparent rollback, because a file
journal may still be pending. Injected SQLite failures after a later file
rename verify reopening and recovery for both directions. Actual process
crash testing remains outstanding. Snapshot recovery may require an author
to select the labelled revision explicitly.
Legacy single-scene replacement also honours configured line endings, snapshots
dirty source text, and refreshes hidden loaded buffers. It refuses replacement
from an assembly draft instead of writing draft text directly to a scene.

Swap Sides previously only changed a persisted flag and did not modify the
rendered layout. It now swaps the actual two-pane geometry while retaining
focus, buffer identity and pane numbering, and persists the resulting split.
With more than two panes or a maximized layout it reports the limitation;
the approved general swap-selection dialogue remains unimplemented.

Assembly drafts were classified as read-only reference panes despite being
editable document buffers. They now use the shared editable-buffer predicate;
ordinary input, undo/redo and Buffer Save are covered by a production-handler
regression. This fixes the existing snapshot workflow only, **not** #88's
shared-buffer continuous editing requirement.

Reference actions now use pane content rather than whether the focused pane
is first in the registry. A regression switches the first pane to a reference
and opens the same manuscript in a peer, then confirms Return to Writing
focuses that peer. The larger equal-pane migration remains incomplete.

The bridge retains an explicitly configured menu opener and invokes a matching
visible production menu row through normal availability and action handling.
It preserves the focused pane and cursor in its targeted regression. It does
not add missing menu rows, implement Table, change the defaults or establish
full keyboard coverage. Current menu layouts and semantics still differ from
the approved design. Some approved actions lack commands or complete handlers.

Latest UAT bundle: `test-builds/alpha-uat-90-59d47b3`, source `59d47b3`;
launch with its `run.sh`. Packaging verified checksums, synthetic project
databases and production PTY/debug/prefix smoke journeys. It predates the
later persistence changes and does not resolve the reported Alpha 82 pane
regression or constitute human acceptance. Retain all prior bundles.

## Active work and next actions

**New author-approved scope:** #102 adds a permanent Analysis menu (Alt+Y),
fiction and non-fiction reports, deterministic readability, configurable
reporting and character timelines. #68 expands metadata applicability, types,
relationships, schemas and progressive-disclosure UX; Tools F/H are approved.
These supersede the older Writing Statistics/Analysis menu locations. The
menu specification, proposal and generated reference now include the amended
rows: 224 specified, 99 candidate mappings, and working coverage unknown.
Most Analysis and metadata menu commands remain missing or partial; no Alt+Y
default is activated. Implement and test functionality, not placeholder rows.
Next incremental task: implement real approved reports and drill-down rather
than relabelling the Analytics workspace as complete. Verify reporting
denominators, inclusion policy, unknown values and live refresh behaviour.
Static Alt+Y inspection found no literal assignment in terminal source or
proposal, but configured global/context bindings can claim it, and modal and
terminal-protocol delivery still require testing. This is not a collision or
compatibility clearance.

1. **#79/#77, panes and buffers:** continue removing privileged-pane and active
   buffer compatibility paths incrementally; verify independent cursor,
   selection and scroll, shared undo and focus, project replacement and accepted
   Ctrl+Backslash sequences. Do not introduce F6 or arrow-based pane focus.
2. **#38/#70, integrity:** verify project-wide explicit Save/Discard, scratch
   isolation, interrupted writes, external conflicts, recovery and backups
   with complete production workflows. Extend conflict protection to other
   managed assets and close the validation-to-write race.
3. **#83/#31, menus and keymaps:** implement approved production rows and
   dialogues, finer contexts and contextual precedence, explicit unbinding,
   named importable/exportable profiles and configurable reserved bindings.
   The bridge needs PTY, modal, disabled-row and full context verification.
   Inventory implicit/dialogue actions and measure actual routes and effects;
   100% menu/custom-bindability and 80% meaningful route requirements remain
   unverified. Do not activate the proposed default without explicit approval.
4. **#88/#89:** replace the separate assembly snapshot with a continuous
   shared-buffer view; implement boundary-safe edits and transactional
   split/merge/group/ungroup. **#84/#85/#93:** preserve semantic objects,
   optional numbering/captions, imported fields and publication fidelity.
   Complete proofreading and publication workflows and repeat the end-to-end
   author journey.
5. **#41:** verify tutorial recovery and escape routes in human UAT, including
   starting from a temporary project and restarting during the tutorial.
6. **#70/#79:** continue recovery drills for temporary and permanent projects,
   including session extraction when source files are missing, independent
   recovery destinations, damaged checkpoints, external assets and interrupted
   multi-document writes. The latest implementation now keeps the application
   open on quit-checkpoint failure and exposes a read-only session extraction
   command. Its complete recovery lifecycle still needs broader interruption
   testing and human acceptance.

Collections (#90), individual document templates/autocomplete (#98),
typewriter scrolling (#99), advanced expressions (#100), multiple subject
indexes (#101), plugin/citation extensions and further multi-cursor work are
deferred. Saved searches, ordinary selection, a single subject index and
basic fields remain v1.0. Milestone membership alone is not authoritative.
Human acceptance of #44, #76, #77, #79 and #83 remains outstanding; do not
close them on automated evidence.

## Verification and worktree

The corrected scene-cards PTY journey, the independent split-Outline journey,
and live counts/paste/save/restart PTY journey passed individually. The
pane-local outline helper now allows more time for each navigation redraw.
The isolated full workspace regression of `59d47b3` passed: terminal units
616 passed and 4 ignored; PTY 119 passed and 1 ignored. A newer full exact
revision run at `f753c0d` also passed (see the dated checkpoint above). The
protected corpus test was ignored. The isolated full run of
`6dcb0d1` stopped in terminal units: 631 passed, 2 failed and 4 ignored;
PTY tests were not reached. Both failures expected Discard to overwrite a
SQLite commit from a second connection, contradicting the newer external
database guard. The tests now distinguish an internal working revision
(Discard restores the baseline) from an external database commit (Discard
stops and preserves both the recovery copy and in-memory edits). All 16
conflict-filtered terminal units pass. The isolated full run of `4df2ba2`
stopped at 633 terminal unit passes, one failure and four ignored, before
PTY tests: the discard warning no longer contained the tested "last explicit
Save" wording. That wording has been restored; 15 quit-filtered units and the
48-column asset-warning regression pass. The isolated full run of `c287fed`
stopped at 637 terminal unit passes, one failure and four ignored,
before PTY tests. Discard deleted the session file, so the session revision
guard rejected subsequent project switching. The discard/session correction
passes the previously failing recent-project test; a full rerun is required.
Human acceptance remains outstanding.

This checkpoint passed 15 project-persistence tests, 6 storage baseline tests,
8 project-save tests (including one PTY workflow), 4 close-project tests,
the independent Save All conflict test, strict affected-crate all-target
Clippy, formatting and diff checks. No change makes multi-buffer saves atomic.

The assembly conflict increment passed all 15 project-persistence tests,
the production Save-key conflict regression, strict terminal all-target
Clippy, formatting and diff checks.

The external-file transition check passed 30 terminal project-persistence
tests, 12 storage project-save tests, strict affected-crate all-target Clippy,
formatting and diff checks.
The tutorial recovery increment passed 18 tutorial-filtered unit tests, the
production first-run tutorial PTY, strict terminal all-target Clippy,
formatting and diff checks.
The discard warning increment passed 30 terminal project-persistence tests,
strict terminal all-target Clippy, formatting and diff checks. The follow-up
48-column rendered confirmation regression also passed with strict Clippy.
The session-recovery validation increment passed 21 session-filtered terminal
unit tests, strict terminal all-target Clippy, formatting and diff checks.
The identity-validation follow-up passed 22 session-filtered terminal units
and strict terminal all-target Clippy.
The checkpoint precondition increment passed 23 session-filtered terminal
units and strict terminal all-target Clippy.
The session revision increment passed 24 session-filtered terminal units and
strict terminal all-target Clippy, followed by 30 project-persistence and 18
tutorial-filtered terminal units. Its validation optimization passed the 24
session-filtered units and strict terminal all-target Clippy.
The staged-publication recheck passed 25 session-filtered units and strict
terminal all-target Clippy.
The legacy scratch recovery increment passed focused and peer-pane
regressions, the 25 session-filtered units and strict terminal all-target
Clippy.
The discard/session increment passed 32 project-persistence units, 16
quit-filtered units, the recent-project switch regression and strict terminal
all-target Clippy.

The malformed-assembly increment passed 16 project-persistence tests,
strict terminal all-target Clippy, formatting and diff checks.

The assembly-revision increment passed 18 project-persistence tests, the
storage assembly-draft regression, strict affected-crate all-target Clippy,
formatting and diff checks. Later I/O failures and concurrent writers can
still leave partial working-state writes.

The baseline-loss increment passed 19 project-persistence tests, 7 storage
baseline tests, strict affected-crate all-target Clippy, formatting and diff
checks. Recovery of a lost baseline identity remains outstanding.

A session-write failure regression reproduces an earlier manuscript flush
and verifies the corrected quit warning. A manually constructed test fixture
was updated to initialize its baseline. The quit increment passed 13
quit-filtered tests and 20 project-persistence tests, strict terminal
all-target Clippy, formatting and diff checks.

The Save As assembly increment passed 21 project-persistence tests, 7 Save As
tests, a focused saved-copy and restored-focus regression, strict terminal
all-target Clippy, formatting and diff checks. Later write failures and
concurrent modifications can still result in partial working-state saves.

The transition-guard increment passed 22 project-persistence tests, the
project-switch regression, 4 close-project tests, strict terminal all-target
Clippy, formatting and diff checks.

The unattached-buffer increment passed 23 project-persistence tests and the
independent Save All conflict test, strict terminal all-target Clippy,
formatting and diff checks.

The autosave feedback increment passed the partial multi-document Save All
regression and 23 project-persistence tests, strict terminal all-target Clippy,
formatting and diff checks.

A staged-project regression now covers first Ctrl+S, cancellation without
baseline advancement, later promotion, retained assembly focus and saved
scene text. All 24 project-persistence tests and strict terminal all-target
Clippy passed; formatting and diff checks passed.

The challenge Save increment passed 10 challenge-filtered and 25
project-persistence tests, strict terminal all-target Clippy, formatting and
diff checks. It covers both permanent and temporary projects.

The manifest-status increment passed 8 storage baseline tests, 26
project-persistence tests and the project status/identity test, strict
affected-crate all-target Clippy, formatting and diff checks. A production
handler test verifies damaged metadata changes `[SAVED]` to `[UNSAVED]`, asks
before quitting and reports `[SAVE FAILED]` when Save is attempted.

The database-conflict increment passed all 142 storage library tests, 27
project-persistence tests, 10 story-app Git tests, strict affected-crate
all-target Clippy, formatting and diff checks. It is not a substitute for
transactional multi-document Save or human acceptance.

The database-file identity increment passed 143 storage library tests before
the final missing-file diagnostic, then 12 targeted baseline tests; 28
project-persistence tests and 10 story-app Git tests also passed. Strict
affected-crate all-target Clippy, formatting and diff checks passed.

The transition-preflight increment rejects dirty assembly or unattached
buffers before flushing scenes for operations such as Compile. It retains the
existing save-or-resolve policy. The 28 project-persistence tests and 16
compile-filtered tests passed, as did strict terminal all-target Clippy,
formatting and diff checks.

This checkpoint passed 26 session and 4 project-open tests, strict terminal
all-target Clippy, formatting and diff checks. The regression verifies a broken
target session leaves the current dirty scratch buffer and recovery file intact.
The preceding feedback checkpoint passed both pane-number-one tests, strict terminal all-target
Clippy, formatting and diff checks.
The preceding session checkpoint passed 25 session-filtered tests, strict terminal all-target
Clippy, formatting and diff checks. The foreign-session test verifies the
recovery file remains intact and its scratch buffer is not loaded; a malformed
session is also preserved. Six Save As
tests and the first-Save promotion test also passed after this checkpoint.
The preceding pane checkpoint passed 6 temporary-pane tests, the relative compile-path test,
workspace all-target Clippy with warnings denied, formatting and diff checks.
The preceding storage checkpoint passed all 6 project-save tests, including modified and
missing reference sources after reopening, storage all-target Clippy with
warnings denied, formatting and diff checks.
The preceding checkpoint passed three previously failing PTY workflows: empty chapter
creation, the production menu authoring journey, and independent split-scene
editing. The PTY menu helpers now check 16 roots instead of 12. Four distinct
failures reproduced individually: hierarchical outline startup, the File menu
in the clipboard journey, external-reference exit and scratch save rejection.
Screen diagnostics showed a stale Navigate selection, an unhandled quit prompt,
and partially entered scratch filename. All four passed after correcting the
harness; the split-editor and production menu authoring journeys also passed.
An isolated workspace regression of exactly `25c7c1c` failed before reaching
the PTY suite: 84 story-app tests passed and the relative compile-path test
assumed a checkout-local `target` directory despite an external Cargo target.
A test fix passed individually with an external target. An isolated workspace
regression of `10a8125` completed: terminal unit tests 610 passed and 4
ignored; PTY tests 118 passed, 1 failed and 1 ignored. The last-scene-cards
return journey could not select Chapter Seven in pane 2. Investigate before
packaging; later session changes are not part of this regression. Its log is
`files/workspace-full-10a8125.log` in the session workspace.
The preceding checkpoint passed 21 session tests and the refocused cached-document
regression, strict terminal Clippy, formatting and diff checks. An initial
session failure exposed the legacy migration dependency; that path retained
its compatibility check and the suite passed. The preceding checkpoint passed
6 scoped-replace and 28 replacement-filtered tests,
including two injected post-rename failures, strict terminal Clippy,
formatting and diff checks. The preceding checkpoint passed 5 cached-buffer, 5 shared-document and 13
project-persistence tests, strict terminal Clippy, formatting and diff checks.
The preceding checkpoint passed the assembly-draft replacement refusal test, strict
terminal Clippy, formatting and diff checks. The preceding checkpoint passed
26 replacement-filtered tests and strict terminal
Clippy, formatting and diff checks. The preceding checkpoint passed 25
replacement-filtered tests and strict terminal
Clippy, formatting and diff checks. The preceding checkpoint passed 2
scoped-replace and 2 replacement-recovery tests,
strict terminal Clippy, formatting and diff checks. The preceding checkpoint
passed 17 find-filtered tests, strict terminal Clippy,
formatting and diff checks. The preceding checkpoint passed the bounded-cache
test, 4 mention-filtered tests and
strict terminal Clippy, formatting and diff checks. The preceding code
checkpoint passed 16 find-filtered, 10 assembly-filtered, 2 entity-mention,
and 2 stale-search tests, strict terminal Clippy, formatting and diff checks.
An initial test compilation failure from tuple arity was corrected. The preceding
checkpoint passed 2 entity-mention tests, strict terminal Clippy,
formatting and diff checks. The preceding checkpoint passed the bounded-cache
test, 3 mention-filtered tests,
strict terminal Clippy, formatting and diff checks. An initial missing test
import was corrected. The preceding checkpoint passed 3 mention-filtered tests, including a rendered CRLF
highlight, strict terminal Clippy, formatting and diff checks. The preceding
checkpoint passed mention-preview/jump and dirty-buffer tests, strict
terminal Clippy, formatting and diff checks. The preceding checkpoint passed
mention-preview and dirty-buffer tests, strict
terminal Clippy, formatting and diff checks. The preceding checkpoint passed
9 spelling-filtered tests and strict terminal Clippy,
formatting and diff checks. A misplaced test was caught by Clippy, moved and
executed. The preceding checkpoint passed 2 temporary-mark/bookmark tests, strict terminal Clippy,
formatting and diff checks. The preceding checkpoint passed 6 CRLF-filtered
tests and the indexed-mention test,
including Unicode offsets, invalid boundaries and bidirectional location
history, plus strict terminal Clippy, formatting and diff checks. The preceding
checkpoint passed 2 Unicode-inspection tests, including a hidden unsaved
buffer and navigation to a finding in an unopened CRLF document, plus strict
terminal Clippy, formatting and diff checks. The preceding checkpoint passed
13 project-persistence tests, the line-ending
preferences test, terminal all-target Clippy with warnings denied,
formatting and diff checks. The new CRLF regression failed before the fix.
The preceding checkpoint passed 3 writing-session tests, including non-fiction prose
with and without scenes and a final-count failure/retry, plus terminal
all-target Clippy with warnings denied, formatting and diff checks.
The preceding checkpoint passed 9 progress-filtered tests and terminal all-target
Clippy with warnings denied, formatting and diff checks. An initial strict
Clippy failure on checked division was corrected and the tests rerun.
The preceding checkpoint passed 2 Writing Progress tests covering unsaved scene/prose,
an unopened scene, scratch isolation and unchanged saved files; terminal
all-target Clippy with warnings denied, formatting and diff checks also passed.
The preceding checkpoint passed 58 menu-filtered tests, the Analysis dashboard and
80-column layout tests, 2 proposal tests, terminal all-target Clippy with
warnings denied, formatting and diff checks. It regenerated the unmapped
annotations, reference and registry inventory using an isolated target.
The first menu run exposed loss of visible roots at 80 columns; the layout
was corrected and the affected test passed. The earlier full workspace
regression completed successfully but had mixed inputs and cannot certify a
revision. A clean full regression on isolated committed revision `fe4da6b` finished with 91 PTY
tests passed, 28 failed and 1 ignored. Most failures report the Outline menu
unreachable even when the final screen shows it open; the harness checks only
12 positions before its final Right key, while Analysis increased menu roots.
The helpers now traverse 16 positions; three previously failing workflows
passed on the current code. Investigate remaining failures and rerun the full
suite on an exact committed revision before packaging.
Newer production changes have not had a full regression or PTY acceptance.
The preceding integration checkpoint passed production PTY tests for pane prefix resizing/navigation,
scratch view identity and writing challenges. The preceding checkpoint passed
the previously failing focus test and 5 shared-document tests, and terminal
all-target Clippy with warnings denied, `cargo fmt --all -- --check` and
`git diff --check`. The preceding checkpoint passed 11 project-persistence
tests. A production PTY scratch/recovery test initially failed because it
expected project-local scratch saves, now deliberately prohibited; its
workflow was updated to check the rejection and save externally, and the
rerun passed. An initially misplaced test was caught by strict Clippy,
then moved and executed successfully. The preceding checkpoint passed 14
pane-layout and 2 pane-prefix tests; the earlier keymap checkpoint passed 2
keymap proposal tests.
A no-split assertion initially expected the wrong error
wording; it was corrected to check the actual actionable availability message.
Production PTY tests for pane prefix, three-pane authoring and Compile
configuration passed on an earlier checkpoint. The preceding swap checkpoint passed 13 pane-layout
tests, 2 swap-filtered tests and the reference/session-restoration test. The
assembly checkpoint passed 8 project-persistence and 10
assembly-filtered unit tests. Earlier checkpoints passed pane-content,
View-menu and keybinding regressions and keymap proposal validation.
A full workspace regression started on an earlier checkpoint failed five PTY
tests (114 passed, 1 ignored): Research and external-reference startup,
scratch save/recovery, scratch identity, and writing challenge input. The first
two and the challenge passed isolated reruns; both scratch tests passed after
updating their project-local destinations to match the new safety restriction.
The executable and Python harness changed while that run was active, so its
results cannot certify one revision. A workspace library/binary run
against `8baa6a5` failed one test (588 passed, 4 ignored): its empty document
fixture asserted that out-of-range view coordinates remained unchanged.
The fixture now contains enough text for those independent coordinates and
passes individually. Repeat the workspace run on the committed revision.
The workspace library/binary run against `7e0fe22` passed; `6b71885` changes
only PTY tests and documentation relative to that revision. The subsequent
mixed-input workspace regression passed, without certifying a revision. No PTY
swap/bridge test or new UAT package was
run. Individual keyboard routes and effects still need testing.

The worktree may contain an unrelated pre-existing historical edit in
`docs/DEVELOPMENT_STATUS.md` and untracked `UAT/` and
`apps/terminal/tests/__pycache__/`. Preserve them; do not stage or delete
them without checking their ownership and contents. No private manuscript
content or identifying source paths belong in commits or issue updates.

## Independent build and UAT

The last verified local toolchain was `rustc 1.98.1` and `cargo 1.98.1`;
the repository does not pin an MSRV. Linux builds also need a C toolchain,
Python 3 and Cargo dependencies. SQLite is bundled. From a clean checkout:

```sh
cargo build --locked --workspace
cargo run --locked -p writers-ide-terminal
cargo run --locked -p writers-ide-terminal -- --debug
cargo test --locked -p writers-ide-terminal --bin writers-ide-terminal menu
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace -- --test-threads=1
./tools/package_uat.sh
```

Use `--offline` only after dependencies are cached. `--debug` and
`--diagnose-input` enable the same production event/dispatch diagnostic and
write private logs to `$WIDE_DEBUG_LOG_DIR`, otherwise
`${XDG_STATE_HOME:-$HOME/.local/state}/writers-ide/diagnostics`; inspect logs
before sharing. Crossterm-decoded keys and dispatcher routes are recorded;
the application cannot report terminal wire bytes that Crossterm does not
expose. The UAT relay can supply allowlisted raw bytes when diagnosing its own
PTY path.
See [BUILDING_UAT.md](BUILDING_UAT.md) for immutable package creation, checksum
verification and startup; packaging builds committed `HEAD` in isolation.

Keep independent backups and test on **copies** of manuscript projects and
sources. If a build fails, retain the previous verified bundle, inspect the
error, restore missing prerequisites or retry from a clean checkout; do not
overwrite an existing bundle. To return to the last available UAT build,
launch its own `run.sh` and separately restore a verified project backup
rather than downgrading an edited project in place. Failed or interrupted
project recovery requires preserving project, recovery and backup copies
before attempting repairs.

## 6 December 2026 — current focused increment

The focused #33 spelling-review increment was committed and pushed as
`e9da9f2` and `75b668c`; issue #33 contains the implementation evidence.
The review pane shows ranked Aspell suggestions and named correction actions.
It remains a partial implementation and human acceptance is open. Its targeted
unit and production PTY evidence is recorded in the dated status entries above.

The current #79 three-pane author journey also passed on `75b668c` in 139.90 s:
the interactive Outline opened its selected scene in place with a dirty scratch
buffer in another pane; a third pane retained its independent view and
selection. This is automated evidence only; Alpha UAT acceptance remains open.
No full workspace or PTY suite was rerun. Continue the next actionable v1.0
implementation task under the documented T0–T5 policy. Leave user-owned
untracked `UAT/` and Python cache directories untouched; preserve existing UAT
bundles.

## 6 December 2026 — spell-review update after e9da9f2

Commit `e9da9f2` is pushed. The selected finding displays cached ranked
suggestions inline. This follow-up also replaces the cryptic one-letter status
string with a named action guide in the Spell Check pane: Replace, Ignore once,
Ignore all, Add to dictionary, Previous/Next finding, Follow text, Close and
Scope. The result-list offset is updated. The focused spelling review unit,
production PTY non-first suggestion journey, terminal check, strict Clippy,
formatting, PTY harness syntax and diff checks pass. This remains a partial
#33 implementation: it is still keyboard-routed rather than the complete
Word-style action-control workflow; human acceptance remains open. The full
workspace and full production PTY regression were not rerun under T0–T5.

The untracked `UAT/` and `apps/terminal/tests/__pycache__/` remain untouched.
The next implementation checkpoint remains #79/#88 author workflow work; use
current source and acceptance comments to select a bounded defect and preserve
all existing pane, continuous editing and recovery behaviour. No new UAT bundle
was created for these focused spelling changes.

## 6 December 2026 — focused #79 run

`production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard`
passed on pushed source `75b668c` (139.90 s). The workflow opens the selected
Outline manuscript in its pane while another pane contains unsaved scratch
text, and checks that a third pane's independent view and selection survive.
This is targeted T2 evidence for the Alpha 65 navigation report, not human
acceptance or a full integration result. The measured duration is recorded in
`DEVELOPMENT_STATUS.md`; under T0–T5, avoid repeating it unless changed behavior
or a later integration checkpoint justifies it. Continue the #79/#88 backlog.

## 6 December 2026 — spelling source context

The current Spell Check footer labels finding navigation, follow-text and close
behaviour in plain terms. A production PTY regression checks that Spell Check
shows its source title and never reports “No manuscript open” while a source
finding is active. The first run failed only because the test expected an
`Active:` footer label suppressed by this UI layout; the rendered screen had the
source title. The invalid expectation was removed, and the PTY passed 1/1 in
11.00 s. Terminal check, warnings-denied Clippy, formatting, harness syntax and
diff checks passed. This is focused verification; full Word-style controls and
human acceptance remain open.

## 6 December 2026 — bulk scene character participation

Uncommitted checkpoint after `26045bf`: Outline now exposes **Set Character
Participation…** for a selected scene or multi-selection. The picker shows a
mixed marker when the selected scenes have different participation roles;
explicit Space/R role actions normalize the chosen value, and Enter applies
the displayed participation set to all selected scenes. Storage performs the
replacement in one immediate transaction and rolls back if any selected scene
is missing. The existing single-scene POV workflow still passes through the
same picker and storage API.

Focused evidence: storage transaction/rollback and transactional entity-link
tests; production PTY workflows for mixed-role normalization, inline creation
and association across selected scenes, persistence after quitting/reopening,
and the existing bulk POV workflow all passed. Formatting, relevant crate/test
compilation and warnings-denied Clippy for storage, app and terminal passed.
No full T4 regression was run. Human UAT and the wider outlining acceptance
journey remain open. Continue the remaining #55/#68 metadata work; do not
package solely for this small increment.

## 6 December 2026 — bulk multiline scene synopsis

Local follow-up after `3bbd45f`: editing Synopsis while multiple scenes are
selected now applies the text to that selected set through the existing
multiline editor. A common current synopsis is prefilled; if selected scenes
differ, the editor starts blank to avoid silently choosing one scene's value.
The storage write is transactional, including missing-scene rollback. Focused
storage coverage and the production PTY menu/editor journey passed: two selected
scenes received the same two-paragraph synopsis, the third remained unchanged,
and values were verified after quitting and reopening. A first PTY attempt had
only an incorrect expected dialogue title; the UI correctly rendered “Edit
Metadata,” and the assertion was corrected. Strict Clippy, affected crate/test
compilation, formatting, harness syntax and diff checks passed. No T4 run was
performed. Human acceptance remains open.

## 6 December 2026 — bulk standard planning text

Local follow-up after `4c5a6c5`: Purpose, Goal and Outcome can now be edited
from the existing Edit Metadata dialogue for multiple selected scenes. Shared
values are prefilled; differing values start blank. Their writes use the same
transactional storage helper as Synopsis, with only a fixed allowlist of SQL
columns. The storage transaction test passed, as did a production PTY journey
that edits all three fields through the visible menu/dialogue, quits/reopens,
checks both selected scenes, and confirms an unselected scene is unchanged.
The bulk synopsis PTY also passed after this extension. Strict affected-crate
Clippy, formatting, compilation, Python harness syntax and diff checks passed.
No full T4 run was performed; human acceptance and broader metadata scope remain
open.

## 6 December 2026 — bulk plotline membership

Local follow-up after `b89a5b2`: the Edit Metadata plotline chooser now applies
membership across selected scenes. It shows mixed membership and Space applies
the displayed state to the complete selection. Storage changes membership
transactionally, preserves each existing link's role and share allocation, and
uses `advances` for newly added links. Creating a plotline from the chooser
associates it with every selected scene. Storage tests cover rollback,
preservation and new-link behavior. Production PTY tests passed for mixed
membership normalization and inline create/associate, verifying close/reopen and
an unchanged third scene. Strict affected-crate Clippy, compilation, formatting,
Python harness syntax and diff checks passed. No T4 run; human acceptance and
remaining outlining requirements remain open.

## 13 December 2026 — #102 required metadata completeness

The Analysis browser now reports required custom-field completeness by
applicable Book, Section, Chapter and Scene owner. It states each field's
applicable-owner denominator and missing count, and lists the owners missing
values for drill-down. Empty text is missing; non-empty values and explicit
integer/boolean values are present. Optional fields are excluded. Focused unit
and production Analysis-menu PTY tests pass; warnings-denied terminal Clippy,
formatting, Python syntax and diff checks pass. No T4 or human acceptance is
claimed. Saved report definitions and the remaining approved #102 analytics
scope remain outstanding.

## 13 December 2026 — metadata completeness consistency correction

Custom metadata distribution and required-field completeness now share one
presence rule: blank/whitespace text and empty references are unset, while
explicit numeric and boolean values are set. A focused assertion confirms an
empty required-field default is not simultaneously counted as set in the
metadata distribution. The production Analysis PTY selects a listed missing
Scene value and verifies that Enter opens that scene. Focused unit and PTY pass;
T4 and human acceptance remain open.

## 13 December 2026 — #102 parallel character event lanes

Analysis > Characters now includes a text-based parallel character event
report built from existing StoryEvent and event-character records. Each
character lane is ordered by known story-time start (unknown starts last),
shows the participation role, source-time label and uncertainty-aware interval,
and preserves linked-scene references in manuscript order. Events without a
character association are listed separately; events without a scene association
remain visible in their character lane. Enter on a linked scene result opens
that scene. Focused calculation and production-menu PTY tests pass, along with
strict terminal Clippy, formatting, PTY syntax and diff checks. This is not a
graphical timeline, does not add an explicit off-camera event role, and does
not complete #102, T4 or human acceptance.

## 13 December 2026 — #102 scene-purpose distribution

Analysis > Structure & budgets now summarizes standard Scene Purpose values
using one-purpose-per-scene counts, active-scene and actual-word denominators,
associated word totals, an explicit unspecified-purpose bucket, and contributing
Scene rows. Word counts use the current analytics dataset, including loaded
buffer counts. A focused unit fixture checks exclusive count/word arithmetic
and safe scene identity; a production Analysis-menu PTY verifies visible values
and Enter opening the correct purpose-bearing Scene. Strict terminal Clippy,
formatting, PTY syntax and diff checks pass. No T4 or human acceptance is
claimed; conflict reports, saved configurable reports, and the wider #102
scope remain open.

## 13 December 2026 — #102 recorded character conflict profiles

Analysis now has a Conflict Analysis section for existing character profile
fields. It reports defined-character denominators, whether internal and
external conflict text has been recorded, lists author-entered text, and
links associated scenes for drill-down. The report does not infer conflict
types from prose or claim that free-text profiles are structured taxonomy.
Focused unit and production PTY workflows verify visible values and opening
the contributing manuscript scene. Strict terminal Clippy, formatting,
Python syntax and diff checks pass. Typed conflict classification, saved
configurable reports, the remaining #102 scope, T4 and human acceptance remain
outstanding.

## 13 December 2026 — #102 manuscript heading hierarchy

Structural Analysis now reads heading nodes from current Scene and structural
prose buffers, reports level totals and potential skipped levels, and
identifies documents without heading markup when headings are used elsewhere.
A level skip is an observation, not a judgment that the author's structure is
wrong. Heading rows identify their source document; Enter opens the uniquely
titled Scene or prose document, while duplicate titles are rejected as
ambiguous. Focused semantic/report tests and a production Analysis PTY verify
H1/H2/H3 counts, an H1-to-H3 skip, a no-heading document and opening the exact
Preface content unit. T4, human acceptance and the remaining #102 scope remain
open.
## 13 December 2026 — #115 standard Book front-matter fields

Book Metadata now explicitly provisions optional `sub-title`, `publication-date`,
`publication-year`, `publisher-imprint`, `publisher-details`, `isbn`, `edition`,
`copyright-holder`, `rights-statement` and `disclaimer` definitions in the
existing typed Book metadata store. Title/Author/Genre remain canonical
Project fields. These typed fields use the existing owner value path, Outliner
metadata mechanisms and same-name compile substitutions. Provisioning occurs
only when the author opens Tools > Book Metadata. Name conflicts, including
archived definitions, are reported before any new fields are created; opening
the Book inspector still works so existing custom metadata remains usable.
Verification: 3 focused story-app tests pass (idempotence, compile/source and
reopen, active-name conflict, archived-name conflict); the production Publish
PTY edits subtitle and integer publication year, then compiles them with
Title/Author/Genre and author-defined `cover-artist` (1/1, 39.54 s). Warnings-
denied Clippy for story-app and terminal all targets, fmt, PTY Python syntax
and diff checks pass. Human Windows Terminal/SSH acceptance and T4 remain
open. Alpha 120 is unchanged; the next periodic package must be from an exact
committed/pushed revision.

## 13 December 2026 — #102 current publication-inclusion coverage

Analysis now reports the current per-Scene inclusion flags with explicit active
Scene and actual-word denominators, included/excluded counts and percentages,
and contributing Scene rows. Results are nested under the navigable Scene
status / Publication inclusion branch. The report explicitly says it is not a
publication-profile preview because profile rules may differ. Focused unit and
production Analysis-menu PTY journeys pass; the PTY confirms 6/7 included
words and 1/7 excluded words across 2/3 and 1/3 scenes. Strict terminal
Clippy, formatting and diff checks pass. This is current Scene-flag coverage
only; profile-specific effective inclusion, broader configurable reports, T4
and human acceptance remain open.

## 13 December 2026 — #102 Spanish readability method

Linguistic Analysis now applies the Spanish Fernández-Huerta (1959) reading-
ease formula for `es` documents, with a deterministic orthographic estimate
of Spanish syllable nuclei. The report labels the language and formula, shows
word/sentence/syllable counts, retains the short-sample warning, and avoids
English readability scores for Spanish text. References: Fernández Huerta,
“Medidas sencillas de lecturabilidad,” *Consigna* 214 (1959), 29–32; the
formula is `206.84 − 0.60 × syllables-per-100-words − 1.02 ×
sentences-per-100-words`. Focused unit tests cover vowel groups, accented
hiatus, silent `h`, `ü`, final `y`, the score, and short samples. The production
per-document readability PTY now displays Spanish and French documents in
their respective chapter language groups and confirms French remains
unsupported. Human linguistic validation, other non-English formulas, T4 and
human acceptance remain open.
## 13 December 2026 — authoring workflow priority and latest verification

Development emphasis is now reliable everyday authoring and integration:
approximately 40% authoring usability/workflows, 25% outstanding functional
requirements, 25% regression/stability and 10% remaining analytics. These are
priority weights, not completion estimates. Prefer a dependable manuscript
editor, Outliner and compiler over adding isolated reports; preserve the
approved analytics scope.

At `c438220`, the serial full T4 run reached terminal unit tests and found eight
failures. The Cards-to-Outline selected-scene loss was a production defect; the
other failures were stale assumptions in fixtures or tests, including
out-of-date generated keybinding references and outdated insertion bindings.
The synopsis inspector also flattened paragraph breaks. The current working
tree fixes the selection restoration and synopsis presentation, updates those
tests to production workflows, and updates generated keybinding references.
The terminal T3 suite now passes: 761 passed, 0 failed, 4 ignored. Related
production PTY checks for Cards-to-Outline selection and inclusion persistence,
multiline synopsis display, outline insertion, and direct Book-level scenes
pass. Strict terminal Clippy, formatting and Python harness syntax checks pass.
After the push, the complete three-pane production author journey passed
(120.57 seconds), and the production DOCX compile journey passed (3.97
seconds). The production Scrivener import → edit → reopen → compile journey
also passed (30.01 seconds). This does not establish full import fidelity. The
full T4 suite has not been rerun after these changes; no full-workspace
regression or human acceptance is claimed.

Commit `7ade63c` is pushed to `origin/master`. Untracked `.serena/`, `UAT/`,
and Python cache directories remain untouched. Continue production author
journeys around editing/revision, Outliner state and compiler reliability.
Keep T4 for a coherent integration/release checkpoint rather than rerunning it
after each bounded correction.

## 13 December 2026 — publication presentation PTY

Added a production-terminal author journey for publication heading visibility
and independent TOC inclusion. It edits profile-level Section headings and
TOC settings through Publish menus, applies per-Section heading and TOC
overrides through the Outline menu, saves, reopens, compiles Markdown, checks
the rendered output and confirms source prose is unchanged. `cargo fmt
--check`, Python harness compilation, `git diff --check`, and the focused PTY
passed. The first test run exposed a brittle expectation for the compiled
heading anchor syntax; the assertion now checks the actual rendered heading.
No full T4 run or human acceptance is claimed. Continue with ordinary author
workflows and remaining v1.0 requirements; retain the frozen Alpha 121 package.
## 14 December 2026 — empty-container cross-parent movement

Latest local implementation extends #111's boundary movement so a Chapter at
the end of a populated Section can move down into an adjacent empty Section,
and move back up from that empty destination. The production PTY verifies the
rendered transition and selected branch visibility, then saves/reopens and
checks stable parent identities and the child Scene prose. Focused mixed and
cross-parent movement PTYs pass (2/2), the corresponding chapter movement
unit passes (1/1), and strict terminal Clippy, formatting, Python harness
syntax and diff checks pass. This increment was committed and pushed as
`9264ee8`. Human acceptance and full T4 remain open. Next: continue the
approved #114/#111
hierarchy corrections; Scenes remain leaves, so the arbitrary recursive
hierarchy requirement is incomplete.

## 14 December 2026 — word-budget recovery follow-up `2dfba07`

Scene archival and restoration now recalculate the containing Book/Section/
Chapter budget before the same SQLite transaction commits. This closes the
specific stale-allocation lifecycle gap for recoverable Scene removal. Storage
regressions verify deterministic 51/50 allocation from a 101-word Book target,
redistribution to the surviving Scene on archive, restoration to 51/50, and
the established manual override/remainder rules. Storage tests, warnings-
denied storage Clippy, formatting and diff checks pass. This does not establish
human acceptance, full Beta word-budget coverage or full T4; see issue #105.

## 14 December 2026 — structural word-budget lifecycle follow-up

Extended the recovery correction to empty structural container archive/restore
and fixed Scene record updates: when the numeric target changes, the stored
mode now becomes Manual (or Unallocated when cleared); unrelated Scene edits
retain Calculated/Manual mode. The first full `story-storage` T3 run exposed
`scene_placement_projection_does_not_require_scene_text_records`: a test set a
Scene target through `update_scene` while leaving mode `unallocated`, and the
new recovery redistribution correctly erased that contradictory state. The
fix changed the update service so that an actual author target edit is marked
Manual. Targeted Scene recovery, structural recovery, 52,000-word manual/
calculated distribution and the original projection test all pass. Full
`cargo test --offline --locked -p story-storage` passes 171/171 (111.03 s),
and warnings-denied storage Clippy, formatting and diff checks pass. No full
workspace T4 or human acceptance is claimed. This local follow-up still needs
it is pushed in `715ef97`.

## 14 December 2026 — populated subtree budget recovery follow-up

`archive_structural_subtree` now recalculates the old parent allocation after
recoverably archiving a populated branch. `restore_structural_subtree`
recalculates after restoring it. A storage test uses a 100-word Book budget
across two Sections, with the removed Section containing a Chapter and Scene;
archive redistributes to 100 for the remaining Section, restore returns 50/50,
and the Scene prose is unchanged. The existing populated-subtree recovery test
also passes. Strict storage Clippy, formatting and diff checks pass. This
follow-up was pushed as `b6a5d58`; human acceptance and full T4 remain open.

## 14 December 2026 — #114 recursive structural container increment

Migration 64 removes Section/Chapter/Group type restrictions from structural
parentage and allows a placed Scene beneath any active structural container.
The existing Scene and structural identities and mixed sibling positions are
preserved. Structural creation, batch creation, movement, conversion, subtree
duplication, scene restoration, template export, import mapping for nested
Chapters, and continuous-manuscript assembly have been adapted. The Outline
New Chapter command now creates under either a selected Section or Chapter.

Verification: `cargo test --offline --locked -p story-storage` passed 169/169;
`cargo test --offline --locked -p story-app` passed 90/90; selected Section and
Chapter insertion unit cases, menu route checks, and the production PTY journey
for nested Chapter insertion/save/reopen passed. `cargo fmt --all -- --check`,
the PTY harness `py_compile`, and `git diff --check` passed. Full terminal T4
and human acceptance are not claimed.

This does **not** complete #114. Scene remains a leaf in the current model;
Scenes cannot parent Scenes or structural items. Next architectural work must
generalize the outline parent/ordering identity without creating a second
authoritative hierarchy, then carry it through Outliner rendering/collapse,
movement, metadata ancestry, compile traversal, analytics, undo/recovery,
imports, and save/reopen tests. Preserve this open limitation and keep #114
open. No claim of arbitrary recursive hierarchy or Beta readiness is valid.

Follow-up: New Scene dispatch now resolves its parent from the originating
focused view. A stale Scene Cards selection cannot redirect a Scene created
with the Book root selected in Outline. Its focused regression and the
production Book-root insertion/movement/collapse PTY pass. This does not
implement Scene-as-parent.

## 13 December 2026 — split-pane Outline workflow retest

The exact production PTY `a_split_pane_keeps_the_full_interactive_outline_and_independent_editor_view` passes on the current source (1/1, 71.34 s). Its harness waits for Switch View to finish rendering before using the restored Outline, navigates down from the Book root to Chapter One, and checks an inactive Outline's selected item through its detail pane while retaining that pane's independent viewport. It then restores the second pane, opens and edits a different scene, saves through File, switches between both documents, returns to the Outline and inserts a chapter. The Rust test reopens the project and verifies the saved prose and hierarchy. An earlier isolated attempt timed out waiting for File after editing the secondary scene; the identical Ctrl+/ menu interaction passed on this rerun. That occurrence remains an intermittent observation, not a confirmed application defect. The full T4 baseline is still failed and has not been rerun.
## 13 December 2026 — stale hierarchy and startup assumptions in PTY tests

Two more failures from the `5db75b4` full T4 log were acceptance-harness defects. `continuous_outline_edits_ordered_source_buffers_and_explicitly_switches_to_outline` treated two Up presses from the initially selected Chapter as movement to its parent Section, but the selectable Book root changes that offset; one Up selects Part I. The production workflow now passes (1/1, 8.26 s), including continuous section editing, cross-document selection/copy/delete, shared undo, save, Escape return and persisted source identity. The cursor-report PTY waited only one second for the first-run chooser and asserted the retired Included/Excluded screen. It now waits for the actual chooser and unified Scene Cards pane, then simulates delayed and missing cursor reports during resize. Both variants pass together (1/1, 8.60 s); the app stays live and emits no cursor-position query. No product assertion was removed. Full T4 has not been rerun since these changes.
## 13 December 2026 — tutorial, Unicode review, and structural undo retests

Three more failed PTY cases from the `5db75b4` baseline have now passed focused reruns. The first-run tutorial was asserting the superseded Included/Excluded presentation after selecting Scene Cards; it now verifies the visible unified Scene Cards and sample item, then completes the remaining tutorial journey (1/1, 13.60 s). The external Unicode review workflow restored its Outline at the Book root and never selected the externally changed Scene, so its scope picker correctly offered only Entire manuscript; the test now selects Opening by rendered row identity and uses the displayed Selected branch choice. The full read-only inspect/quit-without-adoption journey passes (1/1, 6.85 s). Structural removal undo/redo now passes unchanged on a focused rerun (1/1, 7.94 s). These are acceptance/workflow verifications, not human acceptance. No full T4 rerun has occurred since the baseline.
## 13 December 2026 — independent reference-pane author workflow

`production_pty_independent_pane_buffers_external_reference_and_focus_workflow` now passes as a complete production PTY journey (1/1, 100.63 s): two independent panes, outline and manuscript context, buffer switching, loading an external read-only text reference into an existing pane, and returning that pane to Outline. The T4 failure occurred because the test requested View immediately after selecting the external buffer; the terminal still rendered the previous Buffer-menu state, and the harness sent Right after the menu had closed, navigating the Outline instead. The test now waits for the visible Buffer menu to close and one redraw cycle before opening View. This establishes the workflow on Linux PTY; human Windows Terminal/SSH acceptance remains separate. Full T4 has not been rerun.
## 13 December 2026 — T4 passed on `cc41f11`

Full serial T4 passed on pushed revision `cc41f114fb3415d7f536cf291dade0c8397a09c2` with `cargo test --locked --workspace -- --test-threads=1`: 1,445 passed, 0 failed, 5 ignored (4 marked unit tests and 1 protected private-manuscript PTY). All 180 production PTYs passed; elapsed PTY time was 3,608.05 seconds. The complete log is `/tmp/wide-t4-cc41f11.log`. Formatting and warnings-denied terminal Clippy passed before this run.

This T4 includes the nine formerly failing PTYs from the `6756d3a` run. The test harness now waits for rendered pane/menu transitions, sends Find query and F4 scope inputs sequentially, and asserts the current unified Scene Cards and spell-check presentation/count labels. The search-return workflow also verifies and passes the real product correction in `switch_view_in_focused_window`: the current focused view selection takes precedence over stale pane context when switching Search → Cards → Outline, retaining the matched Scene 05 selection. Inline-character save/quit passed in T4 after two focused passes. T4 is automated verification only; human acceptance remains open. Continue the approved Beta 1 backlog; this gate is not goal completion.

## 13 December 2026 — current checkpoint after Alpha 121 UAT corrections

Latest pushed revision is `30ee0311e20450d88eae82755df27662cf909c6e`.
It consolidates container-owned Section/Chapter prose into the owner row
without merging or deleting the separate stable content-unit buffer. The
owner row indicates own prose, Enter opens it, and Outline exposes a
recoverable Move Own Prose to Removed action. Targeted Outline tests (58/58),
prose tests (24/24), focused production PTYs including save/reopen and compile,
strict terminal Clippy, formatting, Python PTY syntax and diff checks passed.
The character participation production PTY is being extended to verify all
complete role labels, including POV, before saving its original Major value;
the focused run passed 1/1. These changes have not received author UAT. Human
Windows Terminal/SSH acceptance remains open, and the latest full T4 result
applies only to `cc41f11`, not these later changes. No new UAT package is
claimed. Untracked `.serena/`, `UAT/`, and Python cache directories are
author/environment data and must remain untouched.
## 14 December 2026 — #114 nested Scene hierarchy work in progress

Latest pushed commits: `d0d2cee` (schema/app/Outliner recursion) and
`b8ce72b` (generic recursive Move To workflow).

The latest issue #114 author requirement now explicitly supersedes the earlier
leaf-Scene matrix: Sections, Chapters and Scenes may nest in any combination
under Book, with stable identity, mixed ordering, own prose, cycle prevention,
and consistent create/move/duplicate/compile/budget/analytics/metadata and
recovery behavior. This was reread from the current issue body and comments.

The schema-65 migration adds `parent_scene_id` to structural and
Scene placement, mixed-sibling constraints, cycle checks, lifecycle validation,
and storage APIs for Scene/structural children of Scenes. Continuous manuscript
ordering now traverses the mixed recursive hierarchy. The production Outliner
renders and collapses Scene descendants; New Scene from a selected nested Scene
preserves its parent and inserts after the selection. Generic Outline > Move
To now offers valid Scene and structural destinations, excluding the moving
item and its descendants. After movement it reveals destination ancestors and
selects the moved item. Scene collapse state is pane-local and saved with the
pane view.

Verification: storage T3 passed 174/174 before terminal-only follow-ups; app
T3 passed 91/91. Focused terminal hierarchy unit tests pass. The production
PTY covers New Scene creation beneath a Scene, moving a Scene under a Scene,
moving a Section/Chapter branch beneath a Scene, save/exit/reopen and persisted
parent identities. Workspace check, terminal warnings-denied Clippy,
formatting, Python PTY syntax and diff checks pass. Remaining #114 work
includes bulk insertion under Scene parents, recursive duplicate/delete/
restore/import/compile/analytics/metadata and word-budget behavior, full T4,
and human UAT. Do not describe #114 as complete.

Untracked `.serena/`, `UAT/`, and Python cache directories remain protected.

## 14 December 2026 — focused recursive creation and schema 66 correction

The current uncommitted follow-up adds storage migration 66 to scope the legacy
root structural-position index to the Book root. The old index treated
Scene-parented structural nodes (also `parent_id = NULL`) as Book-level nodes,
causing valid insertions under distinct Scenes to collide. Outline creation
now reads the focused pane's selected row and supports adding Sections and
Chapters directly beneath a selected Scene. New mixed-sibling positions use
the maximum stored sibling position plus one, not sibling count. Creation
reveals destination ancestry and selects the new item. The production PTY
exercises the menu workflow and save/reopen parent identities.

Current verification: production PTYs pass for recursive Scene/Section/Chapter
creation plus save/reopen (1/1), mixed structural movement (1/1), and the
Book-root workflow (1/1). The full `story-storage` T3 run passes 176/176 in
138.94 seconds. Warnings-denied Clippy for `story-storage` and
`writers-ide-terminal` passes. No workspace T4 or human UAT is claimed.
Remaining #114 work includes recursive bulk creation,
duplicate/delete/archive/restore/import/compile/analytics/metadata and
word-budget behavior.

## 14 December 2026 — mixed recursive subtree recovery (#114)

The next #114 hierarchy gap is recoverable archive/restore/redo for structural
subtrees that cross Scene-parent boundaries. The previous implementation
walked only structural `parent_id` edges, so a subtree containing a Scene with
nested Sections/Chapters could fail a lifecycle trigger or omit descendants.
It now traverses the shared mixed structural/Scene hierarchy, records and
archives every member deepest-first, restores top-down, and redoes deepest-first.
The root's Scene parent is also used when recalculating hierarchical budgets.

Recovery now compares the current mixed descendant identity set with the
removal record before restore/redo. A changed subtree returns a recovery
conflict rather than silently partially restoring/removing it. Regression
coverage includes Scene → Section → Scene → Section → Scene, owned prose,
Scene text/status, close/reopen, restore, redo, and a conflict when a new
child is added before redo.

Verification: `cargo test --offline --locked -p story-storage` passed 182/182
before the final membership guard; after that guard, focused mixed-subtree
archive/restore/redo, changed-descendant conflict, and existing populated
subtree archive/restore tests pass. Warnings-denied storage Clippy, formatting,
and diff checks pass. No production PTY, T4, UAT package, or human acceptance
is claimed for this storage correction. GitHub issue-list refresh showed #114
last updated 05:59Z; subsequent comment retrieval was temporarily unavailable
(`gh` could not connect to api.github.com), so recheck comments before the next
#114 implementation increment.

Known remaining #114 parity work includes recursive import/compile/analytics,
word budgeting across all nested parent kinds, and broader author-facing
lifecycle verification. Full T4 and human acceptance remain open.

The existing production terminal deletion journey was extended so its fixture
includes a Scene-owned Section and nested Scene. The actual menu deletion,
application exit/reopen, compiler omission, and recoverable restoration now pass
as one PTY workflow; persisted nested parent IDs and both manuscript passages
are checked after recovery. This supplements storage tests with the author-facing
path. Still no full T4 or human acceptance claim.

## 14 December 2026 — Alpha 124 preflight and T4 failure correction

The requested T4 run started from exact source `585b5baed6296c9d801f6440f4155a48ed07baf0` in an isolated archive. Its workspace crates passed, then terminal unit tests reported 760 passed, 11 failed and 4 ignored. Cargo stopped at that failure point; the production PTY phase was not run. The retained log is `/tmp/wide-t4-585b5ba-unsandboxed.log` (the earlier sandboxed attempt could not bind a loopback port and was repeated unsandboxed).

Corrected and targeted-reran the failure set: Chapter insertion now inserts a sibling when a Chapter is selected; Book-root mixed-order chapter movement uses the target's mixed sibling position; default Shift+Up/Down resolution dispatches the approved outline action in Outline/Cards; Scene movement prefers the adjacent container of the same structural type and reveals its ancestors; duplicated unplaced Scene rows are filtered by identity. Bulk structural creation now chooses a valid parent for the selected type, and creating a Chapter from a Scene does not create a Scene descendant for Beta 1. Recursive Scene support remains retained and is not part of Beta 1 acceptance.

The other failing assertions were stale relative to approved UI state: structural own-prose is accessed through its owner instead of a second outline row; bulk insertion must honor valid parent types; expansion/collapse is pane-local; and File > Close Reference is contextual. The generated binding reference and review inventory were regenerated. All 11 previously failing terminal unit tests now pass individually, plus focused insertion, movement, menu and keymap-reference checks.

T0/T1 on the working tree: `cargo fmt --all -- --check`, workspace all-target Clippy with `-D warnings`, Bash/Python syntax checks, `git diff --check`, and affected terminal unit tests pass. Alpha 124 still requires a coherent commit, exact-revision full T4 including production PTYs, package/smoke verification and `current-test` update. Do not call this release verification until T4 completes. Author acceptance remains open.

## 14 December 2026 — Scene-parented word-budget recovery regression

Added a focused regression for the parent-budget edge in #105/#114: a Scene
with two Section children receives a 100-word target, removal redistributes the
active child's calculated target from 50 to 100, and restoration returns both
children to 50. The focused test passes; warnings-denied storage Clippy,
formatting and diff checks pass. This is targeted verification only; no complete
storage rerun or T4 was run after adding it.

## Alpha UAT 124 — hierarchy and pane regression checkpoint, 14 December 2026

Exact T4 on pushed revision `78c8e0b` completed the workspace suites and
terminal unit suite, then failed in the production PTY target: 175 passed,
18 failed, 1 ignored in 3,790.58 seconds. The full retained log is
`/tmp/wide-t4-78c8e0b.log`. Failures covered hierarchy insertion/movement,
Book-root ordering, multi-pane authoring, analysis drill-down and outdated
terminal-screen expectations. This is a failed integration gate; do not
represent `78c8e0b` as a clean T4 revision.

Focused reruns on the current working source have passed for Book-root mixed
hierarchy, non-primary Outline insertion, cross-container Scene/Chapter
movement, collapsed destination reveal, split-pane Outline, three-pane
clipboard authoring, Search return, analysis drill-down, and related menu
creation and persistence workflows. The production Chapter-shortcut journey
exposed a real defect: a selected Scene inside a Chapter was treated as a
parent for the new Chapter. This conflicted with the approved Beta 1 leaf-Scene
rule. Creation now places the Chapter at the adjacent valid structural level;
the exact non-primary-pane create/save/reopen PTY passes. Recursive Scene
support and existing regression coverage remain; no further recursive Scene
acceptance is required for Beta 1.

T4 also exposed a real analytics-result identity risk: Enter could resolve a
recalculated result at a stale list index. Result selection now retains the
visible row identity in pane-local state, and the analytics PTY verifies
navigation to the selected source. The test harness had stale screen
assumptions and over-queued navigation keys; corrections wait for observable
selection changes and retain persisted-target assertions.

The current source is not yet packaged or T4-clean. A focused terminal binary
test run is in progress; formatting, Python syntax and diff checks passed
before it. GitHub issue refresh was attempted but the environment could not
connect to `api.github.com`; recheck comments before the next issue-specific
increment. Protect untracked `.serena/`, `UAT/`, and Python cache directories.
Next: complete affected unit/PTY verification, commit and push this correction,
run full T4 against that exact revision, correct any genuine failures, then
build Alpha 124 with an accurate checklist and verification manifest. Human
acceptance remains open.

## 14 December 2026 — Book-level Quick Compile

Added a retained Beta 1 Quick Compile workflow. The Book inspector stores a
per-project output format (EPUB by default); Publish > Quick Compile saves
pending manuscript changes, compiles through the existing publication pipeline,
and writes beside the project. Repeated overwrite is permitted only for the
last generated file when its current hash still matches; unrelated or externally
changed files are left untouched. The PTY journey sets DOCX through the actual
Book inspector, compiles, inspects the DOCX manuscript text, then changes the
output into an unrelated sentinel and verifies the second compile preserves it.

Verification: focused production PTY, project-setting reopen unit test,
terminal `cargo check`, formatting, Python syntax and diff checks pass. Full T4
was not run. Next retained Beta 1 priority is B33 subtree promotion/demotion
with descendant type conversions; human UAT and the previously failed T4 gate
remain open.

The same production workflow now also compiles a Book-level `<$cover-artist>`
variable into the DOCX and verifies that the source manuscript retains the
variable and that its metadata survives reopening. This is targeted end-to-end
coverage of retained publication substitution behaviour, not a full export
fidelity or T4 acceptance claim.

## 17 December 2026 — Write or Die success routing safety

A production PTY reproduction found a real manuscript-integrity defect in
issue #3: with a two-word target, WIDE completed the challenge as soon as the
second word's first character was typed. The terminal had already queued the
remaining characters, so switching back to the manuscript buffer inserted
`wo` into the source scene. The original failure evidence is retained at
`/tmp/wide-challenge-success.log`.

Success completion now occurs in the challenge tick only after the counted
target ends at a word boundary and input has been quiet for 500 ms. Until then,
the isolated challenge draft remains active and displays a safe target-reached
message. This avoids changing buffer routing in the middle of a terminal input
burst. A focused unit test verifies the partial-word, boundary, and quiet-input
states. The serialized production `write_or_die` PTY group passes 4/4 in
58.12 seconds, including setup, repeated Kamikaze inactivity episodes and a
success/save/reopen journey that checks the exact draft and unchanged original
prose. Strict terminal Clippy, formatting, Python syntax and diff checks pass.

The first four-test default-parallel PTY attempt failed 0/4 because the
interactive screens were not ready; the same cases passed serially without
weakening assertions. This suggests load-sensitive terminal timing but does
not establish a harness root cause. Preserve `/tmp/wide-wod-final.log` and the
passing serial evidence at `/tmp/wide-wod-serial.log` during investigation.
Human acceptance remains open, Alpha 162 predates this change, and no T4 run
was performed. Next: commit/push this correction, update #3/#105, then proceed
to the next retained Beta 1 authoring requirement; do not treat this checkpoint
as completion.

The retained #3 timeout acceptance gap now has a production PTY journey. It
starts Write or Die through Tools, sets the minimum one-minute duration in the
visible setup dialogue, writes into the isolated draft, waits for the actual
timer, exits, reopens the project, and verifies `outcome=timeout`, the persisted
60-second deadline, unchanged original prose, and exact recoverable draft. It
passes 1/1 in 69.47 seconds; terminal Clippy, formatting, harness syntax and
diff checks pass. The initial harness attempt mistakenly passed `1` to the
command API (seconds, not minutes), which immediately expired and typed into
the manuscript; that failure is preserved at
`/tmp/wide-wod-timeout-command-seconds.log`, and the final test uses the
author-facing duration field. This is a harness correction, not a product
regression. At this checkpoint, early save/discard, Hall of Shame/Statistics,
append-conflict handling and T4 remained open; see the follow-up entries below.

The production early-exit path is also now covered in commit `ede15ede`: the
PTY starts a real challenge, writes an isolated draft, invokes Ctrl+Q, verifies
the visible Save/Discard/Continue choice, then runs Save and Discard in separate
projects. Reopening after Save shows the `quit` record and exact recoverable
draft; reopening after Discard shows no challenge record or recovery file. Both
preserve the source Scene exactly. This PTY passes 1/1 in 21.69 seconds; the
focused affected-terminal Clippy, formatting, Python syntax and diff checks
pass. Human acceptance remains open. At this checkpoint #3 still lacked
Statistics/Hall of Shame presentation and append-conflict evidence.

The visible statistics gap is now covered by
`writing_activity_hall_of_shame_is_visible_from_the_analysis_menu`. Its
production PTY seeds a timed-out challenge record, opens Analysis → Writing
Progress, navigates to Writing activity, and checks the rendered Hall of Shame
totals (one failed session, two words lost, no successful personal best) while
confirming the source Scene remains unchanged. It passes 1/1 in 5.73 seconds.
Initial runs exposed stale category and detail-row expectations in the test;
the final assertion checks the aggregate actually rendered by the selected
report. Preserve `/tmp/wide-challenge-hall-empty-categories.log` and
`/tmp/wide-challenge-hall-detail-expectation.log` as harness diagnostics.
The remaining #3 author check is human acceptance. The append-conflict path
now has its own production PTY, `recovered_challenge_append_conflict_preserves_external_prose_and_draft`.
It seeds a realistic recoverable challenge record, opens Tools → Review
Challenge Drafts, externally modifies the synthetic Scene file while WIDE is
running, then attempts Append. WIDE reports the external-edit conflict; after
the process is safely stopped and the project reopened, the external revision
and the exact challenge recovery draft both remain, and managed `load_scene`
continues to report the unresolved conflict. It passes 1/1 in 3.47 seconds.
Two initial test-fixture issues were corrected without changing product code:
the integration test now seeds the recovery JSON via the existing service
record, and its file lookup excludes protected project-backup copies. Retain
`/tmp/wide-challenge-conflict-private-state-attempt.log` and
`/tmp/wide-challenge-conflict-backup-copy-ambiguity.log` as diagnostics. This
is targeted Linux PTY evidence only; human acceptance and T4 remain open.


## 18 December 2026 — T4 terminal-unit failure correction

A serial full-workspace T4 was started from exact pushed revision
`4f5ce01d4782a16111da8b6df3c2d9c77bd2433c` in isolated worktree
`/tmp/wide-beta1-t4-4f5ce01`. Supporting suites passed (story-app 99/99;
story-storage 197/197); the terminal unit binary stopped after 778 passed,
23 failed and 4 ignored in 690.76 seconds. Cargo stopped at that failing
binary, so production PTYs and later workspace binaries did not run. Full log:
`/tmp/wide-beta1-t4-4f5ce01.log`. This was a failed, incomplete T4.

The failures were classified and corrected in the test/reference layer; no
product runtime regression was confirmed. Seventeen project-open/close/series
unit cases invoked state handlers directly, which do not run the production
backup worker. They now disable the close-backup prerequisite only in those
isolated fixtures; the production PTY
`production_pty_verifies_a_whole_project_backup_before_project_close` passes
1/1 (6.45s) with backup enabled; the failed-backup Cancel/explicit-override
PTY passes 1/1 (7.81s). The temporary-project Save As test now asserts
the new permanent project reaches the required backup gate before modelling
the worker's successful transition. Other stale assertions were corrected for
current registered backup menu entries, Characters workspace routing,
relationship association storage, named spelling actions, Unicode status
text, Switch View's context-specific Character Reference action, and the
current open-failure diagnostic. Generated keybinding reference and registry
inventory were refreshed only through their documented ignored generator
tests.

All 23 original failing test names were rerun individually and pass (log
`/tmp/wide-t4-unit-fixes3.log` plus the final isolated
`tests::editor_keeps_dirty_document_buffers_when_opening_another_scene`
pass). Strict terminal Clippy (`cargo clippy --offline -p
writers-ide-terminal --all-targets -- -D warnings`), `cargo fmt --all --
--check`, PTY harness Python compilation and `git diff --check` pass. The
production backup-before-close PTY passes 1/1. The next release checkpoint is
to commit/push this correction and restart full serial T4 from that exact
commit. Do not claim T4 until the complete workspace and production PTY phases
finish. Human acceptance remains separate and open.

## 18 December 2026 — Literal-tab rendering correction

The production PTY regression `literal_tab_indentation_is_visible_in_rendered_terminal_with_formatting_marks_off_and_on`
showed that semantic Markdown projection interpreted an authored leading tab as
an indented code block and dropped the tab from the display projection. The
projection now uses its existing source-preserving inline-formatting fallback
for documents containing leading-tab lines. This preserves visible tab width
and formatting-mark behavior without rewriting the manuscript; inline styles
elsewhere in the document remain rendered.

Verification: story-document tests 48/48; focused production terminal PTYs for
literal-tab rendering and paragraph indentation 2/2; strict Clippy for
story-document and writers-ide-terminal, formatting, and diff checks pass.
The full T4 remains failed/incomplete on the previously recorded revision;
this is targeted Linux evidence and human acceptance remains open.

The next previously failing T4 case, the Keybinding Manager production PTY, also
passes after correcting a stale test expectation. The `Publish` mnemonic did
open Compile / Export; the fixture's persisted default is EPUB, while the test
incorrectly required a DOCX dialog. The PTY now asserts the EPUB default and
still checks the route and clean cancellation. Exact test passes 1/1; PTY
Python syntax, formatting and diff checks pass. This was a test expectation
correction, not a product shortcut change.

The Scene Custom Metadata production PTY's historical failure was another stale
rendered-instruction assertion: after choosing Text, the current editor prompts
`Name the new optional custom field`, not the superseded phrase. Updating the
expected visible prompt allowed the complete metadata workflow to finish,
including custom field creation, rename, association editing, save/reopen and
query checks. Exact PTY passes 1/1 in 291.20s. This is a test-reference
correction; it does not establish human acceptance.

The remapped-pane identity PTY exposed two stale diagnostic/test assumptions,
not a manuscript-buffer routing defect. Diagnostics intentionally hashed the
fixed `scratch-buffer:singleton` identifier because its suffix was not UUID
hex; the PTY could not verify that new panes used the approved shared Scratch
buffer. Diagnostics now expose only the fixed singleton name (and numbered
singleton suffixes), while still hashing external paths. The test now checks
the shared singleton's accumulated dirty text after successive pane split/
close cycles rather than expecting a fresh scratch document per pane. A focused
diagnostic privacy unit test and the complete remapped-pane recovery PTY pass;
human acceptance remains open.

## 18 December 2026 — Approved Section-under-Chapter movement correction

Review against the approved hierarchy matrix found that a recent movement
filter had incorrectly rejected placing a Section beneath a Chapter. The
author-approved matrix permits Sections beneath Book, Section, or Chapter;
Scenes remain leaf items for Beta 1. Both Move Earlier/Later and Move To now
offer valid Chapter parents for Sections while continuing to reject Scene
parents. The corrected unit test is
`outline_reordering_allows_sections_under_chapters_per_the_approved_matrix`
(the superseded test name in the earlier T4 note encoded the wrong rule).

Verification: the two focused hierarchy unit tests pass; the production PTY
`outline_section_move_earlier_later_crosses_section_parents_and_persists_through_the_pty`
passes 1/1, moving a populated Section under a Chapter, saving/reopening, then
moving it back under a Section while checking identity and prose persistence.
The explicit `section_move_to_chapter_is_offered_and_persists_through_the_production_pty`
also passes, including the rendered Chapter destination, whole-branch movement,
save/reopen and retained Section prose; the existing Section-to-Section Move To
PTY passes alongside it (2/2). Formatting, terminal Clippy, PTY Python
compilation, and `git diff --check` pass. T4 and human acceptance remain open.

## 18 December 2026 — direct outline type conversion checkpoint

HIER-04 and #120 B33 require Change Outline Type for applicable Scenes as well
as Sections and Chapters. The previous UI only selected Sections/Chapters, and
the storage conversion API did not expose direct Scene conversions. The
Outline command now offers Scene↔Section/Chapter choices and retains the
converted item selected after refreshing the pane. Direct Scene→structural and
leaf Section/Chapter→Scene conversions run in an immediate transaction,
preserve the same UUID, prose file, synopsis, budget, typed metadata and
publication inclusion, and retain Scene associations in the archived Scene
identity. Unplaced Scenes are placed visibly at the Book root when converted.
Invalid parent kinds and structural items with descendants are rejected
without changing the outline. No children are discarded or flattened.

Targeted terminal unit tests cover Scene↔Chapter round-trip, leaf Section→Scene
prose/inclusion retention, invalid child conversion rejection, and unplaced
Scene conversion; all four pass. Production PTY
`scene_chapter_conversion_round_trip_is_discoverable_and_persists_in_production_pty`
passes 1/1 (27.24s), including visible Outline dialogue, Scene↔Chapter and
Scene↔Section conversion both ways, quit/reopen, stable identity, exclusion
state and unchanged prose. Existing populated subtree
conversion PTY passes 1/1 (24.66s). `story-storage` structural conversion tests
pass 2/2. Human acceptance and full T4 remain open. Next: run strict Clippy,
format/diff checks, inspect the final patch, update issue #120, then commit and
push. Do not stage `.serena/`, `UAT/`, or Python cache directories.

## 18 December 2026 — shared inactive-pane renderer checkpoint

Alpha 171 is packaged and verified from pushed source
`ffea511fc33094178f437131b79ed81e96f26b75` at
`test-builds/alpha-uat-171-ffea511`; `current-test` points there. The reusable
packager built in an isolated locked release worktree, verified two synthetic
project databases, exercised diagnostic-sidebar and chooser/sample-open/clean-
exit PTYs, exercised pane-prefix create/restore regressions, verified package
checksums, and published atomically. This is package verification, not a full
T4 run or human acceptance. The test-build registry reports prior numbered
paths missing; cleanup deferred without touching unrelated data.

The renderer consolidation removes the duplicate per-pane rendering
dispatch between `draw_manual_pane_layout` and
`draw_inactive_workspace_panes`. Both now render every registered inactive
pane through the same pane-ID and source-key dispatcher, including editor
projection, continuous editing, external files, metadata, Outline, Cards,
Search, Characters, Relationship Matrix and associated-scenes views. This
targets the confirmed common cause behind inactive Character subviews being
rendered as generic fallback text. Focused TestBackend matrix rendering passes
1/1; the full production Character workflow PTY passes 1/1 (45.72s) and checks
the inactive matrix after transferring focus, then completes its existing
save/reopen assertions. A second shared-buffer Grammar production PTY passes
1/1 (22.56s), and the editable three-pane manuscript/Characters/Scene Metadata
production PTY passes 1/1 (42.50s). Strict terminal Clippy, formatting and diff
checks pass. Broader pane/activity layouts, human acceptance and T4 remain
open. Alpha 172 contains the renderer consolidation.

Next: continue the pane/activity acceptance matrix against the shared
dispatcher. Do not claim the full renderer/lifecycle architecture or all Alpha
167 findings resolved. Alpha 170 and 171 remain as package fallbacks.

### Packaging follow-through

The renderer consolidation above is now pushed as `dcae64e42bcc818a19276f06d3d507ab8caf1231` and packaged as Alpha 172 at `test-builds/alpha-uat-172-dcae64e`. The manifest records the exact revision and says full T4 was not run. `test-builds/current-test` points to Alpha 172. The package script passed clean locked release build, two generated sample-database integrity checks, diagnostic and chooser/sample-open/clean-exit PTYs, pane-prefix create/restore checks, pre/post-relocation verification and SHA-256 checks. The focused source TestBackend regression and production Character authoring/save/reopen PTY passed before packaging. The package checklist and known-limitations file carry the human retest steps and pending-acceptance status. Alpha 170 and 171 remain the previous managed packages; retention removed Alpha 169 only after data-preservation checks, while missing historical registered paths were left untouched. No source changes were included after `dcae64e4` during this package run.

Current issue #105 comments were checked through 21:57 UTC; no newer author finding was present at that check. Alpha 167 inactive activity/renderer breadth and the wider author workflows remain open. The production Grammar and three-pane authoring PTYs also pass on the shared renderer. Next implementation work: continue the pane/activity matrix for remaining source views and layout orientations, then proceed to other high-impact shared pane/activity defects from the reconciled UAT list. No T4 or human acceptance is claimed.

## 19 December 2026 — production Grammar stale-finding workflow

Added a production PTY for Alpha 167-44: the author opens Grammar on a scene,
deletes and saves a preceding line, applies the pending suggestion, saves and
reopens. The test verifies the exact corrected source (`They are ready.`) and
an unchanged second scene. It passes 1/1 (19.63 s); the reanchor unit test
passes 1/1 and the four production Grammar source/origin PTYs pass 4/4
(29.40 s). `cargo fmt --check`, Python syntax and `git diff --check` pass.
The implementation's saved-text exact-context reanchor was already present;
this adds end-to-end regression evidence, not a new application correction.
Ambiguous live edits, multi-finding Undo/Redo and human acceptance remain
open. Full T4 was not run. This change is test and status documentation only;
the application code was already in Alpha 179. Alpha 180 is now packaged as
`test-builds/alpha-uat-180-707bcb0` from `707bcb0d27c138fc84a187496fdaa1b5bcb92039`.

Post-package, the shared-buffer and nested-layout Grammar production journeys
were strengthened to move focus away and verify the unfocused activity still
shows its selected finding, then return to Grammar and complete the existing
correction/reopen workflow. Both pass (2/2, 28.34 s total). The first run's
failure was a test helper incorrectly requiring the pane title inside the
content-only region; the captured terminal screen showed the Grammar finding
was rendered. The assertion now checks title and content separately. This
follow-up is committed and pushed as `0acbf359`; no renderer defect was
confirmed by this probe.

## 19 December 2026 — semantic image deletion

Alpha 167-35 reproduced in the production image workflow: generated image
placeholder positions could map to zero-width source anchors, making Delete
at the placeholder start a no-op. Delete and Backspace now map rendered image
graphemes to the full semantic image source range. The focused unit verifies
atomic deletion in both directions. The production Insert Picture PTY verifies
placeholder selection and deletion, unselected Delete, Undo, save, retained
attachment bytes and EPUB/DOCX compilation (1/1, 30.14 s). T0 formatting,
Python syntax, diff checks and strict terminal Clippy pass. Alpha 180 does not
contain this correction; it is included in Alpha 181 below. Full T4 and human
acceptance remain open. Continue the pane/activity acceptance matrix after
packaging; do not infer broader image editing acceptance from this focused
case.

The Thesaurus production PTY now also transfers focus to the source editor
before Escape and checks that the unfocused activity pane still displays its
own lookup results. The five-mode Thesaurus PTY test passes (1/1, 43.70 s).
This adds a production assertion for focus-routing versus rendering; it does
not change application code or establish the complete activity/layout matrix.

## 19 December 2026 — repeated Enter in Find

Corrected Alpha 167-37 in the shared non-replacing Find panel. The incremental
search now records a signature of query, mode, scope, and matching options;
Enter advances from its current match, wraps, and a changed signature causes a
fresh search. This avoids resetting to the first result on every Enter while
preserving explicit F3/Alt+N navigation and Replace preview behavior. Focused
unit tests pass for sequential navigation, wrap and changed-query reset; the
production PTY opens Find with Ctrl+F, types a three-match query, verifies
Enter advances through results and wraps, closes without changing prose, then
reopens the project to verify persistence (1/1, 4.53 s). Related search unit,
formatting, Python syntax, diff checks and warnings-denied terminal Clippy
pass. Human retest remains pending. This will be included in the next Alpha;
Alpha 181 predates it. No T4 is claimed.

Packaging completed: Alpha 181 is `test-builds/alpha-uat-181-0bab3a2`, exact
source `0bab3a28a5bab63189bd547161892e2a6b72a5a6`; `test-builds/current-test`
points to it. The package's locked isolated release build, generated sample
database integrity, immutable checksums, startup/sample-open/clean-exit,
diagnostic sidebar, pane-prefix create/restore, relocation and package smoke
checks passed. T4 and human acceptance were not performed. Alpha 179–181 are
retained. Focused human retest is image Delete/Backspace/selection/Undo/save
and EPUB/DOCX output, plus the prior Grammar stale-finding and inactive-pane
checks from the package checklist. Continue remaining Beta 1 corrections after
UAT; packaging is not a stopping milestone.

## 20 December 2026 — P0 exit safety and #124 clipboard/import amendment

The latest #124 report distinguishes host clipboard paste from WIDE's internal
clipboard. In manuscript editing, Ctrl+V uses WIDE's internal clipboard;
desktop paste arrives as a terminal paste event (commonly Shift+Insert). The
shared multiline Synopsis field supports its own Ctrl+C/X/V editing path. The
production PTYs for bracketed multiline terminal paste and Synopsis copy/paste
both pass on the current source. On-screen guidance names the distinction and
suggests Shift+Insert. Terminal-host/SSH delivery still requires author UAT.

Open Text File is intentionally filtered to supported UTF-8 text, Markdown and
Org. Import Document has handlers and filters for TXT/text, Markdown, Org,
DOCX, RTF, ODT, HTML/HTM and EPUB. HTML/HTM import is plain-prose extraction
with a warning. Legacy binary DOC has no parser; this is a missing import
capability, not a file-filter defect, and remains unsupported. Focused
extension-filter, rendered-guidance and HTML/DOCX importer tests passed before
this change and were rerun on the current worktree: the filter/rendered dialog
test, HTML import and DOCX import pass (1/1 each). The amendment does not
justify adding an unapproved binary DOC parser.

A further P0 path was reproduced in
`temporary_project_discard_preserves_unsaved_scratch_on_close_and_quit`:
choosing Close Without Saving on a project with dirty Scratch could bypass the
Scratch decision, including for temporary projects whose session store is
removed on close. Close now enters an explicit Scratch Save/Discard/Cancel
resolution. Cancel returns to the still-open project; Save uses the existing
Save Buffer flow; Discard clears Scratch and proceeds with conflict-checked
project discard. Temporary project cleanup also rechecks both project files
and the session revision against WIDE's last checkpoint. If either changed or
cannot be checked, WIDE exits while retaining the staged project rather than
marking it for deletion. The focused state test reproduces an external session
change between discard and shutdown, verifies the session bytes are preserved
and checks that cleanup is deferred; after restoring the checkpoint, it
verifies normal cleanup marking. The production PTY
`modified_scratch_must_be_resolved_before_discarding_and_closing_a_project`
verifies visible prompt, cancel/preserve, explicit discard, clean close, session
cleanup and unchanged saved manuscript (1/1, 7.97 s). Existing production PTYs
for quit Scratch resolution (1/1, 4.37 s), backup-failure close Cancel/override
(1/1, 6.76 s), and conflict plus Scratch discard on quit (1/1, 8.25 s) also
pass. Current-source rechecks also pass for explicit choice after exit-backup
failure (1/1, 2.53 s) and autosaved-draft discard to the explicit baseline
without a backup trap (1/1, 4.74 s). Strict terminal Clippy and Python syntax
checks pass. Human acceptance remains pending; no T4 was run.

The follow-on session-revision guard and its persistence unit are pushed in
`6dd0d541`. The terminal binary unit suite was previously run with four
threads on
application source `6b6125c8`: 816 passed, 18 failed, 4 ignored. Focused reruns
confirmed multiple old persistence assertions expect former blocked-discard
behavior and need case-by-case reconciliation with the explicit-discard safety
contract; not all 18 failures have been classified. Do not treat that suite as
passing. The P0 production PTY workflows above are targeted evidence only. The
Scratch close correction (`bc2f4f90`) and session-revision guard (`6dd0d541`)
are included in Alpha 192 at `test-builds/alpha-uat-192-23b029a`, frozen from
`23b029aeaeaa7308d72b50f327ca3eca450494dc`. The package build, synthetic
sample integrity, startup/sample-open/clean-exit, diagnostics, pane-prefix,
relocation and checksum checks passed; full T4 and human acceptance remain
open. Launch through `./test-builds/current-test/run.sh`. Untracked `.serena/`,
`UAT/` and Python cache files are user/workspace data and must remain
unstaged.

## 20 December follow-up — discard before New Project / Scrivener transition

A focused rerun found a real transition defect: choosing **Discard Project
Changes and Continue** for New Project or Scrivener import opened the file
picker while the current project still had dirty state. The later switch/import
then rejected the transition. The confirmed discard now restores the saved
baseline before opening the picker. Modified Scratch buffers are resolved first
with the existing Save / Discard / Cancel flow; cancelling the Scratch choice
preserves the current project. If baseline restoration detects an external
conflict, the transition is cancelled and both the current project and external
disk version remain available for resolution. Cancelling the picker after a
confirmed discard leaves the current project open at its saved baseline.

Focused terminal-state tests pass for import-picker entry and cancellation,
successful New Project transition, Scratch resolution, and external-conflict
preservation. Relevant production PTYs also pass for saved-baseline discard
after autosave and failed exit-backup choices. Formatting, diff checks, and
strict terminal Clippy pass. These results do not establish a dedicated PTY
journey for the New Project/Scrivener discard gate, T4, or human acceptance.

The 20 December 14:41 #124 clipboard and import findings remain distinct:
Ctrl+V is WIDE's internal clipboard; host/terminal paste is delivered by the
terminal paste event (Shift+Insert works in the reported Linux desktop setup).
Open Text filtering is separate from Import Document capability. Current
import paths cover TXT/text, Markdown, Org, DOCX, RTF, ODT, HTML/HTM and EPUB;
HTML/HTM produce plain-prose extraction with warnings. Legacy binary DOC is
unsupported because no parser exists. Production host-specific clipboard
acceptance and the complete import/filter human workflow remain open.

The existing P0 backup/save/discard/quit work remains the highest-priority
release blocker. Alpha 192 is still the latest packaged UAT; its exact revision
and package verification are recorded above. This follow-up is not in Alpha
192.

## 21 December 2026 — first complete-workspace T4 qualification from Alpha 192 lineage

Exact pushed source `bc48c812eefc10af39c94c83d668862185f7165d` was extracted
to an isolated checkout and tested serially with
`cargo test --locked --workspace -- --test-threads=1`. The initial sandboxed
attempt could not bind a local synthetic HTTP test server (environment
permission denial) and is not counted. The unrestricted rerun completed the
terminal PTY target in 5,318.34 seconds: 252 passed, 3 failed, 1 ignored. Across
all completed test targets, 1,639 passed, 3 failed and 5 were ignored. Cargo
stopped at the failing PTY target, so this is not a fully completed workspace
T4.

The clipboard/title PTY failure was a stale harness path assertion: the actual
workflow successfully bracketed-pasted the project title, emitted the expected
OSC 52 copy payload, saved, and promoted the temporary project to the selected
permanent parent; the assertion then looked for the deleted staging copy. The
assertion now checks the permanent destination, and the exact production PTY
passes 1/1 (20.05s). The other two failures,
`nested_scene_outline_is_visible_and_collapsible_through_the_production_pty`
and `nested_scene_subtree_removal_and_restore_work_through_a_real_pty`, cover
recursive Scene children, which #120 excludes from Beta 1 acceptance. They are
retained and reported as deferred-scope failures, not treated as mandatory
Beta 1 regressions or silently removed.

Next gate: commit/push the harness correction, then rerun full serial T4 with
`--no-fail-fast` so all workspace targets are attempted despite the two known
deferred recursive-Scene PTY failures. Record any newly exposed failures and
classify/correct them before repeating T4 on the resulting exact revision.
Human acceptance, including Alpha 192 UAT, remains separate and open.

The no-fail-fast rerun on `2c19cea5` completed every workspace test target.
Aggregate: 1,638 passed, 4 failed, 5 ignored. Terminal unit target: 837 passed,
1 failed, 4 ignored in 639.44s. Production PTY target: 252 passed, 3 failed,
1 ignored in 5,318.22s. Two PTY failures are the same deferred recursive Scene
tests. The unit failure was a stale assertion in
`inactive_research_pane_renders_its_project_items`: Issues render newest first,
and preserved selected index 1 highlights the second visible item, “Check the
coastal map”, rather than “Verify tide records”. The assertion now checks the
rendered second item and the focused unit passes 1/1. The fiction creation PTY
failed once in the suite at its fixed 120ms Tab delays; its failure snapshot
showed the title/type dialogue still open. The harness now waits for the
actual highlighted `[ Fiction ]` and `[ Create ]` controls before Enter. This
production workflow passes 3/3 isolated repeats (20.33s, 20.17s, 20.29s).
Formatting, Python syntax and diff checks pass. These changes are not yet
committed; a fresh full T4 is required after they are pushed.

## 20 December follow-up — inspection-failure exit and persistence regression

The changed project-persistence test group now passes 43/43 on the current
worktree. Two previous assertions were stale: external attachment changes
require transition confirmation without being counted as an in-memory dirty
buffer, and a failed filesystem inspection offers a visible **Quit Without
Saving** choice alongside Keep Work and Cancel. The latter uses the existing
explicit no-save path; its test verifies that the external symlink remains
present after exit preparation. This is affected-crate evidence, not T4, and
human acceptance of the P0 conflict / save / discard / quit journey remains
open.

On pushed source `cd0dcad9`, targeted checks also pass for production bracketed
terminal paste into a manuscript (1/1), Synopsis internal copy/paste with
persisted multiline text (1/1), the shared Open Text/Import Document extension
filter (1/1), and HTML and DOCX dialog import (1/1 each). These confirm the
distinct terminal `Event::Paste` and WIDE clipboard paths in Linux PTY
execution; they do not prove the author's desktop terminal translation or add
legacy `.doc` support.

## 21 December 2026 — complete serial T4 rerun on `970435f0`

Full T4 completed against exact pushed revision
`970435f0342abc20ce8c47900f181affbb50d0fd`, from isolated source
`/tmp/wide-t4-970435f0`, with serial test execution and
`--no-fail-fast`:

```sh
CARGO_TARGET_DIR=/tmp/wide-t4-2c19cea5-target cargo test --locked --workspace --no-fail-fast -- --test-threads=1
```

Complete log: `/tmp/wide-t4-970435f0.log`. All workspace targets ran to
completion. Aggregate: **1,640 passed, 2 failed, 5 ignored**. Terminal unit
tests: **838 passed, 0 failed, 4 ignored** in 628.78s. Production PTY tests:
**253 passed, 2 failed, 1 ignored** in 5,335.93s. The full workspace gate is
therefore completed but not green.

Both remaining failures are unchanged recursive Scene tests, outside the
controlling Beta 1 scope in #120: `nested_scene_outline_is_visible_and_collapsible_through_the_production_pty`
and `nested_scene_subtree_removal_and_restore_work_through_a_real_pty`.
Their recorded failure snapshots show the recursive-Scene workflow selecting a
new child under a Scene, and a PTY helper failing to reach the Outline menu in
that deferred workflow. They remain visible in T4 output; tests were not
removed, skipped, weakened, or reclassified as passes. There were no failures
in retained Beta 1 test targets. Do not describe this T4 as fully passing.

The two failures from `2c19cea5` that were in retained scope are corrected:
`inactive_research_pane_renders_its_project_items` now asserts the second
visible issue row given the list's newest-first order; the full terminal unit
target passes. The New Project PTY synchronizes on rendered `[ Fiction ]` and
`[ Create ]` focus markers instead of fixed Tab sleeps; it passes in the full
PTY run and 3/3 focused repeats. T0 checks and relevant focused regressions
passed before this full run. Human UAT and all mandatory acceptance gates
remain distinct and open.

The pushed source and tested revision are `970435f0342abc20ce8c47900f181affbb50d0fd`.
Untracked `.serena/`, `UAT/`, and Python `__pycache__` directories were present
and left untouched; none were staged. Next: continue the highest-priority
retained Beta 1 defect/requirement using current author issue evidence, while
preserving this exact T4 result and the two deferred failures.

## Alpha 193 — regression-qualified UAT package

Alpha 193 is packaged at `test-builds/alpha-uat-193-970435f`; the
`test-builds/current-test` launcher points to it. The binaries were built from
exact T4-tested source `970435f0342abc20ce8c47900f181affbb50d0fd`. The package
contains the exact-revision T4 summary, complete raw log, and a focused
consolidated human UAT checklist. The release build, two synthetic sample DB
integrity checks, startup/sample-open/clean-exit, diagnostic sidebar,
pane-prefix create/restore, relocation and checksums all passed. The 11
critical production regression workflows also passed on that application/test
source. T4 itself remains completed but not green: 1,640 passed, 2 deferred
recursive-Scene failures, and 5 ignored, as detailed in the package evidence.
No human acceptance is claimed.

The reusable `tools/test_critical_regressions.sh` now runs 19 exact production
PTY workflows spanning backup/exit, combined external conflict and Scratch
discard, Save All conflict, independent and three-pane workspaces, bulk
hierarchy, subtree conversion, active formatting, spell correction, repeated
timed Write-or-Die inactivity/recovery, sustained typing/reopen, and
publication heading/TOC. The integrated three-pane outline/edit/clipboard
journey passed 1/1 in 124.46 seconds, including workspace restoration and
persisted manuscript verification. The Write-or-Die journey passed 1/1 in
28.19 seconds, with two successive challenges and a maximum 6 ms draft
checkpoint. The combined conflict/Scratch-discard journey passed 1/1 in 8.43
seconds and verified unchanged external bytes and cleared discarded recovery.
The 11-case base gate and all five additions have exact-source passing
evidence; unchanged cases were not needlessly rerun. The base gate/package/CI
integration were committed and pushed in `c46d1dcf`; the additions were pushed
through `8f76ce38`. It also covers repeated Find/Enter
navigation (passed 1/1 in 4.51 seconds, with save/reopen verification) and
Scrivener import → edit → reopen → DOCX compile (passed 1/1 in 27.62 seconds,
with the source fingerprint preserved). Alpha 193 retains exact-source full
T4 evidence, but this later gate strengthening is not a new T4 result or human
acceptance. Human acceptance remains pending.

The complete 16-workflow critical gate passed serially at `8f76ce38`:
`tools/test_critical_regressions.sh` (16/16, 0 failures). Full output is
`/tmp/wide-critical-gate-970435f-16.log`. This revision changes only tests,
package gate and records; the application source remains `970435f0`. This is
the package-critical T2 gate, not a new T4 result and not human acceptance.

Two retained character-workspace production journeys have since been added
to the gate and individually passed on the same application source:
`production_pty_character_authoring_workflow_is_discoverable_and_persistent`
(1/1, 45.43s) and
`character_reference_follows_scene_and_shows_directional_relationships_through_pty`
(1/1, 13.59s). They cover empty-cast character creation, dossiers, plotline,
directional relationship editing/matrix persistence, linked reference
following across Scenes, and manuscript preservation. The gate now contains
18 cases. The complete serial 18-case sequence then passed with zero failures
in the tested tree; full output is
`/tmp/wide-critical-gate-970435f-18.log`. This is package-critical production
PTY qualification, not a new full T4 run or human acceptance. The application
source remains Alpha 193's T4-qualified `970435f0`.

The Find/Replace gate now also covers visible Replace All, Undo and exact
save/reopen restoration with
`find_replace_replace_all_can_be_undone_and_the_original_persists` (1/1,
11.47s). The gate has 19 workflows. This additional case passed individually
on the same application source; the complete 19-case sequence has not yet
been rerun.

The 20-workflow critical gate passed serially in the working tree, but clean
worktree packaging at `316e11dc`, `f3403901`, and `bdcc63a3` intermittently
failed the failed-backup close PTY. An opt-in test-only trace now captures only
Esc/r/x receipt and backup modal state. Its focused workflow passed 1/1 and
asserted `x` reached the dispatcher and dismissed the modal. Formatting,
strict terminal Clippy, Python syntax and diff checks passed. This narrows the
diagnostic question but does not clear the clean-worktree failure; rerun the
20-case gate and package smoke on the exact next commit before calling that
gate green. Alpha 193 remains the regression-qualified fallback.

## 21 December — current critical production regression gate

At pushed revision `b8d7bd53`, `tools/test_critical_regressions.sh` completed
serially with all 20 production PTY workflows passing (0 failures). This is a
T2 package-critical gate, not a full workspace T4 run. It includes failed
backup exit/close, external conflict plus Scratch discard, Save All conflict,
independent and multi-pane authoring, character and scene metadata, bulk
outline generation, subtree conversion, active formatting, spell correction,
repeated Write-or-Die penalties, Find/Replace, sustained typing/reopen,
Scrivener import and publication heading/TOC. The focused key-receipt trace
assertion also passed in the failed-backup close journey. Formatting, strict
terminal Clippy, Python syntax and diff checks passed at this revision.

The clean-worktree package-only failed-backup-close intermittency remains
unexplained despite the current passing T2 gate. Do not call it fixed based on
this pass. Alpha 193 remains the last package with recorded full T4 evidence;
that T4 had two explicitly deferred recursive-Scene failures and five ignored
tests. No new T4 or human acceptance is claimed at `b8d7bd53`.

Three Alpha 185 Outliner production journeys were missing from the durable
critical gate despite existing tests. Added them to the gate: non-primary
`Alt+Shift+Insert` Section creation; `Shift+Arrow` Chapter movement across
Sections with persisted ordering; and Ctrl+Space-selected structural
inclusion with descendant content preserved. Each targeted PTY passed 1/1 at
`a82e403d`. This is regression-protection work, not a claim of human
acceptance. The combined gate now has 23 cases and needs one full serial run at
the commit containing this gate update.

## 21 December — expanded historical Outliner regression gate

At exact pushed revision `7f9bcf85`, the expanded serial production PTY gate
`tools/test_critical_regressions.sh` passed all 23 workflows with zero
failures. The additional Alpha 185 cases cover non-primary
`Alt+Shift+Insert`, cross-Section `Shift+Arrow` movement, and Ctrl+Space
container inclusion. The gate also covers P0 backup/exit, conflicts and Scratch
discard, pane identity and three-pane workspaces, character and Scene
Metadata, bulk outline generation, B33 conversion, formatting, Spell Check,
Write-or-Die, Find/Replace, sustained typing/reopen, Scrivener import, and
publication heading/TOC. Full output was observed from the command run; no
workspace T4 was run at this checkpoint. The two deferred recursive-Scene
failures and five ignored tests remain the recorded T4 baseline at `970435f0`.

The failed-backup project-close PTY was repeated 10 times in a detached clean
worktree at `a82e403d`; all passed. An earlier isolated run had two distinct
intermittent failures, including one where `x` was received and the modal state
cleared but `Project closed` was not visible within four seconds. The new trace
records pending transition and override state; none of the 10 repeats
reproduced the problem. The discrepancy is still classified as unresolved
intermittent automation/application behavior, not fixed. Alpha 193 remains the
only package with exact-source T4 evidence; human acceptance of its P0 behavior
is pending.

## 21 December — failed-backup PTY misdispatch root cause

The clean-package-only failed-close failure has now been reproduced with
rendered and dispatch evidence. The terminal screen showed `Close Project`
selected, but the app dispatched the next File command,
`file.import-scrivener`, opening the Scrivener picker. This was a PTY harness
race: `select_visible_menu_item()` sent repeated Down keys based on a 120 ms
poll window, so a delayed Down could remain queued after the requested row was
rendered. WIDE's menu dispatched the command at its actual selected index.

The shared PTY helper now sends one Down and waits for a rendered selection
change, then waits for the target highlight to remain stable before Enter.
Failure output includes the screen before/after Enter and the test-only menu
command ID trace. The close-failure workflow passed seven consecutive focused
runs after this correction. This establishes the test-harness cause of that
specific package-only failure; it does not establish human acceptance of the
P0 failed-backup, discard, and exit workflow. Run the complete 23-workflow T2
gate and fresh isolated package procedure on the corrective commit.

## 21 December — final menu-helper regression recheck

After scoping selection parsing to the actual `· actions` menu overlay (rather
than the first `▸` elsewhere in a split-pane screen), the exact 23-workflow
critical T2 gate passed serially at pushed revision `31810614`. This includes
the long independent pane/reference workflow and P0 failed-backup close. The
one failed gate attempt at `646c0eae` was caused by the helper parsing an
Outliner row marker; the corrected helper was first exercised by the pane
workflow, then the entire 23-case gate passed. No application behavior or
acceptance assertion was weakened. The test-only menu command trace remains
enabled only when the dedicated environment variable is set. Full T4 remains
the Alpha 193 baseline; no T4 or human acceptance is claimed at `31810614`.

**Follow-up to the close-menu helper finding:** the fresh package run at
`f7c0bb2c` passed initial exit backup but again failed the project-close PTY
after the author selected Close Anyway. Its trace shows `x` reached the
backup handler, `pending=Some(CloseProject)`, and `bypass=true`; the stale
backup prompt remained visible at timeout. Therefore the queued-menu Down race
was a real test-harness defect and is corrected, but it was not the only
intermittent in this journey. In a passing focused run, explicit close
transition start→finish measured 636,531 µs. Added test-only transition start
and finish timing; the next failing isolated run must establish whether the
transition is reached/completed before UI redraw. Do not call the whole
failed-close workflow stable until the package gate passes.

The menu helper now also waits for the `· actions` overlay to appear before
sending navigation input. A clean-worktree repeat had reached the helper
immediately after Escape while the terminal screen was still blank; sending
Down before menu readiness could disturb the next workflow. This was another
harness synchronization gap. The focused failed-backup close PTY passed once
with the readiness wait and recorded a completed 628 ms transition. Repeat
serially and rerun the complete critical gate before the next package attempt.

## 21 December — critical gate after failed-backup PTY diagnosis

At exact pushed revision `bd44d3c1`, the failed-backup exit PTY was
reproduced on the first-run Welcome screen: the harness waited for manuscript
prose and sent Ctrl+Q without dismissing onboarding. This was a test setup
omission, not evidence that WIDE was hung. The isolated-home setup now marks
onboarding as seen for this lifecycle scenario and waits for the fixture prose
before sending Ctrl+Q. The test-only key trace records Ctrl+Q receipt and
modifiers and asserts that the real event reached the production event loop.
The focused exit test passed 1/1; the failed-close focused test passed 1/1 and
retained its transition and menu-dispatch assertions. `cargo fmt --all --
--check`, strict terminal Clippy, Python syntax compilation and `git diff
--check` passed. The serial `./tools/test_critical_regressions.sh` gate passed
all 23/23 production PTY workflows at exact pushed revision `bd44d3c1`, including
the backup exit/close and long multi-pane, typing, import, and publication
journeys. No full workspace T4 was run. This is T2 evidence, not human
acceptance; Alpha 193 remains the exact-source T4 baseline (1,640 passed, 2
explicitly deferred recursive-Scene failures, 5 ignored). Continue tracking
safe failed-backup exit/close as a human acceptance item.

A historical UAT status audit found that `UAT_ALPHA_167_RECONCILIATION.md`
still labelled 167-08 unresolved even though the current character PTY already
edits and reopens Preferred Name independently from canonical Character Name.
The 23-workflow gate at `bd44d3c1` includes this journey and passed; the
reconciliation now records that evidence while keeping current author UAT
open. The original Alpha 167 binary is unavailable, so historical reproduction
is not claimed.

## 21 December — structural regression-gate coverage

Expanded the package-critical gate from 23 to 25 exact production workflows to
include Outline subtree Ctrl+C/Ctrl+V and structural Undo/Redo. Both new
workflows passed individually, then the complete serial 25-case gate passed
with zero failures. The copy/paste PTY verifies fresh subtree identities,
parentage, synopsis, Scene descendant and exact prose after reopen. The Undo /
Redo PTY verifies the author-facing structural removal history path. That
21 December checkpoint did not verify one-step Undo/Redo of a
25-Chapter/75-Scene bulk insertion. This gap was later closed in the
production `bulk_hierarchical_outline_generation_creates_twenty_five_chapters_and_seventy_five_scenes`
PTY: it drives Ctrl+Z/Ctrl+Y and then reopens the project to verify all 25
Chapters and 75 Scenes; targeted current-source run passes 1/1 (11.25s).
Human acceptance remains pending. The source test code at
`50eaa5d9` was unchanged during the gate run; the gate-script and evidence
updates are being committed separately. Human acceptance remains pending.

## 21 December — clean UAT package gate follow-up

A clean isolated `build_latest_uat.sh` attempt at pushed `544fafe4` rebuilt
the PTY binary and passed `production_pty_requires_an_explicit_choice_when_exit_backup_fails`, then failed the close-failure PTY. `x` was received and the app entered `complete_project_close_transition`, but no transition-finished trace arrived before the existing four-second UI assertion timed out; the captured screen still showed the failure-choice modal. This is not yet classified as an app defect or harness timing defect. A focused current-tree rerun completed the same path in 560 ms total transition time (0 ms session checkpoint, 493 ms temporary start-project creation). Added opt-in stage timings around those synchronous close steps and changed this diagnostic PTY wait to 15 seconds because the isolated failure exceeded four seconds. The targeted case then passed, but that single pass does not establish the clean-worktree discrepancy is fixed. Alpha 193/current-test remains intact. Re-run the exact critical package gate before publishing a new UAT; retain the stage log on any repeat failure.

A second isolated package attempt at `83c19c79` failed earlier in the same
failed-close PTY, after Cancel Close and before the second menu overlay. The
current terminal snapshot and output tail were blank, so the first diagnosis
of a slow Close Anyway transition did not cover this failure. The test helper
now includes an opt-in F10/`/` input trace in its readiness failure. A focused
run passed (5.70 s) and showed F10 was received and handled after Cancel Close;
this one run does not classify the isolated blank-screen episode. Keep both
observations separate and use the next clean package gate to reproduce with
input evidence. The P0 path is not declared stable, and no new package is
published.

A third clean-package attempt at `163a07f6` failed in the first failed-backup
exit case, before any Ctrl+Q was sent: no project screen bytes were visible
within ten seconds after the test launched the terminal. This differs from the
other close-journey failures and may be isolated-process startup latency or an
application startup stall; no process-state evidence had been captured. The
failure branch now records child `waitid` and `/proc` state and waits a bounded
30 seconds to diagnose cold isolated startup. A focused current-tree rerun
passed in 6.16 seconds. Do not treat that focused pass as proof about a clean
package. A new isolated gate must run before publishing; Alpha 193 remains the
fallback.

## 21 December — close-after-backup-failure responsiveness

Repeated isolated production PTYs showed variable latency after an explicit
`Close Anyway`: the UI-thread close transition synchronously created a fresh
SQLite-backed temporary start project. Passing runs measured about 0.6–7.7 s;
one run exceeded the PTY's 15 s wait, with the trace stopping inside project
creation. Process sampling also observed the terminal in Linux uninterruptible
I/O wait during a slow run. This was an application responsiveness problem in
the close path, not evidence that the protected project files were overwritten.

The close transition now starts temporary start-screen project creation on a
background worker. The active event loop remains responsive: Escape cancels
the close and retains the current project; Ctrl+Q exits while the worker is
pending. Autosave and session checkpoints are suspended during that transition
so they cannot recreate manuscript recovery which the author just discarded.
A completed worker replaces project state only after the start project is
ready; worker failure leaves the current project open.

Focused verification on the current working source: pending-close Escape and
Ctrl+Q unit tests pass; the temporary-project return unit passes; production
PTYs pass for failed-backup close with Cancel/Close Anyway, deliberately
delayed start-project creation followed by Escape, conflicted Close Without
Saving, and a normal verified backup before close. The 3-second injected delay
is debug-only; the production PTY verifies the live terminal still renders the
pending state and accepts Escape within its 2-second bound, without changing
the project manuscript. Formatting, strict terminal Clippy and diff checks
pass. The serial critical gate `./tools/test_critical_regressions.sh` passed
all 26 production PTY workflows on the working source after `93256ffc`; this
is targeted T2 evidence, not a new T4 run. Alpha 193 remains the exact full-T4
baseline at `970435f0342abc20ce8c47900f181affbb50d0fd`. The close correction
is not part of that immutable package and has not yet been packaged. Human
acceptance of the complete save/discard/close workflow remains open.

The same 21 December follow-up adds the production Spell Check Escape PTY to
the critical gate. It follows finding 2 and verifies yellow highlighting moves
to that occurrence, then verifies Escape clears the highlight and removes the
temporary activity pane. The case passed independently (1/1, 8.75 s); the
previous 26-case suite passed as a whole, but the expanded 27-case suite has
now passed as a whole at the current working revision. One initial expanded
run failed in the multi-buffer conflict journey's five-second post-quit child
exit assertion without saving a screen snapshot. That journey then passed
three isolated reruns and passed in the expanded 27-case gate. The PTY now
asserts that its save-and-quit prompt was reached and records rendered screen,
terminal tail and child status if exit times out. The first failure remains
unclassified; this evidence does not prove intermittent exit timing is fixed.
No T4 or human acceptance is claimed.

The first Alpha 194 clean-package attempt aborted in the combined external
conflict/Scratch workflow. Its screen showed the terminal-level manuscript
conflict error rather than the expected live-editor state. Inspection found
the PTY modified the manuscript without first waiting for the Editor to render
the saved baseline; this is consistent with a setup race but was not captured
as a deterministic reproduction. The harness now waits for the Editor title
and exact saved baseline before replacing the file. The combined conflict /
Scratch test and related external-save, no-save-quit, and no-save-close PTYs
pass individually (4/4). Re-run the clean packaging gate; Alpha 194 was not
published and Alpha 193 remains the fallback.

The next clean-package attempt at pushed `ddb5044d` passed the conflict/setup
cases but failed the sustained-typing PTY near the end of the 490-character
journey: the final paragraph remained visibly incomplete after its eight-second
render wait. The same production PTY passes in isolation (three current-source
runs total, ~29 s each). This is unresolved input/render lag under the serial
gate, not a pass and not yet proven to be only a harness problem. The test now
reports sent character count, elapsed typing time, terminal tail, persisted
manuscript, and a compact render/persistence trace if the failure recurs.
Do not package Alpha 194 until an exact-source critical gate succeeds.

## 21 December — structural cross-parent movement Undo/Redo

Current source is based on `5a43c0cedcb2a1b05dab086902c2a91f05fe6b03` plus
uncommitted cross-parent movement-history work. Structural Move Earlier/Later,
Move To and level changes now use the persistent reorder journal for source
and destination parent membership; this preserves the moved identity and its
subtree and permits atomic Ctrl+Z/Ctrl+Y if no later structural operation
conflicts. Verification: focused storage reopen/undo/redo test 1/1; production
PTY cross-Section move plus rendered undo/redo 1/1 (9.18 s); full
`story-storage --lib` T3 206/206; strict Clippy for story-storage, story-app
and terminal passed. No T4 or human acceptance claimed. Collective movement
across parent boundaries, atomic batch duplication/clipboard paste, and
conversion undo/redo remain outstanding. Next: commit/push this increment,
then resume collective structural operations and package at a coherent pushed
checkpoint.

The first Alpha 195 package attempt stopped at the failed-close-backup PTY.
Its reconstructed screen showed the Welcome chooser, because that test mode
was missing from the shared first-run onboarding dismissal setup. This is now
classified as a PTY fixture setup defect: that exact case passes 1/1 (6.04 s)
after adding the mode to onboarding setup. The helper also waits for the
opened project before sending menu input and emits a screen snapshot if it
does not appear. No application change was made for this failure. Packaging
was not published on the failed attempt; rerun the critical gate on a clean
package attempt before publishing Alpha 195.

On the subsequent packaging attempt, a different delayed-close cancellation
PTY failed before menu input with a blank screen and no key trace. The exact
non-debug case passed in isolation (1/1, 3.56 s), as did one diagnostic-mode
run; this does not classify the gate failure. The test now waits for the
opened Scene before sending input and, if it remains absent, captures the
child's `/proc` status, wait channel and command line. Keep the failure
unclassified pending an exact critical-gate rerun. Do not claim P0 close
qualification based only on isolated passes.

The exact pushed-revision critical-gate run at `91fb3b0e` passed all 33
workflows, including the previously intermittent delayed-close, three-pane
and backup workflows. Packaging then failed in sample generation because the
CLI legitimately created six `.pre-upgrade-*` snapshot directories beside the
two named fixture projects; the helper counted every project manifest. The
next run at `c28c5d31` failed the backup-close test with “Cancel Exit did not
keep the project open”; the exact case then passed alone (1/1, 2.58 s), so its
cause remains unclassified and must not be called fixed. Its run output was
captured at `/tmp/alpha195-close-backup-focused.log`. The helper validates the
two fixture names from `samples.json`, writes an explicit sample manifest, and
packaging copies only those paths, excluding migration snapshots. A fake CLI
regression test creates six snapshot directories and verifies only the two
intended roots are selected. Shell syntax, Python compilation,
`git diff --check`, and 19 package-state tests pass (one existing test skips
because Alpha 107 was retired).

The `c28c5d31` package attempt hit another intermittent critical-PTY failure
(`selected_outline_containers_toggle_all_descendant_content_through_the_production_pty`:
blank rendered menu before navigation); that exact production PTY passed alone
(1/1, 8.63 s) at current source. Packaging then failed its debug-sidebar
restore smoke: the app stayed in a menu instead of reaching editor preferences.
Inspection found the smoke sent Escape, Ctrl+P and command text without waiting
for menu dismissal or palette activation. It now synchronizes on those visible
states. One subsequent isolated run timed out waiting for process exit, though
the diagnostic log contained `shutdown_authoring_completed` and `shutdown: ok`;
another fresh isolated run passed all initial/restored/crash journeys. This
remains unclassified (possible fixed 8-second process wait sensitivity); the
test now emits `/proc` status, wait channel, command line, children and
shutdown-event evidence on recurrence. Neither failed attempt published a
bundle or advanced the counter. Re-run exact pushed packaging; do not call the
intermittent cases fixed or claim Beta qualification.

The `bf6e2efd` package attempt confirmed why the relocated smoke selection
failed: `smoke_uat_bundle.py` sorted every directory with `project.toml`; the
first smoke launch had generated hidden migration snapshots, so the relocated
smoke chose a snapshot name. It now selects the two configured names from
`samples.json`, ignoring generated snapshots, and has a focused unit test.
Running the actual smoke against a disposable copy of Alpha 194 with added
snapshot directories passed diagnostic launch, sample open and clean exit.
The package candidate still needs another exact-revision critical gate and
complete package smoke before publication. Current tooling tests: 20 passed,
one existing skip.

Alpha 195's critical-gate stop was traced to missing onboarding dismissal in
the structural Undo/Redo test mode: first-run Welcome consumed Ctrl+/ and kept
the PTY out of the expected workspace. Added that mode to the existing
onboarding setup; the exact production test now passes 1/1 (8.12 s). Alpha 195
remains immutable with its original failure log; this correction will be in a
later package after the next coherent implementation checkpoint.


## Current increment — collective Outline duplication (22 December 2026)

The Outline Duplicate and Ctrl+C/Ctrl+V paths now share `WriterApp::duplicate_outline_items`. It rejects stale/duplicate source identities and loads every Scene and structural prose file in all selected subtrees before mutation. If a later storage operation fails after a prior root was copied, it archives completed copies into recoverable Removed Documents; it reports that recovery disposition rather than claiming deletion or atomic rollback. A failed archive lists the affected copy identities.

Verification on the current worktree: `cargo test -p story-app outline_batch_duplication_archives_earlier_copies_if_a_later_copy_fails -- --nocapture` passed (1/1); `cargo test -p writers-ide-terminal --test pty_smoke outline_ctrl_c_ctrl_v_copies_a_structural_subtree_through_the_production_pty -- --exact --nocapture` passed (1/1, 8.93 s); the production Duplicate subtree PTY passed (1/1, 9.94 s); the full story-app T3 passes 100/100; strict Clippy for story-app and terminal, format and diff checks pass. The first full crate run exposed three outdated assertions (approved hidden Scene heading and verified schema-72 backup notice); corrected expectations now verify the retained backup directory and the exact approved rendering. The two production PTYs pass 1/1 each. This is targeted verification, not T4 or human acceptance.

Next: complete affected-crate checks, review batch rollback/recovery semantics and exercise mixed Scene/structural selections; then commit and push this increment. Alpha 196 remains the latest published package; its manifest is targeted evidence on `bc2195b`, not T4 on the later packaging-tool commit `2891c515`.


### Packaging-gate failure and harness correction (22 December 2026)

The Alpha 197 attempt at `331598493d7dfa4b0da54148125f2b648cfd8159` was correctly rejected because the serial critical gate stopped before the external-reference journey's first input; screen cells were blank. The exact journey reproduced the same condition standalone at 26.42 s. The harness had waited only 250 ms after spawning the app and then opened View. It now waits for the rendered Welcome or project footer, dismisses Welcome if present, and waits for the editor/workspace before issuing navigation. The corrected exact production journey passed 1/1 in 146.03 s. This was a harness readiness bug; no production code or acceptance assertion changed. The full critical gate still must be rerun on the corrected pushed revision before a new package can publish. The failed attempt published no candidate and performed no retention cleanup.


The next Alpha 197 gate attempt passed the corrected long external-reference journey (149.07 s) and subsequent Character/three-pane/copy workflows, then hit the same blank startup in the collective Scene-movement PTY's direct `open_outline_menu()` path. The readiness fix has now been centralized in both `open_outline_menu` and `open_global_menu_category`: wait for rendered Welcome/project status, dismiss Welcome, then issue navigation. The exact previously failing collective Scene movement PTY passes 1/1 (6.93 s). This remains a harness synchronization correction; the third complete gate attempt is required before UAT packaging.

### Fresh-project creation latency correction (22 December 2026)

The production PTY critical gate reproduced an author-visible delay after explicitly closing a project with a failed backup. The close path stayed responsive and accepted the explicit override, but creating the temporary start-screen project took about 13.5 seconds because fresh projects committed each of the 72 historical schema migrations separately. Fresh-project bootstrap now applies those same migrations and version records inside one SQLite transaction; upgrades of existing projects still use the protected versioned migration and backup path. The exact failed-close production PTY now passes standalone (1/1, 5.79 s total versus 23.68 s on the prior run), and the focused storage create/reopen/schema-migration tests pass (5/5). The complete critical gate and packaging have not yet passed on this change; no human UAT claim is made.

The first exact-revision Alpha 197 critical-gate retry reached only 2/33 workflows before stopping in `production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`: the PTY child was in Linux `D` state on `jbd2_log_wait_commit`, with a blank terminal screen at the 15 s startup readiness bound. `/proc/pressure/io` reported avg10 5.40, avg60 20.84, avg300 14.04 at inspection. The same workflow passed twice in the warm local build (5.79 s and 5.74 s). Classify the gate failure as storage-I/O/load-sensitive and unresolved for isolated package execution; do not treat the full gate as passed, do not increase its timeout without diagnosis, and preserve this failure if an exploratory package is produced. The packaging script correctly published no bundle and kept Alpha 196 current.

### Alpha 197 delivery (22 December 2026)

`test-builds/alpha-uat-197-5e7100b` is now the `current-test` target and was built from exact pushed revision `5e7100b28f776705dc59685d6f052be4dcdbed26`. The fresh-project schema transaction correction is included. The package is exploratory: its 33-workflow critical production gate stopped after workflow 1 passed and workflow 2 failed at project startup with a blank PTY screen while the child waited in `jbd2_log_wait_commit` (18.55 s; I/O pressure was elevated). That same exact workflow passed twice in the warm local build (5.79 s and 5.74 s). Do not report this critical gate as passed or infer the remaining 31 workflows ran. Package release build, synthetic sample DB integrity, diagnostic PTY, launch/sample-open/clean-exit smoke, prefix create/restore regressions, relocation checks and all SHA-256 checks passed. The full workspace + production PTY T4 was not run on this revision; human acceptance is pending. Alpha 197 contains the captured failure log and generated checklist. Alpha 194 was safely removed after package verification; the three retained managed packages are Alpha 195, 196 and 197.

## Close-backup critical-gate follow-up — 22 December 2026

The failing Alpha 199 packaged workflow passed four consecutive isolated
production PTY reruns (14.85s, 12.46s, 5.75s and 5.76s). The clean gate's
earlier failure remains unclassified: one run showed File → Close Project
dispatched but no expected backup-failure choices, and an earlier attempt was
blocked in `jbd2_log_wait_commit` (Linux D state). No application timeout or
assertion was weakened. The PTY diagnostic now records backup transition and
key traces. The P0 acceptance gate in #124 remains open pending a successful
packaged critical gate and human acceptance.

## Current pushed correction — Write or Die warning and Alpha 208 attribution

The author clarified that every finding in #126 was observed on Alpha 208,
after Alpha 202 was replaced for the UAT session. The prior Alpha 202
attribution is superseded. `cb65f88c` corrected the challenge's semantic
rendering, inline-style isolation, and formatted-word count/deletion. Follow-up
`c4bc55c6` corrected a second common UI defect: the live challenge status was
computed in a footer branch that the Editor never displays. The Editor now
shows the challenge countdown, remaining grace count, next pause/deletion
timer and a five-step progress bar. The focused challenge draft and status
change from dark red to bright red as inactivity progresses. The production
test removes Cargo's `NO_COLOR` environment so its ANSI assertions reflect a
colour-capable terminal.

Verification on `c4bc55c6`: `cargo test --offline -p writers-ide-terminal
challenge -- --nocapture` passed 11 unit tests and 2 adjacent challenge PTYs;
`write_or_die_kamikaze_applies_repeated_real_inactivity_penalties_in_the_production_pty`
passed 1/1 (65.62 s), verifying warning color, visible countdown after grace
consumption, repeated deletions, resumed writing/re-arming, successive
sessions, rendered formatting and untouched source prose. `cargo fmt --all
-- --check`, strict terminal all-target Clippy, PTY Python syntax and scoped
`git diff --check` passed. No full T4 or human acceptance is claimed.

Next P0/P1 work must return to the remaining Alpha 208 findings and the
retained Beta 1 register. In particular, the production spell-check source
follow/cleanup workflow still needs author retest; the historical Alpha 208
full critical regression failure remains unresolved. Existing user-owned
character-generator plugin worktree changes and generated PTY bytecode were
left unstaged and untouched.

## Critical regression gate follow-up — 26 December 2026

The 35-workflow critical production PTY gate initially passed workflows 1–12
and stopped at the 25-Chapter × 3-Scene bulk Outline journey. That journey
passed alone. The failure was in PTY input sequencing: the test submitted all
Tab, field-edit and Enter bytes in one write and then waited for completion
without verifying the values rendered by the active production dialogue.
The test now waits for the visible quantity and nested Scene count before
submitting the operation. This retains the actual menu/dialogue path, batch
operation, Undo/Redo and persisted hierarchy assertions; no product assertion
was removed or relaxed.

On the current development tree based on `c5eb8320` plus this PTY harness
correction, `./tools/test_critical_regressions.sh` completed all 35 exact
production workflows: 35 passed, zero failed, zero ignored; each invocation
reported the other 265 tests filtered out. This is the critical production
gate, not full workspace/PTY T4. It supersedes the historical current-source
gate failure classification from Alpha 208, but does not change Alpha 208's
immutable failed package evidence. It also does not establish human
acceptance. The run included the failed-backup exit and external-conflict
Save All journeys, multi-pane editing, bulk generation, structural movement,
conversion, spelling, Write or Die, import, publication and chronology.

At this historical checkpoint, the work was limited to
`apps/terminal/tests/pty_smoke.py`; the author's separate, uncommitted
`plugins/character-generator/` work was not touched. Full T4 and the remaining
Alpha 208 UAT findings are still outstanding.

## Character Gender correction — Alpha 208 finding 132-005 — 26 December 2026

The optional first-class Character Gender field now offers exactly Male,
Female, Other, and Clear value. A new field has no default, so blank remains a
real optional state. Existing projects retain legacy enum choices and stored
values; the Character inspector maps legacy Man/Woman values to Male/Female
and displays former `Unspecified` values as blank without silently rewriting
them. The one-time field check removes the obsolete `Unspecified` default and
required flag, so new characters in upgraded projects also start blank.
Selection, assignment, clear, profile display, category grouping and
save/reopen use the existing shared typed metadata service. The field-added
status text now describes the four actual choices instead of directing authors
to customise the standard field.

Verification: both focused `story-app` tests passed (standard choices/optional
blank and legacy schema/value preservation, including new legacy-project
characters starting blank); the Character profile unit passed
with keyboard assign-to-Female and Clear; the production empty-cast Character
authoring journey passed 1/1 (46.49 s), including grouping and persistence; the
three-pane Character/Scene Metadata journey passed 1/1 (59.55 s) after one
prior intermittent blank-screen failure while moving the menu from Edit to
View. That unrelated menu/PTY failure remains unclassified. Formatting,
strict Clippy for `story-app` and terminal all targets, Python syntax and
scoped diff checks passed. This is automated evidence only: #126 Gender human
acceptance remains open. No full T4 was run after this increment; the previous
exact-source 35/35 critical gate remains evidence for its tested revision,
not this change.

## Critical-gate cross-parent exit synchronization — 26 December 2026

The next 35-case critical-gate run passed its first 20 workflows, then the
cross-parent Outline move workflow reported that the terminal had not exited
within its 5-second post-save bound. The workflow had already verified the
visible cross-parent moves and persisted hierarchy. Its shared quit helper
returns immediately after confirming the Save choice; the case then imposed a
separate 5-second process-exit limit even though save may start the required
asynchronous project backup. This is a test-timing defect candidate, not a
confirmed application defect. The case now waits up to 45 seconds for the
real process to exit and prints the terminal screen and output tail on
failure; no author assertions were removed or relaxed.

The exact production PTY passed on the corrected harness (1/1, 8.51 s),
including post-exit reopening and hierarchy checks. The gate attempt before
this correction did not complete all 35 cases; rerun the complete critical
gate on the exact committed harness revision. The prior 35/35 result on
`9e7c88c6` is not evidence for the subsequent Gender changes or this test
revision. Full T4 and human acceptance remain open.

**Complete critical-gate rerun on `bb673b09`:**
`./tools/test_critical_regressions.sh` completed all 35 production PTY
workflows, 35 passed, zero failed, zero ignored. This includes all three
backup/exit choice workflows, external-conflict Save All, independent and
three-pane workspaces, character editing, the corrected cross-parent movement
exit, Outline operations and B33 conversion, formatting, Spell Check source
follow/Escape, Write or Die, search, sustained typing/autosave, Scrivener
import, publication headings and chronology. The corrected cross-parent
journey exited in 8.53 seconds. This is the critical release workflow gate,
not full workspace/PTY T4, and does not close human acceptance. The full T4
suite remains required for Beta 1 release qualification.

## Recent-project discard/resume regression protection — 26 December 2026

The Alpha 208 report says Resume Last Project sometimes opened a different
project after discarding edits. The current production test
`production_pty_discard_restores_saved_baseline_after_autosave_without_backup_trap`
starts with two recent projects, edits and discards the active project's
autosaved text, restarts, uses Resume Last Project, and verifies the exact
project identity and saved manuscript bytes. It passes 1/1 (6.85 s) on the
current pushed source. This does not reproduce the author's real-use
recurrence, so human acceptance remains open.

The test is now added to `tools/test_critical_regressions.sh` as a P0 data-
integrity workflow. The complete 35-case gate result above predates this one
additional case; the expanded 36-case list has targeted evidence for the new
case but has not yet been run as a complete gate. Preserve that distinction.

## Alpha 208 attribution and current regression qualification — 27 December 2026

The author's clarification is controlling: all findings recorded in #126
were observed on Alpha 208, after Alpha 202 was tried first. They are not
Alpha 202-only findings. Implementations and automated results after that
package remain distinct from human acceptance.

At exact pushed source `875feef0f31ebd762db7d0ce3206d2c873790a94`, a full T4
run completed every phase. The workspace passed 1,420 tests (4 ignored).
Production PTY finished 266 tests with 252 passed, 13 failed and 1 ignored;
therefore T4 failed. Full output: `/tmp/wide-t4-875feef0-loopback.log`.
Three failures are the explicitly deferred B34 recursive-Scene expectations.
The other ten failed PTYs each passed a serial individual rerun on the same
source. The rerun log is `/tmp/wide-t4-targeted-reruns.log`. This indicates
suite-context sensitivity but does not identify whether shared state, system
load or terminal synchronization is responsible, so those ten cases remain
unclassified as application versus harness/resource failures. No test or
assertion was weakened.

The exact source then passed the 36-case critical production gate twice as a
complete sequence (`/tmp/wide-critical-875feef0-rerun.log` is the successful
run). The first attempt stopped at the scene-linked Character Reference
workflow, which subsequently passed alone and in the complete successful
rerun. The 36/36 result protects critical retained workflows, including P0
backup/discard/resume, panes, structural operations, spelling, Write or Die,
search, import, publication and chronology. It does not erase the failed T4
result, the three deferred failures, or pending human acceptance.

The preceding exact-revision test-only change is pushed as `875feef0` and
expanded timeout diagnostics for slow manuscript status and compile PTY
journeys. Alpha 208 remains the latest human UAT baseline; no new UAT package
was built by this qualification run. Preserve the author's uncommitted
`plugins/character-generator/` work and all existing UAT data. Do not stage
the plugin workspace. The next product correction must be chosen from a
retained Beta 1 requirement or an unresolved Alpha 208 author-visible defect;
the recursive-Scene cases remain deferred under #120.

## Alpha 208 character dossier presentation correction — 27 December 2026

The #126 character UAT report listed basic information missing from the
profile. Inspection showed that most corresponding values already existed in
the shared `Character` model but were not available from the author-facing
Characters inspector. The inspector now presents and edits canonical Full
name separately from Preferred name, aliases/nicknames, existing physical
description and background, plus existing secrets and internal/external
conflict fields. It retains Goals, Motivations, Public mask, Role, Gender,
Primary plotline, Vulnerability/leverage, Moral boundary and Notes. The alias
editor is one alias per line, uses the existing alias vector and rejects
case-insensitive duplicates before updating.

Pronunciation, initials, age, pronouns, occupation/function and personality
remain optional author-defined Character custom metadata; the profile's
existing custom-field row now explicitly directs authors there. No new
character storage model or required schema was introduced.

Verification: `story-app` character-profile/alias use-case test 1/1;
terminal Character profile/custom-metadata unit test 1/1; production empty-cast
Character authoring PTY 1/1, which exercises create, field navigation, editing
and persistence of full name, preferred name, alias, physical description
and background through Save/Quit/reopen. `cargo fmt --all -- --check`,
`python3 -m py_compile apps/terminal/tests/character_workspace_pty.py`, and
strict Clippy for `story-app` and terminal all targets passed. Human
acceptance remains pending. Existing #121 profile, association, role, Gender,
custom category, relationships, search and three-pane flows are retained.

## Current continuation — external text workflow and SSH/tmux clipboard — 27 December 2026

Pushed application milestone `a01d6046` adds File → New External Text File
and File → Export Current Scene. The first reuses the existing safe Save
Buffer As flow. The second writes only to a new Markdown destination outside
the project, using a synced temporary file and no-clobber publication. Focused
production PTYs verify file content, Ctrl+S, refusal to overwrite, and that
exporting leaves the open project Scene unchanged. Menu/registry unit tests,
formatting, strict terminal Clippy, Python syntax and scoped diff checks pass.
The exact two new PTYs pass individually. Human acceptance remains open.

Follow-up for #126: WIDE's internal Ctrl+C/Ctrl+V is the cross-pane path;
copying a selection also sends OSC 52 for the terminal host clipboard. When
running under tmux, that request now uses tmux's DCS passthrough encoding.
Focused production PTY checks the exact wrapped sequence while still running
the real author copy flow. Tmux must have passthrough enabled, and Windows
Terminal/SSH must allow OSC 52. Host clipboard paste arrives separately as a
terminal paste event (often Shift+Insert). This environment cannot prove the
author's Windows Terminal SSH configuration, so #126 remains open for human
retest. `docs/AUTHOR_GUIDE.md` now distinguishes those routes and prerequisites.

The current-source production Spell Check PTY was also rerun: it follows two
different findings with yellow source highlights, retains review focus, and
clears the transient source highlight on Escape (1/1, 9.10 s). This is
automated evidence only, not closure of the author's Alpha 208 acceptance gate.

Next: run the deterministic OSC 52 unit and tmux-wrapped clipboard PTY, then
the plain OSC 52 clipboard PTY and core terminal lint/format checks. Commit and
push the coherent clipboard change, update #126, then continue the backlog:
verify the exact human-reported project-resume case, inspect outstanding
retained character/profile requirements and the remaining Beta 1 register,
then produce a coherent UAT package at a pushed checkpoint. Do not run T4
until known targeted issues are resolved and retained functionality is
substantially complete. Preserve all author-owned plugin and UAT data.

## Alpha 209 packaging gate stopped safely — 27 December 2026

The safe packager fetched and built exact `d3a6eaa122154e239a259fd88c413006253bf2b9`
in an isolated worktree, then stopped at case 3 of its 36-workflow critical
gate. The first two backup-exit PTYs passed. The close-backup Cancel/retry PTY
timed out with the File menu visible; trace recorded only the first menu
dispatch. Packaging correctly refused publication and retention did not
advance. The temporary staging directory was removed by the packager; captured
failure evidence is `/tmp/wide-alpha209-close-backup-rerun1.log` plus the
failure details from the build session.

The exact workflow then passed alone on current source after the PTY added
render synchronization after Cancel Close and before retry Enter
(`production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`,
1/1, 6.65 s; `/tmp/wide-alpha209-close-backup-rerun2.log`). The classification
is an intermittent test input/render synchronization issue candidate, not a
confirmed application correction. The package gate has not yet passed as a
complete 36-workflow sequence on this fix. Next: format/syntax/diff checks,
commit and push this harness-only correction, then retry the safe package
build, which will rerun the full critical gate before publication. No Alpha
209 bundle was published; Alpha 208 remains the last available fallback.
# Current checkpoint — direct manuscript export

`File → Export Manuscript as Markdown…` is now an author-facing shortcut to
the established Markdown compile and safe destination flow. It exports all
included manuscript content through the publication service; it does not
replace the open workspace. Production PTYs pass for whole-Book export (both
of two Scene passages verified in output and source after reopen) and current
Scene export (safe no-overwrite behavior). The exact change is in the active
working tree and is not yet committed or packaged. Format check remains
required. Human acceptance is pending. Alpha 210 remains the latest immutable
package from `b13229c11d7907896f08d08328cd0235bee9aee8`.

## B67 Plugins menu checkpoint — 28 December 2026

The B67 Plugins category now presents each enabled, context-compatible plugin
command as an individual flat menu row. Rows show the plugin/command manifest
label and the effective configured or manifest-default shortcut. Activating a
row routes through the same permission review, typed parameter dialog, IPC,
proposal validation and terminal restoration path used by Search All Commands.
Dynamic rows carry their resolved command index and safely re-resolve context
at activation.

Verification on this working source:

- `cargo fmt --all` completed; final `cargo fmt --all -- --check` remains due.
- `cargo test --locked -p writers-ide-terminal
  plugin_manager_is_discoverable_from_tools_and_opens_without_running_plugins
  -- --nocapture`: 1 passed, 854 filtered.
- `cargo test --locked -p writers-ide-terminal --test pty_smoke
  production_pty_runs_external_plugin_and_restores_authoring_terminal
  -- --nocapture`: 1 passed (6.12 s). It launches an individual command from
  Plugins directly, then verifies configured Alt+G and palette routes.
- The first unit run found a test-state issue after direct menu dispatch; the
  test now reopens Plugin Manager before subsequent configuration steps and
  passes. An earlier `--exact` invocation matched zero tests and is not counted.

No full T4 was run. Human acceptance is pending. B67 remains partial: broader
scoped reads, entity/outline mutations through application services, full
transactional proposal/Undo support, B60 provider/credential brokering, and
sandbox end-to-end verification remain open. Linux `bwrap` networking is
restricted in the current environment. No files under the author-owned
`plugins/character-generator/` or `ranperen/` trees are part of this change.

The Plugins-menu increment is committed and pushed as `83b49f9201fa1cefd990d5fcc87ffb145c5de6eb`. The scoped Character-read increment is committed and pushed as `cb36bfcc` (full revision recorded by Git). Commit `6f3e444c` clarifies the missing-permission message so non-buffer capabilities are not mislabeled as active-buffer access; its focused unit test passes.

## B67 scoped Character read checkpoint — 28 December 2026

Added the first non-manuscript project capability: `character.read` with the
`current_project` scope. The host sends serialized core Character records only
when that exact capability is requested and explicitly granted. Cast payloads
above 192 KiB are refused. No manuscript buffer is captured for a
character-only command. This is read-only; create/update/association proposals
remain unsupported and no SQLite path or handle is exposed.

The production plugin PTY invokes a synthetic plugin with a single Mara
Venn character, verifies the returned name, and verifies the character-only
context has no buffer ID value. The same journey retains direct menu
execution, selection-only read, validated undoable manuscript insertion,
normal save and quit. Final focused PTY passed 1/1 in 19.42 s; the Plugin Manager/menu unit passed 1/1. One trial with a raw Ctrl+Q did not complete the quit prompt; the PTY now uses the existing explicit save/quit workflow helper, and passes. This is a test workflow correction, not a product defect classification. Formatting check and strict Clippy pass after the permission-prompt change; the focused unit test passes 1/1. This capability has not received human acceptance.

## B67 Python SDK conformance checkpoint — 28 December 2026

Added a first-party, standard-library Python protocol helper at
`plugins/sdk/python/wide_plugin_api.py`. It validates the v1 request envelope,
builds valid response envelopes, keeps diagnostics off protocol stdout and
converts handler/serialization failures into an error response. Six Python
contract tests pass. The synthetic production PTY plugin now vendors the same
SDK helper and uses it for selected-text read, scoped Character read and a
previewed undoable manuscript insertion, followed by Save/Quit. Focused PTY
passed 1/1 (12.38 s), terminal strict Clippy passed, and diff checks passed.

This is a WIDE-owned SDK contribution; no files in the author-owned
`plugins/character-generator/` or `ranperen/` trees were staged. No full T4 was
run and B67 remains partial and awaiting human acceptance. Remaining work
includes service-backed entity/outline transactions with Undo/Redo, broader
scoped reads, installation/removal and failure/revocation coverage, OS sandbox
verification, representative sample plugins, and B60 provider/credential
brokering over the same host. Linux namespace creation remains restricted in
this execution environment; required sandbox grants fail closed. This
checkpoint's SDK files and PTY integration are being committed independently.

## B67 exact-selection replacement checkpoint — 28 December 2026

Extended the existing proposal contract with `manuscript.replace` scoped to
`active_selection`. It requires an independent `selection.read` grant and
captures the stable project/buffer identity, revisions and exact selected byte
range. Host validation rejects proposals that alter the captured range. WIDE
previews the replacement and rechecks document identity, revision, source,
cursor and selection before routing it through the normal undoable editor
replacement path. Cross-buffer continuous selections remain unsupported.

The synthetic plugin and production PTY now exercise both insertion and exact
selection replacement through the flat Plugins menu and Python SDK. The
workflow checks scoped Character and selected-text reads, preview, author
approval, persisted replacement, Save and reopen. Host tests pass 17/17;
Python SDK tests 6/6; focused terminal tests pass for range capture, apply plus
Undo, and rejecting a selection changed while the proposal was pending. The
production PTY passes 1/1 (15.87 s). Strict Clippy for `story-plugin-host` and
`writers-ide-terminal`, formatting and diff checks pass. No full T4 ran.

B67 is still partial and human acceptance is open. Other entity/outline
proposals, broader reads, installation/removal, complete failure/revocation
coverage, sandbox end-to-end, B60 credential/provider brokering and sample
plugins remain in the B67 backlog. Author-owned plugin/workbook files remain
unstaged.

## B67 sparse relationship-read checkpoint — 28 December 2026

Added `character.relationship.read/current_project` as a separate opt-in
capability from dossier access. The terminal serializes only the persisted
sparse directional relationship records and rejects a payload above 192 KiB;
it does not provide manuscript prose or a buffer ID. The production PTY uses a
synthetic asymmetric relationship and reads it through a direct Plugins menu
command after the Python SDK insertion/replacement workflows. The PTY passes
1/1 (19.54 s), `story-plugin-host` passes 17/17, strict Clippy passes for host
and terminal, and formatting/diff checks pass. Human acceptance remains open.

## B67 active-Scene read checkpoint — 28 December 2026

Added `scene.read/active_scene`, a separate explicit grant that serializes the
currently focused Scene's core planning record, placement, actual word count,
and persisted character/plotline/event associations. It excludes prose,
custom metadata and buffer ID, refuses execution without a focused Scene, and
caps output at 192 KiB. The production PTY verifies this after plugin
insertion, exact-selection replacement, Character and sparse relationship
reads. PTY passes 1/1 (23.90 s). Human acceptance remains open; strict Clippy
and final diff checks are still to run for this increment.

## B67 external-process failure isolation checkpoint — 28 December 2026

Added a production PTY journey that launches a synthetic external command
which exits with status 23. WIDE reports the failure, returns keyboard input
to the original manuscript editor, accepts a new character, saves and exits;
the reopened scene text is checked exactly. The focused PTY passed 1/1
(7.28 s). This demonstrates one process-failure path only; malformed output,
terminal-mode restoration for an interactive crash, timeout/cancellation from
the production UI and runtime-unavailable paths remain unverified. Strict
Clippy and final diff checks are still due for this increment.

## B67 malformed-protocol failure checkpoint — 28 December 2026

Extended that same synthetic production PTY journey to exercise a plugin that
prints an invalid JSON response after receiving the versioned request. After
both the exit-23 process and malformed-output command, the author can resume
editing, save, quit normally, and reopen the project with the exact expected
scene text (`XYThe gate was open.`). Targeted command:

```sh
cargo test --locked -p writers-ide-terminal --test pty_smoke production_pty_restores_editing_after_external_plugin_failures -- --exact --nocapture
```

The follow-on run also adds a third command which sleeps for 30 seconds. WIDE's
default 10-second execution bound ends it, reports the timeout, then accepts
another manuscript edit. Result: 1 passed, 0 failed, 273 filtered, 22.75 s;
the reopened scene contains the exact expected `XYZThe gate was open.` text.
Two initial test iterations exposed a stale-output assertion which matched the
previous error and a too-short expected diagnostic substring (`exit status: 23`
is the actual text); the assertion now captures output after each command is
selected and matches each distinct host diagnostic. These were harness
assertion defects, not reproduced product failures. This does not establish UI
cancellation, permission revocation, missing runtime, interactive-terminal
process failure, or OS sandbox enforcement. Human acceptance is pending; no T4
was run. Focused formatting and strict Clippy checks pass.

## B67 current-project outline read checkpoint — 28 December 2026

Added the separately granted `outline.read/current_project` scope. It exposes
active structural records and Scenes as a flat schema-versioned set of stable
IDs, parent identities, sibling positions and planning fields through
`WriterApp` services. It does not serialize manuscript prose, editor buffer
identity, custom metadata or archived entries; oversized payloads fail before
plugin execution. A production PTY uses the SDK-backed synthetic plugin to
read the Chapter and Scene from the Plugins menu and confirms that this
project-only read has no buffer identity. Focused terminal PTY passed 1/1
(29.09 s), including existing insertion/replacement and other scoped reads.
The plugin permission-description unit test also passed 1/1 (the first command
used `--exact` without the module prefix and matched zero tests; that run is
not counted). `cargo fmt --all`, strict Clippy for terminal/plugin host, and
scoped diff checks pass. B67 is still partial and human acceptance remains
open.

## B67 active-Scene custom-metadata checkpoint — 28 December 2026

Extended the separately granted `scene.read/active_scene` context with the
focused Scene's existing custom-field definitions and values from
`WriterApp::scene_custom_field_values`. This remains limited to that Scene;
it does not expose prose, buffer identity, or other project owners. The
synthetic production PTY creates a typed Scene field (`Scene plan note`),
checks its exact value in the Python plugin response, and verifies the read
has no buffer identity. The earlier assertion was too long for the rendered
status line; shortening the synthetic response preserved the actual value
assertion and the PTY then passed 1/1 (28.96 s). Formatting and strict Clippy
still need to run for this increment. Human acceptance is pending.

## B67 Character custom-metadata checkpoint — 28 December 2026

Extended the existing `character.read/current_project` payload with each
Character's applicable custom field definitions and values while preserving
the existing top-level dossier fields used by API v1 clients. The synthetic
fixture assigns `Faction = Harbour Office` to Mara and the Python SDK plugin
reads that exact value through the direct Plugins menu. The combined
production PTY passed 1/1 (35.45 s), including all previously covered scoped
reads and text proposal/save workflows. Formatting and strict Clippy remain
due; human acceptance remains open. The 192 KiB cast cap still fails closed.

# B67 API v1 compatibility contract — 29 December 2026

Documented explicit API v1 compatibility guarantees in
`docs/plugin-api-v1.md`: optional additive request/context fields are
forward-compatible; established required fields, grant scopes and proposal
semantics remain stable; incompatible semantic changes require a new API
version; manifest compatibility declarations are explicit claims, not host
guessing; and failures must leave project state unchanged and restore the
authoring terminal/workspace. Added a Python SDK test that passes additive
unknown envelope/context fields through v1 parsing while continuing to check
required fields and API version.

Verification: `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s
plugins/sdk/python/tests -v` passed 8/8; `cargo test --locked -p
story-plugin-host` passed 28/28, including the Rust request/response serde
compatibility case. `cargo fmt --all -- --check` and scoped diff checks pass.
Follow-up `d7ca15a8` clarifies that the Python SDK preserves, rather than
strips, unknown additive fields. This is a protocol-contract increment, not
human acceptance, full T4 qualification or completion of B67. Remaining B67
work and existing standalone plugin trees remain as recorded in the
completion register.

## B67 interactive terminal crash regression — 29 December 2026

Extended `production_pty_restores_editing_after_external_plugin_failures` with
a trusted Python plugin command that writes a marker to `/dev/tty` and exits
with status 29. The production PTY confirms the host reports the abnormal
exit, WIDE returns input to the originating manuscript editor, the author can
save and quit, and reopening yields exact text `XYZWThe gate was open.`.
Verification: `cargo test --locked -p writers-ide-terminal --test pty_smoke
production_pty_restores_editing_after_external_plugin_failures -- --exact
--nocapture` passed 1/1 in 25.91 s; `cargo fmt --all -- --check` passed.

Two initial runs exposed test assertion issues only: the expected insertion
position ignored the editor cursor, and the PTY delta check expected the full
rendered line although the terminal emitted only the changed character. The
persisted exact-text assertion remains the content check. This does not verify
unavailable-runtime or UI cancellation paths, OS sandbox enforcement, human
acceptance, or full T4. The B67 failure-isolation row in the completion
register now records the additional path.

## B67 asynchronous protocol execution and cancellation — 29 December 2026

Protocol-only external plugin commands now execute on a worker thread, leaving
the production editor event loop responsive. The UI displays a running status,
accepts manuscript input during a plugin timeout, and Escape cancels the
invocation. Before a completed plugin response is previewed or applied, WIDE
revalidates the command and current grants against the host's latest persisted
state, so revocation during execution rejects the proposal. Explicit
`terminal_access=true` commands retain the trusted foreground-terminal path.

Verification on the current working tree: the focused host test
`completed_async_response_is_rejected_after_plugin_permissions_are_revoked`
passed 1/1, and the complete `story-plugin-host` crate suite passed 30/30;
production PTYs
`production_pty_previews_and_applies_undoable_plugin_buffer_insertion` passed
1/1 (107.96 s),
`production_pty_runs_external_plugin_and_restores_authoring_terminal` passed
1/1 (12.72 s), and
`production_pty_restores_editing_after_external_plugin_failures` passed 1/1
(40.37 s), covering timeout with concurrent editing, Escape cancellation,
malformed output, process failure, stale-proposal rejection after manuscript
editing, interactive-terminal crash and a successful non-Python executable
invoked from the Plugins menu, followed by
editing/save/reopen. A further production Linux PTY,
`production_pty_missing_plugin_runtime_returns_to_editor`, passed 1/1
(7.45 s), reporting an absent executable interpreter, accepting an edit, and
saving/reopening exact text. One initial run of the expanded stale-proposal
journey failed only because the test expected a full diagnostic wider than
the visible status line; the rendered screen showed WIDE's rejection and the
author's `IThe gate was open.` edit. The assertion now matches the visible
diagnostic prefix, and the rerun passed with the exact persisted-content
check. `cargo fmt --all -- --check`, `cargo check --locked -p
writers-ide-terminal`, and strict Clippy for `story-plugin-host` and
`writers-ide-terminal` passed. This is focused evidence only, not T4 or human
acceptance. Windows/macOS behavior and enforced OS sandbox isolation remain
unverified.

## B67 language-neutral executable contract — 29 December 2026

Added a host regression proving a trusted non-Python executable plugin uses
the same manifest, versioned JSON request/response validation and bounded host
execution path as Python plugins. The synthetic POSIX executable reads the
request line and returns a v1 response; no database or project file access is
given to the process by this contract test. The targeted test
`external_executable_plugin_uses_the_same_versioned_protocol` passes 1/1.
The initial `--exact` invocation matched zero tests because it omitted Rust's
`tests::` qualification; the subsequent filtered invocation ran and passed the
test. The refreshed full `story-plugin-host` suite passes 30/30, and strict
Clippy, formatting and scoped diff checks pass. This does not establish
Windows executable behavior, OS sandbox isolation, import plugin workflow, or
human acceptance.

## B67 Python proposal SDK constructors — 29 December 2026

The zero-dependency SDK now provides basic-shape-checked constructors for
revision-bound insert/replace proposals, Character creation, and selected-
parent Section/Chapter creation. WIDE remains authoritative for grants,
identity/revision checks, hierarchy, transactions and Undo/Redo. Updated the
SDK README and protocol guide with this boundary. `PYTHONDONTWRITEBYTECODE=1
python3 -m unittest discover -s plugins/sdk/python/tests -v` passes 10/10.
The host suite remains at 30/30 from the preceding checkpoint. The SDK
constructors do not add wire behavior or broaden permissions; no UAT or human
acceptance is claimed.

The API guide now identifies the per-user and per-project discovery roots,
plugin state/data locations, and safe manual install/removal sequence: copy,
rescan, review grants, explicitly enable; disable before moving a directory
outside the roots. WIDE does not delete plugin code or plugin-owned data. This
uses the current B67 discovery/manager behavior and does not implement the
separate V2.0 Add/Remove management dialogue described in #123.

## B67 scoped plotline read and Character example — 29 December 2026

Exact tested source: `448dfb19c376771662c8dc371a6e178716d7d9f8`.

Added the separately permission-reviewed `plotline.read/current_project`
capability. It supplies external Character and narrative tools a schema-v1
catalogue of stable plotline IDs, names and associated Scene counts through
the existing `WriterApp::list_plotlines` service. It is bounded to 192 KiB and
does not include prose, dossier content, editor/buffer identity or write
authority. The Python SDK's `project_plotlines(request)` validates the
versioned context before returning rows. The repository's Character dossier
example uses the read to map an optional plotline name to WIDE's stable ID,
then returns the already-supported revision-bound Character proposal. Its
Plugin Host contract test exercises this read-plus-mutation use case. The
author-owned Character Generator tree was not edited or staged.

Verification: Plugin Host example contract
`documented_character_dossier_example_runs_through_host` passed 1/1; terminal unit
`plugin_plotline_read_is_grant_scoped_and_contains_no_manuscript_buffer`
passed 1/1; SDK tests passed 14/14; production PTY
`production_pty_runs_external_plugin_and_restores_authoring_terminal` passed
1/1 (12.97 s), verifying the external Python process received the granted
synthetic plotline record, then WIDE restored its terminal and the plugin was
removed without deleting its files/data. `cargo check --locked -p
writers-ide-terminal`, `cargo fmt --all -- --check`, and scoped diff checks
passed. This read extension does not close B67; no T4 or human acceptance is
claimed. Remaining import proposal breadth, other justified data scopes,
platform/sandbox qualification and B60 review/provider paths remain open.

## B67 selected Outline movement proposals — 29 December 2026

The versioned external-plugin proposal contract now supports a separately
reviewed `outline.move/selected_outline_item` capability. A command can propose
moving only the exact selected Section, Chapter or Scene one position earlier
or later. WIDE captures stable item identity and project revision, previews the
proposal, rechecks identity/revision, calls the existing cross-parent movement
service, reveals the destination and retains the existing guarded structural
Undo/Redo history. The Python SDK exposes `move_outline_item(...)`; neither the
plugin nor SDK has a database path or direct storage access. This is a bounded
API extension, not a general arbitrary-target or bulk hierarchy transaction.

Verified and pushed revision: `079f1785` (`Add selected outline movement to
plugin API`). Verification on that revision: `cargo test --locked -p
story-plugin-host -- --test-threads=1` passed 35/35; the Python SDK suite passed
17/17; the focused production PTY `production_pty_previews_and_applies_selected_plugin_outline_movement`
passed 1/1 (8.59 s), including rendered reorder, Undo/Redo, save and normal
exit; the expanded existing plugin author journey
`production_pty_previews_and_applies_undoable_plugin_buffer_insertion` passed
1/1 (257.27 s), including movement and persisted position checks. `cargo fmt
--all -- --check` and `cargo clippy --locked -p story-plugin-host -p
writers-ide-terminal --all-targets -- -D warnings` passed. A brittle PTY check
that assumed UUID-dependent ordering of the flat outline-read records was
corrected to check identity membership and absence of buffer identity; no
production ordering behavior changed.

B67 remains partial and has no human acceptance. Remaining work includes other
justified outline mutation/import proposal types, heterogeneous cross-service
transactions where requirements warrant them, additional demonstrated scoped
reads, cross-platform and OS-isolation qualification, lifecycle acceptance,
and the B60 provider provisional-claim and success/failure terminal journeys.
The author-owned `plugins/character-generator/` and `ranperen/` trees remain
outside this change and must not be staged.

## P0 stalled-backup exit retest — 29 December 2026

Against current source `6b912a4a`, the isolated production journey
`production_pty_can_explicitly_exit_while_backup_worker_is_stalled` passed
1/1 in 2.57 seconds. The exact command is recorded in
`docs/BETA1_COMPLETION_REGISTER.md`. This does not qualify the full critical
gate: Alpha 216's integrated gate remains failed and incomplete, no full T4
was run, and human acceptance remains open.

## Current B67 increment: selected Outline subtree conversion — 29 December 2026

Latest pushed revision: `4c39fee0` (standalone B67 conversion example);
production implementation: `d0c615fa` (`Expose subtree conversion through plugin API`).
This increment extends the versioned external plugin host with a
separate `outline.convert/selected_outline_item` capability. It accepts only
the exact captured Section/Chapter selection and a different Section/Chapter
target at the captured project revision. The Python SDK helper is
`convert_outline_subtree(...)`. WIDE previews the conversion, then delegates
to the existing application conversion service; no plugin database or direct
file access was introduced. Dirty managed buffers are saved before capturing
the revision. The service provides structural validation and guarded
Undo/Redo.

Verification: Plugin Host 37/37; Python SDK 20/20; focused production
PTY `production_pty_previews_and_applies_selected_plugin_outline_movement`
1/1 (20.82 s), covering external Python invocation, selection-bound preview,
rendered conversion, Undo/Redo, save, exit and persisted converted kind and
identity. A pre-existing stale-revision assertion in the Outline movement host
test was found to mutate the duplication variant instead of the movement
proposal; the assertion remains and now targets the actual proposal. Terminal
permission-summary regression also passes 1/1. Terminal test compilation passed
as part of the PTY run. Full T4,
human acceptance and cross-platform sandbox qualification remain outstanding.
The worktree contains unrelated author-owned changes under
`plugins/character-generator/`, `ranperen/`, and Python bytecode paths; do not
stage or discard them. Only the scoped host, terminal, SDK and WIDE docs are
part of this B67 increment.

The new tracked example is `plugins/examples/outline-subtree-conversion/`.
Its manifest declares one `outline.convert/selected_outline_item` grant and
both Section/Chapter directions. A synthetic subprocess check parsed the
manifest, launched the Python command with API v1 context and validated the
revision-bound proposal. The example contains no manuscript data and does not
modify the author-owned Character Generator or `ranperen/` tree.

## B67 selected structural subtree duplication — 29 December 2026

Verified source commit: `0ff08869` (pushed to `origin/master`).

The working B67 increment adds the separately granted
`outline.duplicate/selected_outline_item` API v1 capability. It is bound to
the exact captured Section/Chapter identity and project revision; WIDE
previews, revalidates and applies it through the existing recursive
`WriterApp::duplicate_outline_items` service. Scene targets are rejected.
Dirty managed buffers are saved before the revision is captured, and existing
grouped structural creation history supplies guarded Undo/Redo. Plugins still
receive no SQLite access. The Python SDK helper is
`duplicate_outline_subtree(...)`.

The production PTY found that the new preview title was not dispatched to the
existing acceptance-key handler. The handler now routes both Outline movement
and duplication previews. The corrected production PTY passes 1/1 (13.83 s),
covering actual external Python invocation, movement and duplicate preview,
visible copy, Undo/Redo, save, clean exit and reopened structural identity.
Plugin Host passed 36/36, Python SDK 19/19, terminal compilation passed, and
format/syntax/scoped-diff checks passed. The app-level duplicate rollback and
storage grouped structural Undo/Redo tests each pass 1/1. Full T4 and human
acceptance remain unperformed; B67 remains partial. The early targeted PTY failures were fixed
before the passing run: the test fixture initially selected against an
expanded descendant row, the example menu label was truncated, and the preview
dispatch title omitted the new duplication panel.

Next B67 work remains external import proposal support and other justified
mutations through application services, cross-platform/sandbox qualification,
and human lifecycle acceptance. Do not touch the author-owned
`plugins/character-generator/` or `ranperen/` trees. No UAT package was built
for this small increment; Alpha 216 remains the latest package and its
critical-gate status is recorded above.

## B60/B67 broker example increment — 29 December 2026

Latest pushed implementation and verification revision: `6f369326`.

Added the runnable synthetic example `plugins/examples/local-ai-selection-summary/`.
It requests selected text only under `selection.read`, then returns one API v1
`ai_generate` proposal under a separately granted `ai.generate` permission.
It has no provider endpoint, credentials, direct network client, or project
mutation path. The example relies on WIDE to preview the source, ask for
confirmation, and call the existing local-provider broker. This makes the B60
shared-host boundary concrete without implementing the advanced #127 assistant.

Verification: `cargo test --locked -p story-plugin-host
documented_local_ai_selection_example_uses_only_the_shared_broker` passed 1/1;
the complete serial `story-plugin-host` suite passed 38/38; `cargo fmt --all --
--check`, scoped `git diff --check`, and Python AST parsing passed. The host
test executes the manifest-backed Python plugin with synthetic context and
checks the single broker proposal contains precisely the selected source. The
production PTY `production_pty_plugin_ai_requires_consent_and_can_be_cancelled`
also passes 1/1 (7.01 s): WIDE installs this synthetic example, selects
manuscript text, shows its exact-source preview, cancels before provider contact
and reopens unchanged manuscript text. No live model call, provider
success/failure, full T4 or human acceptance is claimed. B67 remains partial.
The first PTY attempt selected by the command suffix although WIDE renders the
combined plugin/command row; the harness was corrected to select the visible
plugin name and the unchanged workflow then passed. This was a harness selector
correction, not a product defect.
Author-owned plugin and Ranperen files were not staged or changed by this
increment.

## B67 Windows compile check — 29 December 2026

The external plugin host now cfg-gates its `bwrap` path search to Linux. A
cross-target check had exposed an unused-code warning on Windows; the narrow
cfg correction removes it without changing Linux isolation behavior.
Verification: `cargo check --locked -p story-plugin-host --target
x86_64-pc-windows-gnu` passes without warnings; `cargo clippy --locked -p
story-plugin-host --all-targets -- -D warnings` passes; and the serial Plugin
Host suite passes 38/38. Windows runtime/process-tree cleanup, terminal
restoration and sandbox behavior remain unverified. The Linux loopback-provider
PTY success/failure attempt remains blocked by the execution environment: the
sandbox refuses socket creation and the elevated test namespace reports fixed
port 11434 occupied. Those unverified PTY changes were reverted; the previously
passing consent/cancellation PTY using the local-AI sample remains committed.

## B25 explicit continuity Analysis — 29 December 2026

The existing explicit event-precedence and incompatible-location inspection
services and character-interval analysis are now available in a flat Analysis
→ Continuity category. Results show their determinate status and evidence,
retain stable event/scene IDs, and support Enter drill-down to the exact Story
Bible event or contributing manuscript scene. Timing checks are explicitly
suppressed when chronology is disabled. No inferred findings or new continuity
model were introduced.

Verification: `analytics_continuity_exposes_explicit_results_and_stable_navigation_targets`
passes 1/1; production PTY
`production_pty_analysis_exposes_and_drills_into_continuity_failures` passes
1/1 in 7.61 seconds. `cargo fmt --all -- --check`, Python syntax compilation
and scoped `git diff --check` pass. The initial PTY attempt revealed a missing
mode in the harness dispatch condition; after correcting the harness, the
visible report and exact event navigation pass. This was a harness correction,
not an established WIDE defect. No T4 or human acceptance is claimed. B25
remains partial, and B24 Timeline completion remains separate. Current working
tree contains unrelated author-owned plugin/Ranperen changes; stage only the
terminal continuity code/tests and the relevant status rows/notes.

## B30 continuous-view proofreading scope — 29 December 2026

Spell Check and Unicode inspection with Current Document scope now collect all
ordered, stable document sources in the focused continuous container view,
including direct Chapter/Section prose and descendant Scenes. Loaded shared
buffers are authoritative for inspection, including dirty unsaved text. The
review status identifies “Current continuous view”, per-document navigation
retains source identity, and Escape returns to the composite editor.

Focused evidence: `current_proofreading_scope_covers_every_source_in_the_continuous_view`
passed 1/1. Production PTY
`spell_check_current_scope_covers_all_documents_in_a_continuous_view` passed
1/1 (6.24 seconds), checking both source documents, moving to the second
finding and returning to the continuous Editor. The targeted terminal unit
test passed 1/1, strict terminal Clippy passed, and formatting, Python syntax
and scoped diff checks passed. No T4 or human acceptance is claimed. The first
PTY attempt began from the resumed
Editor rather than Outline; the harness now explicitly opens Navigate →
Outline. The later test's project name contained “Spell Check” after close,
so the assertion now checks for the activity pane title instead of matching
the project breadcrumb.

## B42 semantic-format Find and Replace — 29 December 2026

Find and Replace now offers a semantic-format filter for Bold, Italic,
Underline and Strikethrough. Alt+F cycles the filter; the selected constraint
is part of the search signature, applies to continuous and scene search, and
limits replacement previews and one-at-a-time replacement. Replacement keeps
the existing surrounding formatting and does not alter unselected matches.
The filter operates on semantic document ranges, not Markdown delimiter text.

Verification: the story-document UTF-8 semantic-range test and terminal
Find/Replace filtered-replacement unit test pass 1/1 each. Production PTY
`semantic_format_find_replace_only_changes_matching_formatted_text_in_a_real_pty`
passes 1/1: it searches three occurrences, filters to the bold occurrence,
replaces only that occurrence, exits and verifies the persisted source after
reopening. `cargo fmt` passes. Formatting-only searches and commands that
replace formatting properties are still outstanding; this does not complete
B42 or establish human acceptance. No full T4 was run. Existing unrelated
author-owned plugin and Ranperen modifications remain unstaged.

## B43 formatting-only clipboard — 29 December 2026

Format → Copy Formatting captures semantic Bold, Italic, Underline and
Strikethrough at the caret or from a uniformly formatted selection. Format →
Paste Formatting applies the captured set to selected prose as one undoable
manuscript edit, or arms the same set for subsequent typing when there is no
selection. It uses the existing semantic-format toggle service and leaves the
ordinary text clipboard unchanged. A mixed-format source selection is rejected
with an explanation instead of copying an ambiguous style.

Focused terminal unit test
`format_only_clipboard_applies_combined_style_with_one_undo` passes 1/1 and
checks combined Bold+Italic transfer, semantic result, ordinary clipboard
independence, removal of existing Bold and exact single-step Undo restoration
for both formatting operations. Production PTY
`formatting_only_clipboard_is_available_in_the_format_menu_in_a_real_pty`
passes 1/1, using the flat Format menu, saving and reopening to verify the
semantic markup. Continuous-view selection support and paste over mixed
existing styles still need verification/completion. B43 remains partial; no
human acceptance or full T4 is claimed. `cargo fmt --all -- --check` passes.
Strict terminal Clippy still reports the pre-existing
`clippy::unnecessary_filter_map` at `main.rs:15398`, outside this change; the
otherwise strict all-target Clippy run passes when that single known lint is
allowed. The first PTY attempts exposed that the new command IDs were not
routed into the Format menu by the existing category resolver. The resolver
and flat-menu registry are now updated, and the production menu journey passes.

## B53 profile-specific publication inclusion — 30 December 2026

The existing Outline → Publication Settings for Selected Item dialogue now
offers a third, independent setting for structural items, Scenes and
front/back-matter documents: inherit manuscript inclusion, include in this
named publication profile, or exclude from this profile. Structural choices
inherit through descendants and a child can override the parent. The option is
stored with the profile, does not mutate canonical manuscript inclusion, and
heading/TOC settings remain independent. For an explicit manuscript assembly,
profile rules can omit an assembled unit; they do not add units outside the
assembly. Conditional passages/paragraphs and output-format predicates are not
yet implemented.

Focused checks pass: `cargo test --locked -p story-app
publication_profile_inclusion_overrides_are_independent_of_manuscript_state`
and production PTY `production_pty_publication_heading_and_toc_controls_compile_as_configured`
(1 passed). The PTY verifies actual menu navigation, profile persistence,
independent global inclusion, and omitted prose/headings in Markdown and EPUB.
No T4 or human acceptance is claimed.

## B50 semantic index entry management — 30 December 2026

Added a shared storage/application update operation for semantic index subject
fields and a flat Insert → Manage Index Entries command. The manager lists
current and stale passage marks, edits the term, subentry, sort-as, See and
See Also fields, and requires an explicit confirmation before removing an
entry. Edits and removals affect index metadata only; marked manuscript prose
and passage anchors are retained. The existing generated alphabetical index
and stable scene links remain in use.

`cargo test --locked -p story-storage
semantic_index_entries_persist_with_stable_reanchored_passages` passes. The
production PTY `production_pty_marks_semantic_index_entry_and_compiles_generated_index`
now marks a passage, edits the entry through the manager, compiles and checks
the generated index, confirms deletion in a second terminal session, and
reopens to verify the entry is gone while the source prose is byte-for-byte
unchanged. No T4 or human acceptance is claimed. Pagination/page-number
references, format-specific link inspection and stale/broken-anchor diagnostics
remain open for B50.

## B54 scoped File → Print and system printer — 31 December 2026

The flat File → Print… action uses the shared Compile IR and PDF pipeline.
Authors can save the selected scope to a PDF or press F5 to submit that
same scoped PDF to the default printer through CUPS-compatible `lp`; submission
runs on a background worker so a stalled spooler does not block WIDE's event
loop. Alt+S cycles Selection, Current Document, Current Continuous View and
Entire Manuscript. The output-file path retains its overwrite safeguard.

Production PTY `production_pty_print_menu_sends_scoped_pdf_to_the_system_printer`
uses isolated synthetic Pandoc, LuaLaTeX, PDF extraction and `lp` executables.
It verifies the actual File menu route, F5 dispatch, PDF signature and exact
spooler arguments without using a physical printer. Existing scope and PDF
file-output tests remain. A host print service and printer are not available
for physical qualification; the Typst CLI is also absent, so real Typst PDF
rendering and printer qualification remain open. The P0 regression gate on
`73bcf98659dd02e6d3479dacf3a17f4002857c25` did not pass: one close/backup PTY
child entered uninterruptible `D` state in `jbd2_log_wait_commit` before the
close prompt rendered. This is recorded as a host storage-I/O failure, not a
passing application gate; the isolated workflow passed once after the harness
was corrected to accept either a visible preflight frame or the already-ready
backup failure choices. Human acceptance remains pending.

## B51 destination-passage cross-references — 30 December 2026

Extended Insert → Cross-Reference with an optional exact destination phrase.
WIDE resolves only a unique phrase in the chosen target Scene and stores it as
a normal revision-aware passage anchor; absent or repeated text is rejected.
Compilation injects stable target anchors into the target prose and links the
generated entry to that passage in HTML, EPUB and DOCX. Stale target anchors
produce a publication diagnostic and fall back to the Scene heading. Both
source and target identities are validated before either anchor is created.

Focused renderer tests verify HTML/EPUB/DOCX anchors and stale-target
diagnostics. Terminal test
`insert_cross_reference_uses_the_current_scene_and_a_guided_target_picker`
verifies unique target phrase creation and storage;
`ambiguous_cross_reference_target_phrase_creates_no_link_or_anchor` verifies
that repeated destination text leaves no link or orphan anchor. Production PTY
`production_menu_authoring_workflow_creates_edits_and_links_manuscript_documents`
passes (52.26 s), creating and saving source and destination prose, selecting a
source phrase, adding a target phrase, then reopening and verifying both
anchors and generated links. Numbering/display modes, non-Scene structural
targets, full generated-content configuration and PDF link inspection remain
open; named profile controls for the contents page and cross-reference list
already exist and should not be reimplemented. Human acceptance remains
pending.

## B67 plugin menu placement — 31 December 2026

Plugin commands now support an optional validated `menu` manifest field for
existing flat WIDE menus. Context-compatible commands can appear directly in
the declared menu; `characters` and `outline` target the corresponding
contextual menus. Commands without the field retain their Plugins-menu
placement. The Plugins menu and command search remain available. The field
does not change grants, command execution, or parameter/shortcut validation.
The command palette also shows the declared menu location and effective
shortcut.

Verification: `cargo test -p story-plugin-host
manifest_accepts_known_flat_menu_locations_and_rejects_unknown_ones --
--nocapture` passed (1/1); `cargo test -p writers-ide-terminal
plugin_manager_is_discoverable_from_tools_and_opens_without_running_plugins --
--nocapture` passed (1/1), including visible Character menu placement. No
production plugin was executed by the test. T4 and human plugin acceptance are
pending.
## B41 DOCX review discovery checkpoint — 31 December 2026

Added a keyboard-discoverable `Review → Inspect DOCX Review…` command. It
opens a DOCX-only file chooser and shows tracked insertions, deletions and
comments without changing the authoritative manuscript. Escape closes the
review panel and returns to the existing authoring workspace. The command is
searchable as “inspect tracked changes” and has a unique `n` menu mnemonic.

The focused production PTY creates a synthetic DOCX and exercises the Review
menu, file filtering/selection, visible review records, Escape and clean quit.
The menu-registry regression also passes. That regression exposed and fixed a
duplicate File-menu mnemonic (`series.select` now uses `u`) and an incorrect
test assumption that the contextual Table menu includes the global command
palette entry. `cargo fmt --all --check` passes. No full T4 was run.

B41 remains partial: this increment provides inspection only. Guided review,
accept/reject, conflict reconciliation and complete import-baseline handling
remain outstanding. Human acceptance is pending.

## Alpha 224 package and backup-exit regression — 31 December 2026

Alpha UAT 224 is frozen from pushed revision `4b883e8f2a554366781ce93bf7c6448cfcd24046`
at `test-builds/alpha-uat-224-4b883e8`. Its checksum manifest and launcher,
sample-open/clean-exit, diagnostic-sidebar, and packaged prefix smoke checks
pass. It is an exploratory UAT package: the 39-workflow critical gate stopped
at `production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`.
The failure log records the terminal child in Linux `D` state at
`jbd2_log_wait_commit`; no T4 qualification is claimed. The first required
exit-backup failure case and the sidebar case passed on isolated reruns.

The project-close failure was traced to duplicate synchronous workspace-session
and explicit-save checkpoint I/O before starting a required lifecycle backup.
Dirty document buffers are resolved by the close/open/quit workflow first, and
the background backup worker already creates a consistent SQLite archive from
the transactionally persisted project. Lifecycle backup transitions now omit
those duplicate UI-thread checkpoints; periodic backups retain their existing
save behavior, and successful transitions still checkpoint session state on
their normal path. This keeps Cancel/Exit Anyway available when the backup
preflight or destination fails without weakening the archive's integrity
checks.

Focused verification after the correction: production PTYs
`production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`,
`production_pty_requires_an_explicit_choice_when_exit_backup_fails`, and
`production_pty_can_explicitly_exit_while_backup_worker_is_stalled` each pass
(1/1). Alpha 224 remains immutable evidence of the reproduced failure; a new
package must be built from a subsequent pushed commit. Remaining risk: a kernel
filesystem journal stall can still block any synchronous persistence path;
the application correction avoids the redundant lifecycle preflight writes,
but does not claim to repair a host kernel/storage fault. T4 and human UAT are
pending.

The first post-correction package attempt used exact revision
`80d95145efa130260f82d1911b8cd62d2b2fec6a`. Its critical gate passed the first
14 workflows, including the three backup/exit regressions, then the collective
Scene movement workflow reported that the application did not exit inside its
five-second harness window (17.03 seconds elapsed in the gate). The identical
workflow passed alone on that revision (23.67 seconds). The package procedure
therefore correctly refused publication; Alpha 224 remains `current-test` and
no Alpha 225 package was published. This is classified as an unconfirmed
load-sensitive/harness timeout, not a passing integrated gate. Do not weaken
its clean-exit assertion; rerun it at the next relevant coherent checkpoint
and investigate if it reproduces in isolation.

## B38 writing-goal author workflow — 31 December 2026

The Analysis menu now has a keyboard-accessible “Create Writing Goal…” action.
Its guided fields collect a title, ISO start/end dates, target and baseline
word counts, UTC/fixed-offset time zone, raw/real metric, and project/current
Scene scope. Creation reuses the existing persisted writing-goal service; the
existing Writing Progress report remains the display path. The chronology
production PTY passed 1/1 in 54.82s, creating the goal through the actual menu,
saving, quitting and reopening to verify its values. The command-registry/menu
unit test passed 1/1 and palette dispatch test passed 1/1; formatting and scoped
diff checks passed. The change is partial B38 delivery, not completion or
human acceptance. No full T4 was run.

## P0 close responsiveness: lifecycle command history write — 31 December 2026

Alpha 225's `production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`
failed again on source `76822b5e59bd95c5cef2d6ca938b65aeb6265ffc`. The PTY
captured the terminal child in uninterruptible `D` state at
`jbd2_log_wait_commit` after the File → Close Project Enter key. The dispatch
trace confirms the Enter reached `file.close-project`. The close code starts
its read-only inspection on a worker, then generic command dispatch calls
`record_recent_command`; that helper performs a synchronous atomic JSON write
and file/directory `fsync` on the terminal thread. Under the observed kernel
journal stall, the prompt could not be redrawn and Escape could not be read.
This is an application/UI-thread blocking defect triggered by a host storage
stall; it does not establish that the backup worker or archive caused this
particular occurrence.

Revision `0623266afd933f97291c2d9e005c6f5e7eb95029` excludes project
open/close/save/backup/restore/quit commands from recent-command persistence.
Recent-command history is optional palette convenience data, so omitting these
lifecycle actions avoids the redundant durable write without weakening
manuscript, project or backup durability. `project_lifecycle_commands_do_not_add_a_synchronous_history_write`
passes 1/1. The three focused production PTYs
`production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`,
`production_pty_requires_an_explicit_choice_when_exit_backup_fails`, and
`production_pty_can_explicitly_exit_while_backup_worker_is_stalled` pass 1/1
each on that revision. `cargo fmt --all --check` and scoped `git diff --check`
pass. This is targeted verification only; it does not prove the host kernel or
storage journal cannot stall other synchronous I/O.

Alpha 225 is packaged at
`test-builds/alpha-uat-225-0623266` from that exact pushed revision. Its
checksums, launcher, sample-open/clean-exit, diagnostic launcher and packaged
prefix smoke checks pass. The 39-workflow critical gate passed the backup and
several lifecycle/pane cases, then failed at the character custom-category
search PTY described below; the script was explicitly allowed to publish an
exploratory build and records that failed gate. `current-test` points to Alpha
225. No T4 was run and human acceptance remains pending.

The failed character case revealed another real defect: the UI said Enter
filters, but the shared prompt handler inserted a newline unless Ctrl+Enter was
used. The working-tree correction routes Enter to submit mode `/`; the PTY now
types each character while awaiting its visible echo, waits for the explicit
one-result status, then checks that only Mara remains and that Clear Search
restores the cast. The focused production PTY passes 1/1. This character fix
and its PTY are not in Alpha 225 yet; the complete critical gate has not been
rerun after this correction. No full T4 was run.

## Print indexes and PDF cross-reference checkpoint — 31 December 2026

Commits `b634490c`, `9c7ef335` and `4dd4c9e2` are pushed to `origin/master`.
B50 print output now turns revision-aware index marks into native LaTeX
`makeindex` entries; PDF compilation runs LuaLaTeX, makeindex and LuaLaTeX
sequentially, retaining subentries, Sort As and See/See Also text. The
production-format test extracts the actual PDF and checks a marked passage's
page locator, including punctuation in the index term. B51's output test now
also inspects PDF internal links with `pdftohtml`. `CARGO_BUILD_JOBS=1 cargo
test -p story-document --lib` passed all 64 tests on the development checkout.
No full T4 was run and author acceptance is pending.

Alpha 226 is packaged from exact pushed source
`4dd4c9e299fe54d8035371e927edd4bb5c427535` at
`test-builds/alpha-uat-226-4dd4c9e`; `test-builds/current-test` points to it.
The build, archive integrity/checksums, generated sample projects, startup,
sample open, clean exit, diagnostic launcher and package prefix checks passed.
The package's 39-workflow critical gate failed once in
`production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`:
the explicit override was accepted, but the test's 15-second wait expired
while the asynchronous start-screen project was still being prepared. The
exact test passed on a single targeted rerun (1/1, 12.21 seconds) against the
current source with no code change. Treat this as an intermittent close
transition timing/test-environment result; it is not a green critical gate or
proof that the timing risk is resolved. Alpha 226 records the failed gate and
remains exploratory; human acceptance is pending.
