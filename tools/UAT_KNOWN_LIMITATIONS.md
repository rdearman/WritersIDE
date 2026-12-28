# Current source checkpoint — 28 December 2026

Serial T4 on `15ab2755ec6b1a52467f71364d468ccb182ee780` completed with 1,690
passed, 4 failed, and 5 ignored (workspace: 1,424/0/4; production PTY:
266/4/1). Full log: `/tmp/wide-t4-15ab2755.log`. Three failed PTYs exercise
recursive Scene hierarchies explicitly deferred as B34 by #120. The fourth
was an Analysis-readability PTY harness issue: fixed-rate navigation keys
could leave selection on a different report under load. The test now uses
state-aware report selection and passed four exact runs after that change.
Full T4 has not been rerun with the corrected harness, so release-gate status
remains failed. Ignored tests are not passes: four workspace tests and one
private Arrowmaking fixture requiring `WIDE_PRIVATE_ARROWMAKING_PROJECT`.
Human acceptance remains pending.

Retained #120 B15 is not yet fully satisfied. Scrivener supports modern and
legacy layouts and CLI import, but all 24 manifest-bearing projects in the
sanitized collection report remain marked incomplete because warnings and
unsupported items need fidelity review; two folders had no manifest. Ranperen
spreadsheet import has no adapter and cannot be implemented reliably from the
available requirements alone: the three reference workbook schemas are not
in `fixtures/`. Representative workbooks and author mapping decisions are
required. See the development handover and
`docs/SCRIVENER_COLLECTION_IMPORT_RESULTS_2026-12-22.md`.

## Historical checkpoint — 20 December 2026

Alpha 190 was packaged from source `42e0d13a8ae3715608729909d380ed3c9bab4c90`
at `test-builds/alpha-uat-190-42e0d13`; `current-test` points to it. The
package includes the #124 clipboard/import findings and the P0 safe-discard
correction. With no external conflict, Quit Without Saving restores the last
explicit baseline even if working prose was already written by autosave. If
conflict detection refuses restore, existing project files are preserved and
the explicit exit proceeds; discarded project recovery is filtered where the
session file is writable. Targeted unit and production PTY coverage passes for
these cases, failed-backup choices and Scratch resolution. Package build,
sample integrity, launch/clean-exit, pane and diagnostic smoke, relocation and
checksums pass. Full T4 and human acceptance remain pending. The author's
native terminal/SSH/tmux clipboard translation remains a human check. Import
Document exposes DOCX, RTF, ODT, EPUB, TXT/text, Markdown, Org and HTML/HTM;
HTML/HTM is plain-prose extraction with fidelity warnings. Legacy binary DOC
remains unsupported because no parser is present. See the package checklist.

## Alpha 129 corrective checkpoint — 14 December 2026

Alpha 129 is an exploratory corrective package for the 16 Alpha 128 findings.
It must not be treated as a Beta candidate. Focused tests cover the new Outline
bulk-generation discoverability, independent subtree copy/paste clipboard,
block-quote rendering, document-boundary navigation, Find/Replace case toggle,
outline budget badges, analytics result focus, Quick Compile output verification,
Compile format defaults, and existing publication heading controls. Production
PTY tests create 25 Chapters × 3 Scenes and copy a populated structural subtree
through the real application, then verify persisted state after reopen.

Known unresolved findings: 128-004 B33 bidirectional subtree type conversion
is not implemented; 128-009 selection-based manuscript document split/merge is
not implemented. 128-001's reported recursive UNIQUE failure was not reproduced
in the targeted recursive-copy storage regression. 128-007's existing active
match selection/navigation was not given a new rendered end-to-end regression.
128-012 received UI corrections but requires human keyboard/drill-down retest.
Full T4 was not run. Exact evidence and all 16 dispositions are in
UAT-CHECKLIST.md. Human acceptance is pending.

# Current Alpha UAT limitations

## Current source checkpoint — 28 December 2026

The full serial T4 run against `15ab2755ec6b1a52467f71364d468ccb182ee780`
completed with 1,690 passed, 4 failed, and 5 ignored (workspace: 1,424/0/4;
production PTY: 266/4/1). The complete log is
`/tmp/wide-t4-15ab2755.log`. Three failed PTYs exercise recursive Scene
hierarchies explicitly deferred as B34 by #120. The fourth was an
Analysis-readability PTY harness issue: a burst of fixed-rate navigation
keys could leave selection on a different report under load. The test now
uses state-aware report selection and passed four exact runs after that
change. Full T4 has not been rerun with the corrected harness, so the
release-gate status remains failed. Ignored tests are not passes: four
workspace tests and one private Arrowmaking fixture that requires
`WIDE_PRIVATE_ARROWMAKING_PROJECT`. Human acceptance remains pending.

## Current source checkpoint — 18 December 2026

**Latest package:** Alpha 166 at `test-builds/alpha-uat-166-c451539`, frozen
from `c45153925fd8c7bd7b8fd8554ad1cc02e44545a4`; `current-test` points to it.
The isolated locked release build, synthetic sample integrity, package launch,
sample-open/clean-exit smoke, diagnostic and pane-navigation PTY smokes,
relocation and checksums passed. Complete T4 was not run and human acceptance
is pending. This package is an exploratory snapshot, not a release candidate.

Alpha 166 adds Beta-hierarchy constraints to author-facing Move To and
Shift+Up/Down, plus a visible-selection assertion after cross-parent Section
movement. Focused unit and production PTY evidence is in the source handover
and the package verification/checklist files. The frozen package's copied
limitations file retains the previous checkpoint header; it remains immutable.

Current application implementation source is `c8ce75dd`; current focused PTY
test source is `6231e69c`; latest pushed documentation checkpoint is
`c60041e7`. Alpha 164 is the latest published package, built from
`43d316f139174fbd0536f979b4a292652ac77bcf`. It contains the current application
implementation, but predates the subsequent test-only activity-pane Escape and
Save All regression additions described below.

The preceding paragraph describes the Alpha 164 source snapshot, not the
latest package. The current package is Alpha 166 from `c45153925fd8c7bd7b8fd8554ad1cc02e44545a4`.

Current source adds best-effort persistence of dirty manuscript buffers and
session recovery on Unix SIGHUP/SIGTERM. A production PTY sends both signals in
separate synthetic projects, reopens each, and verifies exact persisted text.
This does not protect against SIGKILL or power loss and does not guarantee an
exit-time backup after an abrupt disconnect.

Focused production PTY evidence on current source also covers multi-pane
manuscript/Characters/Scene Metadata authoring, external reference panes,
character creation and asymmetric relationships, sustained typing and
autosave, scratch Save/Discard/Cancel, verified backup restore, keybinding
assignment, split/merge and B33 subtree conversion, Write or Die, publication
heading/TOC controls, imports, proofreading, basic analytics, and picture
insertion. See `docs/BETA1_COMPLETION_REGISTER.md` and the issue-linked exact
test records for durations and limitations. On current test source, the multi-document production Save All journey (two distinct panes, cross-pane clipboard, Ctrl+S, close/reopen and exact contents) passes 1/1 (24.22s). Temporary Unicode Inspection, Spell Check and Grammar Escape journeys pass 3/3 (18.76s); the five-mode Thesaurus PTY group passes 1/1 (43.70s), including Escape cleanup and unchanged-source reopen. These additions postdate Alpha 164. All checks are targeted and are not a full T4 regression.

The first serialized Write or Die PTY group once showed partial typed input
(5/6). Investigation found the test sent a whole sentence as one PTY burst and
then sent completion input before the command palette was visibly ready. The
harness now paces keystrokes and waits for the visible transition; the repeated
inactivity/consecutive-challenge workflow passed twice (29.89s and 29.27s),
and the six-case group passed 6/6. This is classified as a PTY input
synchronization defect, not a confirmed production application defect. Human
Kamikaze acceptance remains open.

Human acceptance remains open for retained Beta 1 workflows tracked in
[GitHub #105](https://github.com/rdearman/WritersIDE/issues/105),
[#120](https://github.com/rdearman/WritersIDE/issues/120),
[#121](https://github.com/rdearman/WritersIDE/issues/121), and
[#3](https://github.com/rdearman/WritersIDE/issues/3). In particular, retest
multi-pane sustained authoring, character and Scene Metadata editing,
formatting and Find/Replace, scratch save/discard, backup/recovery,
proofreading, Write or Die, imports, and EPUB/DOCX output in the author's
Windows Terminal/SSH/tmux environment.

Full T4 regression and all retained Beta 1 requirements have not been
completed. This next UAT remains exploratory, not a Beta release candidate.
Package smoke, targeted automated checks and human acceptance are separate
claims. Consult the exact package `BUILD-MANIFEST.md`, `VERIFICATION.md`, and
`UAT-CHECKLIST.md` for candidate-specific evidence.

Historical checkpoint entries below are dated records. Their package
limitations and test totals do not describe current source.

## Alpha 124 checkpoint — verification limitations and new #105 findings

- Alpha 124 is an exploratory UAT package, not a T4-verified release
  candidate. The last full T4 was on `78c8e0b` and failed in PTY with 175
  passed, 18 failed, and 1 ignored. The three remaining targeted journeys
  were rerun on the packaged source: collapsed-destination Scene movement,
  non-primary Outline insertion, and Chapter/Section Scene movement; all
  passed. No full workspace or production PTY suite was run for Alpha 124.
- Today’s #105 human UAT reports Chapter-to-Scene conversion cancellation;
  multiple scratch buffers instead of one shared scratch; and no useful
  one-command Quick Compile. Quick Compile defaults must be stored per Book,
  exposed in Book metadata, and create the project-name output in the project
  folder without silently overwriting unrelated files. These defects are not
  corrected or human-retested by this package.
- #105 also confirms Alpha 123 Open File destination and remembered-directory
  behavior, and external reference-buffer closure passed human UAT. Do not infer
  that other external-file workflows passed.
- Remaining Beta 1 scope and human acceptance gates remain open in the
  relevant GitHub issues and development handover.

## Latest source checkpoint for packages built from this revision

The current source extends Alpha 118 with deterministic English readability
measures, Swedish LIX, explicit unsupported-language handling, per-Scene and
prose-document results, per-Chapter results grouped by effective language
(including documents below nested Sections), and source rows that open the
contributing document. Analysis also includes Scene Purpose distribution
export, conflict-profile coverage, semantic image alt-text diagnostics, and
heading-hierarchy diagnostics with prose-document drill-down. Focused unit and
production PTY tests, strict terminal Clippy, formatting, harness syntax and
diff checks passed for the corresponding increments. These results are not a
full T4 regression or human acceptance.

This remains an exploratory development snapshot. Additional language
algorithms, selection-level readability, saved/configurable report definitions,
the remaining approved fiction and non-fiction analyses, broader chart and
export coverage, full T4, and author acceptance remain outstanding. The exact
package revision and its verification are recorded in BUILD-MANIFEST.md and
VERIFICATION.md. Alpha 118 predates these source increments and does not
contain them.

## Alpha 114 candidate checkpoint — structural metadata and Analysis

Source commits after Alpha 113 include `8bb7876` (Book/Section/Chapter
metadata queries filter descendant Scenes), `9062d1a` (Analysis reports typed
custom metadata distributions by applicable owner type), and `7732c18`
(structural custom fields can be created, edited, renamed, recoverably deleted,
and restored from the selected-item inspector). The related production PTY
workflows and focused storage/terminal tests pass. Strict terminal Clippy,
formatting, Python syntax and diff checks pass. This candidate has not had full
T4 regression. Human acceptance remains pending.

The reported Book-root insertion/movement and collapse workflows have targeted
production PTY coverage, as do metadata query filtering and the Section field
lifecycle. Recheck them on the author’s actual terminal. The full #102
hierarchical analytical browser, result drill-down, configurable reports and
CSV export remain outstanding. Metadata analytics reports owner-type
coverage; they are not a substitute for the complete analytics design. No
claim is made that Alpha 110 passed human acceptance or that this candidate is
Beta-ready.

Alpha 114's package integrity verification passed and `current-test` points to
it. Post-publication retention was deferred for Alpha 111 because its mutable
data could not be checksum-matched to an existing preserved copy. No prior
package was deleted. Alpha 111–114 remain; Alpha 89 is unmanaged. The retention
helper now safely defers such cleanup rather than failing package delivery or
deleting a source whose author data cannot be verified. Full T4 and human
acceptance remain outstanding.

## Alpha 112 checkpoint (12 December 2026)

Alpha 112 is built from `a42426654e6848bf6f560f9bd54a66afd8ca2380`. Package
launch, sample-open/clean-exit, sample database integrity, checksum/relocation,
pane-prefix and diagnostic smoke checks passed. It is exploratory: complete T4
and human acceptance are pending. The package contains plotline/character
coverage plus scene-status, POV and hierarchical word-budget report rows, but
not the complete #102 hierarchical analytical browser, drill-down, saved report
definitions or CSV exports.

The following defects were found after Alpha 112 was frozen and are not
corrected in this package: Outline > Set Planned Words rejects the selected
Book root, and existing-value numeric target prompts do not support normal
selection replacement. They are corrected and targeted-verified in source
after `a424266`; retest them only in a later package. The package checklist also
does not explicitly cover word-budget editing, top-level menu mnemonics, or
compiled heading/TOC combinations. Do not infer those acceptance results from
the code or from Alpha 112's package smoke checks.

Newer comments on GitHub issues #105, #106, #112 and #114 could not be retrieved
during this session because the GitHub API was unavailable. Review those
comments before the next acceptance cycle when connectivity permits.

## Alpha 110 checkpoint (12 December 2026)

Alpha 110 is frozen from `d2abde6b5afb2725612764f70610cc22d354369f`. It adds
one-operation hierarchical bulk insertion: the author can create a numbered
Chapter run and an equal number of numbered Scenes under each Chapter. A
production Linux PTY created 20 Chapters × 3 Scenes through the Outline menu,
then cleanly quit; storage verification after reopening confirmed all 20
Chapter titles, 60 Scene titles and parent assignments. Storage/app suites
passed 164/164 and 86/86; the prior single-level insertion PTY and related
Outline unit test pass. Full terminal suite/T4 was not run, and the earlier
Alpha 109 full-terminal result of 682 passed, 21 failed and 4 ignored remains
unclassified. Human acceptance is pending. Retest this workflow in Alpha 110,
including the exact generated names, ordering and placement in the author's
own terminal. All other Alpha 109 and earlier limitations below remain unless
explicitly retested.

## Alpha 109 checkpoint (12 December 2026)

The current implementation adds a selectable Book root, direct Book-level
Scenes in shared manuscript order, root-level mixed structural ordering, and
cross-parent structural movement while preserving nested prose and scene
identity. The unified Scene Cards list presents inclusion as item state. A
stale pane focus encountered at input dispatch is repaired and the ambiguous
key event is discarded, so it cannot be applied to the fallback document.
Focused storage, compiler, terminal and production PTY evidence is recorded
in the package manifest and development handover. Human UAT remains pending.

Full T4 was not run. A full terminal unit run during this implementation
checkpoint (before the final stale-focus guard and targeted test corrections)
reported 682 passed, 21 failed and 4 ignored. This has not been rerun against
the packaged commit. The failures were:

```text
keymap_proposal::proposal_and_reference_are_valid
command_palette_shortcut_works_in_a_blank_editor_and_colon_remains_text
direct_prose_breadcrumb_and_idle_escape_preserve_the_active_document_identity
direct_prose_live_counts_roll_up_without_saving_or_creating_scenes
editor_slash_is_text_and_menu_invocation_preserves_edit_state
empty_outline_renders_creation_shortcuts_and_menu_guidance
formatting_marks_are_display_only_toggle_and_persist
inactive_outline_pane_keeps_its_full_list_and_selected_item_panel
independent_outline_pane_restores_selection_by_identity_after_rows_shift
legacy_outline_expansion_migrates_to_each_pane_including_sections
no_layout_focus_cycle_uses_registered_panes_without_a_primary_endpoint
nonfiction_outline_shows_sections_and_writes_selected_chapters_without_scene_ids
outline_chapters_collapse_expand_and_restore_without_changing_scene_order
outline_conversion_rejects_incompatible_children_without_changing_outline
outline_panes_keep_expansion_details_and_session_state_independent
question_mark_remains_manuscript_text
quit_letter_remains_manuscript_text_and_ctrl_q_quits_from_editor
rendered_markdown_view_hides_supported_syntax_without_changing_source
scene_cards_render_two_ordered_collections_at_all_widths
semantic_format_commands_edit_selected_prose_and_remain_undoable_in_rendered_view
spelling_ignore_once_removes_only_the_selected_review_occurrence
```

The Book-root addition changes old row counts, permits Sections beneath
Chapters, replaces split Included/Excluded Scene Cards, and makes Escape/idle
focus behavior follow the approved current interaction rules. Several listed
expectations may therefore be obsolete, but have not all been independently
classified or rerun. The following relevant tests have since been corrected
and individually passed: empty-outline guidance; outline collapse/restore with
a nested hierarchy; Section-to-Chapter conversion preserving nested Sections;
unified Scene Cards; equal Pane 1 lifecycle; independent selection/scroll after
inserted rows; per-pane expansion restoration; stale-focus edit-event
suppression; and the Book-root authoring journey. Do not interpret those
targeted passes as clearing the remaining 21-result run.

The first cross-parent Section PTY attempt exposed a test assumption that an
unselected deep descendant must remain visible in the limited outline viewport.
The test now checks the moved subtree's visible parent and child, while storage
assertions verify descendant identity, placement, prose and content after
reopen. This change is harness scope correction, not weakened persistence
verification.

## Alpha 108 candidate coverage

This package includes source changes after Alpha 107: a compact Word-style
spelling review that keeps focus in the checker while the manuscript follows
the active error; the plotline and character coverage summaries in Writing
Progress; and UAT retention that preserves edited author projects while
recognising unchanged reproducible samples. Focused tests cover the visible
spelling context/actions and selected-suggestion correction. Full T4 is not run
by the package procedure.

Human retest remains required for the reported Alpha 104 workflow defects:
chapter/section shortcut delivery in the author's terminal, inline character
and plot association editing, POV role presentation, formatting marks and
paragraph indentation, interactive spell navigation/replacement, the exact
Editor + Grammar + unfocused Outline trigger, and temporary activity-pane
Escape lifecycle. Linux PTY input does not establish Windows Terminal-over-SSH
shortcut delivery. Passing focused PTYs do not establish human acceptance.

Character and plot coverage are compact reports, not the approved hierarchical
analysis browser, drill-down, saved report definitions or CSV exports. Plot
counts use distinct associated scenes divided by all manuscript scenes;
associated words sum each associated scene's full word count divided by total
scene words. Character coverage uses the same denominators and separately
reports participation roles. Unassigned/no-character scenes are explicit.
Associations overlap, so aggregate associated words can exceed 100%.
Zero-denominator percentages display as n/a. These calculations are not a
substitute for the remaining #102 Beta 1 analytical requirements.

This file is copied into each package and should be updated before packaging.
It describes the development source available on 7 December 2026; it is not a
claim that every item is present or verified in every later bundle.

## Current source corrections — 7 December 2026

Pushed source commit `4781304` includes the shared temporary activity Escape
lifecycle, narrower command-palette matching, registered top-level menu
mnemonics, and preservation of unfocused Outline selection/viewport anchors
when a refresh shifts row positions. Focused unit tests and production PTY
journeys passed for these changes. Alt+E was exercised as ESC then `e` in a
Linux PTY only; Windows Terminal-over-SSH delivery remains unverified.

The new Outline regression creates two Outline panes, selects Later in the
inactive pane, creates and moves a scene in the other, and verifies the first
pane continues to visibly select Later before refocusing. It saves/reopens and
checks manuscript order and original scene text. This proves the stale-row
index mechanism is corrected, but it does not reproduce the exact reported
Editor + Grammar + Outline UAT 104-018 trigger. Human acceptance remains open.

A separate existing production three-pane author journey failed after 105.61
seconds at its Edit > Copy Selection step because the menu did not open; it
stopped before reaching the new Outline assertion. The cause and relation to
the menu-mnemonic change are unestablished. This is a recorded targeted test
failure, not a successful end-to-end verification. No full T4 regression was
run on source commit `4781304`.

Alpha 106's generated Shift+Insert diagnostic instruction was malformed by
shell expansion in the packaging template. Its other bundle checks passed,
but use the main pane navigation instructions or the bundled `--debug`
launcher rather than that checklist line. Current source corrects the template
to direct authors to `./run.sh --debug`; the packaging script validates the
generated instruction before it can publish a bundle.

## Verification status

- Alpha 97 is an exploratory snapshot. Its packaging build, generated sample
  integrity, startup/sample-open/clean-exit smoke, pane regression smoke and
  checksums are verified by the packaging procedure.
- Full T4 was run twice on source revision `e1d460676f1d9ae42b206bf1bb802e5c9f9fe4c3`.
  The second run completed with 126 production PTYs passing, 4 failing and 1
  ignored. Terminal unit tests completed with 685 passing, 0 failing and 4
  ignored; the other completed workspace targets reported no failure.
- Failed PTY tests in that full run:
  `insert_date_time_and_file_work_through_the_real_insert_menu`,
  `outline_scope_and_scene_search_are_independent_through_a_real_pty_restart`,
  `production_pty_secondary_research_workspace_keeps_independent_editor_contexts`,
  `scene_rename_from_the_context_menu_is_editable_and_persistent_in_a_real_pty`.
- Each of those four tests passed when rerun individually on the same
  committed revision. The failures were not reproduced as application defects;
  likely PTY timing/input synchronization remains unproven. Do not treat this
  as a passing T4 result or as proof the application is defect-free.
- No full T4 run is part of Alpha 97 packaging. The incomplete/intermittent
  failure classification and follow-up commands are recorded in the local
  ignored `test-reports/alpha97-t4-e1d4606-20261206.txt` development record.
- Alpha 100 is an exploratory package from `7e1ba2d75822e7c99db2e1df045ba737cb1f02a3`.
  Its release build, generated sample integrity, checksums, launch/sample-open/
  clean-exit, pane create/restore and diagnostic-sidebar package smokes passed.
  The author-facing saved scene-query journey passed a focused production PTY
  on the exact source revision (1/1, 22.35 s). Full T4 was not run. See its
  immutable manifest and verification record for package evidence.

## Alpha 101 — exploratory package

- Alpha 101 is frozen from `a5e30db50c579b54a96aab1e714d3d940b463c70`.
  Its isolated locked release build, generated sample database checks,
  checksums, launcher/sample-open/clean-exit, pane create/restore, and
  diagnostic-sidebar package smokes passed. The production PTY for project
  saved-state behavior passed on this exact source revision (1/1, 14.70 s).
- Alpha 101 includes the five saved scene-query criteria (status, character,
  plotline, location, and text) added after Alpha 100. The full production PTY
  exercising all five criteria, cross-view results and reopen persistence
  passed on ancestor revision `be1d7c6` (1/1, 116.70 s); that exact test was
  not rerun on Alpha 101. Full T4 was not run. Human acceptance remains open.
- The Alpha 89 saved-status concern has not been independently resolved by
  human retest. The focused Alpha 101 journey verifies structural and prose
  changes plus explicit Save in a fresh synthetic project; other project
  states and Windows Terminal/SSH remain unverified.

## Alpha 102 — exploratory package

- Alpha 102 is frozen from `dc726a09dbdd45e137adc36c5ac0a715ac35ba7a`.
  Its isolated locked release build, generated sample integrity, checksums,
  startup/sample-open/clean-exit, pane create/restore and diagnostic-sidebar
  package smokes passed. Full T4 was not run; see `VERIFICATION.md`.
- The package contains custom typed saved-query filters and a menu-driven
  multi-condition builder. Conditions are combined with AND. The production
  PTY verified character-only and plotline-only results, their intersection,
  and persistence after reopening (1/1, 317.88 s). A related 11-test
  outlining PTY group passed on the same source (79.19 s). The author's human
  acceptance remains pending.
- Full cross-pane, manuscript editing, import and publication author journeys
  have not all been reverified on this exact revision. Human acceptance gates
  remain open.
- Windows Terminal-over-SSH delivery of Shift+Insert has not been verified.
  Linux PTY tests decode xterm Shift+Insert successfully, but this does not show
  what the author's host terminal sends. Alpha 103's bundled diagnostic is
  extended to record allowlisted raw Insert key sequences without recording
  ordinary text or paste contents; use its checklist if the shortcut fails.

## Alpha 103 — exploratory package

- Alpha 103 is frozen from `1f2cf2fa0eb09b780514c3c8e5839be301102cc1`.
  Its exact package verification and change list are in `VERIFICATION.md` and
  `BUILD-MANIFEST.md`. Release build, freshly generated sample integrity,
  package hashes, launch/sample-open/clean-exit, pane create/restore and
  diagnostic-sidebar PTY smokes passed. No T4 was run; human acceptance is
  pending.
- It includes the expanded allowlisted terminal-input diagnostic for
  Insert/Shift+Insert/Ctrl+Shift+Insert encodings. It records only approved
  shortcut bytes, not ordinary manuscript text or paste contents. Actual
  Windows Terminal-over-SSH transport remains unverified.
- Alpha 103's frozen limitations still include incomplete scene query and
  metadata coverage. Work after this package is not included.
- Subsequent pushed commits add scalar custom-field sorting, individually
  named custom scene metadata columns in Outline and Scene Cards, and visible
  highlighted selections in the Outliner-column and scene-sort dialogues.
  These are not in Alpha 103; use a later numbered package to accept them.

## Outstanding author verification

- Alpha 96's human outlining UAT failed. Targeted corrections for advertised
  chapter/section insertion, desktop paste, multiline synopsis, Goal/Outcome,
  in-place entity creation/association, custom-only metadata and empty-outline
  guidance have focused automated evidence, but still require author retest.
  Alpha 96's request for idle Escape to return to the originating Outline was
  superseded by approved interaction rule KEY-08 in #79: idle Escape preserves
  the current pane's view and buffer. Use an explicit View/Outline command to
  return. This behavior also needs human verification against the approved
  rule; the obsolete idle-Escape return expectation must not be reintroduced.
- Alpha 104 is frozen at `c03a713183d6359399f17b076ac87ad0301a832b` and does
  not include the subsequent correction to preserve paragraph breaks in the
  structural chapter/section synopsis inspector. Current source has a focused
  unit test and an 80×24 production PTY for this case; that evidence is not in
  Alpha 104. A later package is required for human acceptance of the fix.
- Current Linux production PTYs pass Shift+Insert and Ctrl+Shift+Insert
  chapter/section creation, but this does not verify Windows Terminal-over-SSH
  transport. Retest the advertised shortcuts in UAT; use the input diagnostic
  above if the host terminal does not deliver Shift+Insert.
- Full sustained outlining acceptance, including novel-scale hierarchy,
  planning metadata, filtering/sorting and bulk editing, is not established.
- Named Outliner views restore columns/widths, presentation sort and saved
  filters. Alpha 102 adds compound conditions and typed custom-metadata query
  predicates. Custom metadata applicability remains scene-only; chapters and
  applicable documents, reusable schemas and broad bulk metadata workflows
  remain incomplete. Changes after Alpha 103 add typed presentation sorting
  and individually named columns for scalar scene custom fields, but neither
  change is in this frozen package; see `DEVELOPMENT_HANDOVER.md` in source.
- Pane, persistence, import and publication human acceptance gates remain
  open. Automated checks do not constitute human acceptance.

## Current post-Alpha 193 regression status — 21 December 2026

- Alpha 193 remains the exact T4 baseline: 1,640 passed, 2 deferred
  recursive-Scene failures, and 5 ignored. Those two failures are not counted
  as passes; recursive Scene hierarchies are outside Beta 1 scope in #120.
- Alpha 194 from `e6098994` is a T2 exploratory snapshot. Its gate ran 27
  production PTY workflows and passed, but two generated summary lines
  incorrectly said 19. The package is immutable; the handover records this
  evidence erratum. Future package evidence derives the test count from the
  gate output and preserves the complete critical-gate log.
- After Alpha 194, Ctrl+Space selection of Section/Chapter containers and
  selected-scene bulk status/planned-word workflows were added to the critical
  gate. The 29-workflow gate passed on the latest test worktree. An earlier
  combined run failed once in the three-pane journey and once in the planned
  word clean-exit check; both pass in focused sequences/repetitions. The cause
  is unclassified, and new terminal/child diagnostics are retained. See
  `/tmp/wide-critical-29-final.log` and the development handover.
- Atomic one-step Undo/Redo of the full 25-Chapter/75-Scene creation batch
  remains an explicit P1 implementation and test gap (Alpha 167-27).
- Human acceptance remains pending for backup/save/discard/quit, pane and
  multi-select workflows; the automated regression results do not close those
  gates. No T4 was run after the `970435f0` baseline.
