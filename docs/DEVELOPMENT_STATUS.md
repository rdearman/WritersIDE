# 22 December 2026 — Alpha UAT 203 packaged; exploratory gate failed

Latest source: `a680152ec01662f5ca9400064cdc3b2872d207cd`. Alpha 203 at
`test-builds/alpha-uat-203-a680152`; `test-builds/current-test` points there.
Release build, generated sample integrity, launch/sample-open/clean-exit,
diagnostic, pane/prefix, relocation and checksums passed. Critical 34-journey
gate stopped at workflow 2 because the app child entered Linux `D` state at
`jbd2_log_wait_commit` before project render; workflow 1 passed. Full T4 was
not run and human acceptance remains pending. The failed gate output is
retained in the immutable package.

## Scrivener import correction — pushed `aa7d8e24`, 22 December 2026

Modern front-matter import now handles direct matter documents and nested
containers without assigning descendants to a flat WIDE matter unit. The
non-interactive `writers-ide import-scrivener <source> <new-destination>`
command runs a resolved default mapping immediately; ambiguous mapping is a
diagnosed nonzero exit and pre-existing destinations remain untouched. Blank
source titles receive an explicit generated title proposal and warning.

Focused evidence: `story-import` 52/52; CLI Scrivener integration 7/7;
production modern import/edit/save/reopen/DOCX PTY 1/1; production legacy
Files/Docs import/save/reopen PTY 1/1 on isolated rerun. A full isolated CLI
pass over the 26 supplied top-level folders imported 24; two contain no
manifest or project files. All 24 inspectable sources retained their
fingerprints and their mapped, normalized word-token counts matched on import.
The private-data-free per-project report is local at
`/tmp/WIDE_Scrivener_collection_import_2026-12-22_final.json`. No full T4 or
human acceptance is claimed. The first legacy PTY attempt transiently failed
at Save-Copy confirmation and passed on immediate rerun; cause is unverified.

Exact pushed source is `aa7d8e24e7f48cc81aac5ee9da87b26ac04a44ce`. Next: update
#53 and package this exact revision. Full T4 remains outstanding and Alpha 202
still records a failed critical close/backup gate.

## Current source follow-up — pushed `134e13bc`

The chronology production PTY additionally verifies Escape cancellation leaves
the prior endpoint unchanged before editing and persisting a new one. That
focused PTY passes 1/1 (about 33 s); the exact failed-backup exit-choice PTY
passes 1/1 (2.48 s) in isolation. Neither isolated pass resolves #124: the
earlier package critical gate failed in that path and the author's
existing-project conflict has not been reproduced. No T4 or human acceptance
claim is made. Alpha 202 remains the latest package; this revision is a
test-only follow-up.

## Alpha UAT 202 — packaged from pushed `3916b896`

`test-builds/alpha-uat-202-3916b89` is the current verified bundle and
`test-builds/current-test/run.sh` launches it. Checksums, release build,
synthetic sample database integrity, startup/sample-open/clean-exit, diagnostic
sidebar, pane regression, prefix regression, relocation and launch smoke passed.
The 34-workflow critical gate failed in the project-close backup workflow;
the failure and diagnostics are retained in the bundle. This is exploratory
UAT only; full T4 and human acceptance are not claimed. The chronology
inspector fix has focused PTY evidence and a companion author retest checklist.

## Chronology inspector correction now in Alpha 202

The fix is pushed in `3916b896`; a dedicated chronology prompt mode prevents
the Close Pane dispatch from swallowing edit keys. Focused evidence: story-app
chronology persistence 1/1, terminal chronology setting/persistence 1/1 and
production chronology PTY 1/1 (32.0 s). The companion retest is
`docs/UAT_ALPHA_202_CHRONOLOGY_RETEST.md`. This is not T4 or human acceptance.

Alpha 201 is `test-builds/alpha-uat-201-3fa46cf`; `current-test` points to it.
Exact pushed source is `3fa46cf883977faee215a79cca5abc6c2fcdb0dd`. The package
contains the split-pane chronology correction: an unsaved manuscript remains
visible in pane 1 while Timeline is open in pane 2 with `remaining 39h`.
Focused chronology unit and production PTY pass (1/1 each); formatting,
strict terminal Clippy, Python syntax and diff checks pass.

The 34-workflow critical production gate failed at
`production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override`:
the PTY did not observe the expected failed-backup choices after the close
command. Alpha 201 is explicitly exploratory; T4 was not run, the P0 project
close/backup blocker remains open and human acceptance is pending. Release
build, synthetic sample integrity, launch/open/clean-exit, diagnostic, pane,
prefix and checksum/relocation checks passed. See package manifest, log and
checklist for exact evidence.

Alpha 198's runnable package was safely retired by the three-package policy
after Alpha 201 verified. Its exact source revision and verification log are
preserved separately at
`test-builds/preserved-uat-data/alpha-uat-198-2e59bfe/evidence/`; writable
project/preferences data remain in the sibling preserved-data directory.

The stale 167-27 note about bulk-generation Undo/Redo has been corrected:
Alpha 201's source PTY does one atomic Ctrl+Z and Ctrl+Y on the full 25×3
batch, reopens the project and verifies all 100 records. Focused run passed
1/1 (11.25 s); author acceptance remains open. The detailed author workflow
for Alpha 201 chronology is in `docs/UAT_ALPHA_201_CHRONOLOGY_RETEST.md`.

# 22 December 2026 — Alpha UAT 200 delivered; exploratory gate failed

Alpha 200 is published at `test-builds/alpha-uat-200-46e8898`; source commit
`46e8898fecca2f8c60d14eb59119f745ea2a07b8`, and `test-builds/current-test`
points to it. It extends the real-terminal chronology journey to verify
flashback, overnight, undated and post-deadline scenes, chronological order,
the 39-hour clock and unchanged manuscript ordering. That PTY passes 1/1;
story-core calendar tests pass 2/2 and story-app chronology persistence/restore
passes 1/1.

The first clean package critical gate passed 4/33 and stopped at the
multi-buffer Save All/conflict exit while its visible exit backup was still
running. The exact workflow passed alone (21.68s); its five-second wait is now
45 seconds for this conflict variant only, with explicit failure-dialogue
assertions retained. The targeted rerun passes 1/1 (21.95s). A later clean gate
attempt stopped before workflow 2 input with the app child in Linux `D` state
at `jbd2_log_wait_commit`; `/proc/pressure/io` was elevated (`avg10=4.91`,
`avg60=23.13`). The allowed exploratory package gate failed at workflow 1 with
`explicit Exit Anyway did not finish cleanly`; exact output is in the package.
Package release build, sample DB integrity, startup/sample-open/clean-exit,
diagnostic, pane and prefix smokes, relocation and checksums passed. The exact
backup-close PTY has four consecutive local passes, but the staged gate is not
green. This does not prove the author's existing-project backup conflict is
resolved. Full T4 was not run; human acceptance remains pending.

# Historical 22 December 2026 — Alpha UAT 198

Alpha 198 at `test-builds/alpha-uat-198-2e59bfe` is current-test. Its source
is pushed commit `2e59bfe44556865c20245decbaba2d0923668dcb`. Package build,
synthetic sample integrity, startup/sample-open/clean-exit, diagnostics, pane
smoke, relocation and checksums passed. The 33-case critical gate is
incomplete: 9 passed, then Character Reference scene-follow/menu navigation
failed. The exact case passed alone once; a prior same-source gate stopped at
the 25×3 generation clean-exit bound, which also passed alone once. Both are
unclassified intermittent failures. T4 was not run; human acceptance is
pending.

# 22 December 2026 — terminal menu input correction

The critical 33-workflow gate stopped at the Character custom-category PTY.
Tracing showed Ctrl+/ delivered as Ctrl+Alt+7 after Escape dismissal. The
terminal normalizer now accepts that alias unless the author explicitly bound
it. Focused key-normalisation unit and actual Character grouping/menu PTYs
pass; the adjacent Character authoring workflow passes. The rest of that gate
has not run on this correction, so no green critical gate is claimed. Alpha
193's T4 source remains `970435f`; its executable bundle has since been
retired by package retention, with author data preserved separately.

# 22 December 2026 — grouped structural duplication Undo/Redo

Pushed `c3b1cf5e` adds one-step guarded
Undo/Redo for a multi-selection made entirely of structural roots. Copied Section/Chapter rows, descendant Scenes
and owned prose documents are grouped; Undo/Redo preserves identities and
refuses after copied prose or placement changes. The base single-subtree
history and schema-73 copied prose snapshots are in `50afada9`.

Verification on `c3b1cf5e`: grouped structural-history storage test, injected
later-copy-failure app test, and actual mixed Section/Chapter/Section Outline
copy/paste + Duplicate + single Ctrl+Z/Ctrl+Y + save/reopen PTY each pass 1/1;
strict affected-crate Clippy passes. Base storage T3 passed 208/208 before
the group follow-up. Full T3 reruns after grouping now pass: `story-storage`
209/209 (216.91 seconds), `story-app` 100/100 (102.12 seconds). Human
acceptance is pending. Multi-selected Scenes and
mixed Scene/structural selections still do not share one Undo step; copy
creation uses per-root transactions with recoverable rollback. No critical
gate, T4 or package has run on the grouped-history working source; Alpha 197
remains the latest package and its critical-gate limitation still applies.
The grouped-history change is committed and pushed; this T3 evidence is
recorded in handover commit `3e7f9fb6` and its follow-up.

The first full storage run after the migration exposed stale migration fixture
expectations and a backup-bound bug excluding schema 73. Both causes were
corrected; the final full storage run is green. Do not describe Alpha 197 as
containing these changes.

# 21 December 2026 — Alpha 193 baseline preserved; critical regression recheck

Alpha 193 remains the immutable human UAT package at
`test-builds/alpha-uat-193-970435f`, built from exact T4 application source
`970435f0342abc20ce8c47900f181affbb50d0fd`; `test-builds/current-test` points
to it. Its T4 record is 1,640 passed, 2 failed (the explicitly deferred
recursive-Scene PTYs), and 5 ignored. The two failures remain failures; T4 is
complete but not green. The five ignored tests are described in the package
regression results.

On current tree `45fc4b917533836ea329a2e08aaf8e6490bf9ebe`, all 19 serial
package-critical production PTY workflows passed. The private three-project
Scrivener import/compile regression also passed fixture checksum and
source-immutability checks; generated EPUBs passed EPUBCheck. Import reports
remain provisional because RTF fidelity warnings and historical-publication
differences require review. No private fixture content or reports were added
to Git.

The exact retired Alpha 89 package path is absent. Its 15 unique preference
and diagnostic files were relocated, checksum-verified, and retained at
`test-builds/preserved-uat-data/retired-uat-preferences-and-diagnostics/`.
This preserves evidence without leaving a directory named as a runnable
Alpha 89 candidate. No application code changed in this checkpoint.

The handover and completion register record the evidence and remaining
human-acceptance/release limitations. Latest pushed checkpoint before this
entry: `c88d0ca6`.

Follow-up import-fidelity harness work at current pre-change tree `6f8dabff`
adds compilation of each imported Scrivener format profile. The three-book
rerun compiled all six stored profile EPUBs; EPUBCheck passed for each. The
historical EPUB comparison remains candidate-only and profile warnings remain
unresolved pending verified source-format mapping. The harness's 27 tests
pass; this adds regression evidence but does not alter the app or its UAT
package.

# 19 December 2026 — Alpha 179 packaged; pane/document context correction

Alpha 179 is verified from `a9963762259d7f10b298526e42405ee6b15830d2` at
`test-builds/alpha-uat-179-a996376`; `current-test` launches it. Isolated
release build, sample integrity, launch/sample-open/clean-exit, diagnostic
sidebar, pane-prefix, forced-termination log flush, relocation and checksum
checks passed. Full T4 and human acceptance remain open. See the package
`UAT-CHECKLIST.md`, `VERIFICATION.md` and `KNOWN-LIMITATIONS.md`.

The latest source correction is pushed as
`5c0a596e69de63e4872fe8bd5a6b793025eaeaf6`. Scene Metadata previously chose the
first Editor pane before honoring the focused Outline selection; an empty
Editor pane could also mask a valid manuscript buffer. Scene IDs now resolve
from stable pane buffer identities, and the shared context resolver skips
editors without a scene. Character Reference and Scene Metadata both use it.
Focused tests pass for the selected-Outline metadata workflow (1/1), linked
metadata pin regression (1/1), nested/shared-origin Grammar workflows (2/2),
Character Reference (1/1), and the resolver unit (1/1). Strict terminal
Clippy, formatting, PTY Python syntax and diff checks pass. This correction is
included in Alpha 179; human acceptance and T4 remain open.

# 18 December 2026 — Alpha 177 pane rendering checkpoint

Alpha 177 is verified at `test-builds/alpha-uat-177-7841f37` from source
`7841f37ed97166d4b8bfbd2bb4d07fea5ce3bb12`; `test-builds/current-test` points
to it. The isolated release build, sample integrity, diagnostic and
sample-open/clean-exit, pane-prefix, relocation and checksum checks passed. The
focused inactive Revision diff renderer test and existing production named
snapshot compare/selective-restore PTY pass (1/1 and 12.91 s); strict terminal
Clippy, formatting and diff checks pass. Full T4 was not run; human acceptance
is pending. See package `VERIFICATION.md`, `KNOWN-LIMITATIONS.md` and
`UAT-CHECKLIST.md`.

Alpha 176's six-view inactive renderer test, Alpha 175's Analytics selection
snapshot, and Alpha 174's Reference Library/Research/Issues/Story Bible retests
remain applicable. This change addresses visible content ownership, not full
interactive parity of every workspace.

This extends the shared inactive renderer so project-backed workspaces remain
visible while another pane receives keyboard input. Analytics selected-passage
snapshots and expansion/result navigation remain pane-owned. Earlier Alpha 174
Reference Library/Research/Issues/Story Bible and Alpha 175 Analytics content
checks remain in scope for human retest. Continue auditing other activity
projections and lifecycle transitions; these render tests do not establish
interactive equivalence or overall pane architecture completion.

## Un-packaged Revision diff correction

Revision diff state is stored per pane, but the common inactive renderer only
showed the snapshot list. It now displays the registered pane's selected
snapshot and diff. The TestBackend regression passes (1/1), as does the
production named-snapshot compare/selective-restore PTY (1/1, 12.91 s). Strict
Clippy, formatting and diff checks pass. Alpha 177 packages this change; human
acceptance and T4 remain open. Checklist: `tools/ALPHA_177_UAT_CHECKLIST.md`.

Alpha 174 package verification (historical): isolated release build, synthetic
database integrity, diagnostic/start/clean-exit, pane-prefix, relocation and
checksum smokes passed. T4 was not run; human acceptance remained pending.

The shared inactive-pane dispatcher now renders pane-owned Reference Library
content and visible project records for Research, Issues and Story Bible instead
of generic placeholders. Reference Library has focused TestBackend and
production split/focus/switch/save/exit PTY coverage (1/1); the three list views
have a focused TestBackend selected-row test (1/1). The first package attempt's
restore smoke timed out during exit backup; an optimized-build reproduction and
clean package retry both passed. This isolated failure is recorded, not hidden.

## 18 December 2026 — Reference Library unfocused pane correction

Confirmed and corrected a further shared-renderer gap: inactive Reference
Library panes displayed placeholder text instead of their pane-owned reference.
The TestBackend state/content regression passes 1/1, and the production
Reference Library split/focus/switch/save/exit PTY passes 1/1 (12.53s). Terminal
Clippy, formatting, PTY script compilation and diff checks pass. No T4 run or
human acceptance is claimed. This source change is newer than Alpha 172; the
next pushed coherent checkpoint should be packaged for author retest.

Alpha 172 is pushed-source `dcae64e42bcc818a19276f06d3d507ab8caf1231` at
`test-builds/alpha-uat-172-dcae64e`; `current-test` points to it. Locked
isolated build, two synthetic sample integrity checks, launch/sample-open/clean-
exit, diagnostics, prefix create/restore and checksum smokes passed. T4 was not
run; human acceptance is pending. The renderer consolidation passed its
focused TestBackend test, production Character authoring/save/reopen PTY
(45.72s), two-editor shared-buffer Grammar PTY (22.56s), and editable
three-pane manuscript/Characters/Scene Metadata PTY (42.50s). Strict terminal
Clippy, formatting and diff checks pass. Broader activity/layout acceptance
remains open; see the handover and Beta 1 completion register.

# 18 December 2026 — Alpha 167 proofreading source-pane identity correction

Pushed `3ff23ee4`. Proofreading source-follow now prefers the activity's
originating author pane when multiple panes share the same scene buffer. The
production Pane 2 Grammar journey applies a correction visible in both panes
and persisted after reopening (1/1, 23.85s); focused unit and existing
Grammar/Outline PTY regressions pass. Formatting, Python syntax, warnings-
denied terminal Clippy and diff checks pass. This is not human acceptance and
does not establish all pane layouts, yellow highlight rendering or stale
finding rebasing after arbitrary edits. See the handover and Alpha 167
reconciliation for outstanding criteria.

# 18 December 2026 — Alpha 167-06/07 stronger linked-inspector regression

Strengthened the production four-pane Editor/Characters/linked Scene Metadata/
Outliner journey for stale-content bleed. It now asserts that Scene Two's
synopsis replaces Scene One in the inspector, and that on returning focus to
Scene One the Scene Two synopsis is absent from the actual Pane 3 rectangle.
The production Linux PTY passes 1/1 (51.83s); PTY Python syntax and
`git diff --check` pass. This is current-source regression evidence, not proof
of the exact Alpha 167 binary and not human acceptance. T4 remains outstanding.

Rechecked the approved Ctrl+Backslash pane-prefix route through the real host
tmux PTY on current source: `WIDE_PTY_MULTIPLEXER_ONLY=tmux cargo test
--offline -p writers-ide-terminal --test pty_smoke
window_prefix_survives_installed_screen_and_tmux_pty_layers -- --exact
--nocapture` passes 1/1 (16.44s). This verifies Linux tmux, not Windows
Terminal-over-SSH or human acceptance.

# 18 December 2026 — UAT-18 populated Save As and first-save instructions

Reran the production Save As journey against the #38 concern that author-owned
project files might be omitted. `save_as_preserves_populated_project_trees_through_the_production_pty`
passes 1/1 (9.17s), checking source and independent copy contents after the
actual File-menu workflow: project identity, prose, attachments, templates,
exports, research, custom files and empty directories. The user-facing
Getting Started and Author Guide wording was corrected: New Project begins in
private temporary storage; first Save creates the permanent copy. Human
acceptance and T4 remain open.

# 18 December 2026 — Alpha 167-04 author workflow guide

Repository review found a brief Getting Started page but no practical manual
for common author workflows. Added `docs/AUTHOR_GUIDE.md` with current project,
outline, pane, reference, linked Scene Metadata, character, Find/Replace,
proofreading and compilation instructions. Linked it from README and Getting
Started. The guide intentionally directs users to menus/command search for
contextual actions and records limitations; it is not a complete
command-by-command manual. Link and diff checks are pending. Human usability
review remains open.

# 18 December 2026 — Alpha 167-01 file-browser focus visibility

The shared terminal file browser previously identified the active region only
with the word “focused”; both regions had the same border. The active
directory-tree or contents region now uses a double-line border while the
inactive region retains a single-line border, so focus is distinguishable
without colour. The focused TestBackend render test checks both focus targets
and passed 1/1. The production Insert Picture PTY now tabs between Contents
and Directory tree and checks the active border glyph before proceeding through
image import and compilation; it passes 1/1 (6.94s). Python syntax, formatting,
strict Clippy and diff checks pass. Alpha 168 and `current-test` predate this
change. Human acceptance and T4 remain open.

# 18 December 2026 — Alpha 167-05 F4 manuscript return from Scene Metadata

Reproduced the reported failure in the production PTY: F4 opened the correct
scene title, but `refresh_following_scene_cards` immediately rewrote the
focused pane's source identity to `scene-card:<id>` because the former linked
Scene Metadata pane still had `follow_context = true`. The pane therefore
continued rendering metadata instead of manuscript prose. Opening a Scene or
structural prose document now clears that reference-follow lifecycle flag.
The focused linked-metadata state test now verifies F4 converts the same pane
to `Workspace::Editor`, source `scene:<id>`, and the correct focused scene.
The production four-pane PTY verifies the visible manuscript prose after F4,
returns the pane to Scene Metadata, creates a separate Outliner, and checks
that inactive pane regions remain distinct; it passes 1/1 (43.27s). Follow-up
for 167-06 also refreshes linked metadata when focus changes between editor
panes. The focused unit test verifies the inspector follows Scene Two opened
in another editor pane, then returns to Scene One when the original editor
pane regains focus. The expanded production PTY creates two scenes and checks
the visible synopsis change across pane focus; it passes 1/1 (43.27s), including
saved synopsis values after reopen. Strict terminal Clippy, format, PTY Python
syntax and diff checks pass. Alpha 168
predates these source corrections. Human acceptance and T4 remain open.

# 18 December 2026 — Alpha 167 four-pane rendering regression

Alpha UAT 168 is packaged at `test-builds/alpha-uat-168-f716d40` from exact
source `f716d40554a9ea542229c0d13db6f990ba0cda2d`; `current-test` points to it.
The isolated offline locked release build, fresh synthetic sample integrity,
launch/sample-open/clean-exit smoke, pane regressions, diagnostic PTY,
relocation and SHA-256 checks passed. T4 was not run and human acceptance is
pending. Alpha 167 remains preserved as an immutable fallback.

Strengthened the production author journey for UAT 167-03/07 to reproduce the
four-pane layout. It creates Editor, Characters, linked Scene Metadata and a
separate Outliner, explicitly focuses Pane 4 before changing its view, returns
focus to the manuscript, and checks each numbered pane's actual terminal
rectangle. The unfocused dossier, metadata inspector and Outliner remain
visible; unique Outliner empty-state text does not appear inside the metadata
rectangle. The exact Linux PTY passes 1/1 (30.06s). The first attempt failed
because the test did not focus newly split Pane 4 before switching its view;
captured output showed Pane 2 changed instead. Explicitly focusing Pane 4
corrected the test sequence; this was not an application defect. Current
source did not reproduce 167-03/07, but Alpha 167 binary inclusion and human
acceptance remain unverified. No T4 was run.

# 18 December 2026 — Project Discard preserves external attachments/templates

`ProjectStore::discard_project_changes` previously restored every file in the
explicit-save manifest, including author-owned attachments and templates with
no storage-level working revision. A focused regression reproduced the
overwrite: external edits and additions were replaced by the saved baseline.
Discard now restores managed manuscript state while retaining current
`attachments/` and `templates/` paths; the storage test verifies edits,
additions and deletions survive while unsaved manuscript structure is
discarded. The production Save/Discard/reopen PTY also changes an attachment
externally during the discard workflow and verifies the bytes survive. Tests:
`cargo test --offline -p story-storage project_save::tests -- --nocapture`
(16/16), and
`cargo test --offline -p writers-ide-terminal --test pty_smoke project_save_from_scratch_and_discard_after_autosave_preserve_explicit_state_through_reopen -- --exact --nocapture`
(1/1). Storage and terminal all-target Clippy with `-D warnings`, formatting,
Python syntax and diff checks pass. Linux tmux prefix PTY passes outside the
sandbox (1/1, 16.41s). This does not claim T4 or human acceptance. The visible
Discard message now says attachments/templates are retained; that transient
message is not asserted in the PTY because exit can precede a redraw. A
focused explicit-save divergence/indicator follow-up remains under #38/#70.

# 18 December 2026 — 64 KiB production rendering latency correction

Pushed implementation `489200a2` replaces a per-line full-projection scan in
editor rendering with a source-range lookup for block-quote detection. The
production Linux PTY now seeds 65,542 bytes and exercises 60 visible edit /
backspace cycles plus 60 independently rendered navigation events. On the
release-profile binary, p95 edit input-to-visible output is 28.6 ms, draw is
10.3 ms; navigation event-to-render is 34.4 ms, draw is 17.8 ms, handler is
17.1 ms. This is synthetic local PTY evidence, not sustained human, SSH or
Windows Terminal acceptance. Debug-profile p95 was 220.3 ms visible edit and
125.6 ms draw, so profile matters.

The probe now waits for changes in the reconstructed screen because terminal
diff output may contain only the changed cell; it also waits for an output
update after each navigation input instead of queuing a fixed burst. The full
release-profile PTY passes 1/1 (9.32 s). The existing block-quote rendered and
persistence unit test passes; strict terminal Clippy, formatting, PTY Python
syntax and diff checks pass. The first optimized build hit a stale local
November `story-core` `.rmeta`; removing that single generated cache file set
forced a rebuild, after which optimized build and PTY passed. This was local
build-cache state, not a source change. Full T4 and human acceptance remain
open. Alpha 167 is still the latest immutable package and does not contain
this correction.

# 18 December 2026 — Character Reference workflow correction

A focused #121 author journey, fixed and pushed in `68496fbe`, exposed two real interface defects: Character
Reference existed in command registration but was absent from View, and the
linked pane duplicated reciprocal relationship entries because its storage
query includes incoming and outgoing edges. The correction exposes the command
for an open manuscript Scene and renders each directional relationship once.
The production PTY opens the View command, verifies both directions, proves
typing stays in the manuscript pane, changes to another Scene and verifies the
linked cast follows, then saves/reopens and checks both scene prose and
relationship records. It passes 1/1 (14.00s); strict terminal Clippy, format,
Python syntax and diff checks pass. The existing empty-cast character
authoring/matrix/save-reopen journey also passes on current source `e237a331`
(1/1, 43.76s). This change is not in Alpha 167; human acceptance remains open.
The prior Alpha 167 package and T4 status follow.

# 18 December 2026 — Alpha 167 / current Beta 1 checkpoint

Alpha UAT 167 is the latest immutable exploratory package, built from exact
pushed revision `d3af1f166fdd42d74a13ce00fd282eec19faa412` at
`test-builds/alpha-uat-167-d3af1f1`; `current-test` launches it. Release build,
sample integrity, launcher/sample-open/clean-exit, diagnostic sidebar, pane
smoke, relocation and SHA-256 checks passed. Full T4 was not run and human
acceptance is pending. The package contains B33 direct Scene↔Section/Chapter
conversion and the Alpha 166 hierarchy corrections.

Focused tests since the earlier T4 failure include direct B33 conversion,
three-pane editable Character/Scene Metadata persistence, four historical T4
failure rechecks (live counts, Keybinding Manager, SIGHUP recovery and Unicode
review), and two Analysis PTYs (exact-source drill-down and heading hierarchy);
all passed individually. This does not constitute T4. See
`docs/DEVELOPMENT_HANDOVER.md` and `docs/BETA1_COMPLETION_REGISTER.md` for exact
commands, package evidence, outstanding work and human acceptance gates.

# 18 December 2026 — Alpha 165 targeted current-source follow-up

Latest pushed revision: `6e5fc82b0a08e016506908f74f9c0a1b410f51f4`.
Alpha 165 is built from that exact commit and `current-test` points to it.
Package build, smoke, integrity and checksum evidence is in its
`VERIFICATION.md`; complete T4 and human acceptance remain open.

Four previously failing cases from T4 at `17aeea1c` were individually rerun
against current source and pass: selected-passage analysis (1/1, 11.60s),
long-document cursor/resize (1/1, 16.42s), fiction project creation and
reopen/edit/save/compile (1/1, 19.33s), and semantic image/table report (1/1,
6.94s). These focused passes do not change the historical T4 result. The
recursive-Scene PTY is deferred with B34 under #120 and was not altered.

The retained Analysis production PTY group passes 12/12 in 157.92s when the
recursive-Scene-parent report is excluded as deferred B34. The group covers
inclusion, headings, passage analysis, readability, semantic images/tables,
issue state, character events/conflicts, metadata, research, scene purpose
and plots. Independent reference-data comparison and human acceptance remain.

Issue #43's Replace All production PTY now verifies the actual rendered result:
the panel fields disappear, updated prose is visible, Undo restores the
original and save/reopen preserves it. Exact test passes 1/1 (11.52s). No
product behavior changed; the author-facing closure requirement remains open
for human retest.

The real production pane-prefix test also passes through the installed Screen
and tmux wrappers (1/1, 66.33s). This verifies Linux multiplexer handling only;
Windows Terminal-over-SSH and human acceptance remain open.

The latest #105 comment check found no new author UAT findings after the
current package evidence. Next development continues from the retained Beta 1
register; use targeted verification and keep author acceptance gates open.

# 18 December 2026 — Production PTY reopen/view-menu harness correction

The fiction project reopen test was redundantly opening a second file browser
after the test process had already launched with the saved project. It then
matched stale editor text and sent subsequent input while the browser modal was
active. The journey now verifies the second-process reopen directly, continues
editing and checks save/reopen/compiler effects. The View menu PTY now selects
the visible presentation command and checks the corresponding pane title.
No application code changed.

Focused production PTYs pass: project create/reopen/edit/save (1/1, 19.27s),
Outline Tree/Scene Cards switching (1/1, 4.28s), and Switch View outside Editor
(1/1, 9.48s). PTY Python syntax passes. The historical T4 at `17aeea1c` remains
failed/incomplete (213 passed, 25 failed, 1 ignored); no T4 or human acceptance
is claimed. Continue focused failure isolation.

# 14 December 2026 — Alpha UAT 129 bounded corrective checkpoint

Alpha 129's bounded changes and targeted evidence are summarized in `docs/DEVELOPMENT_HANDOVER.md` and `tools/ALPHA_129_UAT_CHECKLIST.md`. The production PTY created 25 Chapters with three Scenes apiece from the Outline bulk dialogue and copied a populated outline subtree through Ctrl+C/Ctrl+V, then verified persisted structure/prose after reopening. Focused tests cover the current editor/publication/UI changes; full T4 was not run. Known incomplete acceptance: P0 128-004 subtree type conversion, P1 128-009 selection split/merge, partial rendered match-highlight and analytics interactions, and human UAT. This is an exploratory package only.

# 14 December 2026 — Alpha UAT 128 semantic formatting controls

The Format menu now exposes Underline, Strikethrough and Block Quote commands.
Underline and Strikethrough toggle semantic inline formatting; Block Quote
toggles quoted paragraph prefixes while retaining line content. A focused
terminal application UI test verifies underline, crossed-out and italic Ratatui
attributes, menu exposure, toggling off, and persistence through save/reopen.
It includes unsupported HTML source to verify fallback rendering. Targeted
story-document projection and existing semantic-format tests pass. No new PTY
test or full T4 was run. Human acceptance remains outstanding; Alpha 128 is
exploratory. Source commit: `bb1c3c4927ae3302b790c179e8849dd85c496f78`.
Package: `test-builds/alpha-uat-128-bb1c3c4`; `test-builds/current-test`
points to it. The isolated release build, sample integrity, checksum and
launcher smoke passed; full T4 remains unrun.

# Previous checkpoint — Alpha UAT 127 pasted-source formatting correction

The latest Alpha 125 report concerns pasted/imported prose with other
unsupported syntax. In addition to Alpha 126's legacy-preference default
correction, the document projection now retains unsupported source syntax while
rendering supported inline Bold/Italic spans and preserving source mappings.
`story-document` passes 46/46, focused terminal formatting tests pass, and the
production PTY verifies both commands emit SGR styling, hide Markdown
delimiters and save the expected canonical Markdown. A separate terminal PTY
injects bracketed desktop paste containing Bold/Italic Markdown, entity and
table syntax and checks rendered SGR, delimiters and persisted source. Strict
Clippy, formatting, Python syntax and diff checks pass. The correction is committed/pushed as
`bdf9378` and packaged in Alpha UAT 127 at
`test-builds/alpha-uat-127-bdf9378`; `current-test` points there. Checksums,
isolated release build, sample DB integrity and package launch/pane/diagnostic
smokes pass. No T4 or human acceptance is claimed. Safe retention removed Alpha
124 after preserving its author data and removed inspected cache-only Alpha 89;
Alpha 125–127 remain.

# 14 December 2026 — Alpha 126 formatting correction

Pushed `e92ea01288649a0ff909e9a86a5a0a8936da599a` corrects legacy editor
preference files that omitted `rendered_markdown`: formatted Word Processor
view now defaults to enabled, while explicitly saved Source view remains
available. Focused unit/UI tests verify hidden delimiters and rendered Bold /
Italic terminal attributes; a production PTY verifies the old preference-file
shape. Strict terminal Clippy and formatting pass. Exploratory Alpha UAT 126
is packaged from that exact revision; `current-test` points to it. Package
smokes and integrity checks pass; full T4 and human retesting remain open.
Latest #105 follow-ups on Underline/Strikethrough menu availability and Org
block quotes remain outstanding.

# 18 December 2026 — pane-local editor viewport correction

Committed as `86a5427147d1a24260e051b2de00bb28ae2e3248`, the terminal renderer
now takes cursor and scroll from the focused pane's own state, updates that
pane's viewport dimensions on split/terminal changes, and preserves nearby
text context when a wider viewport moves the caret above the previous offset.
This fixes the current production viewport restore/resize workflow without a
global T4 rerun.

Verification: production PTY
`cargo test -p writers-ide-terminal --test pty_smoke editor_cursor_scrolls_a_long_document_and_tracks_terminal_resizes_in_a_real_pty -- --nocapture`
passes 1/1 (16.20s); focused independent-view scroll tests pass 2/2; strict
terminal Clippy, workspace fmt, PTY Python syntax and diff checks pass. T4 and
human Windows Terminal/SSH/tmux acceptance remain open. Next: push the commit
and continue focused investigation of the remaining PTY failures in
`/tmp/wide-beta1-t4-17aeea1c.log`.

# 14 December 2026 — Beta 1 scope #120 checkpoint

Issue #120 now controls Beta 1 implementation: deferred requirements are not
active work, while subtree promotion/demotion with descendant type conversion
is mandatory. New Scratch requests reuse one shared unnamed buffer identity;
closing it clears in place after explicit discard, preserving any pane that
shares that identity. Targeted tests pass (2 unit, 1 production PTY); formatting,
PTY harness syntax and diff checks pass. Legacy UUID recovery buffers remain
preserved. Human acceptance and full T4 are outstanding; Alpha 124 remains the
latest package. Continue retained Beta 1 workflows, prioritising B33 and other
current authoring defects.

# 14 December 2026 — Alpha UAT 124 delivery checkpoint

Alpha 124 is packaged from pushed commit
`5e0605447dbb81bd0c2323edb89cb5621232f99f` at
`test-builds/alpha-uat-124-5e06054`; `current-test` points to it. GitHub
connector review confirms today's #105 findings: Chapter→Scene conversion
cancellation, multiple/hidden scratch buffers instead of one shared scratch,
and missing per-Book Quick Compile defaults/output. They remain outstanding
and are in the candidate checklist.

The three previously outstanding targeted PTY failures were rerun after
correcting Scene movement to select the first adjacent valid container; all
three pass. Full T4 is intentionally not being rerun for this alpha. The last
T4 on `78c8e0b` remains failed: 175 passed, 18 failed, 1 ignored. Alpha 124
records this limitation; package integrity and launch smoke checks passed.
Human acceptance remains open. See the latest Alpha 124 section in
`DEVELOPMENT_HANDOVER.md` and package `KNOWN-LIMITATIONS.md`.

# Earlier 14 December 2026 — Alpha UAT 124 T4 preflight corrections

The first full T4 attempt against `585b5ba` reached terminal unit tests and
reported 11 failures (760 passed, 11 failed, 4 ignored); the PTY phase did not
start. The failures exposed real outline defects: new Chapter insertion under a
selected Chapter, mixed-order Chapter movement, navigation-default dispatch,
destination reveal and duplicate unplaced Scene rows. Related stale test
assumptions involved hidden owner-prose rows, contextual menu visibility and
pane-local state; generated keybinding references were out of date.

These corrections now pass focused regressions, including visible/persisted
Chapter creation and movement, mixed Scene/Chapter order, insertion of Sections
under valid structural parents, cross-parent Scene move destination reveal,
pane-local outline selection, menu visibility, and the generated keybinding
reference. Creating a Chapter from a Scene now keeps Scenes leaf-level for
Beta 1. Recursive Scene support remains present but is not an acceptance
requirement. Full T4 is being rerun on the next exact committed revision before
Alpha 124 packaging; no full-suite pass or human acceptance is claimed yet.

# 14 December 2026 — recursive cross-parent Scene movement

The working tree now moves a selected Scene across an outline-container
boundary when no sibling remains in its current mixed parent. It reuses the
validated Book/Section/Chapter/Scene move services, prevents destinations in
the moved Scene's own subtree, reveals the destination and retains pane-local
selection. Same-parent mixed sibling reordering is unchanged.

Targeted production PTYs pass: Scene-parent mixed order and boundary roundtrip
3/3; Scene movement between Chapter/Section parents 1/1; structural mixed
Earlier/Later 2/2; Section/Chapter crossing 1/1; populated-Part Chapter
movement 1/1. Warnings-denied terminal Clippy, `cargo fmt --all -- --check`,
PTY Python syntax and `git diff --check` pass. Full T3/T4 and author acceptance
are outstanding. Alpha UAT 123 (`ed880e3`) predates this working change.

Next: commit and push this correction with #111/#114 evidence, then continue
the outstanding Beta 1 authoring work. No human acceptance is inferred from
these tests.

## 14 December 2026 — recursive custom-metadata filters

Pushed `2123332` fixes saved owner-scoped metadata queries through nested
Scene/structural hierarchies. The production Outline PTY first reproduced the
omitted nested match, then passed with the mixed-parent ancestry query and
save/reopen checks. Storage T3: 187/187; targeted production PTY: 1/1; strict
storage/terminal Clippy, formatting and diff checks pass. Human retest and T4
remain open. Alpha UAT 122 is verified from `70f09c4` and predates this fix;
it remains the latest package and `current-test` target.

## 14 December 2026 — Alpha 122 and populated-Part movement regression

Alpha UAT 122 is built from pushed commit `70f09c4` and verified at
`test-builds/alpha-uat-122-70f09c4`; it is an exploratory package, not a full
T4 release candidate. Build, synthetic sample integrity, startup/open/clean
exit, diagnostic and pane-prefix package smokes passed; `current-test` points
to this package. The latest relevant GitHub issue comments were checked.

A new production PTY now reproduces the #111 UAT layout exactly: move a
populated Chapter Thirteen from Part One to the beginning of populated Part
Two (Chapters Fourteen through Twenty), verify the visible subtree and
selection, reverse the move, save/quit/reopen, and verify persisted parentage,
ordering and prose. It passes 1/1. Terminal all-target Clippy with warnings
denied, formatting, PTY harness syntax and diff checks pass. Human acceptance
and full T4 remain open. Alpha 89's incomplete residual bundle was removed
only after confirming its sole LibreOffice profile matched the separately
preserved SHA-256 copy; other unmanaged/historical UAT evidence was not
deleted.

## 14 December 2026 — recursive word budgets and Scene-level author workflow

Pushed `68492ba` fixes allocation recursion through Scene owners and keeps
recursive descendant rows in the Analysis Word budgets subsection. Storage
T3 187/187, focused storage tests 4/4, report unit 1/1, recursive Analysis PTY
1/1, and strict affected-crate Clippy pass. A follow-up in the working tree
extends the production word-budget PTY to set a manual Scene target via the
Outline interface and verify nested Scene and sibling residual allocations,
including persistence and Manual/Calculated modes after reopen. This PTY
passes 1/1 (44.47 s), terminal all-target Clippy, formatting, PTY syntax and
diff checks pass. Follow-up is not committed yet. No T4 or human acceptance.
Issues #105/#102/#114 and related current issue comments were checked; no newer
author requirement found. #119 remains explicitly V2.0/deferred.

## Current checkpoint — 14 December 2026

Latest pushed revision: `0436dc8`. Scrivener import now resolves mapped
manuscript parents to Book, structural nodes or Scenes and assigns mixed
siblings from one ordering sequence. The approved hierarchy validator permits
direct Book Scenes and recursive Section/Chapter/Scene nesting. The new app
integration test verifies Scene → Section → Chapter → Scene plus a Scene
sibling, compiled order and persisted identities after reopen.

Verification: `story-app` 92/92, `story-import` 47/47, existing production
Scrivener import PTY 1/1 (30.96 s), warnings-denied Clippy for
import/app/terminal, formatting, Python syntax and diff checks. The prior
`3321286` #114 recursive Scene-root archive/restore correction passed storage
186/186 and its menu-driven recovery PTY 1/1. No full T4, UAT package or human
acceptance is claimed.

Latest checks of #105, #109, #111, #112, #114, #115, #102 and #53 found no
newer author clarifications beyond the current notes. Preserve `.serena/`,
`UAT/`, and Python cache directories.

On `8b8d101`, storage T3 passes 178/178. The focused regression proves nested Scene duplicates preserve
their Scene parent, mixed order, Book-level placement and reopen integrity;
production PTY duplicates a selected nested Scene and confirms visible and
persisted results. The existing chapter-based duplicate PTY passes. Strict
warnings-denied Clippy, formatting, PTY syntax and diff checks pass. Full T4
and human acceptance remain open. Next #114 action: implement full subtree
duplication for Scene parents and structural subtrees containing descendants
under Scenes; current fix covers placement only.

## 14 December 2026 — word-budget recovery author workflow

The existing production terminal word-budget workflow passes against the
current source (1/1): author sets a Book target, applies a manual Chapter
override, confirms deterministic residual allocation, saves, and reopens to
verify the persisted 52,000-word reconciliation. The affected storage T3 also
passes 172/172. Human UAT and full workspace T4 remain open.

## 14 December 2026 — storage T3 checkpoint

After the subtree archive/restore/redo budget correction, the full affected
`story-storage` crate regression passes 172/172 on `ac4fabb` (111.38 s).
No full workspace T4 was run. Human acceptance remains open, and #114's
arbitrary recursive hierarchy is still incomplete.

## 14 December 2026 — budget recalculation on redo

Completed the recoverable subtree budget lifecycle in #105: redoing an
archive now recalculates the former parent's allocation in the same
transaction, restoring the remaining active siblings' budget. The regression
archives, restores, then redoes a populated Section subtree and checks the
sibling allocation changes 100 → 50 → 100 while the subtree prose remains
available. Focused storage test passes (1/1), strict storage Clippy,
formatting and diff checks pass. Human budget acceptance and full T4 remain
open.

## 14 December 2026 — pushed subtree budget recovery `b6a5d58`

Extended #105 budget recalculation to populated structural subtree archive and
restore. Archiving a Section containing a Chapter and Scene now reallocates
the Book target to remaining active Sections; restoring the subtree restores
the equal distribution without changing the Scene identity or prose. Focused
storage tests pass alongside the existing populated-subtree recovery test,
warnings-denied storage Clippy, formatting and diff checks. This follow-up is
not yet committed at this point. Human acceptance and full T4 remain open.

## 14 December 2026 — pushed structural budget lifecycle fix `715ef97`

Extended the #105 word-budget lifecycle fix to recoverable empty Section/
Chapter removal and restoration. The parent budget is recalculated within the
same transaction, and editing a Scene target through the complete Scene
record now marks a changed value Manual, preserves its mode when unrelated
metadata changes, and redistributes siblings. Storage T3 passes 171/171 after
the first run exposed a real stale-mode bug in `update_scene`; its exact
regression now passes. Strict storage Clippy, formatting and diff checks pass.
No full T4 or human acceptance is claimed.

## 14 December 2026 — pushed word-budget recovery correction `2dfba07`

Closing the word-budget lifecycle gap under #105: recoverable Scene archival
and restoration now recalculate the Book/parent allocation in the same SQLite
transaction. A storage regression allocates 101 words across two Book-level
Scenes (51/50), archives one and verifies the remaining Scene receives 101,
then restores it and verifies deterministic 51/50 allocation. The existing
52,000-word manual-override/residual-allocation test also passes. Affected
crate Clippy with warnings denied, formatting and diff checks pass. Human
acceptance and broader Beta regression remain open.

## 14 December 2026 — pushed cross-parent movement checkpoint `9264ee8`

Extended #111 boundary movement: when the selected structural item is at the
edge of its current parent, Move Earlier/Later can now enter an adjacent empty
Section/Chapter container. Moving down inserts as its first child; moving up
from an empty container returns the item to the previous container's end. A
production PTY starts with a Chapter and child Scene, moves the Chapter from a
populated Part into an empty Part, reverses it, then verifies final persisted
parent identities and unchanged prose after save/reopen. Focused movement PTYs
(2/2), the chapter boundary unit (1/1), strict terminal Clippy, formatting,
Python harness syntax and diff checks pass. Human acceptance, full T4 and the
broader #114 arbitrary-parent matrix remain open.

## 14 December 2026 — structural items follow mixed sibling order

Section/Chapter Move Earlier/Later now uses the same stored mixed-sibling
sequence as Scene movement. A structural item can move past an adjacent Scene
without changing parentage; existing cross-parent movement is used only when
there is no sibling in that direction. The command availability check includes
these mixed siblings, so a valid move is not disabled because no same-type
structural neighbor exists. Production PTYs pass for direct Book Scene/Section
reordering, mixed Section/Chapter ordering, and existing cross-parent Scene,
Section and Chapter moves. Warnings-denied terminal Clippy, formatting, PTY
harness syntax and diff checks pass. No full T4; human acceptance remains open.

## 14 December 2026 — mixed sibling movement and root placement

Extended the #114/#111 hierarchy correction. Move Earlier/Later for a placed
Scene now reorders against the shared stored positions of Scene and structural
siblings, including direct Book-root Scenes, instead of separate Scene or
structural counts. At sibling boundaries, existing cross-parent movement is
retained. Move To now appends a moved structural branch after the destination's
full mixed sibling list, and expands a collapsed destination in Outline so the
selected branch remains visible. Production PTYs verify direct Book Scene ↔
Section ordering, Chapter Move To after existing mixed Book siblings, and
cross-parent scene movement into a collapsed destination; focused movement
unit passes. Warnings-denied terminal Clippy, formatting, Python harness syntax
and diff checks pass. Human acceptance and full T4 remain open.

## 14 December 2026 — Move To offers recursive structural destinations

Extended Outline > Move To for Section/Chapter branches to offer every active
structural container in hierarchy order, including destinations under collapsed
branches. Self and descendant destinations remain excluded, and the storage
service remains authoritative for hierarchy validation and cycle prevention.
After a move, the destination ancestors are expanded in the focused Outline so
the moved selection remains visible. A regression covers moving a populated
Chapter into another Chapter, preserving its Scene and prose, and reopening the
collapsed destination. Targeted unit and production PTY tests pass (1/1 each);
warnings-denied terminal Clippy, formatting, PTY harness syntax and diff checks
pass. This is partial #114/#111 progress; Scene-as-parent remains unsupported,
and human UAT/full T4 remain open.

## 14 December 2026 — recursive structural container support (#114)

Current source adds schema migration 64, removing type-based parent restrictions
between structural containers and permitting a placed Scene under any active
structural item. Structural creation, batch creation, movement, conversion,
subtree duplication, template export, scene restoration and continuous-manuscript
assembly now use the recursive structural hierarchy. The Outliner New Chapter
command creates beneath a selected Chapter as well as a Section. Storage tests
pass 169/169; application tests pass 90/90; focused terminal insertion unit and
production PTY pass; formatting and Python harness syntax pass. This is only a
partial implementation of #114: Scenes remain leaf items and cannot own
structural or Scene children. Human acceptance and full T4 remain open.

An additional Book-root Scene insertion guard resolves parent identity from the
focused view instead of allowing stale Scene Cards selection to override a
selected Book row in Outline. Its focused regression and the existing
production Book-root insertion/movement/collapse PTY pass. This addresses the
parent-routing class without claiming Scene-as-parent support.

## 13 December 2026 — Alpha 121 container-owned prose presentation

Active Section/Chapter body prose remains stored and edited in its existing
stable content-unit buffer, but now appears through its owning structural row
instead of a duplicate `Chapter prose`/`Section prose` row. Owner rows disclose
`own prose` and its inclusion state; Enter opens the container view. The Outline
menu retains recoverable **Move Own Prose to Removed…**, and restore selects
the owner again. Returning from SectionBody editing maps selection to its
Section. Production PTY verifies visible hierarchy, Section and Chapter prose
access, Escape return, recoverable action, and saved/reopened/compiled prose
and child Scene. Targeted prose unit tests (24/24), focused inclusion/render/
Escape units (3/3), focused section-removal units (3/3), new production PTY
(1/1), non-fiction section-removal PTYs (2/2), and the affected Outline unit
group (58/58) pass. An initial run caught an obsolete `[excluded]` rendering
expectation and an Outline selection assumption in two non-fiction PTYs; the
tests now assert consolidated owner-row behavior and pass. Formatting,
warnings-denied terminal Clippy, PTY Python syntax and diff checks pass. Human
acceptance, T4 and UAT remain outstanding.

The existing production character-participation workflow now cycles one
assignment through Major, Minor, Off-camera, Mentioned, POV and back to Major,
asserting the complete visible labels and explicitly rejecting the ambiguous
`[P]` abbreviation. This is automated regression evidence for UAT 104-008;
the focused PTY passed 1/1. No production behavior change was needed because
the picker already uses the shared `POV` label. Human acceptance remains open.

## 13 December 2026 — close external reference from File menu

Added contextual File > Close External Reference using the existing safe
buffer-close command path. It appears only with an external read-only buffer
focused and closes that buffer without closing the pane; unrelated buffers
are protected. Focused menu test and production two-reference PTY pass (1/1,
142.47 s), including unchanged manuscript sibling. Formatting and strict
terminal Clippy pass. Human acceptance remains open; no T4 or package claimed.

## 13 December 2026 — external reference directory behavior

Open Text File now remembers the parent directory after a successful read-only
open and reuses it on subsequent opens. If the directory has disappeared,
the browser safely falls back to home. This session-level preference survives
project switches but is not persisted across application restarts. Focused
unit assertions pass; the two-reference production PTY passes 1/1 (138.20 s).
Formatting, strict terminal Clippy, PTY syntax and diff checks pass. A nested
path-entry PTY attempt was inconclusive because the harness did not complete
the F3 dialog; do not count that as product evidence. Human UAT is open.

## 13 December 2026 — dirty scratch and save/quit correction

The production pane-buffer PTY now covers the Alpha 121 Save Project → Quit
case with pristine scratch and read-only external panes, and separately covers
dirty scratch text: Save Project does not absorb it, Quit names it as separate
unsaved work, Cancel preserves it, and explicit discard is required. PTY
passed 1/1 (129.77 s); the focused quit-state unit passed 1/1. Formatting,
warnings-denied terminal Clippy, Python PTY syntax, and diff checks passed.
No full T4 or new package is claimed. Human Windows Terminal/SSH acceptance
remains open; latest #105 comments were checked.

The same PTY journey now covers the Alpha 121 wrong-target report using two
synthetic external files: opening the second from Pane 2 replaces Pane 2,
leaves Pane 1's manuscript unchanged and creates no pane; cross-pane copy,
save and reopen also pass. Targeted PTY passed 1/1 (137.76 s). This is Linux
PTY verification; author-side Windows Terminal/SSH acceptance remains open.

## 13 December 2026 — latest Alpha 121 corrective work

Current source includes an external-text file-browser origin PaneId guard and
production PTY coverage for explicit File > Save Project followed immediately
by a clean Quit. The PTY preserves independent manuscript/Outline panes,
pristine scratch and read-only external references, and asserts no second save
prompt or dirty indicator. Targeted workflow passed (1/1, 100.47 s); focused
external routing unit (1/1), terminal strict Clippy, formatting, PTY syntax
and diff checks pass. No full T4 or package is claimed. The latest
human-reported wrong-pane file-selection behavior has not been reproduced in
the Windows Terminal/SSH environment and remains an acceptance gate.

## 13 December 2026 — current verified checkpoint

Latest pushed source: `cc41f114fb3415d7f536cf291dade0c8397a09c2`.
Full serial T4 passed on this exact revision: 1,445 passed, 0 failed, 5
ignored; all 180 production PTYs passed, with one protected local manuscript
fixture intentionally ignored. Log: `/tmp/wide-t4-cc41f11.log`. Formatting
and warnings-denied terminal Clippy passed. Human acceptance remains open.
The Search → Scene Cards → Outline author workflow now preserves the matched
item selection. Continue the approved Beta 1 backlog; do not treat this test
checkpoint as goal completion.

The Alpha 121 pristine-scratch concern was checked through the production
pane-buffer PTY: an empty split scratch buffer did not display `buffers
UNSAVED`, and saving the edited manuscript cleared its dirty indicator. The
focused journey passed (1/1, 91.93 s); no Linux PTY product defect reproduced.
Human terminal acceptance remains distinct.

UAT 104-015 is implemented as **Unwrap Paragraph** in the Format menu,
preserving the historical command ID for user keymaps. It joins imported soft
wraps while retaining paragraph boundaries, explicit Markdown breaks,
structural blocks and words. Focused unit tests and the production Format-menu
PTY pass; the PTY verifies save/reopen and rendered indentation. Strict
terminal Clippy, formatting and Python PTY syntax checks pass. This increment
has not received a full T4 rerun or human acceptance.

## 13 December 2026 — T4 terminal unit failure classified (historical)

The full regression on `4236336e0f9f9868e91fa6eb4022c4249887e0b8` reached
the terminal unit suite and stopped at one invalid test setup. That test tried
to make an obsolete global workspace mirror stale by assigning
`state.workspace = Editor`; `AppState` now dereferences this field to the
focused pane, so the setup actually changed the pane. The focused test now
checks the real Cards-to-Outline command transition and passes. This is a test
correction, not a product defect. T4 did not reach the production PTY suite;
rerun the full gate on the next committed revision. Full log:
`/tmp/wide-t4-4236336-unsandboxed.log`.

## 13 December 2026 — PTY checks wait for visible author state

Two more T4 failures were traced to acceptance-check defects, not application behavior. Dirty Find navigated to and rendered the target scene; the test stopped because it expected the internal scope token `all` while the screen says `All scenes`. It now uses the documented terminal-safe F4 scope cycle and checks the rendered label, then completes save/quit/reopen assertions (PTY passes). Unicode activity Escape did close its temporary pane, but the test considered an intermediate full-screen clear sufficient evidence and immediately sampled an empty frame while the application was still running. It now waits until Pane 1 · Editor is rendered/focused before asserting Pane 2 is absent; the production PTY passes. No functional assertions were removed. These are targeted test corrections; the full T4 baseline remains the failing exact revision and requires a later integrated rerun.

## 13 December 2026 — plotline membership preservation

The previously failing production PTY `selected_scenes_share_plotline_membership_through_the_production_pty` reproduced a storage error. A selected scene already had one plotline at 60% explicit word attribution under Overlap; bulk membership editing rejected the unchanged membership because it revalidated that valid pre-existing allocation as a complete 100% AuthorShares allocation. `set_scene_plotline_membership` now skips writes/validation for unchanged membership, preserving the role and share; changed memberships retain existing validation. Storage regression and full production PTY (visible chooser, two selected scenes, save, clean exit, reopen and verify both associations plus untouched third scene) pass. Formatting, Python harness syntax, diff checks and warnings-denied Clippy for story-storage and terminal pass. This is a targeted fix, not a complete T4 rerun; full T4 on 5db75b4 remains failed (151/29/1) and the outstanding list is below.

## 13 December 2026 — T4 failure triage and focused-pane correction

Full T4 was executed on exact committed revision `5db75b43d5890e7aadeaabe97755276e979af0d5`. Formatting and strict workspace Clippy passed. Workspace tests passed except production PTY: 151 passed, 29 failed, 1 ignored (approximately 59m 48s). The complete log is `/tmp/wide-t4-5db75b4-unsandboxed.log`; this is not a passing T4.

Confirmed corrections since that run: (1) registered command labels and `view.cards` toggle routing now use the focused pane workspace rather than a stale `AppState.workspace` mirror; unit coverage reproduces the stale-mirror case. (2) Delete from a selected Scene Cards chapter now switches that same focused pane to Outline before invoking recoverable removal; focused unit test passes. (3) Pane-local outline selection is used for Delete and structural-removal validation. (4) PTY assumptions were updated where rendered evidence showed current behavior: Book root replaces the former Top level label; planning fixture now uses the manual-target API; Scene Cards assertions check the unified per-item cards rather than the superseded Included/Excluded groups. Targeted chapter-removal PTYs (3), duplication PTYs (3), sorting PTYs (2), Move To PTY (1), planning-columns PTY (1), and last-Scene-Cards-pane workflow (1) pass.

The 29 T4 failures remain open pending targeted diagnosis: `cancelling_populated_chapter_removal_preserves_hierarchy_and_prose_in_a_real_pty`, `continuous_outline_edits_ordered_source_buffers_and_explicitly_switches_to_outline`, `delayed_and_missing_cursor_reports_do_not_terminate_on_workspace_resize`, `escape_dismisses_unicode_activity_and_returns_to_author_pane_through_production_pty`, `first_run_tutorial_navigation_and_resume_work_through_a_real_pty`, `last_scene_cards_pane_can_return_to_interactive_outline_in_a_real_pty` (now passes after current expectation corrections), `outline_duplicate_copies_a_structural_branch_through_the_production_pty`, `outline_duplicate_preserves_scene_content_metadata_and_exclusion_through_the_pty`, `outline_item_conversion_preserves_identity_through_the_production_pty`, `outliner_planning_columns_are_selectable_rendered_and_restored_in_production_pty` (now passes after fixture correction), `populated_chapter_removal_can_rehome_scenes_to_a_selected_chapter_in_a_real_pty`, `populated_chapter_removal_retains_scenes_through_the_real_terminal_workflow`, `populated_chapter_subtree_deletion_is_recoverable_through_a_real_pty`, `production_pty_analysis_compares_document_readability_and_drills_down`, `production_pty_analysis_shows_plot_coverage_from_the_author_menu`, `production_pty_analysis_shows_scene_purpose_coverage_and_drilldown`, `production_pty_find_navigates_away_from_dirty_focused_manuscript_without_data_loss`, `production_pty_independent_pane_buffers_external_reference_and_focus_workflow`, `project_dictionary_addition_persists_and_suppresses_findings_in_the_production_pty`, `removed_scenes_remain_pane_local_across_restart_in_a_real_pty`, `returning_from_search_restores_all_outline_items_in_a_real_pty`, `review_menu_exposes_spellcheck_and_grammar_actions_in_a_real_pty`, `scene_rows_can_be_sorted_by_custom_numeric_metadata_in_a_real_pty` (now passes after fixture correction), `scene_rows_can_be_sorted_by_planned_words_and_restore_without_reordering` (now passes after fixture correction), `selected_scenes_share_plotline_membership_through_the_production_pty`, `structural_move_to_reparents_a_chapter_branch_through_the_production_pty` (now passes after corrected Book-root expectation), `structural_undo_and_redo_work_from_outline_in_a_real_pty`, and `unicode_review_inspects_external_text_without_adopting_it_through_the_production_pty`. The corrected focused tests pass, but a full T4 rerun remains due at an integrated checkpoint.

At the time of the baseline these were uncommitted; the pane command-routing and storage corrections have since been committed and pushed. Current local edits are PTY expectation/render-wait corrections and this handover update. Do not package until committed. Next: continue focused T2 triage, run terminal strict Clippy/format/diff checks, then commit and push. Human acceptance remains open.

## 13 December 2026 — publication heading controls extended

Latest #105 Alpha 121 UAT said imported EPUB headings remained visible and
the author could not discover controls. Added existing compiler options for
legacy imported Group and Front/Back Matter titles to the named publication
profile dialogue. The author-facing PTY test saves these settings, then
compiles actual EPUB and inspects its XHTML: a hidden Section heading stays
out of the body while its independent TOC link and prose remain, and an
item-level Show override appears. CompileIR tests cover hidden legacy
“Manuscript” Group and “Title Page” matter titles without suppressing prose.
Targeted PTY and unit tests, terminal strict Clippy, formatting and diff checks
pass. No full T4 or human acceptance is claimed; retesting against the
author's imported Scrivener project remains open, as does the separate
first-paragraph monospaced appearance report.

## 13 December 2026 — Alpha UAT 121 packaged

Alpha UAT 121 is frozen at `test-builds/alpha-uat-121-15ef061`, exact pushed
source `15ef061c475a775b5457b21bf79bac8267a23872`. The isolated offline
release build, two synthetic sample integrity checks, checksum/relocation,
startup/open/clean-exit, pane create/restore and diagnostics PTY smoke checks
passed. Full T4 was not run; this is exploratory and human acceptance is
pending. Retest addendum: [ALPHA_UAT_121_ADDENDUM.md](ALPHA_UAT_121_ADDENDUM.md).
The package remains immutable. Managed retention is Alpha 119–121; cleanup
deferred unsafe/incomplete Alpha 89 and missing historic paths.

## 13 December 2026 — structural metadata with multiline synopses

The production Section/Chapter metadata PTY now includes multiline synopsis
paragraphs and verifies the ordinary keyboard path to Custom Metadata, value
editing, field management and save/reopen persistence. It passes (1/1,
13.62 s). Human acceptance and full T4 remain open.

## 13 December 2026 — hierarchy collapse discoverability

Section and Chapter inspectors now expose Left/Right collapse/expand
instructions. The integrated Book-root production PTY workflow verifies the
visible instructions, direct Book Scene creation, moving a Chapter to Book
root, and collapse/expand of Book and Section (1/1, 13.63 s). Clippy,
formatting and Python harness compilation pass. Alpha 110's human acceptance
gate remains open; this is not a full T4 run.

## 13 December 2026 — synopsis field alignment

Focused Outliner rendering now preserves multiline scene synopsis paragraphs
and keeps subsequent field focus attached to the visible field label. This
also prevents structural Custom Metadata focus from being displaced by
multiline synopses. Both relevant terminal unit tests and the structural
synopsis production PTY pass, as do formatting and warnings-denied terminal
Clippy. No full T4 or human acceptance is claimed.

## 13 December 2026 — authoring priority and latest workflow evidence

Development emphasis is now dependable author workflows: approximately 40%
authoring usability/integration, 25% outstanding requirements, 25%
regression/stability and 10% remaining analytics. These are priority weights,
not completion estimates. Prioritize the manuscript editor, Outliner,
persistence and compiler while preserving the approved analytics scope.

Commit `7ade63c` is pushed to `origin/master`; it fixes Cards-to-Outline scene
selection and multiline synopsis presentation. Terminal tests passed 761/761
runnable (4 ignored), and targeted production PTYs, strict terminal Clippy,
formatting and harness syntax checks passed. Post-push, the three-pane editing,
clipboard and reopen workflow passed (120.57 s), and the DOCX compile workflow
passed (3.97 s). The production Scrivener import → edit → reopen → compile
journey also passed (30.01 s). Full T4 has not been rerun; import fidelity,
whole-novel acceptance and human acceptance remain open. Continue with
integrated editor, outline and compile workflows; defer analytics that do not
directly support author decisions.

## 13 December 2026 — T4 initial failure classification

Formatting and warnings-denied workspace Clippy pass. The first T4 test run
failed at a localhost-only `story-ollama` test because sandbox socket creation
was denied; that test passes with local socket access. The elevated exact-source
rerun then exposed a stale `story-pipeline` fixture: its allegedly unplaced
scene had a manuscript position, which correctly makes it a direct Book-level
scene under the approved hierarchy. Setting its position to `None` and
assigning a position when it joins a Chapter makes the targeted test pass.
Crate Clippy/format and the targeted test pass; full T4 is pending rerun after
the fix is committed. This was a test-fixture correction, not an application
hierarchy change.

## 13 December 2026 — prose publication-inclusion drill-down

Scene Status analysis now keeps prose-document inclusion rows with publication
inclusion rather than misclassifying prose source rows as language analysis.
The production PTY selects the excluded Endnotes result and verifies that it
opens the exact Endnotes buffer; reopened storage retains its inclusion flag
and content. Focused unit and PTY tests pass. This is a small author-navigation
correction, not completion of analytics or Beta 1; no T4 or human acceptance
is claimed.

The same increment also corrected a stale three-pane PTY expectation: the
production Outline move was succeeding and displaying the destination, but
the harness expected obsolete status-message wording. The full journey now
continues past the move and passes pane identity, clipboard, save and reopen
checks (122.31 s). The existing Book metadata/publication compile journey also
passes (39.91 s). Terminal strict Clippy, workspace formatting, Python syntax
and diff checks pass. This remains targeted verification, not T4.

Further targeted production PTYs pass for new-fiction create/write/reopen,
empty-outline planning entity creation, spell correction, Research note
creation, long-editor scrolling/resizing, Find/Replace and DOCX compilation.
Stale harness assumptions were corrected only after inspecting current
rendered state; no operation or persistence assertions were weakened. No
complete T4 or human acceptance is claimed.

Additional snapshot capture/compare/selective-restore, outline insertion
shortcut and rendered indentation journeys pass. A research-note test now
starts from the actual saved Scene Cards workspace before opening View, rather
than assuming the old Included/Excluded projection. These are harness
expectation updates based on observed behavior, not application fixes. The
next requested release verification is serial full-workspace T4 on the exact
committed source after these harness changes.

## 13 December 2026 — Alpha UAT 120 package

Frozen from pushed `be338649f9f4138557a36f79e52035393a6b9074` at
`test-builds/alpha-uat-120-be33864`; `current-test` points to it. Isolated
workspace release build, generated samples, database integrity,
checksum/relocation, startup/open/clean exit, diagnostics and pane keyboard
prefix smoke passed. It is exploratory: no T4 or human acceptance. The
package's supplemental Book metadata retest is in
[`ALPHA_UAT_120_BOOK_METADATA_ADDENDUM.md`](ALPHA_UAT_120_BOOK_METADATA_ADDENDUM.md).
Managed packages are Alpha 118–120. Alpha 89's only residual file matched its
preserved copy and was removed; its preserved settings and diagnostics remain.

## 13 December 2026 — #115 Book variables include Genre and observed aliases

Compile substitution now supports Genre from the canonical Project field and
the `<$project-title>` and `<$authorname>` spellings, retaining legacy title,
author and arbitrary Book custom-field tokens. The production Publish PTY
edits Title, Author and Genre, creates `cover-artist`, compiles and verifies
the output and persisted values after reopen (1/1, 35.50 s). Focused resolver
and application tests pass (1 each); workspace check, strict Clippy, format
and Python syntax checks pass. Additional publication metadata remains
author-defined through custom fields. No T4 or human acceptance is claimed.

## 13 December 2026 — Editable standard Book publication details

The Book-root inspector now edits the existing project Title, Author and Genre
fields via the shared modal text editor. Save/reopen and compile are exercised
through the production PTY workflow alongside Book custom-variable creation.
Targeted PTY passes (1/1, 35.40 s), storage persistence test passes (1/1),
terminal compilation, strict Clippy, formatting, PTY Python syntax and diff
checks pass. Human UAT remains required; no full T4 is claimed.

## 13 December 2026 — Book metadata Tools access

Tools > Book Metadata… now takes the focused pane to the Book-root Outline
inspector and focuses its existing custom-publication-metadata control. The
production compile PTY now creates/edits a Book custom field through that route,
then verifies compile substitution and save/reopen behavior (1/1, 32.65 s).
Strict terminal Clippy and formatting checks are pending; human acceptance
remains outstanding.

## 13 December 2026 — hierarchical budget acceptance coverage

The production Outliner journey now checks the approved 13-Chapter example:
52,000-word parent, one 8,000-word manual override, eight calculated targets
of 3,667, four of 3,666, and exact 52,000 reconciliation after reopen. The
targeted PTY passes (1/1, 27.72 s). Strict terminal Clippy and final formatting
checks are pending. No T4 or author acceptance is claimed.

## 13 December 2026 — Book metadata and compile author journey

The production Publish-menu PTY now creates and edits a custom Book field via
the Book-root inspector, configures publication heading/TOC controls, compiles
the named Markdown profile, and checks substitution plus source/metadata
persistence after reopen. Targeted PTY passed (1/1, 34.20 s). This verifies the
actual author route in automation; Windows Terminal/SSH and human acceptance
remain outstanding. No T4 is claimed.

## 13 December 2026 — #102 outline plotline progression

Analysis > Plots and subplots now exposes Outline progression grouped by the
actual scene-placement parent, distinguishing Sections, Chapters, Book-level
Scenes and unplaced Scenes. Each group reports scene/word denominators,
plotline presence/absence and contributing Scene rows; associations overlap.
The focused calculation test passes. The production author-menu PTY verifies
both Chapter and Section results, existing report/export interactions, and
passes (1/1, 111.13 s). Formatting, strict terminal Clippy, PTY Python syntax
and diff checks pass. No full T4 or human acceptance is claimed.

## 13 December 2026 — #102 selected-passage readability

Opening Analysis > Writing Progress with selected manuscript text adds a
pane-local selected-passage report under Linguistic Analysis, labeled with
source and effective language and explicitly marked as a captured snapshot.
Scratch/external selections are excluded; mixed-language ranges do not run a
single-language formula. Unit/readability tests (8), focused production PTY,
strict terminal Clippy, format and harness syntax passed. No T4 or human
acceptance. Saved configurable reports and remaining #102 scope remain open.

## 13 December 2026 — UAT retention verified

The corrected preservation hashing passed 13 packaging-state tests (one
fixture skip). Real-package retention verified author-data snapshots,
removed older managed bundles and left Alphas 117–119. Alpha 89's sole
LibreOffice registry file matched its existing preserved copy before removal.
`current-test` remains verified Alpha 119. No manuscript, report or
diagnostic file was removed. Alpha 119 is exploratory; full T4 and human
acceptance remain open.

## 13 December 2026 — #102 chapter-scoped readability

Linguistic Analysis now aggregates documents by containing Chapter and
effective language, including descendants beneath nested Sections. Chapter
results list their source documents and drill down to the exact selected
document. Focused hierarchy/language unit, identity and production PTY tests
pass. Selection-level comparison, additional language algorithms, T4 and
human acceptance remain open.

## 13 December 2026 — Alpha UAT 119

Exploratory Alpha 119 is frozen at `6000061b1e5c96cf4a4b785362145a7309ac48b5` and `test-builds/current-test` points to it. Package release build, sample DB integrity, checksum/relocation, launch/sample-open/clean-exit, pane and diagnostics smoke passed. Full T4 and human acceptance were not performed. Retention initially deferred cleanup because of a filter mismatch; the helper correction and 13 packaging-state tests pass (one skip because Alpha 107 was retired), and the real-bundle run preserved current data and removed older packages. Alpha 89's only file was checksum-matched to its preserved copy before removal. Only Alphas 117–119 remain.

## 13 December 2026 — #102 Scene Purpose chart export

Scene Purpose can now be exported as SVG from Analysis > Export Report. The
chart includes the active-scene denominator, unspecified scenes and the
one-purpose-per-scene rule. Focused calculation and production author-menu
PTY checks pass. T4 and human acceptance remain open.

## 13 December 2026 — #102 research evidence coverage

Research Coverage uses explicit Cites relations, counts scenes with at least
one cited research item, lists uncited scenes and unused sources, and supports
scene drill-down. Related links are not treated as citations; multiple source
associations can overlap. Focused calculation and production PTY workflows
pass. T4 and human acceptance remain open.

## 13 December 2026 — #102 tracked issues report

The Analysis browser now summarizes tracked issue status counts, linked-scene
counts, unlinked issues and contributing scenes. Enter on a canonical scene
result opens that manuscript document. The report is omitted when a project
has no issues. Focused unit and production PTY tests verify these behaviors;
T4 and human acceptance remain open.

## 13 December 2026 — Alpha UAT 118

Packaged from exact pushed revision `c4e8dec470706340d147a946fe178bcd0e153ae6`
at `test-builds/alpha-uat-118-c4e8dec`; launch with
`./test-builds/current-test/run.sh`. Release build, fresh sample DB integrity,
checksums, relocation, startup/sample-open/clean-exit, pane regression and
diagnostic-sidebar checks passed. Exploratory package only: no T4; human
acceptance pending. Automatic old-package cleanup was safely deferred where
author-data preservation checksums did not match; alpha 89 remains incomplete
and untouched.

## 13 December 2026 — #102 figures and tables

Analysis now exposes a Figures and Objects report based on the semantic
manuscript model. It counts Markdown image references and table blocks across
scene/prose documents, identifies each contributing document, and explicitly
states that equations are not classified. Focused unit and production PTY
tests pass. Equation, caption/asset, cross-reference, configurable-report
coverage, T4 and human acceptance remain outstanding.

Verification: two focused unit tests, the new production figure/table PTY,
the existing comprehensive Analysis-menu PTY, formatting, PTY Python syntax
and strict terminal Clippy all pass. No full T4 was run.

## 13 December 2026 — #102 image alt-text diagnostics

The Figures and Objects report now counts non-empty alternative text on
semantic Markdown images and lists each image reference with missing alt text
by manuscript document. It reads the existing semantic image nodes and does
not alter manuscript source. A focused parser-backed unit test distinguishes
formatted non-empty alt text from an empty description; the production
Analysis-menu PTY verifies the rendered count and missing-image diagnostic.
Strict terminal Clippy, formatting, PTY harness syntax and diff checks pass.
This does not add captions, managed asset metadata, equation semantics,
cross-reference analysis, saved report definitions, T4 or human acceptance.

## 13 December 2026 — #102 Topics and Themes

Scene Enum fields whose names identify a topic or theme now appear in their
own Analysis category; other Enum fields remain in Content Composition.
Availability is metadata-driven, not restricted by Book type. Focused unit
and production Analysis-menu PTY checks pass. Full approved non-fiction
analysis, T4 and human acceptance remain open.

## 13 December 2026 — #102 metadata-driven content composition

Analytics now groups scene-level author-defined Enum metadata into a navigable
Content Composition report, available whenever that metadata exists regardless
of Book type. It shows allowed/unused values, unclassified
scenes, denominators, associated words and scene titles. Live unsaved scene
word counts are used without saving. Focused unit and production menu PTY
checks pass; T4 and human acceptance remain open.

## 13 December 2026 — #102 hierarchical word-budget SVG

Analysis export now visualizes actual versus planned words at Book, structural
container and Scene levels, retaining manual/calculated labels and showing
overruns. Export uses loaded unsaved scene/prose buffers without persisting
them. Focused unit and production-menu PTY checks pass. T4 and human acceptance
remain open.

The historical Keybinding Manager PTY failure was a stale expected-format
assertion: Publish → Compile / Export opened successfully, but the test expected
DOCX although the fixture's stored default is EPUB. The PTY now verifies EPUB
and still checks menu routing and clean cancellation; exact test passes 1/1.
This is a harness correction, not a product shortcut change.

The Scene Custom Metadata production PTY also had a stale prompt assertion.
After Text is selected, the visible prompt is `Name the new optional custom
field`; updating that expected text lets the full create/rename/associate/
save/reopen/query workflow pass 1/1 in 291.20s. No human acceptance is inferred.

## 13 December 2026 — #102 POV distribution SVG

Analysis export now includes a POV distribution chart with a distinct
no-recorded-POV category, denominator and overlap disclosure. Focused unit and
production menu PTY checks pass. T4 and human acceptance remain open.

## 13 December 2026 — #102 location coverage SVG

Analysis > Export Report now includes per-location scene coverage and a
separate “No location assigned” bar. The chart states the denominator and
explains that multi-location assignments overlap. Focused unit and production
menu PTY checks pass; strict terminal Clippy, formatting, harness syntax and
diff checks pass. T4 and human acceptance remain open.

## 13 December 2026 — #102 character coverage SVG

Analysis > Export Report now includes a character-coverage SVG with all-scene
denominator, overlap disclosure and zero-appearance characters. Focused unit
and production menu PTY tests pass. Strict terminal Clippy, formatting, PTY
harness syntax and diff checks pass. This is partial #102 implementation; no
T4 or human acceptance is claimed.

## Current checkpoint — 13 December 2026

Analysis export now includes scene-status, plotline-coverage,
character-coverage, location-coverage and POV-distribution SVGs, plus a
hierarchical actual-versus-target word chart and metadata-driven Content
Composition branch. Association charts state the manuscript-scene denominator,
disclose overlap, retain unused entities and use separate non-overwriting filenames. Production Analysis PTY
tests verify overlapping plotline/character assignments, absent characters,
unassigned locations and no-recorded-POV scenes. Focused tests, strict terminal
Clippy, formatting, harness syntax and diff checks pass. No T4 or human
acceptance is claimed; #102 remains incomplete.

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

## 13 December 2026 — Alpha UAT 117 packaged

Exploratory Alpha 117 is frozen from `bb19013be4d19c531bfa6d6104558af616800f42`.
The isolated build, generated sample integrity, package checksums/relocation,
startup/sample-open/clean-exit, pane regression and diagnostic PTY checks passed.
The package includes English readability reporting. Full T4 was not run and
human acceptance remains pending. Managed retention cleanup is deferred where
prior bundles contain author data that cannot be independently verified; no
such data was deleted. Continue the approved backlog.

# Writer's IDE Development Status

# Current checkpoint — 13 December 2026

Linguistic Analysis now shows per-Scene and per-prose-document readability
under the document's effective language, including unsupported-language and
short-sample details, and provides a source row that opens the exact document.
Focused calculation and identity-resolution unit tests plus the production
Analysis PTY journey pass. T4 and human acceptance were not run; additional
language formulas, chapter/selection comparisons and saved reports remain
outstanding.

Linguistic Analysis now calculates Swedish LIX from the effective language of
each prose document and displays sample size and short-sample caveats without
applying English formulae. The production Analysis PTY renders correctly
tagged English, Swedish and unsupported-language samples together; a stale
English fixture count was corrected to match the two-word English sample after
language assignment. Swedish calculation unit and production PTY pass; strict terminal
Clippy, formatting, harness syntax and diff checks pass. This is partial #102
work, not T4 or human acceptance. Alpha 117 does not include it.

## 13 December 2026 — English readability analysis

Analysis now includes a navigable Linguistic Analysis report with English
Flesch Reading Ease, Flesch–Kincaid, Gunning Fog, Coleman–Liau, ARI, LIX and
SMOG when the sample has 30+ sentences. Text is grouped by the effective
language on each scene or prose document, includes loaded unsaved buffers and
excluded active content, and reports unsupported languages and short samples
explicitly. Focused formula/unsupported-language tests and the production
Analysis PTY passed. English syllables are estimated; other languages,
selection/chapter comparison and reading-level targets remain open. No T4 or
human acceptance is claimed.

## 13 December 2026 — Alpha 115 chapter/section shortcuts

Outline and Scene Cards now default New Chapter to Alt+Insert and New Section
to Alt+Shift+Insert; Insert remains New Scene and Shift+Insert is unbound for
terminal paste. Production PTY workflows send the actual xterm modified-Insert
sequences and verify visible creation and persistence. Linux PTY evidence
passes; Windows Terminal/SSH delivery and human acceptance remain open.

## 13 December 2026 — Analysis export format selection

The approved Analysis **Export Report…** menu action now offers CSV, TSV,
Markdown, plain text and HTML through a keyboard-operated selector. The
production PTY exports all five and reads the files back to verify report
content; HTML escaping and project language-tag output are verified. Strict
Clippy, formatting, harness syntax and diff checks pass. SVG chart export, the
configurable report builder and human acceptance remain open.

## 13 December 2026 — saved coverage report author workflow

Coverage definitions now support character, plotline, POV, location and event
dimensions. The Analysis browser lists the matching scenes beneath each
result, and the saved rules are grouped under Writing activity > Writing
progress. Targeted unit and production PTY workflows pass, along with strict
terminal Clippy, formatting and PTY syntax checks. #102 and human acceptance
remain open; no full T4 run was performed.

## 13 December 2026 — character timeline gap endpoints

Timeline absence findings expose both boundary scenes as individually
navigable results under the Timeline subcategory. Focused calculation,
identity and production PTY checks pass; strict Clippy, formatting, PTY syntax
and diff checks pass. Human acceptance remains open.

## 13 December 2026 — character timeline endpoint navigation

First/Last appearance rows now resolve through the duplicate-title-safe scene
result path. Focused unit tests verify endpoint lookup and ambiguity handling;
the production Analysis PTY continues to verify timeline presentation.
Formatting, strict terminal Clippy and diff checks pass. No T4 or human
acceptance is claimed.

## 13 December 2026 — location coverage scene drill-down

Location coverage now lists contributing and unassigned scenes. Focused unit
and production Analysis PTY tests pass, as do terminal strict Clippy,
formatting, PTY syntax and diff checks. #102 remains partial; no T4 or human
acceptance is claimed.

## 13 December 2026 — word-budget scene drill-down

Scene-level budget rows now carry an explicit Scene label and can use the
shared Analysis result-to-scene navigation. Focused calculation and production
PTY tests pass, as do terminal strict Clippy, formatting, PTY syntax and diff
checks. No T4 or human acceptance is claimed; #102 remains incomplete.

## 13 December 2026 — POV report drill-down

POV distribution now lists the scenes associated with each POV character and
the scenes without a POV assignment. Focused unit and production Analysis PTY
checks pass, along with strict terminal Clippy, format, PTY syntax and diff
checks. #102 remains partial; no T4 or human acceptance is claimed.

## 13 December 2026 — scene-status drill-down

Scene-status results now include the scenes contributing to each status, and
Enter opens a uniquely titled contributing scene. Focused unit and production
Analysis PTY tests pass. No T4 or human acceptance is claimed; #102 remains
incomplete.

## 13 December 2026 — location transition scene drill-down

Location route results list their contributing scene(s), and Enter opens the
uniquely matching scene through the common Analysis result handler. Regression
coverage checks the transition subcategory grouping and production PTY output.
Focused calculation and PTY pass. Full T4 and human acceptance remain open.

## 13 December 2026 — plotline scene drill-down

Each Analysis plotline now lists its contributing scenes; unassigned scenes
are also listed. Enter on a scene result opens the unique matching manuscript
item and refuses ambiguous duplicate titles. Focused unit tests and the
production Analysis PTY verify result construction and visible rows; strict
terminal Clippy, formatting, PTY harness syntax and diff checks pass. This is
partial #102 work, not T4 or human acceptance.

## 13 December 2026 — scene-length analytics

Structure & budgets now includes an objective Scene lengths report with mean,
median, shortest/longest scene and empty-scene counts based on actual manuscript
word counts. A category grouping correction prevents duplicate subcategory
nodes when report rows recur later in a category. Two focused unit tests and
the production Analysis PTY pass; strict terminal Clippy, formatting, PTY
Python syntax and diff checks pass. This is partial #102 implementation; full
analytics coverage, T4 verification and human acceptance remain outstanding.

## 13 December 2026 — location transition analysis

Analysis > Locations > Transitions now reports within-scene and between-scene
location changes separately, using start/end location metadata and manuscript
order. Unknown endpoints have a separate count and do not become fictitious
transitions. Calculation coverage and the production Analysis menu/branch PTY
pass; strict Clippy, format, harness syntax and diff checks pass. No T4 or
human acceptance; #102 remains incomplete.

## 13 December 2026 — character first/last appearance and absence analysis

The Analysis > Characters branch now reports each defined character's first
and last manuscript appearance and longest internal gap, with presence
denominators. POV, major, minor and off-camera roles count; Mentioned-only
links do not. Unrepresented characters remain visible in the report. The
synthetic production Analysis PTY verifies an off-camera character's first and
last scenes and one intervening scene, then exercises report export and
heatmap navigation. Calculation test and PTY pass; strict Clippy, format,
harness syntax and diff checks pass. No T4 or human acceptance; #102 remains
incomplete.

## 13 December 2026 — pane maximise/restore preserves scrolled views

Corrected a production defect where editor resize handling moved the active
pane's scroll position to its caret during maximise/restore. A real PTY now
uses the approved Ctrl+Backslash then M sequence with two independently
scrolled views and checks the visible manuscript rows are unchanged after
restore. Targeted PTY passed (1/1, 22.90 s); formatting, strict terminal
Clippy, harness syntax and diff checks pass. Alpha 110 human acceptance remains
open; no full T4 or UAT package was produced.

## 13 December 2026 — expandable Analysis report hierarchy

Analysis categories now expand into pane-local subcategories with Right and
collapse with Left. Up/Down traverses the outline, PageUp/PageDown scrolls
results, and choosing a subcategory filters the right-hand report pane. The
Character report separates Coverage, Scene participation and Interactions;
plot, structure/budget and writing-activity reports also receive subcategories.
Expansion survives session restore. Focused unit tests cover grouping and
session persistence; a production PTY expands Characters, checks its filtered
heatmap, collapses it, and continues navigating the report categories. Targeted
unit, PTY (1/1, 22.93s), strict Clippy, format, Python syntax and diff checks
pass. No T4/human acceptance. Comprehensive #102 coverage, result drill-down,
saved report definitions and author acceptance remain outstanding.

## 12 December 2026 — explicit character coverage percentages

Analysis now reports each character's scene share and attributed-word share as
percentages alongside raw counts and the explicit manuscript denominators.
Zero-coverage characters and unassigned scenes are shown as 0%/their share;
zero-denominator projects report `n/a`. Multi-character assignments may
overlap, so aggregate percentages are not implied to sum to 100%. Character
coverage unit test and production Analysis PTY pass (1 each, PTY 7.47s); strict
terminal Clippy, format, Python syntax and diff checks pass. Human acceptance is
pending, and the broader #102 browser/report requirements remain incomplete.

## 12 December 2026 — publication heading and TOC workflow

The actual Publish and Outline menus now expose the existing publication
profile heading/contents command and selected-item override. A production PTY
configures a Markdown profile, compiles it, and verifies independently hidden
Section/Scene headings, retained Chapter headings, a Scene-level Show override,
independent Scene TOC omission, and Book metadata substitution in the generated
file. This PTY also exposed that the registered actions were not in either
curated menu; the menu entries were added. Focused PTY (1/1, 30.12s), menu
registry/visibility and publication persistence unit tests pass; strict
terminal Clippy, formatting, Python syntax and diff checks pass. Automated
verification does not close Alpha 110 human acceptance; no T4 was run.

The empty-fiction insertion-shortcut journey also passes after its helper was
aligned with the approved unified Scene Cards presentation; it now reaches the
actual Chapter/Section/Scene shortcut checks instead of expecting the
superseded Included/Excluded layout.

## 12 December 2026 — outline shortcut regression uses current unified Scene Cards

Corrected a production PTY helper that still expected the obsolete Included /
Excluded Scene Cards presentation. It now checks for the approved unified
`Outline · Scene Cards` view, allowing the empty-fiction shortcut journey to
reach and verify the advertised chapter, section and scene operations in both
Cards and Outline. The targeted PTY passed 1/1 (9.21s); Python syntax, workspace
formatting and diff checks pass. No product code changed and no human
acceptance is implied. Continue the Beta 1 backlog; UAT 110 remains failed
pending retest of its reported author workflows.

## 12 December 2026 — Alpha 115 packaged

Exploratory Alpha 115 is packaged from exact source
`f0d01ff65dbd1404067886b8dc2d84fc53026bc5` at
`test-builds/alpha-uat-115-f0d01ff`; `current-test` points to it. Isolated
release build, fresh fixture DBs, startup/sample/clean-exit smoke, diagnostic
launcher, pane prefix checks, manifest and checksums passed. Launch with
`test-builds/alpha-uat-115-f0d01ff/run.sh`. This is not a full T4 run or human
acceptance. Retention deferred Alpha 111/112 because preserved author-data
checksums mismatch and left incomplete Alpha 89 unmanaged; nothing was deleted.

## 12 December 2026 — paragraph indentation PTY acceptance

Corrected the Format-menu PTY's obsolete expectation of a literal tab. It now
measures the rendered paragraph before and after indentation and requires an
actual four-column shift, then verifies persisted nonbreaking-space
indentation after Save/Quit. Production PTY (1/1), formatting and Python syntax
checks pass. Existing unit rendering coverage checks unindent and compiled
Markdown semantics. Human UAT still needs to retest this correction; no T4.

## 12 December 2026 — location coverage analysis

Added a Locations category reporting distinct scene coverage and associated
words per location, with explicit scene and word denominators and a
no-location count. Duplicate start/end assignment within one scene is counted
once. The production PTY checks shared and unused locations plus an unassigned
scene. Initial assertions exceeded the visible width of the split report pane;
compact headers fixed the visibility issue. Targeted unit/PTY, strict Clippy,
formatting, Python syntax and diff checks pass. No T4 or human acceptance.

## 12 December 2026 — Book compiler variable workflow

Extended the production Publish > Compile Configuration journey to define a
Book custom field, compile its `<$cover-artist>` reference, verify output
substitution and confirm the canonical source remains unchanged after reopen.
The targeted PTY and strict terminal Clippy, formatting and diff checks pass.
Human acceptance is still open.

## 12 December 2026 — location coverage report

Analysis now reports per-location scene coverage and associated manuscript
words, explicit denominators, and scenes with no location. Duplicate start/end
assignment in one scene counts once. The production PTY covers shared, unused
and unassigned locations; focused unit and PTY pass. Strict Clippy, formatting,
harness syntax and diff checks pass. This is partial #102, not full analytics
completion or human acceptance.

## 12 December 2026 — Analysis CSV export

Added a visible Analysis-menu CSV export for the full current analytics report,
with safe non-overwriting file publication. The production PTY verified the
menu route, generated file and plotline coverage content. The first PTY run
found that command registration alone did not make the command visible; adding
it to the Analysis common menu entries corrected the author workflow. CSV
escaping unit test, targeted PTY, formatting, strict terminal Clippy, Python
syntax and diff checks pass. No T4 or human acceptance. Remaining #102 scope
includes subcategories, broader drill-down, configurable/saved reports and
additional analytics coverage.

## 12 December 2026 — Pane recovery safety

After a stale focused-pane identity is repaired during rendering, the next
keyboard event is now discarded before command or editor dispatch. Explicit
focus selection clears the guard. This prevents fallback focus recovery from
redirecting an ambiguous editing key into another document. The production
dispatcher regression draws after injecting stale focus, sends a real key
event, and verifies both open document buffers remain unchanged; the focused
registry guard test also passes. Human UAT remains open.

## 12 December 2026 — Analysis report navigation

Analysis now displays report categories and a separately selectable results
list. PageUp/PageDown selects result rows; Enter opens a Character Heatmap
scene only when its current title resolves to exactly one stable scene
identity. Duplicate-title matches are rejected safely. Nine focused terminal
analytics tests and the production PTY journey pass, along with strict Clippy,
formatting and diff checks. Expandable subcategories, complete per-result
drill-down, configurable/saved report definitions, export and human acceptance
remain open under #102.

## 12 December 2026 — Current source after Alpha 114

Alpha 114 remains the latest packaged exploratory candidate at exact source
`57c6efb6222a0d62224161670f5047770f5a3194`; it is immutable and
`test-builds/current-test` points to it. Post-publication package retention is
deferred for Alpha 111 because author-data preservation could not be verified;
no prior package was deleted. The packaging state helper now keeps such a
bundle and reports deferred cleanup. Its targeted safety tests pass.

Source after Alpha 114 adds a hierarchical category/results browser to
Analysis. Production PTY coverage navigates the visible status, POV, character,
plot, budget and custom-metadata reports; the focused browser test and strict
terminal Clippy pass. This does not complete #102: expandable subcategories,
result drill-down, configurable/saved reports and CSV export remain outstanding.
No full T4 or human acceptance is claimed for the current source. The GitHub
API was unavailable while attempting to read/update #102.

Alpha 110 Book-root findings were reconciled against the latest #105/#106/#112/
#114 author comments. A production PTY workflow now verifies direct Book Scene
insertion, moving a Chapter into Book, Book and Section collapse/expand, and
save/reopen identity. It also asserts a positioned Book Scene appears once in
the rendered Outline; the common tree builder previously appended it again via
the unplaced-scene fallback. Targeted PTY passes. This is automated evidence,
not human acceptance; Alpha 110 remains rejected until author retest. Structural
metadata inspector editing is now covered; generic filtering/report coverage is
still outstanding.

Structural inspector follow-up: Book, Section and Chapter detail panes now show
their custom metadata values and the selected field row aligns with editing.
A production PTY creates author-defined fields from Section and Chapter
inspectors, edits them, verifies visible values, and checks both definitions and
values after reopen. Targeted PTY, custom-owner unit test, menu label,
indentation, Clippy, format and diff checks pass. Structural custom-field
filtering/report coverage and author acceptance remain outstanding.

Current pushed source is `f05204a` on `master`. Alpha 113 was packaged from
earlier exact source `01d70b6` at `test-builds/alpha-uat-113-01d70b6`; isolated build,
package integrity, startup/sample-open/clean-exit, pane and diagnostic smoke
checks passed. The checklist includes the new Book/Section/Chapter word-budget
author journey and other UAT 110 retests. Full T4 and human acceptance remain
open.

Follow-up production PTY found and fixed Book target editing being rejected by
Set Planned Words despite storage/save support. It also verified full single-
line field editing (Ctrl+A, cursor movement and replacement) in the numeric
dialogue. The journey sets Book and Section budgets, manually overrides one
Chapter, saves/quits/reopens, and verifies calculated sibling targets. Alpha
112 predates this correction; targeted PTY and strict Clippy pass, but T4 and
human acceptance remain open.

## 12 December 2026 — Alpha 110 corrections pushed (`be8bb60`); human retest open

The local follow-up closes several reported workflow gaps: Book-root direct
insertion and Move To are named in the selected-root guidance; Book and
Section collapse/expand state is per-pane and persisted; selected Book/Section/
Chapter/Scene custom metadata uses the existing typed owner model; hierarchical
manual/calculated budgets are retained; publication heading visibility and TOC
inclusion are separately editable; menu roots are compact with colored
mnemonics; and indentation visibly shifts rendered prose and survives compile.

Evidence: `story-document` 44/44, `story-app` 87/87; focused terminal tests
cover root insertion/movement/collapse, metadata, budgets, publication
settings, rendered indentation and shared-document view state. The production
PTY outline insertion/reordering journey passes with distinct checks before
and after Move Item Earlier. Strict affected-target Clippy, formatting and diff
checks pass. This is not a full T4 run, UAT package or human acceptance. Latest
GitHub comments could not be fetched because the API was unreachable; see
[`DEVELOPMENT_HANDOVER.md`](DEVELOPMENT_HANDOVER.md) for evidence and limits.

## 12 December 2026 — Alpha 111 packaged from `a6e60bf`; exploratory

The isolated package `test-builds/alpha-uat-111-a6e60bf` is verified and
`test-builds/current-test` points to it. Offline locked workspace release build,
sample DB integrity, checksums before/after relocation, startup/open-sample/
clean-exit, pane-prefix create/restore and diagnostic-sidebar PTY smoke passed.
No T4 regression was run. Human acceptance is pending. The package checklist
and known limitations identify the outstanding UAT retests and analytics gaps.
See the immutable package manifest and verification record.

## 12 December 2026 — structural metadata Outliner columns

Follow-up to Alpha 111: custom metadata values now appear in aggregate or
field-specific Outliner columns on the Book, Section and Chapter rows as well
as the existing Scene rows. The focused metadata create/edit/save/reopen test
initially exposed the missing Book rendering branch, then passed after the
projection was corrected. Warnings-denied terminal Clippy, formatting and diff
checks pass. Structural custom-metadata filtering and analytics remain
outstanding; no PTY/T4 or package was run for this small follow-up. Human UAT
remains open.

This follow-up is pushed as `3170b73`. Next: complete structural metadata
filter/report coverage and continue the approved hierarchical analytics browser
under #102. No human acceptance is implied.

## 12 December 2026 — Analytics scene-status distribution

Analytics now reports status counts/percentages using configured project labels
and an explicit denominator. Empty manuscripts are called out without a
division-by-zero result. Exact unit coverage and the production
Analysis > Writing Progress PTY journey pass, alongside strict terminal
Clippy, formatting and diff checks. This does not complete the hierarchical
analytics browser or the remaining #102 reports/exports; no T4 or package was
run. Human acceptance remains open.

Follow-up: Analytics now presents POV distribution by character plus scenes
without recorded POV, with explicit denominators. The focused calculation test
and production Analysis menu PTY pass, as do strict terminal Clippy, formatting
and diff checks. Remaining #102 browser, drill-down, report configuration and
CSV work are still open; no package/T4 run.

## 12 December 2026 — hierarchical word-budget report

The Analytics author journey now displays actual-versus-planned word progress
for the Book, structural containers and Scenes, retaining Manual/Calculated
allocation labels. It aggregates Book-level scenes and descendant prose, using
live editor word counts where available. Targeted report unit and production
Analysis-menu PTY tests pass; warnings-denied terminal Clippy, formatting and
diff checks pass. This is incremental #102 coverage; hierarchical analytics
browsing, drill-down, report configuration and CSV export remain outstanding.
No full T4 or human acceptance was performed.

## 12 December 2026 — Alpha 110 corrections in progress

The current increment responds to Alpha 110: Book-root collapse is pane-local,
cached with the view identity and persisted; Section/Chapter/Scene heading and
independent TOC controls are being exposed through named publication-profile
dialogues; the menu bar uses compact labels with colored mnemonic letters; and
paragraph indentation uses whitespace that renders as prose instead of
Markdown code. Targeted production-handler and TestBackend tests pass so far,
including horizontal cell displacement, profile save/reopen and Book-root
collapse/session restoration. The affected crate run and strict linting remain
to be completed. No T4 run or UAT packaging occurred in this increment. Human
acceptance and all Beta 1 release gates remain open. Exact current evidence and
next actions are in [`DEVELOPMENT_HANDOVER.md`](DEVELOPMENT_HANDOVER.md).

## 12 December 2026 — typed structural metadata, budgets and Book compile variables

Implementation is in progress after Alpha 110. Schema 62 adds typed custom
metadata values for Book, Section and Chapter using the existing custom-field
definitions/applicability model; Scene values remain on their existing path.
Schema 63 distinguishes manual, calculated and unallocated word targets, with
deterministic equal allocation, recursive recalculation and preserved manual
overrides. Book custom metadata now supplies compiler variables of the form
`<$field-name>` without changing canonical manuscript source. The selected
Outline detail can edit metadata on Book and structural nodes. Scene sort
presentation now applies within nested hierarchy without rewriting manuscript
order.

Verification: storage 166/166 and app 87/87. Focused compiler-variable,
budget, custom metadata and schema-upgrade tests pass. Production PTY custom
Outliner column persistence and nested numeric sorting pass; focused View
toggle and pane-context test passes. Strict Clippy, formatting, Python syntax
and diff checks pass. One full story-document run had a transient `ETXTBSY`
launch failure for a generated Pandoc test fixture; the isolated rerun passed,
and the full document suite was not repeated. No T4 or new UAT package was
created. Exact evidence and the next priorities are in
[`DEVELOPMENT_HANDOVER.md`](DEVELOPMENT_HANDOVER.md).

## 12 December 2026 — Alpha 110 packaged; hierarchical bulk outlining pushed

Alpha 110 (`d2abde6b5afb2725612764f70610cc22d354369f`) is verified at
`test-builds/alpha-uat-110-d2abde6`; launch with
`./test-builds/current-test/run.sh`. Its clean isolated locked build, synthetic
sample integrity, checksums, startup/sample-open/clean-exit, pane restoration
and diagnostic sidebar checks passed. This is exploratory; full T4 and human
acceptance are not claimed. See the immutable package manifest and verification
record.

The new #109 workflow in `c911ffa` creates 20 Chapters with three Scenes each
in one Outline operation. One storage transaction writes all 20 Chapters and
60 Scene placements; production PTY creates via the dialogue, quits, reopens
and verifies titles, order and parentage. The affected storage/app suites
passed (164/164 and 86/86), as did the new and existing bulk PTYs, strict
Clippy and formatting. Retained managed packages are 108–110. Alpha 89's
duplicate incomplete bundle was removed after verifying its only file matches
the checksum-preserved copy in `preserved-uat-data`; no private project data
was removed. Next: #112/#68 custom metadata applicability and editing.

## 12 December 2026 — Pushed #109 bulk hierarchy increment (`c911ffa`)

Outline > Insert Multiple Items now optionally creates Scenes for every
generated Chapter. A single operation creates 20 numbered Chapters and 60
ordered Scenes. Storage runs the structural and scene-record writes in one
transaction, prepares empty manuscript files first, and cleans those files if
the operation fails. Production PTY covers the dialogue, completion, clean
exit and reopen; assertions verify all Chapter/Scene titles, counts and parent
identities. Verification: focused storage test; story-storage 164/164;
story-app 86/86; new hierarchical-bulk PTY and existing single-level-bulk PTY;
related Outline unit test; strict affected-crate Clippy, formatting, Python
syntax and diff checks. No full terminal suite or T4 run. Commit `c911ffa` is
pushed to `origin/master`; it is not yet packaged or human-accepted.

## 12 December 2026 — Alpha 109 packaged and verified

Alpha UAT 109 is published at `test-builds/alpha-uat-109-11209c8` from
`11209c81257c20df2479f671a2c3ad67e77f162b`. Launch with
`./test-builds/current-test/run.sh`. Its release build, sample integrity,
checksums, launch/sample-open/clean-exit, pane restoration and diagnostic
sidebar smoke checks passed. Full T4 was not run; see package
`KNOWN-LIMITATIONS.md` for the earlier 682/21/4 terminal unit result and
focused tests subsequently corrected. Human acceptance remains pending.

Retention verification confirms the three managed successful packages are
Alpha 107, 108 and 109, and `current-test` points at 109. Alpha 89's sole
unique LibreOffice profile file was checksum-preserved under
`test-builds/preserved-uat-data/alpha-uat-89-d627096/` before the incomplete
package was removed. Alpha 105/106 author data remains preserved. Continue
with #109 bulk hierarchical creation, then approved metadata, word budgets,
compiler variables, heading/TOC controls and analytics.

## 12 December 2026 — Alpha 109 hierarchy and pane-safety implementation

Implementation commit `72e037ccd533eac70d1643b0a7176e8ebe06fbf8` is pushed to
`origin/master`.

The packaged source completes the selectable Book root and direct Book-level
Scenes, mixed root ordering, and the approved hierarchy matrix. Schema 61
distinguishes a placed Book-level Scene (`chapter_id`/parent absent but
position present) from an unplaced Scene (no placement record). The unified
Outline, Scene Cards, structural movement, storage and compile ordering use
the shared hierarchy. Cross-parent Chapter, Section and Scene movement
preserves subtree prose and stable identities.

Stale focus recovery now discards the ambiguous input event after repairing
focus; a two-document test proves the event does not modify the fallback or
missing document. Opening Outline from an editor follows the document's
structural parent. Unfocused Outline refresh anchors selection by stable row
identity and keeps the matching scroll row. Tests with obsolete row counts,
split inclusion collections and privileged Pane 1 assumptions were aligned
with the approved Book-root/equal-pane design.

Verification on the local candidate: story-storage 163/163 and story-app
86/86 passed; the compiler direct-Book ordering test passed; focused terminal
unit regressions for stale focus, Outline context/selection, independent-pane
refresh and expansion, compatible conversion, empty Outline, unified Scene
Cards and legacy expansion passed. Five exact production PTY journeys passed:
selectable Book root and direct Scene creation with save/reopen; populated
Chapter movement across Sections in both directions; Section movement across
Chapters in both directions; mixed Chapter/Section root ordering; Scene
movement between Chapter and Section in both directions. Full T4 was not run.

A full terminal unit run earlier in this implementation increment reported
682 passed, 21 failed and 4 ignored. Focused investigation corrected and
reran several hierarchy/pane failures caused by old expectations; the other
failures remain unclassified. The precise list is in
`tools/UAT_KNOWN_LIMITATIONS.md`; do not claim that the full terminal suite or
T4 is green. Formatting, cargo check, warnings-denied affected-crate Clippy,
Python syntax and diff checks pass. Package and human-acceptance status are
recorded above; author acceptance remains open.

## 12 December 2026 — bounded loose Scrivener source trees

Commit `046c40a` extends #117's importer resource bounds to unpacked
Scrivener projects: at most 100,000 files, 200,000 total entries, depth 256
and 2 GiB total, checked during inventory and against bytes actually read.
Local follow-on tests cover file-count, entry-count, depth, byte-limit and
in-limit cases. The whole `story-import` suite passes 47/47; strict all-target
Clippy, formatting and diff checks pass. This is pushed. No T4, UAT or human
acceptance.

## 12 December 2026 — pushed authoring corrections and keybinding manager fix

Pushed `3c6515f` #117 import-safety increment bounds source files and ZIP archive entry,
expanded-size and compression-ratio limits, and applies a streaming cap to ZIP
member reads. Full `story-import` tests pass 45/45; strict all-target Clippy,
formatting and diff checks pass. No UAT or T4 was run; see #117 comment
`7640621829`.

Pushed `5f16d40` corrects mixed Section/Chapter sibling reordering; its new
production PTY and existing cross-parent Chapter/Section journeys pass (3/3).
Pushed `62d9660` makes Save As folder creation separate, named and cancellable;
the new workflow plus existing populated Save As PTY pass. Both commits passed
warnings-denied terminal Clippy, formatting and diff checks. They have not had
a full T4 run, a new UAT package or human acceptance.

Commit `b4d4288` makes the Keybinding Manager's ordinary workflow
discoverable through Enter/Right and an explicit capture panel. The search
handler now accepts shifted/title-case letters. A production PTY passes
title-case search, assigning Alt+K to New Chapter, invoking the captured chord,
creating the chapter and verifying persisted structure after reopen. Adjacent
manager unit tests (5), manager-related production PTYs (2), and the explicit
workflow pass. Strict Clippy, formatting and diff checks pass. No default
profile change is made. Windows Terminal/SSH input and human acceptance remain
unverified. No UAT package or full T4 regression was produced.

Pushed `0b47ddf` #108 follow-on groups command results by task group, and corrects the
Outline registry classification so structural commands appear under
Manuscript Structure rather than Other Commands. Group rows do not intercept
arrow navigation. The search/assignment PTY verifies the visible group and the
existing assignment/save/reopen workflow; five focused manager unit tests, two
manager PTYs, strict Clippy, formatting and diff checks pass. The increment is
committed and pushed; default keys and host-terminal acceptance remain unchanged.

Latest GitHub review reconciled open issue comments and the recent #105/#108
UAT reports, #111/#113/#114 hierarchy clarifications, #117 pane evidence, and
#31/#77 keybinding requirements. No confirmed manuscript data loss was reported
in #113; the scenes were located under a collapsed chapter. The wrong-parent
selection report remains unresolved. UAT104-001/108-008 New Folder and the
chapter shortcut failure remain open for author retesting.

Pushed `c705cad` routes bracketed terminal paste to the
focused New Project/file-browser field (including title, folder-name and path
inputs). Production PTY sends a real bracketed-paste sequence after selecting
the prefilled title, then creates, saves and reopens the book to verify exact
project title and manuscript content. Existing typed-title creation/write PTY
also passes. Targeted strict Clippy, formatting and diff checks pass. Windows
Terminal clipboard transport and human retest remain open.

## 11 December 2026 — safe Save As folder dialogue, pushed in `62d9660`

UAT 104-001/108-008 showed Alt+N immediately creating a folder using the
project-copy name. It now opens a separate editable New Folder dialogue.
Enter explicitly creates a safe leaf name, Escape cancels without touching
the filesystem, invalid/colliding names remain editable, and the project's
name field is preserved. A production PTY creates an isolated `UAT` folder,
proves it is absent before confirmation and after cancellation, then confirms
creation, navigates to it, saves the copy as `A Serious Test`, and reopens it
to verify project identity and prose. This new PTY and the existing populated
Save As PTY pass. Warnings-denied terminal Clippy, formatting and diff checks
pass. No T4 or human retest; author acceptance remains open.

## 11 December 2026 — mixed-type outline movement, pushed in `5f16d40`

Move Item Earlier/Later previously considered only same-type targets, so
adjacent mixed structural siblings could not be reordered. It now allows a
different structural type when the target shares the current parent, while
cross-parent movement continues to seek the next same-type structural item;
this preserves movement across Parts without treating an intervening Section
container as the target Chapter. A production PTY exercises Chapter/Section
sibling reordering in both directions, rendered order, save/quit/reopen; it
passes. Existing cross-parent Chapter and Section PTY journeys also pass (3/3).
Warnings-denied terminal Clippy, `cargo fmt --check`, and `git diff --check`
pass. A first unconstrained candidate search broke the existing Chapter-across-
Sections journey and was corrected before this checkpoint. No T4, UAT package,
or human acceptance.

## 11 December 2026 — local schema-60 conversion checkpoint

The approved hierarchy allows Scenes beneath both Chapters and Sections, but
legacy Rust/SQLite conversion guards still rejected Chapter→Section conversion
with attached Scenes. Schema 60 updates those guards and storage validation:
conversion between the two compatible scene containers preserves the Scene's
stable identity, content, and parent; conversion to Group remains rejected.
The migration-upgrade regression recreates the schema-59 guard and verifies
that opening upgrades the project before conversion. Verification: storage
crate 161/161; focused conversion and migration tests pass; warnings-denied
Clippy, `cargo check`, formatting, and diff checks pass. No PTY/T4/UAT or human
acceptance was performed. This checkpoint is local and not yet committed.

Follow-up in the same hierarchy checkpoint: branch duplication previously
copied Scene children only when the parent was a Chapter. It now copies Scenes
attached directly to Sections as well. The existing duplicate-branch storage
test covers direct Section and nested Chapter Scenes, confirming a new Scene
identity and preserved prose. A production terminal PTY now duplicates that
branch, reopens the project and verifies copied and compiled Scene text. The
focused test, warnings-denied Clippy, formatting and diff checks pass. The full
storage crate was not rerun after the duplication correction.

Template follow-up: project-template validation and export still assumed only
Chapters could own Scenes and prohibited Sections beneath Chapters. They now
accept the approved matrix. The existing app template round-trip test includes
a Scene below a nested Section, verifies parent on restore, and confirms private
prose is not copied. Focused app test and story-core suite (38/38), strict
Clippy and checks pass. No full story-app suite or human acceptance was
performed.

Scrivener hierarchy follow-up: import-plan validation and execution had the
same Chapter-only Scene and Section-only parent assumptions. They now accept
the approved Section/Chapter container matrix. The synthetic nested import
test verifies prose order and Scene parent after reopen; focused app test and
`story-import` (43/43) pass, with strict Clippy/check/fmt/diff clean. Direct
Book-root Scenes remain open; human acceptance is pending.

## 11 December 2026 — pushed scene cross-parent movement `8550484`

After pushed `8252a9c`, Shift+Up/Down moves scenes across scene-bearing Section
and Chapter boundaries; the Move Scene To picker includes either type. Storage
and deleted-scene restoration accept both parents. Targeted evidence: existing
collapsed-Chapter production PTY (1/1), new Chapter↔Section bidirectional
production PTY with save/reopen identity and text checks (1/1), existing
selection/ancestor expansion unit (1/1), Section-parent storage rule (1/1), and
assembly compile IR with direct Section-scene content (1/1). Warnings-denied
Clippy, formatting and cargo checks pass for story-storage, story-app, and
terminal. Commit `8550484` is pushed; no T4 or human acceptance. Full Book-root,
mixed sibling ordering and cross-workflow hierarchy support remain outstanding.

## 11 December 2026 — current local increment: Scenes beneath Sections

Latest pushed source is `232b459`. The current local increment adds the
approved Section → Scene placement edge. Schema 59 accepts placements beneath
active Sections or Chapters. It fixes the production Insert handler, which
previously treated a selected Section as an unplaced-scene context, and updates
recursive Outline rendering to show scenes under both container types.
Verification so far: storage identity/save-reopen test (1/1), Outline
render-order unit test (1/1), empty-project production keyboard journey creating
a scene below the selected Section and verifying its parent after reopen (1/1),
formatting, terminal `cargo check`, warnings-denied Clippy for story-storage and
terminal all targets, and `git diff --check`. No T4 or human acceptance was
performed.

This is still a partial hierarchy migration: direct Book scene placement and
selectable Book-root behavior, mixed structural/scene sibling ordering, scene
cross-parent movement, and propagation through all importer/compiler/analytics
paths are not complete. `SceneRecord.chapter_id` remains a legacy field name
used for generalized structural parent identity. Keep #113 open pending the
author's exact insertion and movement retest; do not treat the synthetic PTY as
human acceptance.

## 11 December 2026 — pushed checkpoint `6405960`

The nested Section hierarchy increment is committed and pushed. The local
schema-58 and authoring changes described below are now in `origin/master`.
Focused verification includes the storage structural regression group (12/12),
the Outline tree ordering test (1/1), and production PTY shortcut/save/reopen
journey (1/1), plus `cargo check`, warnings-denied Clippy, formatting and diff
checks. The preceding full storage run was 157/159 before two obsolete
assertions were corrected; do not describe it as a full passing crate run. No
T4 or new UAT package was produced. Implementation is partial, automated
verification is focused, and human acceptance remains open.

## 11 December 2026 — approved nested Sections under Chapters

The approved hierarchy now permits a Chapter to contain Sections, while still
rejecting Chapter-under-Chapter and legacy non-Section child types. Storage
schema 58 recreates the parent/child triggers and conversion guard; upgrades
from schema 57 use the existing verified pre-upgrade backup path. Section
creation from Outline or Scene Cards uses the selected structural item as its
parent, and Move To offers Chapters as valid destinations for Sections. The
outline projection now renders chapter-owned prose before scenes and nested
structural descendants. The production PTY shortcut workflow creates a Section
under the selected Chapter, quits, and reopens to verify its parent. Storage
structural tests passed (12/12), the specific schema/matrix test passed,
Outline rendering passed (1/1), and the production shortcut PTY passed (1/1).
The full storage crate run had 157 passes and two failures caused by tests that
still asserted the superseded rule forbidding Sections under Chapters; those
expectations have been updated and the 12 structural regressions passed after
the update. This is not a complete full-crate pass or T4. Book-root Scenes,
Scenes directly under Sections, mixed sibling ordering, full parent-matrix
coverage in every importer/compiler/analytics path, and human acceptance
remain open. This is a local increment after `3d01a42` and must be committed
after final focused checks.

## 11 December 2026 — cross-Section chapter reordering

Outline Move Earlier/Later now considers same-type nodes in recursive
manuscript order, not just same-parent siblings. At a parent boundary it moves
the selected subtree into the adjacent item's parent, before that item for
Later and after it for Earlier; ancestor rows are expanded in the focused
Outline pane and the moved identity remains selected. A production PTY sends
Shift+Down to move a populated Chapter Thirteen from Part One into Part Two
ahead of Chapter Fourteen, then Shift+Up to move it back. It verifies the
rendered hierarchy both ways and, after quit/reopen, the original parent,
scene identity and prose. The focused state test and related collapsed-branch
movement regression pass. Formatting, harness syntax and warnings-denied
terminal Clippy pass. No full T4 was run. This addresses the demonstrated
chapter cross-Section path from #111, not all structural/scene cross-parent
movement. Human retest remains open.

## 11 December 2026 — UAT 108 collapsed-branch movement

The exact reproduction project and `debug-*.jsonl` files requested in #113
were not present under Alpha 108's documented diagnostics path. A synthetic
production PTY reproduces a related failure with nested chapters: the scene
move handler treated sibling-relative structural positions as one global
chapter order and could report “last scene” despite a later chapter under the
next Section. Scene movement now uses recursive manuscript order, and successful
moves expand only the focused Outline pane's destination ancestry before
restoring selection. The PTY sends Shift+Down, verifies the scene appears under
the formerly collapsed Chapter Two, quits, reopens storage and checks its
parent and prose. The formerly failing PTY passed after the correction; its
initial failure is retained in tool output, not a repository diagnostic file.
The focused movement unit test and existing structural Move To PTY also pass;
T0 formatting and warnings-denied terminal Clippy pass. This confirms a root
cause for the synthetic cross-section workflow, not the author's exact original
wrong-parent reproduction. Scene placement still uses chapter-only storage;
the newer approved hierarchy decisions and #113's exact insertion behavior
remain outstanding. Human acceptance is open.

## 11 December 2026 — #117 focus and restore identity invariant

The current implementation checkpoint makes the focused pane ID private to
`PaneStates`; callers must focus a registered identity through a checked
operation. Removing the focused pane now selects a surviving registered pane
before removal, and removal of the final registered pane is rejected. Pane
registry replacement now validates a nonempty, unique set and installs a valid
focused ID atomically before session restoration continues. Focused registry
tests pass (18/18), as does the close/reorder identity regression (1/1);
terminal `cargo check`, formatting and warnings-denied Clippy pass. No full T4
run was performed. This addresses the stale focused-ID path at focus, close
and restore boundaries but does not complete #79's shared-buffer/equal-pane
migration or prove the full author workflow. Human acceptance remains open.

## 7 December 2026 — Alpha 108 preparation

The current increment adds a focused spelling-review pane that keeps review
focus while the manuscript follows the selected occurrence; it also includes
plotline and character coverage in Analysis > Writing Progress. A targeted
production PTY covers spelling actions and persisted corrections. Package
retention preserves edited projects and diagnostic evidence, skips only
verified fixture-identical projects, and keeps the newest three successful
builds. The `current-test` reference helper is implemented, but Alpha 108
packaging is blocked before build because the existing protected path is a real
directory rather than a symlink; it was not changed. Commit `caeb0b4` is
pushed to `origin/master`. Package-state tests pass 13/13. Full T4 was not
run. See `DEVELOPMENT_HANDOVER.md` for the exact
verification and remaining migration dependency.

## 7 December 2026 — current source after Alpha 107

Latest pushed commit is `95a1395`. Its focused production PTY exercises an
Editor, an unfocused Outline and a Grammar activity: correcting the source
preserves the Outline selection, and both documents persist after save/reopen.
The author's exact UAT104-018 trigger remains unknown; the defect and human
acceptance stay open.

Commit `95a1395` changes the character chooser's label from `P` to `POV`. A
production PTY cycles the actual control, confirms visible `[POV]`, saves and
verifies the stored participation role. Human retest remains open.

Current uncommitted #102 reporting increment adds compact character scene and
word counts, role counts, unrepresented characters and scenes without
characters to Analysis > Writing Progress. The unit calculation and production
menu PTY pass. Configurable/hierarchical reports, drill-down, exports and
human acceptance remain open.

Commit `6ea1b14` preserves pending POV/participant and
plotline edits across inline entity creation, immediately associates the new
entity, and transactionally rejects a plotline membership change that would
leave explicit word shares invalid. Focused PTY journeys cover nested
character/plotline creation, save/cancel and reopen; existing bulk creation
also passes. The affected terminal unit checkpoint had 686 passes, 4 failures
and 4 ignored; each failure was classified and its targeted rerun passed. The
full unit suite was not repeated.

Commit `c42f409` adds explicit plotline scene/word coverage and overlap
denominators to Analysis > Writing Progress; its calculation and production
menu PTY pass. Commit `2ea667e` makes Keybinding Manager distinguish direct
shortcuts from named menu access in Keybinding Manager. Unit tests cover
route construction and actual mnemonic dispatch; a production PTY opens the
manager, checks Compile / Export, and uses `Alt+P`, release, `e` to open its
destination browser. The full #102 hierarchical browser, drill-down and
exports remain outstanding. Exact UAT 104-018 is still untriggered; no human
acceptance is claimed. Alpha 107 remains immutable.

## 7 December 2026 — Alpha 107 delivered

Frozen Alpha 107 from exact pushed revision
`3b6cd8367c703ee4044f0b7de5508247db67c5ce` at
`test-builds/alpha-uat-107-3b6cd83/`; launch with
`./test-builds/alpha-uat-107-3b6cd83/run.sh`. Clean isolated offline locked
release build, synthetic sample integrity, checksums, startup/sample-open/
clean-exit, pane restoration and diagnostic production PTY checks passed.
Alpha 107 fixes the malformed Shift+Insert checklist instruction in Alpha
106; Alpha 106 remains immutable. No full T4 was run. Human acceptance is
pending. See the current handover and package verification/limitations for
exact evidence.

Current implementation corrections include registered Alt+E Edit menu
dispatch and stable row/viewport preservation for unfocused Outline panes.
The exact UAT 104-018 Editor + Grammar + Outline sequence remains unverified.
The earlier three-pane PTY failure was a confirmed harness race: its
Select All wait checked text already present instead of command completion,
so the next menu sequence overlapped the first. After waiting for the unique
visible completion message, the complete journey passed 1/1 in 120.63 seconds,
including cross-pane clipboard and persistence. This is a harness correction;
it does not close human UAT. Next are the remaining UAT 104 P1 keyboard,
entity, formatting and proofreading items. Routine T4 remains deferred; use
targeted T0–T3 checks.

## 7 December 2026 — exploratory Alpha 105 delivered

Packaged and verified isolated Alpha 105 from pushed commit
`595fc4fbb1d4aeb47b34f9beb1bb1e80b973a4f1` at
`test-builds/alpha-uat-105-595fc4f/`; launch with
`./test-builds/alpha-uat-105-595fc4f/run.sh`. Clean offline locked release
build, fresh synthetic sample integrity, checksums, launcher/sample-open/
clean-exit, pane-prefix and diagnostic-sidebar production smokes passed. No
full T4 was run; human acceptance remains pending. The shared activity Escape
correction and command-palette filter correction are included. Exact targeted
test results, known defects and next actions are in `DEVELOPMENT_HANDOVER.md`
and the bundle's `VERIFICATION.md`/`KNOWN-LIMITATIONS.md`.

## Post-UAT 104 targeted source corrections

Current source (not yet packaged) now treats Grammar Settings and Unicode
Inspection as temporary language-tool activities. Central Escape closes only
the focused temporary activity and returns to its originating author pane;
dirty unbacked content is kept visible. Nested Unicode previews and spelling
choosers retain their own first Escape. The production Unicode activity
Escape PTY, existing Unicode preview/cancel/apply PTY, lifecycle unit test and
Grammar Settings persistence unit test pass. Command Palette fuzzy matching
no longer searches long descriptions as subsequences; the snippet filter
regression test passes. Terminal Clippy, formatting and harness syntax pass.

The approved Alt+E Edit-menu mnemonic was displayed but not registered as a
default command shortcut. It now resolves through the typed menu command
registry. Unit coverage verifies the menu defaults and dispatch; the existing
production PTY workflow sends ESC then `e`, sees the Edit menu, and continues
through menu actions. This confirms Linux PTY behavior only, not Windows
Terminal-over-SSH delivery. Keybinding Manager visibility and other reported
shortcut defects remain open.

Current source also corrects a concrete inactive-Outliner selection defect:
`refresh()` previously preserved row identity only for the focused Outline;
unfocused panes retained numeric indexes when another view changed row order.
It now remaps the selected item and viewport anchor for every registered
unfocused Outline. The focused unit and production PTY tests pass; the PTY
creates/moves a scene in one Outline and verifies the other still selects Later
before focus returns, then saves/reopens and checks manuscript order and prose.
The stale-index mechanism is fixed, but the author's exact Editor + Grammar +
Outline trigger is not reproduced, so 104-018 remains partially implemented
pending UAT.

A separate existing full three-pane PTY failed after 105.61s at its Edit >
Copy Selection step: it could not find the menu item and the visible screen
had no menu open. It stopped before the added row-shift assertion. Cause and
relation to the mnemonic change are unestablished; no full three-pane pass is
claimed.

Unresolved: #105 104-018's exact reported trigger has not been reproduced.
The stale-row-index mechanism is corrected, but acceptance remains pending.
Chapter shortcut event delivery under Windows Terminal/SSH and Alt+E delivery
remain unverified outside Linux PTY. The existing full three-pane PTY has a
recorded clipboard-menu failure; investigate before declaring that author
journey verified.
No full T4 was run. Alpha 105 is unchanged; the next exploratory package must
use a committed source revision and include these corrections.

## 7 December 2026 — exploratory Alpha 104

Packaged Alpha 104 from exact pushed source revision
`c03a713183d6359399f17b076ac87ad0301a832b` at
`test-builds/alpha-uat-104-c03a713/`; launch with
`./test-builds/alpha-uat-104-c03a713/run.sh`. The isolated locked release
build, generated sample database integrity, immutable SHA-256 checks,
startup/sample-open/clean-exit, pane create/restore, and diagnostic sidebar
production journey passed. Independent post-package checksum and startup
smoke checks also passed. No full T4 regression was run; this is an
exploratory development snapshot and human acceptance remains pending. The
manifest and `KNOWN-LIMITATIONS.md` inside the bundle record the exact
verification and outstanding defects.

The package contains the custom scene metadata Outliner/Scene Cards sorting,
per-field columns, visible chooser selection, and saved-view restore journey
implemented in commits `98b0e76` through `c03a713`. Their targeted storage,
unit, and production PTY results are recorded in `DEVELOPMENT_HANDOVER.md`.
Broader typed-field applicability and other v1.0 requirements remain open.
Routine Alpha development follows T0–T3; full T4 is reserved for Beta
preparation or a reproducible product/data-integrity issue. Historical T4
diagnostics remain recorded locally.

## 7 December 2026 — current-source structural synopsis display correction

Follow-up to Alpha 96: the selected structural item inspector now preserves
multiline chapter/section synopsis paragraph boundaries instead of collapsing
them to spaces. Focused unit and production 80×24 PTY checks pass. Additional
targeted PTYs on current source pass the advertised chapter/section shortcuts,
multiline scene synopsis, and Purpose/Goal/Outcome editing. These source
changes are not in frozen Alpha 104; Linux PTY coverage does not establish
human or Windows Terminal-over-SSH acceptance. No T4 was run. See the handover
for exact test names and timings.

## 7 December 2026 — Alpha 103 and custom metadata presentation sorting

Packaged exploratory Alpha 103 from exact pushed revision
`1f2cf2fa0eb09b780514c3c8e5839be301102cc1` at
`test-builds/alpha-uat-103-1f2cf2f/`; launch with
`./test-builds/alpha-uat-103-1f2cf2f/run.sh`. The isolated locked release
build, generated sample DB integrity, immutable checksums, startup/sample
open/clean exit, pane-prefix restore/create and production diagnostic-sidebar
smokes passed. No full T4 was run; full automated acceptance and human
acceptance remain open. Alpha 97 is historical; the monotonic package counter
was 102, so Alpha 103 was issued rather than overwriting an earlier package.
Latest-three managed retention kept 101–103 and removed 100 only after
verified data preservation. Missing/incomplete older paths were deferred.

Since that frozen revision, a focused #68 increment adds custom scalar-field
sorting to the existing Outliner/Scene Cards presentation-sort menu. It sorts
typed values, leaves canonical manuscript placement unchanged and restores
the selected presentation sort after reopening. Storage/buffer unit tests,
terminal `cargo check`, relevant strict Clippy and a production PTY journey
passed; see `DEVELOPMENT_HANDOVER.md` for exact commands and durations. The
changes are currently uncommitted and not part of Alpha 103. Routine Alpha
development now prioritizes author functionality and targeted T0–T3 checks;
do not run full T4 until Beta release preparation unless a reproducible
application defect or credible data-integrity risk justifies focused
investigation.

Pushed commits `98b0e76` and `5e53199` add typed scene custom-field sorting
and individually named custom-metadata columns while preserving the aggregate
column. Focused production PTYs verify sorting and rendering in Outline and
Scene Cards, persistence after reopen, and unchanged canonical metadata and
positions. The expanded custom-column journey also verifies both views and
passed 1/1 in 26.10 seconds. Existing Planning-preset and aggregate
Custom Metadata PTYs also pass. Exact timings and two corrected harness
expectation mistakes are recorded in `DEVELOPMENT_HANDOVER.md`. These commits
are not in Alpha 103.

Pushed `cc28810` corrects a selector presentation defect: Outliner Columns and
Sort Scene Rows visibly highlight the selected row instead of treating its
index only as a scroll offset. Production PTYs assert the marker before
applying the custom field/sort; both journeys pass. One initial test attempt
caught a Python bytes-literal syntax error in the harness, not an application
failure; the marker assertion now encodes UTF-8 explicitly. Current uncommitted
work exercises saving a custom-field Outliner column in a named view, hiding
it and applying the view to restore it through production menus. The PTY passed
1/1 in 91.49 seconds; a focused unit test verifies field IDs persist in the
view's column, width and sort.

## 7 December 2026 — terminal Insert-key diagnostic for next UAT

The pane-input diagnostic relay now captures allowlisted raw encodings for
Insert, Shift+Insert and Ctrl+Shift+Insert (xterm and common CSI-u forms), in
addition to the approved pane-prefix inputs. It still discards ordinary
characters and bracketed-paste contents. Three focused Python tests verify the
allowlist, manuscript-text privacy, and preservation of Ctrl+Backslash
capture. Formatting/syntax checks and `bash -n tools/package_uat.sh` pass. The
package checklist now gives the author a command to record the actual Windows
Terminal-over-SSH input if Shift+Insert fails; the app's decoded event log can
then be compared with terminal bytes. This does not assume a cause or change
the approved shortcut. Alpha 102 remains frozen and does not contain this
diagnostic extension; it will be included in the next package.
Pushed as `97ecdc5`. Local focused Python, shell syntax and diff checks pass.
The full package procedure and repository CI job were not run locally; the
next package process is configured to execute the diagnostic test.

## 7 December 2026 — exploratory Alpha 102 package

Packaged exact pushed revision
`dc726a09dbdd45e137adc36c5ac0a715ac35ba7a` at
`test-builds/alpha-uat-102-dc726a0/`; launch with
`./test-builds/alpha-uat-102-dc726a0/run.sh`. Isolated locked release build,
sample databases, checksums, startup/sample-open/clean-exit, pane-prefix
create/restore and diagnostic-sidebar smoke checks passed. No full T4 was run;
this is exploratory. Human acceptance remains open. The frozen bundle's
copied limitations file predates the compound-query feature and is inaccurate
on that point; it is not modified. The source limitations file is corrected
for the next package. Package verification and retention details are in the
handover.

## 7 December 2026 — compound saved scene queries

Save Scene Query now supports multiple conditions through a visible
Add-another/Save choice; every condition must match. Production PTY exercised
the real menu and dialogue, proving character-only and plotline-only queries
match distinct pairs and the combined query matches only their intersection.
After closing and reopening, all ten saved query results remained correct.
Focused PTY passed 1/1 (317.88 s). The first attempt failed in its Python
helper before the second condition was sent because it called `.encode()` on
an already-byte value. The helper now accepts both text and bytes; no product
failure was established by that attempt. The focused storage saved-query test,
terminal test-target compile, strict terminal Clippy, formatting, PTY harness
syntax and diff checks pass. Full T4 remains deferred; do not represent this
as a full regression or human acceptance. Details and reproduction command are
in `DEVELOPMENT_HANDOVER.md`.

The related production outlining group `cargo test --offline -p
writers-ide-terminal --test pty_smoke selected_scenes_ -- --nocapture` passed
11/11 (79.19 s), including Purpose/Goal/Outcome and multiline synopsis editing,
scene associations, status, participation, location, planned words and custom
metadata. This is targeted coverage for Alpha 96 findings, not a full PTY
regression; the author's UAT acceptance remains open.

The current source also passes the production PTY for multiline terminal
bracketed paste into a manuscript (1/1, 2.91 s) and the external-text /
cross-document internal clipboard journey (1/1, 26.44 s), including source
immutability and persistence after reopen. Windows Terminal over SSH remains
unverified; these Linux PTY passes do not explain the human paste failure.

The production `empty_fiction_outline_can_create_and_associate_planning_entities_in_place`
journey now begins with no chapter or scene. It verifies the empty-outline
guidance, creates Chapter One and its first scene through the production
Outline/Insert paths, creates and associates planning entities, then closes
and reopens to verify persisted identities and metadata. It passed 1/1 (68.06
s). Its earlier fixture had pre-created the structure and did not satisfy the
stated acceptance journey; the revised run replaces that misleading coverage.
The old prompt assertion failed because it expected stale wording, while the
captured screen showed the correct live title prompt. This PTY is not a full
regression or human acceptance.

## 7 December 2026 — custom metadata saved-query filters

View > Save Scene Query… now offers contains-text filters for compatible
custom text, long-text and date/time fields, exact validated enum/Boolean
matches, and integer/decimal numeric comparisons. Numeric values may be prefixed with `>=`,
`<=`, `!=`, `>`, `<` or `=`; an unprefixed value remains exact equality.
Invalid values keep the prompt open with a useful error.
Saved-query pickers visibly mark the current selection. Production PTY creates
and applies status, character, plotline, location, manuscript text, custom
text, Boolean and integer filters, verifies each selected query name, then
reopens and checks the original eight query results (1/1, 224.54 s). The
expanded production PTY creates/applies nine queries using the enum choice
dialogue and `>40` against a stored integer value 42, then verifies results
after reopen (1/1, 265.65 s). This also corrected a previous PTY
gap where wrong saved-query indexes could pass because fixture queries shared
one result. Strict terminal Clippy, formatting, test-target compile, Python
syntax, diff checks and the focused saved-query unit test pass. Full T4 was not
run. Custom metadata remains scene-only; combining predicates and
chapter/document applicability remain open. Human acceptance is pending. Not
included in Alpha 101; numeric comparisons and exact enum matching are pushed
at `bf30607` and `bfb7740`, respectively. The enum choice-list follow-up is
uncommitted.

## 7 December 2026 — Alpha 101 exploratory snapshot

Packaged exact pushed revision `a5e30db50c579b54a96aab1e714d3d940b463c70` at
`test-builds/alpha-uat-101-a5e30db/`; launch with
`./test-builds/alpha-uat-101-a5e30db/run.sh`. The isolated offline locked
release build, generated sample integrity, SHA-256 verification, startup,
sample opening, clean exit, pane create/restore and diagnostic-sidebar
production smoke checks passed. The production save-state PTY passed on this
exact revision (1/1, 14.70 s). The all-five saved-query workflow passed on
ancestor `be1d7c6` (1/1, 116.70 s); it was not rerun on the package revision.
Full T4 was not run and human acceptance is pending. The package's copied
limitations file contains an outdated status-only description; source
documentation is being corrected, without altering this frozen bundle.

## 7 December 2026 — project saved-state PTY journey

A new production PTY journey verifies that creating a chapter and scene marks
the project unsaved, autosaved prose does not claim that the explicit project
baseline has been saved, and File > Save Project changes the visible status to
saved. The test reopens the project and checks the exact hierarchy and prose.
Targeted test passed (1/1, 14.70 s). An initial test attempt failed because
its scene-prompt expectation used chapter wording; the visible scene prompt
was inspected and the test now matches the actual author-facing text. No
product defect was established by that first failure. The historical Alpha 89
human observation remains unresolved for other project states and Windows/SSH
UAT. Formatting, Python harness syntax and diff checks pass; full T4 was not
run under the revised Alpha policy. This verification is included in exploratory Alpha 101 but remains unaccepted by the author.

## 7 December 2026 — saved scene-query author workflow

View > Save Scene Query… now provides a named prompt and a chooser of enabled
manuscript statuses, character associations, plotlines, locations or text
terms, then stores reusable filters through the existing saved-query service.
Outline > Filter Outline by Saved Query… applies each one, and a pane-local
filter follows when switching between Outline and Scene Cards. The production
Linux PTY creates and applies all five filter types, verifies matching and
nonmatching scenes in both views, exits cleanly, reopens and checks exact
stored query results (1/1, 116.70 s). Warnings-denied terminal all-target
Clippy, formatting, PTY Python syntax and `git diff --check` pass. The PTY
found and corrected a mode collision: text-query input had reused `q`, which
is the project-quit workflow; its own prompt mode now receives the text.
Advanced combinations and custom metadata predicates still lack an ordinary
query-builder dialogue. Human acceptance and broader #68 work remain open;
full T4 was not run. The original status-only workflow is in `7e1ba2d`; the
criteria expansion is committed and pushed as `be1d7c6`. Alpha 100 is frozen
at `7e1ba2d`, so it contains the status-only workflow rather than all five
criteria.

## 7 December 2026 — Alpha 100 exploratory UAT package

Packaged exact pushed revision `7e1ba2d75822e7c99db2e1df045ba737cb1f02a3`
at `test-builds/alpha-uat-100-7e1ba2d/`; launch with
`./test-builds/alpha-uat-100-7e1ba2d/run.sh`. Clean isolated offline release
build, generated sample database integrity, package checksums, launch/sample
open/clean exit, pane create/restore regression, and diagnostic-sidebar PTY
smokes passed before and after relocation. The targeted saved-query PTY also
passed on that exact source revision before packaging (1/1, 22.35 s). Follow-up
coverage verifies the active filter remains in effect after switching from
Outline to Scene Cards, hiding the nonmatching scene in both views (1/1,
23.42 s). Full T4 was not run. This is exploratory; human acceptance is
pending. The package
manifest records the exact source and package checks, while its limitations
file records historical T4 failures and open UAT items.

## 7 December 2026 — bounded PTY reliability investigation

No full suite was active during this checkpoint. Read the retained Alpha 97
T4 diagnostics and inspected PTY process lifecycle, isolation, waits and
literal sleeps; did not rerun the suite. The Python harness uses per-test
temporary projects and XDG/TMP/multiplexer state and has atexit/signal cleanup
that terminates, reaps and closes its child PTY. Literal sleeps are 50 ms
cleanup polling and a one-second intentional interrupt probe; menu navigation
waits for rendered state (220 ms read per arrow). The four historical failing
cases each passed individually on their old source revision; root cause
remains unproven and no manuscript-integrity failure was recorded. Exact
reproduction commands and classifications are in
`docs/DEVELOPMENT_HANDOVER.md` and the failure output in
`test-reports/alpha97-t4-e1d4606-20261206.txt`. A serial group of the four
historical failing PTYs and their immediate predecessors passed all four
historical targets. One predecessor exposed a stale PTY success-message
assertion; the expected phrase now matches the production handler, and its
exact rerun passed through persistence/reopen checks (1/1, 266.91 s). Full
diagnostics are retained locally in ignored
`test-reports/pty-neighbor-investigation-20261207.md`. No tests were weakened
and no full T4 was rerun. The assertion correction and updated handover are
not yet committed.

## 7 December 2026 — Alpha 99 exploratory UAT build

Packaged pushed revision `72e840e3ea31018599703aef4485ed564063b98a` at
`test-builds/alpha-uat-99-72e840e/`. Launch with
`./test-builds/alpha-uat-99-72e840e/run.sh`. Isolated offline release build,
two generated sample database integrity checks, package checksums, startup,
sample opening, clean exit, pane prefix create/restore PTY regression and the
diagnostic-sidebar PTY passed before and after relocation. Full T4 was not run;
this is an exploratory snapshot and human acceptance is pending. Managed
retention now keeps 97, 98 and 99; incomplete/missing older paths were left
untouched. See its `BUILD-MANIFEST.md`, `VERIFICATION.md` and
`KNOWN-LIMITATIONS.md` for evidence and limitations.

## 7 December 2026 — named Outliner views (implementation checkpoint)

Outline > Save Outliner View… now stores the focused Outline/Scene Cards
pane's columns, column widths, presentation sort and saved-query filter in a
validated project-managed file. Apply Saved Outliner View… presents named
views in a keyboard-selectable list; applying a removed saved-query filter
reports that it was cleared. A production PTY saved a Planning view, exited,
reopened the project, selected and applied the saved view through the actual
menu, then verified the rendered planning fields and custom Synopsis width
(1/1, 93.77 s). Follow-up coverage clears the filter after reopen, applies the
named view and verifies the non-matching scene is hidden (extended journey
1/1, 124.12 s). The test-only assertion passes; formatting and Python harness
syntax pass. No full T4 was run; human acceptance remains open. This work is
not included in Alpha 98. See the handover for checkpoint and next task.

## 7 December 2026 — adjustable Outliner metadata widths

The existing Configure Outliner Columns dialogue now lets the author set a
per-pane display width for each metadata field. `[`/`]` adjusts between 12 and
120 terminal cells; Backspace restores automatic width. The author can see
each setting in the picker. Outline and Scene Cards use the same saved setting;
default automatic rendering is unchanged. Production PTY narrowed Synopsis,
verified rendered truncation and column order in Outline, opened Scene Cards,
closed/reopened, and verified the width was restored (1/1, 37.54 s). Warnings-
denied terminal all-target Clippy, formatting, harness syntax and diff checks
pass. Human usability acceptance and the remaining #68 requirements are open;
no full T4 run was made.

## 7 December 2026 — sort outline rows by planning fields

Extended the existing pane-local, presentation-only scene sorter with Planned
words, Synopsis and POV character criteria. These are available in the same
Outline > Sort Scene Rows dialogue and are sorted within their current chapter;
the persisted manuscript positions remain unchanged. A production PTY chooses
Planned words from the actual menu, verifies ordering in Outline and Scene
Cards, quits/reopens, verifies the selected presentation sort is restored, and
checks the original scene positions (1/1, 26.65 s). Existing Shift+Insert and
Ctrl+Shift+Insert PTY workflows were rerun and passed on the Linux PTY; this
does not resolve the author's Windows Terminal/SSH report. Warnings-denied
terminal Clippy, format check, Python harness syntax and diff checks pass. No
full T4 regression or human acceptance is claimed.

Follow-up optimization moves the added sort keys to one lightweight metadata
projection query rather than issuing one lookup per scene or reading prose
files. The projection is covered by the text-independent metadata projection
test, and the production sort PTY passes after this change. Strict Clippy across
Storage/App/Terminal and formatting pass. This optimization is committed
separately from the initial sort interaction.

## 7 December 2026 — Alpha 98 exploratory UAT snapshot

Packaged the exact pushed revision `e6d085f37c99313e076ba40c4043122ecc5f0b60`
at `test-builds/alpha-uat-98-e6d085f/`. The clean isolated offline release
build, synthetic sample database integrity, package checksums, startup/sample
open/clean exit, pane create/restore journey, and diagnostic-sidebar production
PTY passed before and after relocation. Full T4 was not run; this package is
exploratory and human acceptance remains pending. The manifest records changes,
verification and known limitations. See `docs/DEVELOPMENT_HANDOVER.md` for the
next outlining work items and the current targeted-regression policy.

## 6 December 2026 — Outliner column order

The Configure Outliner Columns dialogue now lets authors reorder visible
metadata columns with Left/Right, and Outline/Scene Cards render metadata in
that saved order. Inclusion remains always visible; hidden columns cannot be
reordered. The production PTY changed the Planning preset so Synopsis preceded
Planned words and verified the rendered scene row, then continued through
Scene Cards and close/reopen restoration (1/1, 37.21 s). Early attempts exposed
test assumptions about terminal width and whether chapter or scene word targets
were shown on a row; the screen showed the intended order and correct 850-word
scene target, and the assertions were corrected. Warnings-denied terminal
Clippy, formatting, harness syntax and diff checks pass. Human acceptance
of column workflow remains open; width customization and broader #68 criteria
remain incomplete. No full T4 regression was run.

## 6 December 2026 — bulk typed custom scene metadata

The Outline's existing custom-field value editor now applies a typed value to
the selected scene set, while retaining single-scene behavior when there is no
multi-selection. Storage validates the declared field type and all referenced
entities inside one immediate transaction; clearing a field for selected scenes
uses the same all-or-nothing behavior. A stale scene identity rolls back the
complete batch. The production PTY journey edited Purpose, Goal, Outcome
and a custom Long Text field for two selected scenes, then reopened the project
and verified both scenes changed while a third remained untouched. The test
completed in 47.78 s. A storage regression verifies multiline value persistence,
selection isolation and rollback. The first PTY attempt failed because its
reopen assertion expected a second paragraph that the test had not entered; the
assertion was corrected, and the actual visible author workflow passed. Strict
Clippy for Storage/App/Terminal, relevant compilation, formatting, PTY harness
syntax and diff checks pass. No full T4 regression was run. Human outlining
acceptance remains open; this does not establish bulk editing of every
applicable metadata field or human acceptance of the overall workflow. The
follow-up clear operation has a production PTY workflow: it cleared the custom
field for two selected scenes, then quit/reopened and confirmed the third scene
retained its value (1/1, 15.77 s). Long Text custom fields now use the existing
multiline editor with bracketed paste and paragraph preservation; the PTY
edited a two-paragraph value for two selected scenes and verified it after
reopen (1/1, 47.56 s).

## 6 December 2026 — bulk plotline membership

Plotline membership can now be edited for selected scenes from the existing
metadata dialogue, with a mixed-state marker. Existing link roles and shares
are preserved; new links use `advances`. Inline plotline creation applies to
the selected scenes. Storage rollback/preservation tests and two production
PTY journeys pass, including reopen and an unchanged third scene. Strict
affected-crate Clippy, compile, format, PTY harness syntax and diff checks pass.
No T4 run or human acceptance is claimed.

## 6 December 2026 — bulk Purpose, Goal and Outcome

The Edit Metadata fields Purpose, Goal and Outcome now apply to the selected
scene set. Common values are prefilled and mixed values start blank. A
production PTY edited all three via the visible dialogue, then verified both
selected scenes after reopen and an untouched third scene. The storage
transaction regression and bulk synopsis PTY also pass. Strict affected-crate
Clippy, compile, format, Python harness syntax and diff checks pass. No full
regression or human acceptance is claimed.

## 6 December 2026 — bulk multiline synopsis

The existing Synopsis editor now applies a multiline synopsis to all selected
scenes when editing from the Outliner. It prefills only a common existing value;
different values start blank. Storage applies the batch transactionally. The
production PTY menu/editor workflow verified two-paragraph text and persistence
on reopen while leaving a third scene unchanged; storage rollback coverage
passed. Strict affected-crate Clippy, compilation, formatting, harness syntax
and diff checks passed. An initial PTY expectation used the wrong dialogue
title and was corrected after inspecting the rendered screen. No T4 run or
human acceptance is claimed.

## 6 December 2026 — bulk character participation editor

After `26045bf`, a local Outline increment adds **Set Character
Participation…** for one or more selected scenes. Differing role values are
shown as mixed; the author can choose a role and apply the resulting set to all
selected scenes. The author can also create a character inline and associate it
with the selected scenes. Storage changes are transactional. Storage rollback,
bulk existing-character and inline-create production PTY workflows, persistence
on reopen, and the existing bulk POV PTY test pass. Relevant crate/test
compilation, strict Clippy, formatting and diff checks pass. This is not a full
regression or human acceptance result; no T4 run was started. See the handover
for next actions.

## 6 December 2026 — selected-scene location associations

Outliner metadata increment adds `Set Start Location…` and `Set End
Location…` for the focused selection, using a navigable chooser of existing
project locations. Both fields update as one database transaction per batch;
missing location or scene identities leave the batch unchanged. A production
PTY selects two scenes, assigns both locations, quits/reopens and verifies
both fields plus an untouched third scene (1/1, 22.49 s). Storage rollback and
clear tests pass (1/1); after the shared chooser refactor the bulk POV PTY also
passes (1/1, 13.78 s). Formatting, diff checks, terminal test-target compile
and warnings-denied Clippy for Storage/App/Terminal pass. This source is after
Alpha 97; human acceptance and wider bulk metadata remain open.

## 6 December 2026 — selected-scene POV assignment

Local outlining increment adds `Outline > Set POV Character…` for one or more
selected scenes, using existing project characters and a keyboard-navigable
chooser. Storage applies the references transactionally and rejects missing
scene/character identities without partial updates. Production PTY selects two
scenes, chooses Mara Vale, quits/reopens and confirms both assignments while
an unselected scene remains unset (1/1, 13.72 s). Storage transactional
coverage passes (1/1); terminal test-target compilation, formatting, diff
checks and warnings-denied Clippy for Storage/App/Terminal pass. This is
implementation plus automated evidence only; human acceptance and broader
bulk editing remain open. This source increment follows Alpha 97.

## 6 December 2026 — selected-scene planning target batch

The active source increment adds `Outline > Set Planned Words…` for one or
more selected scenes. It accepts a non-negative count or a blank value to
clear the targets. The Storage API updates the selected rows transactionally;
if any selected identity is missing, the operation rolls back. A production
PTY selects two scenes, applies 750, exits, reopens, and verifies both saved
targets while the third scene remains unchanged (1/1, 13.29 s). Storage
transaction/clear coverage passes (1/1), and the existing selected-scene
status/inclusion PTY still passes (1/1, 12.97 s). Formatting, diff check,
terminal test compilation and warnings-denied Clippy for Storage, App and
Terminal pass. Broader bulk metadata editing and human acceptance remain
incomplete. This source change is after frozen Alpha 97.

The active PTY harness also adds rendered-state synchronization around menu
category movement and startup readiness. No assertions were removed or
weakened, and no full suite has been rerun under the current policy.

## 6 December 2026 — exploratory Alpha 97 delivery policy

Alpha 97 is available at `test-builds/alpha-uat-97-c94c38f/`; launch with
`./test-builds/alpha-uat-97-c94c38f/run.sh`. It contains pushed source
`c94c38f6238f70af7f0a4c3ce957781b798c63e7`. The isolated offline release
build, synthetic project database integrity, package checksum validation,
startup/sample-open/clean-exit smoke, packaged pane-prefix regression and
diagnostic-sidebar production PTY workflow passed. The package verifier
passes. This is an exploratory Alpha: T4 did not pass on the prior app
revision, and human acceptance remains pending. Exact test gaps and known
outlining limitations are inside the package's `KNOWN-LIMITATIONS.md`.
Managed retention now has Alphas 95–97; incomplete Alpha 89 remains untouched
and unmanaged.

Author policy now permits Alpha UAT after isolated compilation, package
integrity and basic launch/sample-open/clean-exit verification; a passing T4
suite is not required for exploratory packages. Do not run routine full T4.
The latest full regression on `e1d4606` recorded 4 intermittent PTY failures
(each passed individually on that same revision); see `tools/UAT_KNOWN_LIMITATIONS.md`
and the ignored local report `test-reports/alpha97-t4-e1d4606-20261206.txt`.
No root cause has been established, and no test failure is being represented
as a pass. Full T4 remains a Beta-preparation gate.

Alpha 97 is built from the latest pushed revision by the safe isolated
packaging script. Its manifest carries known failures and unverified items;
human acceptance remains pending. Continue functional v1.0 development while
awaiting UAT. Next implementation focus remains completing the practical
novel outlining workflow; use focused tests and avoid another full T4 run.

## 6 December 2026 — Alpha 96 human UAT failed; Alpha 97 repairs in progress

Alpha 96 is rejected for sustained authoring. The current corrections cover
chapter/section keyboard insertion, return from an opened manuscript to its
originating Outline, bracketed desktop paste, multiline synopsis persistence,
Goal/Outcome editing, in-place creation and immediate association of planning
entities, custom-only metadata editing, and visible empty-outline instructions.
Focused production PTY workflows and unit/render tests pass; see
`DEVELOPMENT_HANDOVER.md` for exact commands and results. Human retest remains
required.

The latest full T4 attempt on `86b7281` did **not** pass: 3 production PTY
failures and 1 ignored private-fixture test. Each of the three previously
failing PTY journeys passed individually on `754d40a`. A new T4 run on
`754d40a` then found that history-based Esc return also left a directly opened
chapter-prose editor. That deterministic failure was corrected locally by
making return an explicit Enter-from-Outline action and restoring the exact
origin pane selection/scroll. Focused unit tests for both the return and
direct-open idle-Escape behavior and the production Outline PTY pass. The
correction is uncommitted; Alpha 97 remains blocked on committing it and a full
T4 pass on its exact revision.

## 6 December 2026 — Alpha 95 regression failures reproduced and corrected locally

Alpha 95 is still the latest immutable package and remains exploratory. The
full T4 run on `f2bafb0` reported 14 PTY failures. Targeted reruns identified
stale PTY assumptions about menu context, selected outline nodes, visible
labels and idle Escape behavior; those journeys were corrected to exercise the
named current UI and verify the intended target/persisted state. A real
Spell Check defect was fixed: result refresh erased the project-dictionary
success notice. The notice now remains visible after the matching findings are
removed.

Targeted production PTY checks now pass for the split Outline/Cards workflow,
four chapter-removal workflows, structural undo/redo, final Scene Cards return,
project opening, live counts/save, independent-pane/external-text workflow,
Scrivener import/edit/reopen/compile, spell correction, Ignore All, and
dictionary add/recheck. Formatting, Python syntax, strict terminal Clippy and
10 spelling unit tests also pass. The **full T4 workspace/PTy rerun is pending**
on the next exact committed revision, so no new Alpha package is ready yet.
Only after T4 passes will the next numbered UAT be built. The full regression
must include 100% of the suite; no failed/skipped PTY result will be hidden.

## 6 December 2026 — scene-row sorting committed; full T4 rerun pending

Alpha 95 is an immutable package from pushed revision `6bbf035` at
`test-builds/alpha-uat-95-6bbf035/`; launch with
`./test-builds/alpha-uat-95-6bbf035/run.sh`. Build, package smoke and checksum
verification passed. Alpha 95 is exploratory, not a full T4 regression or
human acceptance. Alpha 94 has the same exploratory-only caveat; it has not
reverified all previously working functionality against that exact revision.
The next UAT candidate must pass a full workspace and production PTY regression
on its exact source revision before packaging.

Commit `69e768d` adds named `Outline > Sort Scene Rows…` selection (Manuscript
order, Scene title, Status, Actual words), applies
sorting within sibling scene rows in both Outline and Scene Cards, persists the
choice per pane, and leaves saved manuscript positions unchanged. Production
PTY verifies menu access, rendered sorting in both views, close/reopen and each
scene's original persisted chapter and position (1/1, 35.87 s). Focused
Outline unit tests pass 47/47 and related column/filter PTY workflows pass
3/3. Warnings-denied terminal Clippy passes. The initial PTY exposed that
command registration alone did not add an action to the explicit Outline menu;
the menu projection is fixed. Its next failing assertion used a creation-time
database listing as a proxy for manuscript order; it now checks actual stored
positions. Its first full T4 attempt passed workspace formatting/Clippy and
most workspace targets but failed the generated keymap-reference consistency
test before integration/PTy targets. The review-only keymap reference and
registry disposition inventory have now been regenerated; their targeted
consistency test passes. No proposed keymap was activated. A complete T4 rerun
on the updated committed revision is required before Alpha 96 or any next UAT.

Managed retention currently keeps Alphas 93–95. Missing/incomplete legacy
entries are deferred without deletion; Alpha 89 remains unmanaged/preserved.
Outlining implementation and automated verification are not human acceptance.

## Historical status entries

## 6 December 2026 — saved-query filtering in the Outliner in progress

The local increment adds a named Outline menu workflow to apply existing typed
saved scene queries to the pane's hierarchy. The pane-local filter persists in
session state; Outline and Scene Cards share the matching scene projection and
ancestor headings without changing stored manuscript ordering. A production
PTY journey verified menu selection, filtered rows, Scene Cards parity,
close/reopen, and unchanged stored placements (1/1, 33.35 s). Focused Outline
tests pass 45/45; terminal test-target compilation, strict Clippy, formatting
and diff checks pass. Configured planning columns also appear in Scene Cards;
the PTY verifies synopsis and POV values there (1/1, 32.82 s). These changes
are not yet committed. Sorting and bulk metadata editing remain incomplete;
human acceptance remains open.

## 11 December 2026 — cross-Chapter Section movement acceptance

A production PTY now moves a populated Section from beneath Chapter One to
Chapter Two with Shift+Down, then back with Shift+Up. Its nested Chapter,
Scene, scene prose, and the Section's own multiline prose are retained; after
quit/reopen, parent IDs, positions, sibling Section, and canonical prose are
checked. The first PTY assertion incorrectly required the following sibling to
fit in the small tree viewport; persisted records showed it remained at the
correct next position. The check now distinguishes visible selected subtree
from full saved sibling order. The production workflow passes (1/1); this
clarifies coverage rather than claiming a previously broken operation was
fixed. Human UAT remains open; no T4 run.

## 6 December 2026 — configurable Outliner columns; Alpha 93 available

Pushed checkpoint `4410f7858f3d788ca1db9c12efeb07db07af9434` adds per-pane Compact, Planning and Progress
column presets and optional planning metadata columns, persisting them in the
workspace snapshot. Outline and Scene Cards use the shared hierarchy renderer;
inclusion remains visible. A production PTY flow applies Planning, verifies
rendered word-target/synopsis values, reopens the project and verifies they
remain present (1/1, 26.88 s); focused Outline unit tests pass 45/45. Formatting,
terminal compilation and warnings-denied terminal Clippy pass. A stale test
screen size after PTY resize was corrected in the test harness. This is
implementation and automated verification only; no human acceptance is
claimed. Metadata filters, presentation-only sorting and bulk metadata editing
remain incomplete; Alpha 92 predates this work.

Alpha UAT 93 is at `test-builds/alpha-uat-93-4410f78/`; launch with
`./test-builds/alpha-uat-93-4410f78/run.sh`. Its bundle verifies and package
smokes passed. Retention initially reported stale Alpha 88 and incomplete
Alpha 89 managed entries. Pushed retention correction `8e27bac` now keeps
verified Alphas 91–93, preserves Alpha 90 writable data before pruning that
bundle, and defers stale/incomplete paths. Alpha 89 remains untouched and is
classified unmanaged/preserved. Alpha 93 remains verified; source changes
after its revision are not in that package. This is not full T4 or human
acceptance.

## 6 December 2026 — Alpha 92 and outlining workflow in progress

Alpha UAT 92 is an immutable package from pushed revision
`1e4071ce0c8d3bf151454177b2529d51e8d6a310` at
`test-builds/alpha-uat-92-1e4071c`; launch with
`./test-builds/alpha-uat-92-1e4071c/run.sh`. It passed package build, startup,
sample-open, pane/session, sidebar-navigation, checksum and integrity checks.
Its evidence is an exploratory snapshot, not a complete workspace/PTy
regression or author acceptance.

Pushed implementation checkpoint `9ff013d` adds persisted synopsis and
planned-word fields to structural nodes; a multiline, WIDE-clipboard-capable
synopsis editor for scenes, chapters and sections; and a keyboard-focusable,
scrolling Selected Outline Item panel shared by active and inactive Outline
panes. Duplicating a structural branch now copies chapter/section synopses.
Verification: targeted storage structural tests (12/12), schema tests (5/5),
storage/app/terminal test-target `cargo check`, strict Clippy for those crates,
and the production scene-planning PTY journey (1/1, 241.68 s), which edits and
reopens multiline scene and chapter synopses and exercises character, plot and
custom-metadata workflows. Formatting and diff checks pass. Configurable
Outliner columns/presets and metadata-driven filters remain incomplete; Alpha
92 predates this checkpoint and no new UAT package is claimed. Human
acceptance remains open.

## 6 December 2026 — independent UAT packaging and retention

Added a one-command latest-pushed-revision UAT builder, detached packaging
worktree, durable Alpha numbering, persistent timestamp/revision state, staged
verification, atomic publication, and three-package managed retention.
Writable project/preferences data are copied and verified before an older
package can be pruned; active packages are deferred. Synthetic tests cover
counter persistence, failed builds, data preservation, corrupt bundles and
symlink rejection (5/5). Full production packaging remains the next checkpoint;
no UAT candidate or T4 pass is claimed until that completes. See
[BUILDING_UAT.md](BUILDING_UAT.md).

## 6 December 2026 — active scene context is pane-owned

A non-manuscript pane no longer treats its selected row as an index into the
global scene list. Scene-specific commands use the pane's explicit `scene_id`
context, or have no scene target when the pane is context-free. The focused
regression `non_manuscript_pane_uses_explicit_scene_context_not_its_row_index`
passed (1/1); `cargo fmt --all -- --check` and `git diff --check` passed. This
change is part of #79, which remains in progress. Alpha UAT 91 is the next
requested candidate; package only from a committed verified revision and keep
all prior bundles intact.

## 6 December 2026 — scratch and external buffers have no scene target

The generic empty `manuscript-editor` placeholder keeps its existing selected
scene fallback, but other non-scene Editor buffers such as Scratch and
external text resolve to no scene. The stale-index identity and scratch
isolation tests pass (2/2); the production external-text read-only PTY passes
(1/1, 24.74 s). Terminal check, strict Clippy, formatting and diff checks
pass. #79 remains open for wider pane routing migration and human acceptance.

## 6 December 2026 — editor panes cannot inherit an unrelated scene target

Editor panes now return a scene action target only for a scene-backed buffer;
Scratch, external-text and other non-scene buffers no longer fall through to
the global scene selection. The Scratch isolation and stale-buffer-index tests
pass (2/2); external text read-only production PTY passes (1/1, 24.74 s).
Terminal check, strict Clippy, formatting and diff checks pass. This is a
focused #79 target-identity correction; human acceptance remains open.

## 6 December 2026 — editor action target follows the stable buffer identity

For Editor panes, `active_scene()` now resolves the scene from the pane's
`scene:<id>` buffer identity before consulting a selection index. This avoids
targeting the wrong scene if outline rows have changed since the editor opened.
The focused-buffer/stale-index regression and cached-document focus unit pass
(1/1 each); the production three-pane author workflow passes (1/1, 142.65 s).
Terminal test-target check, strict Clippy, formatting and diff checks pass.
This is a targeted #79 correction; overall pane migration and human acceptance
remain open.

## 6 December 2026 — latest pushed pane resolver checkpoint

Checkpoint `7abd1d6` is pushed. `active_scene()` reads workspace and selected
row from the registered focused pane. Search-subset persistence and independent
search-pane context tests pass (1/1 each); terminal test-target check, strict
Clippy, formatting and diff checks pass. #79 remains in progress; human
acceptance is open.

## 6 December 2026 — active scene lookup uses the focused pane record

`active_scene()` now reads workspace and selected row from the registered
focused pane explicitly. The search subset persistence test and independent
search-pane context test pass (1/1 each); terminal test-target check, strict
Clippy, formatting and diff checks pass. This is a source-ownership migration
with unchanged selection behavior. #79 remains incomplete; human acceptance is
open.

## 6 December 2026 — pane focus and session state read from pane records

Pushed checkpoint `c7e8b80`. Focus validation and session checkpointing now
read focused/peer pane view state directly from registered pane records rather
than the implicit `AppState` focused-pane facade. Focus transition and shared
document session/narrowing tests pass; restored-pane and pane restore/close
production PTY journeys pass (1/1 each, 26.21 s and 20.39 s). Terminal test
check, strict Clippy, formatting and diff checks pass. #79 architecture work
continues; the facade and legacy session readers remain, and human acceptance
is open.

## 6 December 2026 — focus transitions validate the target pane directly

Pane focus now reads the previous workspace and validates target view state
from registered pane records rather than routing those checks through the
implicit `AppState` focused-pane facade. The focus-transition unit test and
the production restored-pane/buffer PTY journey pass (1/1, 26.21 s). Terminal
test-target check, strict Clippy, formatting and diff checks pass. #79 remains
under migration; the facade and remaining legacy assumptions are not yet
removed, and human acceptance remains open.

## 6 December 2026 — editor viewport follows its registered pane

Viewport-follow now reads the focused pane's geometry, cursor, scroll and
narrowing only after matching that pane's buffer identity to the requested
document, then writes scroll back to that pane. Unit coverage passes; production
PTY coverage passes for long documents/resizing (1/1, 11.73 s) and independent
split-pane scrolling (1/1, 20.56 s). Terminal check, warnings-denied all-target
Clippy, formatting and diff checks pass. #79 remains open for further migration
and human acceptance.

## 6 December 2026 — shared undo/redo updates the owning pane directly

After a shared-document edit changes text shape, cursor, selection, extra
cursors and narrowing are now clamped directly on the focused registered pane.
The document history remains buffer-owned; no pane snapshot is restored and
peer view state is untouched. Three focused shared undo/redo tests pass,
including independent selections/cursors/narrowing. The production three-pane
author workflow passes (1/1, 141.13 s), including edit, undo, structure,
clipboard, save and reopen. Terminal check, warnings-denied all-target Clippy,
formatting and diff checks pass. #79 remains in progress; human acceptance is
open.

## 6 December 2026 — additional pane journeys verified on `d430d04`

On exact commit `d430d04`, production PTY journeys passed for independent
Research context (1/1, 38.82 s) and the complete independent editor/external
text workflow (1/1, 114.15 s), including cross-pane internal clipboard transfer,
outline switching and persisted manuscript content. The exact former Scenes
pane and split interactive Outline/editor journeys also passed. This is targeted
T2 verification; full T4 regression and human acceptance remain outstanding.
The populated-project startup/open workflow also passed (1/1, 4.11 s): the PTY
checks for a selected outline item, absence of the old Included/Excluded layout,
opening the selected scene, and persistence of chapter/text. This is automated
evidence for the #79 P0 report, not human acceptance.

## 6 December 2026 — Split stops copying focused view state back into its pane

Removed redundant cursor, scroll, selection, narrowing, extra-cursor, workspace
and selected-row checkpoint copies during pane split. The selected outline
identity and initial new-pane selection behavior remain intact. Production PTY
journeys pass for the formerly unregistered Scenes pane (1/1, 2.77 s) and split
interactive Outline/editor workflow (1/1, 67.88 s); formatting and diff checks
pass. #79 remains under migration and human acceptance is open.

## 6 December 2026 — Reference Library list/scroll state is pane-explicit

Reader list selection and content scroll now use the focused registered pane
in production interaction and rendering paths, alongside the reader-specific
state migrated in `ea47e3f`. The independent-reader state restore unit test and
production Research menu/note PTY passed (1/1; 12.12 s). Terminal check,
warnings-denied all-target Clippy, formatting and diff checks passed. This
reduces reader paths through the compatibility dereference but does not remove
that facade globally; #79 acceptance remains open.

## 6 December 2026 — Reference Library navigation state is pane-explicit

Reference offset, reader/list focus, passage-selection anchor and active versus
removed-list state now use explicit focused registered-pane access rather than
implicit `AppState` dereference. The independent Reference Library pane
restoration test and reading-render unit test pass; the production Research
menu/note PTY passes (1/1, 12.19 s). Terminal check, warnings-denied all-target
Clippy, formatting and diff checks pass. This is one bounded #79 migration
step; the compatibility facade remains and human acceptance is still open.

## 6 December 2026 — Reference Library document identity is pane-explicit

Reference Library open/read/annotation/bookmark/removal/rendering paths now
resolve the active reference ID through the registered focused pane rather
than AppState field dereference. Four reader-related unit tests pass, including
independent pane restoration and rendered annotations; the production Research
menu/reference PTY passes 1/1 (12.05 s). Check, strict Clippy, formatting and
diff checks pass. Other reader-local navigation fields remain to be migrated;
#79 acceptance remains open.

## 6 December 2026 — focused-pane Search scope routing

Search scope assignment/clearing now resolves the registered pane directly in
the five production scene-search paths. The related terminal unit group passes
18/18, including separate Search result contexts and search/Outline restore.
Formatting, terminal check, strict all-target Clippy and diff checks are run for
this increment; no production input or rendering path changed. #79 and human
acceptance remain open.

## 6 December 2026 — explicit focused-pane Outline scope routing

Outline restore, hoist/widen availability and widen execution now resolve the
registered focused pane directly instead of reaching its scope through
`AppState` dereference. The scope/search-across-peer-view and narrowed-outline
save/reopen unit regressions pass (2/2). The production Spell Check origin
closure PTY also passes on current source (1/1, 10.26 s). Formatting, terminal
test compilation, strict focused Clippy and diff checks pass. The broader
focused-pane facade remains and #79 acceptance is open.

## 6 December 2026 — production terminal latency probe

Connected the existing synthetic latency harness to a repeatable Linux
production-PTY integration test. It records visible edit latency, navigation
handler/render latency and autosave/session timings while verifying clean
application exit. Two debug/test-profile runs passed after correcting a
harness sequencing race: edit input-to-visible p50 51.8–54.1 ms / p95
58.3–68.6 ms; navigation p50 50.4 ms / p95 52.2–53.3 ms. The optimized
release-profile run passed: edit p50 6.23 ms / p95 6.24 ms; navigation p50
4.95 ms / p95 9.16 ms; handler p95 2.36 ms; draw p95 6.80 ms; one autosave
sample 14.8 ms. This synthetic single-scene sample does not establish
large-project performance. It does not justify a speculative event-loop change;
human sustained-session acceptance remains open.

## 6 December 2026 — pane-local viewport ownership

Editor viewport width, height and last rendered rectangle now live in
`PaneState`, not as application-wide focused-view fields. The focus-state unit
regression, long-document/resize production PTY (11.24 s), and independent
split-scroll PTY (20.70 s) pass. Compilation, strict Clippy, formatting and
diff checks pass. Commit `7822905` is pushed. This is an incremental #79
state-ownership change; human acceptance remains open.

## 6 December 2026 — production Compile navigation journey

Added a Linux production PTY workflow that opens Compile Diagnostics, advances
through two source findings and returns to the first after focus moves to
manuscript panes. It verifies visible target text and that the original
documents remain unchanged. Result: **1/1 passed in 13.46 s**. This supplements
the terminal unit target result below; automated checks do not establish human
acceptance.

## 6 December 2026 — terminal regression checkpoint

The four-worker terminal unit target initially exposed ten failures. Fixed
session restore of saved hashes for active scene/direct-prose buffers,
diagnostic navigation state after focus changes, and search navigation from
unsaved assembly drafts. Corrected tests that still asserted legacy session
fields, old UI wording, stale find results or the compatibility editor dirty
flag; the underlying behaviours remain asserted against current pane/buffer
state and persisted results. The keybinding reference was regenerated from the
current command registry. Final affected-crate result: **679 passed, 0 failed,
4 ignored in 285.05 s at four workers**. Focused regressions pass. This is
automated verification only; pane architecture remains in progress and human
acceptance is still open. No UAT candidate was produced.

## 6 December 2026 — Series state is pane-local (68b2c2f)

Series root selection and reference/removed-book view context have moved from
`AppState` into each pane. The new two-pane focus regression and all 11
`series_` unit tests pass; strict terminal Clippy, formatting and diff checks
pass. This bounded state-ownership migration did not change command dispatch or
rendering, so production PTY tests were not rerun. The commit is pushed; #79
and human acceptance remain open.

## 6 December 2026 — pane-local navigation history

Commit `c051cf5` moves workspace and manuscript-location navigation stacks
into the pane. The new focus-switch regression plus existing previous/next and
find-return tests pass (3/3); terminal check, strict Clippy, fmt and diff
checks pass. Command dispatch is unchanged, so no extra PTY run was needed.
#79 remains incomplete and human acceptance is open.

## 6 December 2026 — revision and diagnostics navigation by pane

Commit `c7945c6` moves revision identity/hunk position, proposal-review
selection and compile-diagnostic navigation into each pane. The focus-switch
regression and three relevant revision/proposal/diagnostic tests pass (4/4),
with terminal check, strict Clippy, fmt and diff checks. No PTY rerun for this
in-memory state change; #79 human acceptance remains open.

## 6 December 2026 — independent search pane state

Commit `31313ec` moves search hits, match locations, result rows, navigation
index and saved-query identity to the registered pane. The focus-switch unit
regression, 12 matching unit tests and 5 related production PTY journeys pass
(61.8 s); strict terminal Clippy, crate check, fmt and diff checks pass. Search
results remain transient across project restarts, as they were previously.
Human UAT and #79 acceptance remain open.

## 6 December 2026 — planning-board pane state migration

Commit `805158a` stores planning-board identity, viewport, and pointer gesture
state on each pane. New session snapshots persist board context per pane; old
global board context still migrates to the focused pane. The two-pane save /
reopen regression plus all five planning-board unit tests pass, as do terminal
check, strict all-target Clippy, formatting and diff checks. Human UAT and the
remaining #79 architecture are open.

## 6 December 2026 — revalidate explicit-save sources before publishing

The new explicit-save generation is checked against live managed-file hashes
and external database revision immediately before its manifest is published.
Deterministic tests mutate an attachment and commit through a second SQLite
connection during staging; both attempts preserve the old baseline and clean
up the unpublished candidate. The complete `story-storage` suite passes
(147/147), as do focused tests, strict storage Clippy, formatting and diff
checks. A narrow external-writer race remains after final validation and
before rename; this does not establish transactionality across files. Terminal
workflows and human acceptance remain open.

## 6 December 2026 — persist reading and assembly context on their pane

New snapshots omit legacy top-level reading-document/offset and assembly-draft
identities; pane records retain the active context, and old session fields
remain readable. Modern shared-view restore and legacy migration pass (2/2),
with formatting, strict terminal Clippy and diff checks passing. No PTY rerun
was needed for this serialization-only migration.

## 6 December 2026 — remove duplicate global scene selection from sessions

New pane-based snapshots omit `selected_scene`; old sessions still deserialize
it for fallback restoration. Shared pane state and legacy migration tests pass
(2/2); formatting, strict terminal Clippy and diff checks pass. No PTY rerun
was needed. The monolithic terminal target took 66 seconds to rebuild for
focused tests, reinforcing the documented tiered verification approach.

## 6 December 2026 — pane sessions no longer write a global workspace label

New snapshots omit the redundant top-level active workspace string and still
read it from legacy sessions. Shared-buffer pane view restoration and
maximized legacy-session restoration pass (2/2); formatting, strict terminal
Clippy and diff checks pass. The change is limited to session persistence;
the broader #79 migration remains incomplete.

## 6 December 2026 — remove duplicate active-document IDs from new sessions

New snapshots now rely on each pane's stable buffer identity instead of also
serializing a global active scene/content-unit ID. Legacy fields remain
readable for older snapshots. Shared-buffer view-state restoration plus two
legacy-session restoration tests pass (3/3); format, strict terminal Clippy
and diff checks pass. This does not complete #79 or human acceptance.

## 6 December 2026 — production Spell Check origin-close journey

The existing `closing_spellcheck_origin_retires_activity_through_the_production_pty`
test passes against the current build (1/1, 10.28 s). It exercises source
navigation with Spell Check retained as the active pane, then closes the
originating manuscript pane and verifies the temporary checker is removed and
the source remains unchanged. This covers that Linux PTY workflow; Windows
terminal delivery and human #33 acceptance remain open.

## 6 December 2026 — cross-platform project writer lock

Replaced the Unix-only project lock syscall with the already-used `fs2`
cross-platform file-lock implementation. Projects remain non-blocking,
exclusive-write locked, and multiple same-process storage services share the
existing lock guard. The focused process-lock tests pass (3/3), including
contention and release/reopen. Strict story-storage Clippy, formatting and
diff checks pass. All 145 `story-storage` tests pass, and the crate
cross-compiles for `x86_64-pc-windows-gnu`; native Windows/macOS execution
remains outstanding. This does not complete persistence safety or human
acceptance.

## 6 December 2026 — selected spelling context and count

Spell Check now renders the current error number, remaining count, misspelt
word, and the selected source sentence in the result row. The row also indicates
whether suggestions have loaded or how to request them. Two focused unit
regressions and the production broader-scope review/follow/save PTY pass
(1/1, 12.43 s). Terminal check, strict Clippy, format, Python syntax and diff
checks pass. This is partial #33 implementation; eager suggestions, complete
author-facing correction controls and human acceptance remain open.

## 6 December 2026 — remove duplicate reference-pane toggle

Removed the obsolete “Hide or Show Reference Panes” command and dispatcher
alias. Generic View-menu maximize/restore controls remain. The session,
reference View-menu, and curated menu/registry regressions pass (3/3); terminal
check, strict all-target Clippy, formatting and diff checks pass. The focused
production split Outline/editor View-menu PTY passes (1/1, 73.56 s). Human
#79/#83 acceptance remains open. See the handover; continue with the tiered
regression policy rather than repeating the full PTY suite for this bounded
change.

## 6 December 2026 — #79 remove inert reference layout state

Removed the no-op “Set Reference Split Layout” command and its app/session
preference; the actual recursive pane tree is the sole layout authority. Old
session JSON containing `reference_layout` still opens, and current sessions
omit it. Both approved split commands remain registered and their production
View-menu Outline/editor workflow passes. Focused session/menu tests 2/2,
production PTY 1/1 (55.45 s), terminal check, strict Clippy, formatting and
diff checks pass. Human acceptance and broader #79 migration remain open.

## 6 December 2026 — #88 keep plain-text redraws incremental while typing

The measured 100,000-row redraw scan after every edit is removed for ordinary
single-line typing, Backspace/Delete, line joins and Enter. A known plain-text
syntax hint remains cached when an edit cannot introduce Markdown triggers;
typing a trigger conservatively activates semantic projection. Ordinary
non-narrowed edits also avoid joining the full document solely to update
passage bounds. Debug-profile synthetic timings: 31.56 ms initial scan,
0.62 ms cached visible render, then 0.15–0.17 ms for three redraws after
ordinary edits, versus 27.55–28.07 ms before. Focused rendering, hint,
narrowed-passage and cursor tests pass, including Insert/Backspace/Delete/Enter
handlers on 10,000 lines; the production continuous-edit PTY passes too.
The optimized test-profile run measured 1.51 ms initial scan, 0.115 ms cached
render and 13–21 µs for three post-edit redraws. Terminal check, strict
all-target Clippy, formatting and diff checks pass. This remains a synthetic
renderer/edit-handler measurement, not a full packaged-app typing benchmark;
human acceptance remains open.

## 6 December 2026 — #79 session serialization boundary

New session JSON omits the obsolete `secondary_panes_hidden` migration field;
older snapshots remain readable. The focused current-session serialization
and legacy-session migration tests pass (2/2). This is not a claim that the
broader pane migration or human acceptance is complete. `cargo fmt --all --
--check`, terminal `cargo check`, warnings-denied all-target terminal Clippy,
and `git diff --check` pass. T0–T1 verification is complete; no PTY rerun was
needed for this serialization-only change. See the handover.

## 6 December 2026 — #88 continuous viewport performance and PTY sequence

The 100,000-row plain-text viewport now takes 28.30–29.38 ms for its initial
syntax scan and 0.25–0.67 ms to render 10 visible rows with the hint cached,
avoiding the 1.84 s full projection. The cache invalidation/Markdown activation
unit, continuous rendering units (2), and production Outline-to-continuous
editing PTY pass. Two PTY attempts exposed a harness sequencing ambiguity:
Ctrl+/ was sent immediately after Escape, before a distinct Escape event had
completed. The harness now waits one input/render interval, after which the
exact production journey passes (18.31 s). All-target strict terminal Clippy,
formatting, Python syntax and diff checks pass. Three repeated redraws after
editing in the 100,000-row test each took 27.55–28.07 ms in the Cargo test
profile because the syntax hint must rescan the full buffer. Release-profile
typing performance remains unmeasured. No full workspace/PTY rerun was made
under T0–T5. See the handover for details.

## 6 December 2026 — #88 continuous rendering fast path for plain prose

Corrected a measured cost introduced by semantic continuous rendering: the
100,000-row plain-text case fell from 1.84 s to ~30.05 ms combined (29.38 ms
initial syntax scan; 0.67 ms render with cached hint) by avoiding full Markdown
projection and full display-line arrays. A cached syntax hint is invalidated
after edits; tests verify plain-to-Markdown transitions. The semantic
formatted path and production edit/save/reopen PTY still pass. The syntax scan
after edits on very large buffers and repeated-edit latency remain unmeasured.
T0–T2 passed; no full suite rerun. Details are in the development handover.

## 6 December 2026 — #88 continuous view preserves semantic formatting

Continuous editing now renders semantic Markdown formatting in the combined
manuscript view, maps cursor/selection positions through formatting, and keeps
the canonical source unchanged. Source mode continues to expose Markdown.
Evidence: focused rendering unit tests 2/2; production Outline-to-continuous
editor PTY 1/1 (18.00 s); terminal all-target strict Clippy, formatting,
Python harness syntax and diff checks passed. One initial PTY attempt failed
at a workflow assertion and the rerun passed; its cause was not established.
Human acceptance remains open. This bounded change did not trigger a full
workspace/PTY rerun under T0–T5; see the handover for test details.

## 6 December 2026 — #79 external text idle Escape

The production external-reference pane handler no longer treats idle Escape
as pane cycling. A new assertion in the existing production pane-buffer PTY
first reproduced the unwanted focus change, then passed after the correction:
two Escapes preserve Pane 2 focus and the external buffer, followed by the
journey's existing cross-pane copy, save/reopen, and view checks. PTY: 1/1,
114.58 s. Formatting, test-harness Python syntax, diff check and terminal
all-target strict Clippy pass. Automated Linux evidence only; human UAT and
Windows Terminal acceptance remain open. T0–T2 were used; the full 2,446-second
PTY suite was not rerun for this bounded change.

## 6 December 2026 — #79 mouse-focus preserves another pane's Outline selection

The production three-pane PTY now exercises Pane 3 changing from Scene Two to
Outline, selecting Chapter Six, then losing and regaining mouse focus without
changing its view or selected item. It explicitly switches Pane 3 back to
Editor and continues the existing editing/autosave/clipboard/session workflow.
Final PTY: 1 passed (140.31 s). The initial attempts were harness issues (fixed
equal-width click assumption; one click was on a selectable outline row), not
application failures. No application behavior changed. Linux automation only;
human and Windows Terminal acceptance remain open.

## 6 December 2026 — #79 Escape is no longer a hidden view switch

Removed pane-local Outline return contexts and the Editor/WordStar Escape
dispatch that consumed them. Escape now leaves an opened manuscript in its
current pane; the author explicitly changes views through View. Updated
interaction-design KEY-08 to supersede the former “return to originating view”
interpretation for idle Escape. Evidence: focused unit tests 2/2; production
Outline editing PTY 1/1 (20.75 s); terminal all-target strict Clippy, fmt,
Python syntax and diff checks pass. Human UAT remains open. This does not claim
the broader #79 pane architecture is complete.

## 6 December 2026 — #88 grouped delete/cut history

Continuous multi-document deletion uses the grouped history created by the
shared replacement path; it no longer adds or removes a single-buffer history
entry. Regression evidence: focused unit 1/1; production Outline deletion/
Undo PTY 1/1 (9.91 s); terminal all-target strict Clippy, fmt check, Python
harness syntax and `git diff --check` pass. The PTY initially asserted a
transient status string which autosave replaced; it now verifies visible source
content after an additional Undo. Human acceptance and #88/#79 remain open.

## 6 December 2026 — #88 replacement work is limited to selected documents

Continuous cross-document replacement no longer copies every document in a
chapter view. It stages only the endpoint-to-endpoint source range and the
document service validates/applies the range directly without constructing a
display projection. A terminal unit case removes a later unrelated buffer and
verifies grouped replace/undo/redo still succeeds. All 42 `story-document`
tests, the focused terminal unit, and the production continuous-edit PTY pass;
the PTY took 6.63 s. Strict warnings-denied Clippy for both affected crates,
formatting and diff checks pass. No end-to-end typing or latency claim is
made. The full workspace/PTy gate and #88/#79 human acceptance remain open.

## 6 December 2026 — #79 Find navigates away from unsaved text safely

Find no longer blocks navigation to another matching scene just because the
focused scene has unsaved edits. The source remains in its registered dirty
buffer; Save after navigation writes both documents. The focused unit test and
production PTY journey pass. PTY verifies the target pane heading and prose,
then Save/reopen verifies source and target contents. One initial test attempt
used case-sensitive input against lowercase prose; the fixture query was
corrected. Final PTY: 1 passed, 0 failed, 4.83 s. Human acceptance remains
open.

## 6 December 2026 — #88 source-local continuous selection copy

Ctrl+C for a continuous selection now extracts byte ranges directly from the
participating source line buffers. It no longer joins every manuscript buffer
and builds a full projection for a copy action. The result is checked against
the existing projection for same-document and forward/reverse cross-document
UTF-8/grapheme selections, including an empty intermediate source. Focused
equivalence/dirty-container tests, the production cross-source clipboard and
edit/undo/save/reopen PTY, terminal all-target warnings-denied Clippy, format
and diff checks pass. #88 remains open; grouped history and Save All durability
limitations are unchanged, and human acceptance remains open.

## 6 December 2026 — #79 outline target and peer-pane isolation

The production pane-buffer PTY journey now opens the selected `Later` scene
from Pane 2's Outline while Pane 1 displays a read-only external reference and
Pane 3 holds dirty scratch text. It asserts the correct target identity and
visible text, preservation of both peer panes, and safe explicit discard/close
of the scratch pane. The first test attempt had an incorrect expected target;
the rendered screen showed the correct selected scene had opened. The final
journey passes (1/1, 113.01 s); terminal all-target warnings-denied Clippy,
format and diff checks pass. This is Linux production-PTY evidence, not human
acceptance or Windows Terminal verification. #79 remains open.

## 6 December 2026 — #88 continuous render latency follow-up

Continuous-view rendering no longer builds a full text projection on each
draw. It calculates source row offsets and renders directly from the visible
source rows, and maps selection anchors without joining the complete source
text. The 100,000-row synthetic document with a 10-row viewport took 213.63 µs
in the latest focused local run, compared with 48.06 ms immediately before
viewport-only rendering. This is render-helper timing, not end-to-end typing
latency. Focused render/offset, dirty-container, cross-document replacement/
undo, unsaved recovery and Save All conflict tests pass; production continuous-
edit PTY passes; terminal all-target strict Clippy, format and diff checks pass.
#88/#79 remain incomplete and human acceptance remains open. Verification
followed the repository T0–T5 policy; the full workspace and PTY suites were
not rerun for this bounded render-path change.

## 6 December 2026 — #88 multi-document Save All conflict/recovery

A cross-source edit followed by an external scene modification exercises Save
All: the prose source saves, the externally changed scene remains untouched,
WIDE retains the scene edit as dirty, and session reopening exposes its
recovered text while preserving both disk states. Focused regression,
warnings-denied terminal Clippy, format and diff checks pass. Save All can
partially write earlier documents before a later conflict; atomic multi-file
save is not provided. Human acceptance remains open.

## 6 December 2026 — #88 continuous-view viewport rendering

Continuous editing now generates styled rows only for the visible viewport and
keeps the source cursor visible as the projection scrolls. Both focused and
inactive panes use local scroll and viewport state. A synthetic 10,000-row
render emitted ten visible rows in 9.64 ms in this environment. Focused render,
cross-document edit/recovery unit tests, production PTY journey, strict
warnings-denied terminal Clippy, formatting and diff checks pass. Projection
metadata still scans full source text on each draw; this is not a claim of
constant-time redraw or benchmarked author typing latency. Human acceptance
remains open.

## 6 December 2026 — #88 recovery of unsaved grouped edits

Verified session recovery after an unsaved cross-source replacement: the
canonical prose and scene files remain unchanged, while separate recovery
buffers preserve each affected document's edited text and the UI reports
recovered manuscript content. Focused recovery regression passes. This protects
text, not grouped undo history; atomic multi-file Save All and conflict recovery
remain open. Large-view rendering still needs a measured performance check.

## 6 December 2026 — #88 grouped replacement interleaving check

An independent edit on one source prevents a pending cross-document Undo until
that later edit is undone; neither source is partially changed. The grouped
replacement then undoes/redoes both documents as one operation. Production PTY
verifies Shift+Arrow selection, clipboard copy, cross-source replacement,
single-step undo, then edit/Save/Outline/reopen. Focused unit and PTY pass;
terminal warnings-denied Clippy, formatting and diff checks pass. Group history
is not persisted across restart and multi-file Save All is not atomic; crash,
recovery and conflict paths remain to verify. Large continuous-view performance
and semantic Markdown remain outstanding; human acceptance is open.

## 6 December 2026 — #88 grouped multi-document replacement, partial

Continuous selections can now be replaced by typing/paste, deleted, or cut
without creating a flattened manuscript buffer. A single grouped undo/redo
updates every affected source buffer when that group is topmost in each
document history; unsafe interleaving is refused. Focused regression verifies
two-source replacement, group Undo/Redo and Save All persistence. Production
PTY exercises Shift+Arrow across prose/scene, internal copy, cross-source
replacement, one-step undo restoring both documents, then scene edit, Save,
Outline return and reopen. Focused unit and PTY tests pass; strict terminal
Clippy, formatting and diff checks pass. Limits: file Save All is not atomic,
group history is not persisted over restart, crash/recovery paths need
verification, large continuous-view rendering is unprofiled, and semantic
Markdown presentation is incomplete. Human UAT remains open.

## 6 December 2026 — #88 cross-source selection, partial

Continuous-editor selection now keeps a document ID and byte-offset anchor as
the caret crosses source boundaries. Rendering highlights each source-local
range, and Ctrl+C copies prose while omitting synthetic boundaries. Production
PTY verifies Shift+Down across chapter prose into a scene, Ctrl+C, then typing,
Save, return to Outline, reopen, and content integrity by document identity.
Focused test passed; continuous unit subset 3/3; PTY 1/1; terminal warnings-
denied Clippy, formatting and diff checks passed. A fixture initially had an
empty prose body and gave a misleading failure; the fixture was populated and
the test passed. Cross-source cut/delete/paste/replace is not implemented;
per-document undo cannot safely represent one multi-document edit yet. Human
acceptance remains open.

## 6 December 2026 — #88 cross-document selection and clipboard, partial

The continuous manuscript pane can now extend a selection across ordered source
documents using Shift+Arrow. It stores the anchor with the source identity and
byte offset, maps highlighted spans back into each source, and copies selected
prose through WIDE's internal clipboard without copying synthetic boundary
labels. Entering the continuous view resets stale selection/scroll from the
previous document. The production PTY workflow verifies the real Shift+Down,
Ctrl+C, subsequent scene edit, Save, return to Outline and reopen; saved scene
content changes while the chapter prose stays intact. Relevant terminal unit
tests passed, including 3 continuous-edit tests; PTY 1/1; warnings-denied
terminal Clippy, formatting and diff checks pass. This is not complete #88:
cross-source deletion/replacement/paste and multi-buffer undo/recovery are still
unimplemented. Human acceptance remains open.

## 6 December 2026 — #88 continuous manuscript editing, partial

Populated chapter/section activation now creates a transient view over the
ordered existing scene and direct-prose shared buffers. Cursor movement across
source boundaries switches document identity without flattening or persisting
a replacement copy. Session restoration retains source order, and dirty source
buffers are not overwritten. A production PTY journey edits a prose source and
a following scene, saves, returns to Outline, reopens the project and verifies
the persisted scene edit and unchanged prose. Verification: terminal unit suite
665 passed, 4 ignored at four workers; continuous projection render test 1/1;
production PTY journey passed; terminal strict Clippy, formatting and diff
checks passed. A strict Clippy warning found during the initial checkpoint was
fixed and affected checks rerun. #88 remains open: cross-document selection,
copy/cut/paste, delete/replace, semantic Markdown presentation and large-book
render performance still require implementation and workflow coverage. Human
acceptance is not established. Current uncommitted implementation is in
`apps/terminal/src/main.rs`, `apps/terminal/src/pane_registry.rs` and the
continuous-edit PTY test; do not stage user-owned `UAT/` or Python cache files.

## 5 December 2026 — #88 grapheme-aware coordinate mapping

Added terminal-compatible grapheme-column/source-byte mapping to the transient
continuous-edit projection. Focused regression verifies combining marks,
emoji, round trips, invalid interior-byte offsets and non-editable boundaries.
The focused `story-document` test, formatting and diff checks pass. This does
not yet provide a continuous editing UI; #88 remains open. The next step is
integration with shared live document buffers and source-aware editing.

## 5 December 2026 — #88 ordered source descriptor layer

Added an application-service query for the stable scene/direct-prose identities
within a selected structural subtree or the whole outline. It orders direct
section/chapter prose and placed scenes through the hierarchy, includes
publication-excluded documents for authoring, and omits unplaced scenes. The
storage query reads metadata only. Focused `story-app` regression passed (1/1),
affected storage/application all-target Clippy with warnings denied passed, as
did workspace formatting and `git diff --check`. The terminal does not yet use
this API; continuous editing remains unimplemented and #88 remains open.

## 5 December 2026 — #103 forward-compatibility review

Issue #103 remains deferred to v1.1 and does not require a v1.0 refactor. The
shared pane/buffer direction can support later semantic themes and optional
inline graphics; preserve separation of render inputs from editing state and
text/alt fallback. The renderer is still concentrated, literal colours are
scattered, and terminal capability detection is not centralized, which may make
future polish cross-cutting. No code or dependency change was warranted. Review:
https://github.com/rdearman/WritersIDE/issues/103#issuecomment-7447483789.

## 5 December 2026 — pane navigation hint consistency

Replaced the non-editor status hint that incorrectly advertised Tab/Shift+Tab
as primary-view navigation. It now displays the approved Ctrl+Backslash prefix
followed by Tab or pane number, plus mouse focus. Added a regression for the
rendered hint's source helper. Targeted terminal test 1/1, formatting and diff
checks pass. This is not a claim that all pane workflows or #79 are complete;
human acceptance remains open.

## 5 December 2026 — tiered testing policy and PTY cost investigation

Established repository-persistent T0–T5 regression tiers. Routine bounded edits
use focused checks; full workspace and production PTY coverage is reserved for
substantial integration and UAT checkpoints. CI now runs fast verification on
push/PR and exposes full serial regression by manual dispatch; package smoke
remains active. See [`AGENTS.md`](../AGENTS.md) and the benchmark in
[`DEVELOPMENT.md`](DEVELOPMENT.md).

The eight-case PTY benchmark took 326.49 s at one worker, 168.56 s at two,
120.44 s at four, and 122.31 s at eight. A repeated four-worker run passed in
118.89 s. One of eight cases failed at eight workers while handling Save As;
it passed alone in 34.31 s and at four workers. Four is a promising bounded
ceiling, not full-suite concurrency acceptance. The prior complete serial PTY
run remains 121 passed, 0 failed, 1 protected local test ignored, in 2446.27 s.
The sampled slowest cases were three-pane authoring (119–122 s) and independent
pane/reference authoring (84–89 s). No polling/sleep optimization was justified
without weakening event and persistence assertions. Human acceptance remains
open.

The non-PTY workspace unit/binary tests passed with unchanged coverage at both
one and four test threads (1101 passed, 4 ignored). Summed crate time improved
from 621.5 s to 392.0 s at four. The initial sandboxed run was blocked only by
the Ollama loopback socket; the complete command passed with local socket
permission. Ordinary CI uses four threads for this non-PTY tier; full release
regression remains serial.
Formatting, CI YAML parsing, `git diff --check` and workspace Clippy with
warnings denied pass for the current checkpoint.

## 5 December 2026 — pane restoration regression correction

The workspace run at `21d7072` passed the crate test binaries reached before
the failure, including terminal unit tests, but its production PTYs had one
failure (120 passed, 1 failed, 1
ignored): invalid saved pane geometry could leave a provisional one-pane tree
in place, hiding other restored panes. The correction clears that provisional
tree before saved-layout validation and rebuilds from all restored pane
records. The formerly failing identity-remap PTY and its paired focus-restore
PTY now pass; four related session restore unit tests pass. The complete
production PTY suite after the fix passed (121 passed, 0 failed, 1 ignored;
the ignored case requires the author's protected local corpus). Strict
terminal Clippy, formatting and diff checks pass. The workspace command itself
has not been rerun at the fixed revision, so complete workspace verification
remains outstanding.

Issue #103 remains post-v1.0. Its forward-compatibility assessment is recorded
at https://github.com/rdearman/WritersIDE/issues/103#issuecomment-7440874285;
no visual refactor, terminal graphics feature or dependency was added.

## 5 December 2026 — continuous editing foundation (not yet integrated)

Added a renderer-neutral document projection and edit-range mapper for #88.
It borrows ordered source descriptors and text allocations, represents boundaries as non-editable
rows, and maps cross-document selections back to stable per-document ranges.
The terminal still uses its separate assembly-draft editor; the continuous
editing author workflow is **not implemented or accepted**. The full
`story-document` suite passes (41/41), strict crate Clippy, formatting and diff
checks pass. Next: integrate with registered panes and shared document buffers,
then verify the full author workflow through production PTY tests.
The latest pushed source revision is `4d932fc` (projection feature introduced
at `f106766`).

Issue #103 is a v1.1 deferral. Its existing forward-compatibility assessment
notes semantic theme inputs, reusable render components, centralized terminal
capabilities and text fallback for future inline images; no visual refactor or
graphics dependency is in the v1.0 work.

## 5 December 2026 — pane workflow production PTY checkpoint

On current source `46f7772`, production PTY journeys passed for the numbered
Scenes/Outline pane, three-pane outline/editor/clipboard authoring, independent
scene editing and persistence across panes, shared-buffer peer caret/delete,
external/reference pane focus, temporary spell-check cleanup, spell-check
focus/identity across Save Project, and grammar correction/reopen. These are
automated production-interface results, not human acceptance. No UAT package
was produced. Full workspace regression remains open.

## 5 December 2026 — pane workspace ownership clarification

Source review established that `AppState` has no separate workspace field:
`Deref` and `DerefMut` resolve legacy `state.workspace` syntax directly to the
focused `PaneState`. Four intervening commits added helper wrappers and tests
on the false premise that this was a stale global mirror; they did not migrate
ownership and were reverted at `f3b571a`. The terminal source therefore has
the same behavior as `6238529`. `DocumentBuffers.active_id`, its activation
helper and its implicit accessors are all `cfg(test)` only; production
buffer access is by stable identity. Do not describe these test shims as a
production active-buffer facade or repeat workspace-wrapper work. The original
session restore correction at `6238529` remains.

## 5 December 2026 — pane-local session state takes precedence

Session restoration now uses the registered focused pane's saved workspace
and stable selection identity whenever pane-view records exist. Older
top-level workspace and selected-scene fields remain supported only as
fallbacks for pre-registry sessions; stale legacy values can no longer
override the current pane record. The regression test deliberately writes
conflicting top-level values and verifies the outline pane restores its
selection by identity.

Verification: terminal binary suite passed (**662 passed, 0 failed, 4
ignored**); the targeted identity-restoration case passed (1/1), four related
session restoration tests passed, terminal all-target Clippy with warnings
denied passed, and formatting and diff checks passed. Human acceptance and
full-workspace regression remain open. This is a narrow #79 migration step,
not completion of the pane architecture.

## 5 December 2026 — PaneLayout no longer owns runtime focus

Committed as `019508a`, the pane registry is the sole owner of active pane
focus. PaneLayout now owns only recursive geometry and display numbering. The
old layout focus key is accepted only while loading older session or named
layout files and is omitted from new serialization. Split, close, maximize,
resize, focus cycling, numbered focus, rendering, mouse geometry and restore
paths now use the registry's stable pane identity.

Verification: terminal binary suite passed (**662 passed, 0 failed, 4
ignored**); production named-layout save/load PTY passed (1/1), and the
three-pane Outline/editor/clipboard PTY passed during this change (1/1).
Terminal all-target Clippy with warnings denied, formatting and diff checks
pass. Full workspace regression and human acceptance remain open. #79 is not
complete. Source access through `AppState` dereferences to the focused pane;
the `DocumentBuffers.active_id` compatibility facade is test-only, not in the
production binary. See the current workspace-ownership clarification above.
#103 remains deferred as v1.1; the forward-compatibility assessment is
recorded on the issue and in the development handover.

## 5 December 2026 — named layouts preserve registered pane state

Loading a saved one-pane layout while another author pane is open no longer
fails the pane-registry invariant. The other pane remains registered with its
buffer and view state, and selecting a saved two-pane layout restores both.
The invariant now checks that every displayed layout leaf refers to a
registered pane; a named layout may leave registered panes dormant. The full
terminal binary suite passes (**667 passed, 0 failed, 4 ignored**), as does the
production three-pane Outline/editor/clipboard PTY (1/1). Terminal all-target
Clippy with warnings denied, formatting and diff checks pass. Full-workspace
verification and human acceptance remain open. The correction is committed
and pushed as `da6c4b9`. The saved-layout regression was subsequently
extended to edit a dirty scratch buffer, hide its pane under the one-pane
layout, and restore it; content, dirty state, identity and registration all
survive, and the updated test passes. Strict terminal Clippy, formatting and
diff checks pass. A production shared-buffer peer-edit PTY also passes (1/1),
verifying edits through peer panes persist. No UAT build was produced.

Issue #103 remains post-v1.0 and is not implemented. Preserve semantic style
inputs and a future renderer boundary for capability-gated inline images with
text fallbacks; keep theme/capability work out of current pane migration unless
a small touched-code change naturally supports it. See the #103 review comment
and development handover for compatibility considerations.

## 5 December 2026 — pane construction uses neutral identity-based API

Renamed the uniform `PaneState::primary()` constructor to `PaneState::new(id)`
and made its stable identity explicit. The initial project pane continues to
use ID 1 as its display number; later panes have equal lifecycle and no
primary-constructor path. Pane-filtered tests pass (116/116), project startup
identity passes, and strict terminal Clippy, formatting and diff checks pass.
Human acceptance remains open.

## 5 December 2026 — layout creation no longer assumes pane ID 1

Fallback retained-pane layouts and Outline bootstrap now start from the
registered pane identity directly using `PaneLayout::single`. Pane number 1
remains the initial display slot, but no runtime remap assumes that ID is the
first tree leaf. The custom-ID constructor, overflow, narrow restore, new
project, non-primary Outline unit tests (4/4), and production Outline PTY
(1/1) pass. Strict terminal Clippy, formatting and diff checks pass. The full
terminal suite last passed at `d9c2a31` (664 passed, 4 ignored); rerun at the
next integration checkpoint. Human acceptance remains open.

## 5 December 2026 — remove layout IDs from live pane state

`PaneState.layout_id` and runtime lookup/allocation through that compatibility
identity have been removed. Recursive layout leaves now address registered
`pane_id` values directly. The old optional `layout_id` remains only as a
deserialize-only session field; legacy active and maximised trees are remapped
once during restore. Newly written pane snapshots omit that field. Pane-focused
tests pass (114/114), as do production PTYs for the three-pane Outline/editor/
clipboard journey and the independent external-reference workflow (1/1 each).
Full terminal binary suite: 664 passed, 0 failed, 4 ignored. The first full
run caught one named-layout test fixture that still created a geometry-only
ID; the fixture now registers matching stable IDs and its focused rerun passed.
Strict terminal Clippy, formatting and diff checks pass. Human acceptance
remains open; this does not complete #79.

## 5 December 2026 — stable pane IDs used across runtime layout consumers

The current #79 slice removes runtime layout-ID translation from pane
rendering, reference geometry, document opening, pane closure, review return,
session layout validation and named-layout save/restore. The live
`PaneState.layout_id` field remains for session compatibility/normalization
and is the next migration target. Verification on this worktree: terminal
suite 665 passed, 0 failed, 4 ignored; three-pane Outline/editor/clipboard
and manuscript/external-reference production PTY journeys passed (1/1 each);
strict terminal Clippy, formatting and diff checks passed. Human UAT and
full-workspace verification remain open.

## 5 December 2026 — pane lifecycle refuses identity-mismatched layouts

Temporary-pane cleanup and pane reordering now operate by stable pane ID after
layout reconciliation. Layout states containing unregistered leaves fail
safely without modifying focus or the tree. The new invalid-layout regression,
four focused lifecycle/reorder tests and the production Spell Check cleanup
PTY passed; strict terminal Clippy, formatting and diff checks passed. The full
terminal unit suite most recently passed immediately before this increment
(664 passed, 4 ignored) and has not been rerun for these targeted changes.
Next: confine legacy layout-ID translation to session migration and remove
runtime `PaneState.layout_id`.

## 5 December 2026 — temporary-view replacement follows stable pane IDs

`open_pane_buffer` now reconciles legacy layout leaves before replacing pane
state, then focuses by registered pane identity. This fixes a real review-pane
failure where replacement erased the old geometry-ID mapping before focus.
The complete terminal unit suite passes on the current worktree: 664 passed,
0 failed, 4 ignored. The affected Spell Check production PTY passes (1/1), as
do warnings-denied terminal Clippy, formatting and diff checks. Full workspace
verification and human acceptance are open. Runtime `layout_id` state remains
the next #79 migration target.

## 5 December 2026 — runtime callers stop translating through layout IDs

Follow-up work after `40a08f1` changes Outline setup, review return, source
buffer navigation, spelling and reference focus callers to use registered
pane IDs directly. Other runtime paths still consume `PaneState.layout_id`;
moving its compatibility role to session migration and removing the field are
not complete.
Spell Check navigation/source-origin unit tests (2/2), pane identity reuse
(1/1), and the production review-activity close PTY (1/1) pass. Terminal
warnings-denied Clippy, formatting and diff checks pass; full workspace
verification has not been rerun. Next: move legacy ID mapping completely to
session migration and remove `PaneState.layout_id` from runtime ownership.

## 5 December 2026 — focus routes by registered pane identity

Current #79 working increment: focus/editor-target helpers now pass stable
registered `pane_id` values rather than translating through optional
`layout_id`. Focus normalises legacy active/restore trees first; reopening an
existing author pane also goes through the common focus path. Targeted identity,
reuse and named-layout tests, plus the production numbered/focusable Outline
PTY, passed. Terminal strict Clippy, formatting and diff checks passed. The
full workspace suite has not been rerun and human acceptance remains open.
Continue removing runtime layout-ID storage and focused `AppState` facades.

Issue #103 is a post-v1.0 visual enhancement. Ratatui and shared buffers are
compatible; the renderer still has scattered literal colours and no central
terminal-capability model. Preserve semantic asset fallbacks and avoid adding
new style literals while touching rendering. Theme abstraction and optional
inline images remain deferred; no speculative refactor is planned.

## 5 December 2026 — named and fallback layouts follow registered pane IDs

The current working increment normalizes live recursive trees before layout
operations, constructs fallback trees from registered pane identities, and
reconnects named layouts to current registered pane IDs. The complete terminal
unit rerun on `ca09a32` passed 664 tests with 4 ignored and no failures. The
former Scenes/Outline production PTY, terminal all-target warnings-denied
Clippy, formatting and diff checks also pass. Full workspace/PTy verification
and human acceptance remain open.

## 5 December 2026 — pane/layout identity reconciliation

New split panes and the restored Outline pane now use one stable ID for both
the registered `PaneState` and its recursive layout leaf. ID allocation takes
both current and legacy layout IDs into account, including restored allocator
state and newly registered panes. Focused tests passed for allocation,
repeated pane split/close, legacy-root Outline bootstrap and a production PTY
that renders and focuses the former Scenes sidebar. Terminal all-target
warnings-denied Clippy, formatting and diff checks passed. Full-suite
verification and human UAT remain open. Legacy session views can still carry a
distinct optional `layout_id`; removing that compatibility mapping is the next
#79 architecture step. No #103 implementation was made; its v1.1 theme and
terminal-capability considerations remain recorded in #103 and the handover.

Follow-up working change: restoring older sessions now rebinds active and
maximised layout leaves from legacy layout IDs to the registered pane IDs when
all mappings validate. Invalid mappings are left unchanged for the existing
safe recovery path. Two migration unit tests passed; the production three-pane
Outline/editor/clipboard workflow passed after save/reopen. Strict terminal
Clippy, formatting and diff checks passed. This follow-up has not yet been
committed; full workspace verification and human acceptance remain open.

## 5 December 2026 — initial pane layout and session migration

New projects now start with the registered Pane 1 in the recursive layout.
Session restoration replaces that provisional tree with persisted or migrated
pane records and reconstructs a safe tree when the stored layout is invalid.
Terminal unit suite: 660 passed, 4 ignored. PTY suite: 119 passed, 2 initial
failures, 1 protected-corpus skip; the two failures passed independently (one
workflow was timing-sensitive, one required unsandboxed Screen socket access).
Human acceptance remains open.

## 5 December 2026 — pane swap state

Removed the duplicate live `reference_swapped` flag; recursive layout order now
records pane swaps and is verified across maximise, save, reopen and restore.
Older JSON containing the flag is ignored, and new sessions omit it. Two
targeted pane/session tests, formatting, diff checks and strict terminal Clippy
passed. Full regression and human acceptance remain open.

## 5 December 2026 — hidden-pane state migration

Removed the live secondary-pane visibility flag and converted the old
Reference Toggle path to the common pane maximise/restore layout. Legacy
session values migrate into `restore_pane_layout`; rendering hints and input
dispatch use registered visible layout geometry. The focused persistence and
legacy-migration test passed, along with format and strict terminal Clippy.
Full workspace/PTy verification and human acceptance remain open.

## 5 December 2026 — shared Reading Library buffers

Reading Library extracted text now resides in the shared `DocumentBuffers`
store under stable `ReadingId` keys. Panes keep independent reading cursor,
selection and list state; panes showing the same reference share one content
buffer. Session restore loads each referenced ReadingId once, avoiding
per-pane clones of large source texts. The four-test Reading unit filter
passed (4/4); `cargo check`, format and terminal strict all-target Clippy also
passed. Full workspace/PTy verification and human acceptance remain open.

## 5 December 2026 — pane-local Reading Library state

Continued the #79 pane-state migration by moving Reading Library document
identity and navigation state from the focused-view facade into each
registered pane. Per-pane session restore now reloads each reference by its
stable document identity. A new save/reopen regression with two independent
reading documents passed, verifying content, offsets, selection anchors and
reading/list modes. The test also covers legacy sessions with a single
top-level Reading Library selection. The four-test Reading unit-test filter
passed (4/4), as did formatting and terminal all-target Clippy with warnings
denied. Full workspace/PTy regression and human acceptance remain open; no UAT
package was created.

## 5 December 2026 — workspace regression and clipboard PTY correction

The locked offline workspace run on pushed `aedc102` passed all unit,
author-workflow, diagnostics, crate and CLI integration tests: terminal 658
passed/4 ignored; four author workflows passed; diagnostics passed. The first
sandboxed run failed only because the Ollama local test listener could not
bind loopback; the unchanged permission-enabled rerun completed those tests.
Its production PTY summary was **120 passed, 1 failed, 1 protected-corpus test
ignored**. The failure came from an invalid test path: the PTY had opened its
external source in the only pane, then claimed a cross-pane paste based on the
external text still appearing anywhere on screen. No manuscript pane existed.
The application correctly reused the focused pane.

The test now creates Pane 2 explicitly, opens the external source there,
asserts Pane 1 focus after prefix + Tab, verifies both copied external-text
segments in the manuscript pane, and checks persistence after reopen. The
corrected targeted production PTY passed (1/1). Formatting, terminal
warnings-denied all-target Clippy, Python syntax and diff checks passed. The
full 122-PTY suite has **not** been rerun after this test-only correction; do
not describe the complete workspace run as fully green. No UAT package was
created and human acceptance remains open.

## 5 December 2026 — focused external-file reuse regression

The terminal unit suite passed with **658 passed, 4 ignored**. The external
file unit workflows now reflect the approved behavior: opening a source in the
focused pane reuses that pane even when a peer already displays the same
buffer, while a replaced dirty scratch document remains available for session
recovery. The production independent-pane/external-reference/focus PTY passed
(1/1, 85.24s). Formatting and terminal all-target Clippy with warnings denied
passed. The changes to the test expectations and coverage are not yet committed
at this entry; full workspace verification and human acceptance remain open.
GitHub issue access failed because the environment could not connect to
`api.github.com`; retry #79/#33 updates after connectivity returns. No UAT
candidate was created.

## 5 December 2026 — external-file pane switching

Open Text File now replaces the focused pane's view, including when the same
external file is already open in another pane. This permits equal panes to
share the read-only document buffer without creating a new pane or redirecting
focus. Switching away from dirty scratch text preserves it in the document
buffer store; Keep Work checkpoints it for recovery.

Production PTY verification passed for the complete interaction: switch a
second pane from dirty scratch to a reference already displayed in the first
pane, return to the exact scratch text, reopen the shared reference, verify the
source file remains read-only, and confirm the scratch copy is in the Keep Work
session checkpoint. The existing independent-pane clipboard PTY and Spell
Check origin-close PTY also passed. Formatting, Python syntax, terminal
warnings-denied all-target Clippy and `git diff --check` passed. Full workspace
regression has not been rerun on this working change. Human acceptance remains
open.

## 5 December 2026 — temporary pane origin lifecycle

Working #79/#33 change: application-temporary panes now retain a generic
origin pane identity, inherited when one temporary activity replaces another.
Closing that author pane retires only its associated temporary views; unrelated
author panes remain. Dirty unbacked temporary buffers are preserved and
detached as author-owned. Previous session records remain readable.

Targeted verification passed: lifecycle and backward-deserialization unit
tests, a production Spell Check origin-close PTY, and the existing spell-check
correction/reopen PTY. Formatting, terminal strict all-target Clippy, PTY
Python syntax and `git diff --check` passed. **The full workspace suite has not
been rerun for this working change.** The last complete workspace result is
still the exact-revision run on `3dc1291` recorded below. No new UAT candidate
has been built. #79 and #33 human acceptance remain open.

The #103 v1.1 forward-compatibility assessment is recorded in the issue and
handover: retain Ratatui and semantic document assets; later theme/capability
work should enter through renderer abstractions. No #103 implementation was
started.

## 5 December 2026 — current checkpoint

The exact committed revision `3dc1291` passed the complete offline locked
workspace test suite. Terminal coverage: 656 unit tests passed, 4 ignored; all
4 author-workflow tests and the diagnostics PTY passed; 120 production PTYs
passed and 1 protected-private-corpus PTY was ignored because its local path
was not supplied. Other workspace unit, integration and doc-test suites also
passed. Workspace Clippy with `-D warnings`, formatting and diff checks pass.
The earlier sole Outline PTY failure was a harness sampling race; after adding
content-aware waits, the exact Outline scope/search/restart scenario passed in
the full run. This is automated verification, not author UAT or completion of
#79.

The latest pushed commit is `3dc1291`; it contains a follow-up that uses
left- and right-biased grapheme boundary maps for selected
text through undo/redo. This prevents inserted Markdown delimiters from
entering the selection and avoids rescanning the full remaining text for each
unmatched grapheme. A 5,000-grapheme replacement-boundary test and the shared
buffer selection/undo/redo test pass. The Outline PTY now waits for visible
pane content after narrowing/widening; its focused production workflow passes.
Formatting, strict terminal all-target Clippy, Python syntax and diff checks
passed before the final full workspace run. User-owned `UAT/` and test
`__pycache__` remain untracked and untouched.

### Shared-buffer undo and PTY outline timing follow-up

The shared-buffer undo change now rebases only an active selection in the
focused pane when undo/redo changes that document's text; it does not restore
cursor, selection, narrowing or extra-cursor snapshots into peer panes. A new
unit regression verifies selection continuity and independent peer view state.
The complete terminal test command reached 655 unit passes (4 ignored), 4
author-workflow passes, 1 diagnostics pass, and 119 PTY passes (1 ignored).
The Outline scope/restart PTY initially failed because its harness sampled the
pane immediately after the menu disappeared, before the updated pane content
was observed. Its failure varied between an empty pane sample during narrowing
and a stale pane sample after widening. The harness now waits for the target
pane to visibly render the expected branch before asserting. The corrected
case passed in the full 120-PTY suite on `3dc1291`; human acceptance remains
open.

Issue #103 is a post-v1.0 presentation enhancement and does not conflict with
the shared-buffer/pane direction or require replacing Ratatui. Current
rendering still uses literal Ratatui colors across the large terminal module;
there is no semantic theme palette or centralized terminal-capability model.
When presentation code is next touched, prefer semantic style inputs over
adding new scattered color literals, but do not refactor for #103 during v1.0.
Keep optional terminal graphics in a renderer adapter: image meaning, paths,
captions and fallback text must remain in the semantic document model, and
unsupported terminals must render textual placeholders. No graphics protocol
dependency or raw escape-sequence content belongs in manuscript buffers.

The current committed revision is `a1e82e0` on `master`, pushed to
`origin/master`. This checkpoint contains two pane ownership corrections:
shared document undo/redo snapshots now store manuscript lines only, and
focusing a registered pane aligns the temporary app-wide workspace dispatch
state with that pane's workspace. Focused regressions confirm that undo does
not restore a saved cursor/selection, shared-document pane views remain
independent, and an Outline pane becomes the rendered/dispatched view when
focused. The Outline regression renders the view and sends Down through the
production handler to verify navigation dispatch. Existing production PTYs
for independent pane/editor/reference use, the three-pane outline/editor/
clipboard journey, split editors with independent documents, and the numbered
Outline pane passed. Formatting, terminal all-target Clippy with warnings
denied, and `git diff --check` pass. Four author-workflow tests passed on
`ab22b9e`; no full workspace regression has been run on `a1e82e0`.

The preceding full workspace regression passed on `f753c0d`: 1,234 tests
passed and 5 were ignored (653 terminal units, 4 author workflows, 1
diagnostics test and 120 PTYs passed; remaining workspace crate suites and doc
tests passed). Workspace Clippy with `-D warnings`, formatting and diff checks
passed there. The initial sandboxed run was denied a localhost socket by the
Ollama test; the unchanged full rerun with loopback permission passed. The
protected ArrowMaking PTY was ignored because its fixture path was not supplied.
Human acceptance remains pending.

Alpha UAT 90 was successfully packaged from exact revision `59d47b3` at
`test-builds/alpha-uat-90-59d47b3`; its immutable distribution checksums
verify. It predates the newer source changes. Alpha 88–90 and untracked UAT
data were preserved; no new package was created at this checkpoint.

GitHub REST review succeeded using the Git credential helper despite `gh`
reporting a stale configured token. The latest read of #79 includes the
author's 30 November pane-closure/proofreading scenario: a surviving pane can
display manuscript content while retaining stale spell-check interaction
state. Reproduce this during pane-routing acceptance; this checkpoint does
not claim to fix it. Latest reviewed amendments for #68, #83, #84, #85, #88,
#89, #93 and #102 remain in force; see the durable handover. Do not close
human gates based on automated passes.

Earlier checkpoint `f753c0d` added the manual session-recovery export command
for cases where missing manuscript files block ordinary restoration. It
leaves the source session/project unchanged, writes output outside the project
and includes a source-identity index; it does not merge or automatically
restore content.

## Current checkpoint

If project-file inspection fails on quit, WIDE now offers only Keep Work or
Cancel; Save and Discard cannot be invoked from that restricted prompt. A
session checkpoint must succeed before exit (#70).

Quit now offers **Keep Work (k)** without advancing the explicit Save or
discarding the working project. Dirty scene/prose buffers are checkpointed as
separate recovery copies; unattached dirty buffers block this route. Temporary
projects remain staged. The full `f1cc8e4` regression passed 643 terminal
units but failed one external-Unicode-review PTY (118 passed, one ignored):
Save correctly rejected the external edit and there was no safe quit choice.
The new Keep Work route passes that PTY and a crash/reopen recovery drill.
A full regression of the new revision and human acceptance remain required
(#38/#70/#76).

Session checkpoints now include separate recovery copies of dirty manuscript
buffers. On reopening, use Buffer > Switch Buffer and compare recovered copies
with current documents; they are not automatically merged. Edits since the
last successful checkpoint, or edits that could not be checkpointed, can still
be lost on crash. Autosave failure feedback warns of that risk (#70/#79).
A focused regression also preserves an unsaved copy when its scene is moved
to Removed Scenes; actual crash and missing-file recovery remain unverified.
Recovery guidance is placed at the start of the status message and retained
when the startup chooser replaces the earlier session message (#70).

Project Save now checks every file and the database in the previous explicit
generation before flushing dirty buffers or advancing the baseline. A missing
or corrupt generation blocks Save with recovery guidance (#38/#70). This adds
full baseline hashing to Save and can add latency on large projects; concurrent
changes and later partial writes remain possible.

Session restoration now rejects window layouts with invalid split ratios,
duplicate pane identities or more than four panes, including the saved layout
behind a maximized window. The author is warned when a layout is skipped
(#79). This does not resolve the reported Alpha 82 pane-focus regression.

Quit now checkpoints the session before exiting; failure keeps the application
open. For a temporary-project Discard, the deletion marker is staged and
synced only after that checkpoint succeeds (#70). The project may already have
been restored before a final checkpoint fails; feedback says so.

Discard now checkpoints session state before and after restoring the project,
rather than deleting it. A session conflict stops Discard before project
changes; temporary-project Discard blocks unsaved scratch until it is saved
outside the project or explicitly discarded (#70/#79).

The full `c287fed` regression stopped with 637 terminal unit passes, one
failure and four ignored before PTY tests: Discard deleted a session that the
new revision guard expected to exist, blocking recent-project switching. The
corrected workflow passes its targeted regression; a full rerun is required
(#76).

The full regression of `4df2ba2` stopped with 633 terminal unit passes, one
failure and four ignored, before PTY tests. A shortened discard warning had
lost the tested "last explicit Save" wording; it is restored and 15 quit
units pass. A new complete exact-revision run is required (#76).

Session checkpoints validate the existing session before replacing it and
preserve malformed or foreign files; focus-mode and split-ratio checkpoint
failures are reported. A session revision check also detects external
modification or deletion after observation; pre-observation changes and races
remain unprotected. A second check after staging narrows the write race;
already validated unchanged sessions are not reparsed at every checkpoint
(#79/#70).

Session restoration rejects recovered buffers with an empty line array before
changing the workspace or overwriting recovery data; editor clamping requires
at least one line. Duplicate or unsupported recovery-buffer identities also
produce an explicit error rather than losing recovered text. Legacy scratch
text recovered from pane-view data is marked unsaved, including in peer panes
(#79/#70).

The full regression of `6dcb0d1` stopped after 631 terminal unit passes, two
failures and four ignored; PTY tests did not run. Both tests assumed Discard
could overwrite a second connection's SQLite commit, contrary to the new
external-change guard. Their corrected internal/external conflict scenarios
pass; a new exact-revision full regression is still required (#38/#76).

Close, quit and open-project confirmation warn that Discard may replace files
changed outside WIDE; the warning is rendered before long destination names.
This does not yet prevent such loss (#38).

Starting the tutorial from the disposable startup project now preserves its
working state and explicit baseline in recoverable staging, so tutorial exit
still returns to that project after restarting (#41). Human acceptance remains
outstanding.

The exact `59d47b3` workspace regression passed: 616 terminal unit tests and
119 PTY tests, with 4 and 1 ignored respectively. Immutable UAT package
`test-builds/alpha-uat-90-59d47b3` passed packaging checks; newer persistence
changes are not in it and still need full regression and human acceptance
(#76). This does not resolve the reported Alpha 82 pane regression.
Close, quit and project replacement now check project-owned files against the
explicit Save before leaving an otherwise clean project; errors stop the
transition. The live indicator can still miss external asset edits (#38/#42).
Compile and similar transitions now preflight dirty assembly and unattached
buffers before flushing scenes (#38/#88).

SQLite commits by another connection while a project is open now invalidate
the saved indicator and block Save, Discard and Git restore. Unix also detects
replacement of the open database file by device/inode. Pre-open changes,
in-place corruption, non-Unix replacement and validation/write races remain
unresolved (#38/#70).

Ordinary explicit-save manifest metadata changes invalidate the cached
`[SAVED]` indicator and trigger the quit prompt. Same-size changes with a
preserved timestamp and arbitrary asset changes are not detected (#38/#42/#70).

Ctrl+S during an active isolated writing challenge now checkpoints the
challenge draft without saving manuscript or opening Save As (#3).

The assembly Save As regression now also covers a staged temporary project's
first Ctrl+S, cancellation and later promotion (#38/#88).

Autosave failure feedback now warns about possible partial document writes and
points to Ctrl+Q for quit choices (#38/#45).

Project Save and Save As now detect unattached dirty buffers before flushing
other documents; independent Save All still saves available documents (#38).

Project switch and close now reject dirty assembly buffers at their low-level
boundaries, preventing a direct transition with uncommitted draft edits
(#38/#46/#88). Session snapshots already include loaded assembly buffers as
transient recovery; that is distinct from committing their scene edits.

Save As now preflights and checkpoints dirty assembly drafts before copying
and switching projects. Cancelling does not advance the source explicit
baseline; later write failures and races remain possible (#38/#88).

Quit-after-save failure no longer incorrectly promises that no manuscript
was written; it warns that working changes may have been partially saved.
An injected session-write failure reproduces that condition (#38/#45).

Missing or malformed explicit-save manifests now block project Save before
dirty buffers are flushed. Baseline initialization preserves existing
generations if the manifest is missing rather than deleting them (#38/#70).
Automatic reconstruction of a lost baseline remains outstanding.

Project Save preflights stale assembly scene revisions and overlapping drafts
with conflicting text before flushing any documents. Overlapping drafts with
identical text remain saveable; later failures and races still can cause partial
working-state saves (#38/#88).

Project Save also checks dirty assembly boundaries before flushing unrelated
documents; malformed drafts and unsaved scene edits remain open (#38/#88).

Project Save now detects overlapping dirty assembly and scene buffers before
flushing either; the production Save-key conflict path preserves both (#38/#88).
Other assembly conflicts or later I/O failures may still cause partial saves.

Explicit project Save preflights manuscript and managed-reference integrity
and dirty scene/prose buffer revisions before flushing dirty documents. The
production Save-key regression preserves both buffers and the baseline on
pre-existing conflicts. Partial saves after preflight and concurrent external
writes remain possible; Save All retains its independent-document behaviour
(#38/#70).

The `10a8125` isolated full regression completed with 118 PTY passes, one
failure and one ignored. The failed scene-cards journey passed individually
after correcting the harness to navigate upward from a lower selected row
before selecting Chapter Seven. Independent split-Outline and live-count
journeys also passed; a clean full regression including newer changes remains
outstanding (#76).

Explicit project Save and Discard now reject missing or externally modified
managed reading sources before changing the baseline or working project.
Other asset conflicts and concurrent changes still need protection (#38/#70).
Four distinct PTY failures passed after correcting harness menu selection,
quit-prompt waiting and filename input timing; the full regression remains
outstanding (#76).
The final retired temporary pane clears obsolete view and return state, avoiding
a stale Outline return. A relative compile-path test no longer assumes a
checkout-local Cargo target directory (#79/#76).
New session files record their project identity and reject foreign sessions
without overwriting recovery data; unreadable or malformed session files also
produce explicit errors. Untagged legacy sessions remain compatible, but their
provenance cannot be established (#79).
Opening an already-selected project preflights its session before prompting to
leave the current project; the destination-browser workflow still prompts
before a destination is selected (#79).
Single-pane focus feedback no longer labels scratch or reference content as
manuscript (#45/#79).

The configured menu-sequence bridge now retains a menu opener and activates
only a matching visible row through the existing menu checks. It is not the
complete approved menu implementation. The review-only Standard proposal
remains inactive. View-menu reference and Return to Writing actions now use
the focused pane's content instead of treating the first pane as privileged.
Existing assembly draft buffers now receive ordinary editor input, undo and
save through the focused pane; they remain separate snapshots, not the
shared-buffer continuous editor required by #88.
The existing Swap Sides action now changes and persists two-pane geometry,
rather than only updating an unused flag. For more than two panes it reports
that limitation; the approved general swap-selection dialogue remains open.
Configured menu-opener sequences remain active while their menu is open;
waiting to choose a mnemonic no longer falls back to an unrelated menu action.
Ctrl+Backslash then G/R now grows/reduces the focused pane through the
existing resize commands; the approved S/L dialogues are still outstanding.
Resize limits now produce feedback rather than a false success or a divider
movement opposite to the requested direction for extreme saved ratios.
Named scratch buffers must be saved outside the active project; Discard blocks
loaded legacy project-local scratch destinations until they are saved elsewhere.
Already-closed legacy scratch files still need manual protection.
Missing scratch parent directories do not block project Discard.
Refocusing a shared editor view clamps cursor, selection and narrowed-range
coordinates left outside the document after another pane shortens it.
Two PTY workflows that failed in an earlier workspace run passed individually
on `8baa6a5`; both failures occurred while waiting for initial views.
A completed mixed-revision full run also failed three other PTY workflows;
isolated challenge and corrected scratch-destination workflows pass. Pane
prefix G/R is now exercised through the production PTY.
A library/binary run on `8baa6a5` found a focus-state test using empty text
with invalid coordinates; its corrected valid-text fixture now passes alone.
The workspace library/binary suite passed on `7e0fe22`; the full regression for `6b71885` completed successfully but used mixed inputs;
the exact-revision regression for `fe4da6b` finished with 91 PTY passes,
28 failures and 1 ignored. Most failures appear tied to the harness's
12-step Outline menu traversal limit after Analysis was added. The harness
now checks 16 positions and three previously failing PTY workflows pass;
other failures and a clean full regression remain outstanding.
The permanent Analysis menu now exposes the existing Writing Progress dashboard
via `writing.stats`; other #102 reports and #68 metadata work remain incomplete.
Its overall word count uses live scene and prose buffers plus unopened saved
documents. Chapter progress includes chapter prose, uses titles, and reports
missing/zero targets and over-target percentages explicitly.
Writing sessions started from prose now count project scene and prose buffers;
failed final counts leave the session active instead of recording a false delta.
CRLF scene and prose documents now load into LF editor buffers and save with
the configured line ending without adding carriage returns. Saved-source
offset mapping into those buffers remains to be audited. Unicode inspection
now uses all loaded buffers and navigates unopened CRLF documents correctly.
Find navigation, indexed mentions and previous/next location history now map
CRLF positions to editor text; saved bookmarks and temporary marks also resolve
unopened CRLF documents correctly. Proofreading and other saved-offset
consumers still need review. Replacement source semantics are unchanged.
Broader spell-check now navigates and corrects unopened CRLF documents using
canonical editor text; the change is automatically verified, not human accepted.
Indexed mention preview and legacy mention-jump now translate CRLF offsets and
refuse stale content. Highlighting also maps saved offsets into the editor,
with a bounded, memory-accounted source cache rather than per-redraw reads.
Cached source is shared across buffer clones to avoid repeated large copies.
Reopening loaded scenes and prose no longer clones their text and undo stacks.
Focused shared-scene detection uses pane/buffer identity rather than a stale
compatibility flag; legacy session migration retains the old flag check.
Entity-mention navigation skips externally changed open buffers; existing
find and mention results reject navigation after their source text changes.
Already-loaded search sources are hashed once per navigation, while unopened
sources are rechecked after loading to detect a transition-time change.
Scoped replacement undo refreshes all affected loaded scene buffers.
Replacement separates disk rollback from editor snapshots, honours configured
line endings for loaded scenes and snapshots dirty source text before writing.
Replace and undo retain recovery after failed writes; injected post-rename
multi-file failures recovered correctly on reopen. Real crash testing remains.
Legacy single-scene replacement also preserves configured line endings,
snapshots dirty text and refreshes hidden buffers; assembly drafts are refused.
The proposed Alt+Y default is not activated.
The latest author-approved scope amendments are reconciled
in the menu specification and requirements traceability. See
`DEVELOPMENT_HANDOVER.md` for current tests, limitations and next work.

## Alpha 86 corrective cycle

This section supersedes the historical Alpha 82 save/navigation descriptions
below. The Ctrl+Backslash pane-navigation correction (`b63bb21`) is already
human-accepted over Windows PowerShell SSH; its bindings and regression tests
remain unchanged. Wider #79, #33, #44, #55, #76 and #77 acceptance gates remain
open.

The retained Alpha 86 diagnostic session was inspected before corrective
changes. Forty autosaves failed despite successful manuscript writes and
session/database commits. Save All treated unrelated dirty scratch buffers
as failures, while scratch Save wrongly treated a recovery checkpoint as an
explicit file save. Consequently the focused document could correctly be
clean while the project operation failed. Historical logs withheld the
individual failure payloads, so their exact buffer/error mapping cannot be
reconstructed retrospectively.

The severe Outline slowdown was reproduced on an isolated private copy of the
retained imported project (66 scenes and four direct-prose documents).
Rendering repeatedly queried every chapter/scene combination; `get_scene`
read manuscript files and recounted words. Mouse-motion input triggered more
full redraws. Alpha 86 production PTY navigation measured median/p95/max
830.5/1283.6/1347.5 ms (24 samples). The corrected optimized binary measured
8.3/10.1/20.3 ms without diagnostics and 8.9/10.2/10.5 ms with diagnostics
(25 navigation samples each, final corrective code `c665223`). Editing the
largest scene in that imported project (7,585 bytes) measured median/p95/max
11.6/22.6/35.3 ms normally and 11.9/20.8/40.9 ms with diagnostics (40
synthetic character insertions per isolated copy). The exact saved insertion
and otherwise unchanged manuscript bytes were verified. A 500-event motion
burst preserved the following navigation key. Explicit durable project Save
took 213/218 ms normally/debug; subsequent unchanged Save took 75/71 ms.
Orderly exit took 15/24 ms. These are local
input-read-to-render measurements, not SSH latency or sustained human UAT.
No evidence established memory exhaustion, database failure or deadlock.

Explicit project saves now publish checksummed immutable database/file
baselines independently of canonical working state and recovery checkpoints
(`90732fa`, subsequently refined). Discard uses the existing journaled restore
transaction, including structural records, metadata, entities, configuration
and document contents. Unchanged immutable files can be shared between
generations; writable manuscript files are never linked to a baseline.
Generation retention is bounded, unchanged saves avoid redundant copying,
and SQLite backup steps no longer deliberately sleep in the UI operation.
Assembly buffers participate in project Save and Discard. Saving retains their
stable draft identity and updates scene views without adding unchanged undo
steps or attributing hidden-document edits to an unrelated pane. Assembly
draft files are included in the explicit baseline; Discard also reloads or
removes their loaded buffers.
The initial migration adopts the existing persisted working state: it cannot
reconstruct an Alpha 86-era explicit Save for which no baseline was recorded.

File > Save Project and Buffer > Save Buffer are distinct. Unnamed scratch
buffers do not block project persistence or become falsely clean. Their first
Buffer Save asks for a destination, refuses existing files, and preserves
identity, views and undo history. Recovery retains hidden scratch/named
buffers and edited assembly drafts. Project Discard restores project-owned
data; transient scratch text remains recoverable while that project is
retained. Discarding a temporary project removes its temporary recovery data.
Genuine external manuscript changes or an unusable recovery directory block
unsafe restoration instead of overwriting external data or pretending that
Discard succeeded; resolve the conflict/storage problem before retrying.

Editable semantic projection now retains consecutive/trailing empty rows
without changing manuscript bytes or publication projection (`7cfaa73`).
Scrolling and caret rendering use wrapped visual rows. Outline Insert,
Shift+Insert and Ctrl+Shift+Insert use the same registered insertion handlers
as menus, including non-primary panes. The permanent Buffer menu owns buffer
lifecycle commands. Contextual-help preference suppresses routine menu help
and greyed-command explanations. Interactive spelling defaults to the current
document, supports explicit branch/manuscript scope, selectable findings,
linked highlighting, suggestions, replacement, ignore and dictionary actions,
and keeps review focus during correction and Save.

Recovery no longer overwrites a just-completed command's confirmation or
claims an explicit Save occurred. Production regression journeys now choose
Save explicitly on exit, rather than relying on the superseded assumption
that autosave permanently committed structural/metadata changes. Menus are
selected by their rendered category, not indices predating the Buffer menu.
The external-conflict journey verifies blocked Discard, Cancel, explicit
version adoption and exit without overwriting the external version.

Diagnostics still use one shell sidebar/event stream. They now distinguish
project failure from focused-buffer dirty state, record opaque affected
identities and controlled filesystem/SQLite failure metadata, sample RSS,
peak RSS, buffer/cache statistics and queue pressure, and record fresh render
samples and shutdown operations rather than recycled timing snapshots.
Individual buffer writes record opaque identity at entry as well as
completion, so an interrupted write can be distinguished from a completed one.
Private logs and the profiling corpus are not release inputs.

The final offline workspace run passed 1,098 tests: this includes 541 terminal
unit tests, three author-workflow tests and all 109 active production PTYs.
One opt-in protected import/publication corpus gate remains ignored, not
accepted. Warnings-denied all-target workspace Clippy and formatting checks
passed. Diagnostics-on/off performance runs used the optimized terminal
executable; packaged startup/navigation/relocation checks remain a separate
delivery gate. One earlier parallel application relocation test reported a
busy writer lock; its isolated rerun, serial application suite and final
parallel workspace run passed. Its transient cause was not established.

Corrective commits: explicit baselines `90732fa`, editable empty-row projection
`7cfaa73`, retained assembly/history and generation refinements `4325c55`, and
terminal authoring/persistence/performance/diagnostic integration `c665223`.
Alpha 87 was built from committed source
`cff41a811cceb84522e083b12d9ed8590a7a1ff4` using the isolated packaging
script's fresh offline release build. Checksums, two synthetic project database
integrity checks, normal/debug chooser startup and orderly shutdown, legacy
and enhanced prefix navigation, pane/session restoration, diagnostics and
forced-termination log flushing passed. Startup/navigation were checked before
and after relocation, before the bundle was atomically published.

Launch from the repository root, without a project argument:

```bash
./test-builds/alpha-uat-87-cff41a8/run.sh --debug
```

The published bundle must not be overwritten or reused
for subsequent development tests; later work uses separate disposable copies
and sequential packages. Human acceptance of these corrective changes is
pending, including sustained Windows PowerShell SSH use, Save/Discard/Cancel,
scratch lifecycle, caret/selection, Outline insertion and proofreading.

## Overnight continuation after frozen Alpha 87

Priority 1 (#79/#77/#13/#25/#47) remains in progress. A new production PTY
reproduction showed that Show Editor, when already editing a UUID-backed
scratch buffer, replaced its association with a pane-number-derived scratch
buffer. The original text remained hidden, but the displayed text and undo
history appeared lost. Named scratch-derived files could be affected too.

The working development branch now preserves an already-loaded editable
buffer when its Editor view is requested again. Explicit conversion of an
unloaded scene reference still uses the existing document-opening handler.
Scratch allocation is consolidated in the document registry using independent
UUID identities, not layout slots, across split/new/close/removal/Save As.
Legacy scratch IDs remain readable. The production regression verifies text,
undo/redo, first filename Save, subsequent named Save and an unrelated
manuscript's unchanged bytes. It failed on Alpha 87 code and passes after the
correction. The Alpha 87 persistence/recovery and three-pane journeys pass;
four compatibility regressions pass after narrowing the no-op to loaded
buffers and replacing a layout-derived ID assertion with independent-buffer
and empty-content checks. The other 537 terminal tests passed the preceding
sweep; strict terminal all-target Clippy and formatting pass.

These post-baseline corrections are not in Alpha 87. Its binaries,
preferences and synthetic project files remain untouched. Further primary
rendering/dispatch assumptions still require incremental migration; neither
#79 nor the wider release gates are closed.

A second production reproduction reopened three different manuscript panes,
changed an inactive document's file externally, and focused that pane through
the accepted Ctrl+Backslash prefix. Alpha 87's restoration put its text in the
pane but left its document buffer unloaded. Focus then attempted a disk reload;
the conflict left focus on the unloaded view and the renderer panicked.
The same journey independently exposed the first restored pane displaying
another document's title.

Session restoration now reconstructs every modern saved pane through the
same source loader, including the first pane. Manuscript text is registered
in its document buffer rather than duplicated in pane content. Recovery
inventory is restored before view reconstruction, and loaded recovered text,
dirty state and named-file hash are not overwritten by inline legacy copies.
Modern view records override conflicting legacy scene-context fields, including
an explicitly absent scene identity in a scratch view.
Assembly-draft peers are also reconstructed through this loader. Focus validates
the target's loaded buffer and layout before changing view state; a rejection
restores the previous geometry focus and records a controlled diagnostic reason.
Focus and inactive rendering no longer load manuscript files. Missing editable
buffers display an explicit unavailable-document message, never stale pane text.

Automated evidence comprises the preceding 541-test terminal sweep, all 49
restoration-selected unit regressions after the common-loader change, the new
remapped-identity rejection test, and all 12 pane-related production journeys
in a final combined run. The new
journey verifies all three document headings, cached content despite the
external change, actual logged focus, loaded revision and independent cursor
movement, and unchanged external/unrelated files after termination. Strict
terminal all-target Clippy and formatting pass. A menu-navigation harness
off-by-one was corrected: it now checks the result of its final arrow, without
relaxing the required menu or subsequent author operations. The new setup waits
for actual dispatch/focus rather than assuming fixed sleeps completed them.
At this restoration milestone, broader verification and sustained human UAT
remained outstanding. Prefix actions still synchronously checkpointed
session/recovery metadata; the subsequent correction is recorded below.
Remaining privileged presentation routes are not completed #79 acceptance.

Broader verification of pushed `bb9a9f2` encountered another intermittent
already-open error after an application test dropped its writer. A deterministic
storage regression independently proved that a duplicated, non-writing file
description retained the OS lock after the last `ProjectStore` disappeared.
This matches an inherited-descriptor window during concurrent subprocess
creation, but the particular failing process was not captured, so that run's
exact cause is not claimed as established.

The shared writer-lock guard now explicitly unlocks when its final legitimate
owner is dropped, preserving same-process nested service ownership and
cross-process exclusion while owners remain. Interrupted unlocks retry;
other release errors produce metadata-only storage diagnostics. Acquisition
distinguishes an actual busy lock from other filesystem errors. All 85
application tests and 136 storage tests, including the new inherited-description
regression and existing cross-process exclusion test, pass together; strict
workspace all-target Clippy and formatting pass. Full workspace verification
was subsequently completed as recorded below. Native non-Unix project locking
remains a pre-existing limitation, not a correction claimed by this change.

### Common editor rendering and bounded focus checkpoints

Verified source commit: `4ba399bfad2c07a2b40f8e0f8af21e54801eab2d`.
Full offline workspace verification passes: **1,105 tests**, including
545 terminal units, three author-workflow tests and all 111 active production
PTY journeys; one protected corpus gate remains ignored. Strict offline
workspace all-target Clippy and formatting checks pass. All 28 files in the
frozen Alpha 87 inventory still match their retained checksums.

Broader verification found that cached transient review text survived reopen
but its pane association was dropped. Restoration now retains cached transient
associations and titles. This restores the saved display, not a claim that
every interactive review's live findings and actions survive restart.

Numbered/cyclic prefix focus no longer writes session metadata synchronously.
Keyboard and significant mouse events use the existing 500 ms debounce with
a two-second maximum checkpoint delay; orderly shutdown still checkpoints.
An unavailable session destination no longer prevents focus. The permanent
production trace independently verifies matching dispatch completion and no
operation nested inside numbered focus dispatch.

A separate maximized-peer branch rendered editable manuscripts as plain
reference text, exposing Markdown and omitting the normal semantic caret.
It has been removed. TestBackend verifies bold styling and the caret; the
production journey verifies formatted peer maximization/restoration, unchanged
associations/revisions, retained independent cursor position and exact
external/unrelated manuscript bytes. Existing plain-text navigation assertions
are retained; a separate bold peer exercises the semantic renderer.

These corrections are pushed, but are not in Alpha 87. Human sustained
authoring/SSH acceptance and the remaining equal-pane migration remain open.
Stable/layout identity allocation and pane-local display preferences are the
next implementation work; the other eight ordered workstreams have not been
claimed complete. No later package or Beta 1 acceptance is claimed here.

### Stable pane allocation independent of geometry

Verified source commit: `e2d73965ec55c442d135ce9d96895685774eb920`.
Red/green regressions reproduced geometry-generated IDs colliding with
restored stable pane IDs, and remapped temporary-pane reuse incorrectly
resolving a layout ID as a registry ID. The registry now allocates identities
monotonically and persists its high-water mark independently of geometry.
Session migration repairs duplicate saved pane IDs, preserving distinct
document associations, focused layout and dirty recovered text. Exhaustion
is explicit rather than wrapping. Existing remapped view reuse preserves its
stable and geometry identities; view-opening persistence failures are reported.

Verification: all **548 terminal units**, three author workflows, diagnostic
integration and **112 active production PTYs** pass; one protected corpus gate
remains ignored. Strict workspace all-target Clippy and formatting pass.
The remapped production journey repeatedly creates, edits and closes a fourth
pane, checks unique non-reused identities and unchanged retained views, and
verifies both hidden dirty scratch drafts in recovery after termination.
The close/reopen unit also checks the allocation high-water mark survives.
The old bootstrap test now resolves its Outline by geometry rather than
assuming a stable ID equals its layout leaf; all prior geometry assertions
remain.

Two broader runs exposed an intermittent Save/Discard harness failure.
Permanent diagnostics captured scratch input queued behind the previous
palette command: its helper assumed a fixed 200 ms completion delay. The
helper now waits for the palette to close and all scratch input to render
before Save. The original save/discard/reopen/existing-file-rejection
assertions and timeouts are retained; diagnostic and full final production
runs pass. Diagnostic failure evidence includes the synthetic screen and
metadata-only events. No private source material is introduced.

Remaining pane-local display preferences and privileged presentation routes
still require migration. Alpha 87 is unchanged; #79 and human release gates
remain open. Other workstreams are not represented as complete.

### Pane-local source and formatting-mark modes

Source `e377e85e38c4acad5df3cbbaba0386cd7d4ce4ca` implements the
WS-06/ED-05 author-approved display-state migration. Source/formatted mode
and formatting-mark visibility now belong to each pane, including inactive
rendering and cursor-wrap measurement, and persist in its session record.
Focus and toggles do not rewrite the shared document. Legacy records without
display state inherit the existing project preference once during migration.
The preferences dialogue explicitly labels its display choices as applying
to the current and new panes; existing peers keep their own presentation.

The new red/green unit verifies simultaneous source/formatted views, independent
marks, focus cycling, unchanged text/revision/dirty state and restoration.
A production PTY verifies both presentations and marks at once, edits the
canonical source through the source pane, checks both views update, and checks
exact manuscript bytes after Save and a second process reopen. The preferences
and legacy migration test verifies existing peers are not overwritten.
The literal-tab production test now enables marks through the author command
rather than assuming an external default change overrides a saved pane.
Its exact four-column indentation and visible-arrow assertions are retained.

All 550 unit cases pass across the broad run and isolated timing rerun:
the unchanged tutorial cold-entry limit failed at 26.55 seconds amid parallel
fixtures, then passed at 466 ms cold / 17 ms warm in isolation. No timing
assertion was relaxed. All 113 active production PTYs pass across the broad
run and corrected tab-command rerun, together with the three author workflows,
diagnostic integration, strict workspace Clippy and formatting. The subsequent
serial full-workspace gate passed **1,112 tests**, including all 550 terminal
units and all 113 active production PTYs together. One protected corpus gate
remains ignored. Strict workspace all-target Clippy and formatting also pass.
Alpha 87 remains immutable. Remaining common-view/dispatch migration and
human #79 acceptance are still open.

Independent inspection then reproduced an author-access defect: the actual
View menu excluded Source in Editor, although command search and an earlier
constant-membership assertion passed. The menu now exposes **Show Source /
Hide Source**, matching ED-05, while retaining the command ID and old search
aliases. A red/green actual-menu test activates both directions. The shared
source/formatted production journey now activates Source and Formatting Marks
through the visible View menu, retaining identity, revision, shared-edit and
exact Save/reopen assertions. Five menu units, the semantic rendering unit,
the updated production journey, strict workspace Clippy and formatting pass.
A separate Alpha 88 package remains pending at this source checkpoint.

### Immutable Alpha 88 overnight checkpoint

Alpha 88 is packaged from exact pushed source
`6c39bbdd224aaa9f2ef7e9d7886891c0a954442b`. Launch from the repository root:

```bash
./test-builds/alpha-uat-88-6c39bbd/run.sh --debug
```

The established packager built a clean committed archive offline in a private
release target. Both fresh synthetic project databases, manifest/checksums,
normal/debug chooser launch and orderly exit, legacy/enhanced prefix handling,
pane/session restoration, forced-termination diagnostic flushing and relocation
checks passed before atomic promotion. Alpha 87 remains the author's requested
next UAT baseline; Alpha 88 is a separate later checkpoint, not a replacement.
Each package has a private 28-file frozen checksum inventory, reverified after
profiling. Subsequent development must not modify either package's binaries,
preferences or projects.

Verification: the preceding full serial workspace gate passed 1,112 tests,
including 550 terminal units, three author workflows, diagnostic integration
and 113 active production PTYs. One opt-in protected corpus gate remains
ignored. The final Source-menu correction passed six relevant units and the
updated real-menu shared-display PTY. Strict workspace all-target Clippy and
formatting pass on the packaged source. This distinguishes the full preceding
gate from focused verification of the final small menu correction.

Sequential optimized measurements used the packaged executable directly with
disposable private project/HOME copies, never the frozen launcher or state.
The retained import contains 66 scenes; the edited scene is 7,585 bytes.
Both runs verified the exact 40-character insertion with all surrounding
manuscript bytes unchanged and reaped their production terminal process.

| Local PTY measurement | Normal median / p95 / max (ms) | Debug median / p95 / max (ms) |
|---|---|---|
| Outline navigation, 25 samples | 8.6 / 9.5 / 10.7 | 8.9 / 9.6 / 9.9 |
| Editing, 40 samples | 12.6 / 21.3 / 37.8 | 12.7 / 20.4 / 32.8 |

Durable project Save after editing measured 196/212 ms normally/debug;
subsequent unchanged Save 65/63 ms; orderly exit 24/32 ms. These are local
input-read-to-render measurements, not end-to-end SSH or sustained human UAT.

Corrections beyond Alpha 87 include cached restored-buffer/focus safety,
explicit final-owner writer-lock release, bounded focus checkpoints, common
maximized semantic rendering, transient association recovery, independent
stable pane allocation and duplicate-ID repair, pane-local source/marks and
actual View-menu Source access. Earlier sections retain individual evidence.
Known limitations include remaining primary/secondary presentation/dispatch
routes, Ctrl+Home/End document-boundary handling, incomplete live interactive
review restoration, non-Unix locking and the remaining eight workstreams.
Sustained authoring, Save/Discard/recovery, target-terminal interaction,
import/publication fidelity and wider human release acceptance remain open.
#44, #76, #77 and #79 are not closed; this is not Beta 1.

### Post-Alpha 88: equal-pane geometric reordering

Independent red/green regression reproduced another privileged path: Move
Reference Earlier/Later excluded the registry's first pane and only swapped
registry positions, not the recursive layout. These commands now move the
focused pane between adjacent geometry slots through one validated layout
operation. The labels are **Move Pane Earlier/Later** because the same actions
apply to any pane, including the first and non-editor panes; stable command IDs
and legacy command prefixes are retained. Split names and accepted navigation
bindings are unchanged.

The layout keeps pane numbers, focus, split ratios and allocation state;
registry order, pane/buffer associations, cursors and dirty draft contents do
not change. Missing geometry IDs fail before mutation. Boundary movements
report that the pane is already first/last. Reordered layouts and dirty drafts
survive process restoration.

Sixty pane-related units and five menu units pass, including the new geometry,
first/peer ordering and recovery cases. The production shared-display journey
now uses the actual View menu to move Pane 1 both directions, checks rendered
spatial order and unchanged focus/buffer/revision/cursor, and verifies the
reordered geometry and exact shared manuscript after reopen. Strict workspace
all-target Clippy and formatting pass. These changes are subsequent source,
not part of either frozen package. Remaining equal-pane and human gates stay
open; the legacy Swap Editor and Reference Sides action still needs migration.

### Pane-local review controls and global prefix help

The review footer still depended on first-versus-other registry position.
It now resolves Unicode, thesaurus, spelling and grammar controls solely from
the focused pane's review state. Focus classification likewise uses the
displayed buffer type rather than registry position.

A separate red regression showed review instructions masking a pending
Ctrl+Backslash prefix. Pending prefix controls now take precedence, including
inside reviews, and no longer advertise rejected arrow navigation. Accepted
bindings and actual arrow rejection are unchanged. Idle Escape help no longer
incorrectly promises an implicit return to Outline.

The Unicode workflow unit renders review/prefix controls with the same stable
review pane both first and non-first in the registry, then exercises the
original jump/preview/cancel/apply flow. The production Unicode journey
verifies prefix controls, cancellation and continued normalisation through
the actual event loop. Both pass, alongside the footer regression, strict
workspace all-target Clippy and formatting. Neither frozen package contains
this later correction; sustained human acceptance remains open.

### Common editor layout and temporary narrow-screen collapse

The subsequent development source removes the duplicate primary/reference
editor renderer and its separate compact geometry. Editor startup now creates
the common numbered layout in focus mode too. Reconstructing retained geometry
or the Writing preset no longer fails merely because the terminal is narrow;
explicit user-requested splits still enforce the existing minimum dimensions.
When any leaf cannot fit, geometry temporarily displays only the focused pane.
Other panes remain registered and keyboard-accessible, and expanding the
terminal restores the exact retained tree, ratios and stable numbers.

Broader integration caught and corrected two consequences of earlier bootstrap:
leaving focus mode must still create the ordinary Writing Outline, and an
additional outer pane frame must not clip previously visible custom metadata
at 80x24. The focus toggle now explicitly restores the Outline when appropriate;
existing multi-pane arrangements are retained. The composite Outline uses
internal header separators rather than redundant inner boxes when framed as
a pane. Common headings retain pane-local source/rendered status and the
author-facing Reference Library name, without confusing geometry IDs with
displayed pane numbers.

Regression expectations now assert geometric reordering rather than registry
mutation, and displayed number 1 rather than a remapped geometry ID. The
production harness recognises common numbered headings and distinguishes
Scene Cards from the Outline tree instead of accepting their shared prefix.
Pending window help consistently says Pane prefix; accepted bindings are
unchanged. No manuscript-content or persistence assertion was removed.

Focused checks cover narrow bootstrap through the actual focus-mode key,
hidden-pane access, restored ordering, exact menu inventory and semantic
rendering. Production journeys verify resize/focus in both shared-buffer
display modes, exact saved bytes, normal Outline/metadata operations and
Reference Library identity through resize and repeated idle Escape.
Source `b19779e79bf3d54d449cd297147df5376c7fb8d2` passes the final serial
full-workspace gate: 1,115 tests, including all 553 terminal units and 113
active production PTYs. One protected corpus gate remains ignored. Strict
workspace all-target Clippy and formatting also pass for this source.

The completed broad sweep passed all 553 terminal units, author-workflow and
diagnostic integrations, and 109 production PTYs, with four PTY failures.
Focused corrections now pass all four: the external-text journey verifies
the common scratch heading plus actual independent editing/undo; removal
confirmations inspect the current screen rather than concatenated redraw
bytes; empty annotation boxes no longer clip manual thesaurus results; and
the tmux probe reads the multiplexer's actual screen. Permanent diagnostics
confirmed successful numbered-pane dispatch with no dropped events before
the latter harness correction. Accepted input bytes and bindings were not
changed. The clean complete rerun above passes all four alongside the rest
of the workspace. Its production executable checksum was unchanged between
the post-build observation and completion; subsequent Rust-only migration
edits were not compiled into this gate.

Alpha 87 and Alpha 88 remain immutable: both complete 28-file inventories
match their frozen hashes. This source is not in either package. #44, #76,
#77 and #79 remain open. Outline expansion and some other workspace navigation
state are still global; inactive non-editor projections and legacy reference
layout/visibility/swap controls still need common-model migration. Long
metadata detail scrolling and sustained human SSH acceptance remain outstanding.

### Independent Outline expansion and session migration

The next increment removes the global Outline expansion set. Each stable pane
now owns its collapsed chapters and sections, retaining that state when its
displayed buffer is replaced. Inactive Outline rows and Selected Outline Item
details use that pane's own projection rather than the focused pane's rows.
The bounded presentation cache retains four recently used projections, avoiding
rebuilding both Outlines on every focus change.

New session writes store expansion with each pane and omit the old global
field. Legacy sessions migrate the old set, including sections previously
filtered out; an explicitly empty per-pane set takes precedence over legacy
state. Both pre-registry and mixed old/new session representations are covered.
Two new behavior tests verify independent rendered details, repeated focus
without cache misses, stable associations after reopen and migration authority.

Verification passes: 40 Outline-filtered units, 90 pane-filtered units, the
extended production split-workspace journey, strict workspace all-target Clippy
and formatting. The production journey collapses one Outline while its peer
retains Later and its matching details, then focuses the peer, expands the
original and continues the existing insertion/reordering/edit/save workflow.
Its added waits observe actual focus and restored rows before subsequent input;
without them the test could navigate past Arrival before observing its frame.
The preceding complete workspace gate above applies to `b19779e`, not this
subsequent increment.

Optimized source `6aca1fe` was measured sequentially using disposable copies
of the same retained 66-scene import and a 7,585-byte manuscript document:

| Local PTY measurement | Normal median / p95 / max (ms) | Debug median / p95 / max (ms) |
|---|---|---|
| Outline navigation, 25 samples | 8.6 / 9.9 / 17.5 | 9.7 / 15.1 / 15.3 |
| Editing, 40 samples | 12.2 / 20.5 / 39.3 | 13.0 / 26.5 / 39.7 |

Both runs verified the exact inserted bytes with all surrounding manuscript
bytes unchanged and reaped their production process. Durable Save after the
edits measured 215/212 ms normally/debug; unchanged Save 69/71 ms, and orderly
exit 28/32 ms. These are local input-read-to-render samples, not sustained
authoring or SSH measurements. The original retained import and both frozen
packages were not used as writable test projects.

Neither frozen UAT package changes. Bulk selection, Scene Cards and other
workspace navigation still have global state; inactive non-editor projection
parity, legacy reference controls, focused-frame presentation and wider #79
human acceptance remain open. This is not completion of the pane migration.

### Common pane bootstrap and colour-independent focus frames

A new production-renderer regression reproduced that a full-screen Outline
could still lack common pane geometry. Bootstrap now applies to every workspace,
retaining the existing migration of Writing's formerly unregistered Scenes
sidebar. This does not create an extra pane for an ordinary view switch.

All pane-frame rendering paths share one presentation helper. Focus uses a
double-line frame, peers a single-line frame; colour is supplementary. Padded
headings retain stable displayed numbers and view/document names without the
redundant “focused” label, as required by WS-08. Narrow headings are clipped by
the terminal widget rather than changing identity or geometry.

The new red/green renderer test checks all four corners, keyboard focus,
unchanged pane associations/cursors and narrow collapse/restore across Outline
and Editor. All 91 pane-filtered units pass. Nine focused production journeys
pass across broad/focused runs, covering mouse selection, duplicate Outlines,
external-reference/clipboard/scratch lifecycle, numbered legacy sidebar,
prefix/session restoration, shared semantic display and spelling-review
follow/save/focus. The PTY harness now identifies focus from each pane's actual
double frame instead of the removed label, and parses both frame glyph sets;
document-content, persistence and input assertions are retained. Strict workspace
all-target Clippy and formatting pass.

The source-pinned `fbd9269ed03af626d95c7be56b8dac95ffdf0aea` broad run
completed with 1,115 passes, three PTY failures and one protected gate ignored.
The tested production executable SHA-256 was
`1bf7898317d896ba580b4a46e643a07a9f524229417b2f8317ebe1e44bad123b`.
Two failures asserted concatenated redraw bytes instead of the current screen;
the separate Outline-shortcut harness still expected the removed focus label.
Reconstructed-screen assertions and actual double-frame checks correct those
three harness paths. All three journeys then passed against that unchanged
executable, retaining manuscript-order and source-preservation checks.
The reference-removal assertion now requires its actual success message.
Cargo stopped before doctests after the failed PTY target; this is not claimed
as a clean end-to-end workspace run. The subsequent Cards increment below
records the clean complete rerun.

Neither Alpha 87 nor Alpha 88 is changed. Remaining global navigation state,
inactive-view functional parity, legacy reference commands and human acceptance
still prevent claiming the equal-pane migration or Beta 1 complete.

### Pane-local Scene Cards and metadata-only rendering

Scene Cards chapter/collection selection now belongs to each pane rather than
AppState. Session restoration reconstructs it from the existing stable
selection key, without adding another serialized identity. Structural refresh
clears removed chapter selections in every pane, including inactive views,
without clearing another pane's valid selection.

Inactive Cards panes now use the same complete Included/Excluded renderer as
the focused pane, retaining chapter boundaries, synopses and selection. The new
restoration regression also reproduced an existing identity mismatch: view
switching persisted `workspace:Cards`, but restoration matched only the
display title. The loader now accepts the persisted workspace variant as well
as historical titles, preventing the inactive Cards pane from disappearing.

Full peer rendering exposed another manuscript-I/O path: Cards repeatedly
called `get_scene`, which reads and counts the entire manuscript. Bulk
placement and synopsis projections replace those calls in card construction.
Storage coverage verifies active/archived filtering with both manuscript files
absent. The renderer regression temporarily removes a manuscript before cold
rendering both panes, then verifies independent selection/session restoration,
an editor peer and removal of a selected chapter.

Automated evidence: the storage projection regression, 103 Cards/pane-filtered
units and four production PTYs pass; strict workspace all-target Clippy and
formatting pass. The extended production Cards journey uses the named Switch
View chooser, selects different chapters through each pane's Outline, verifies
both complete Cards views across focus changes, returns to the retained
manuscript buffer, and continues the existing last-pane recovery workflow.
Exact original manuscript content and synopsis remain unchanged.

The complete serial workspace gate on
`d6270968d9c3aa0a204328625fae622e1f2742f2` passed **1,119 tests**, including
557 terminal units and all 113 active production PTYs; one protected corpus
gate remains ignored. All workspace doctest targets completed. The post-build
production executable SHA-256 remained unchanged throughout the run:
`543c0bc30c529f0ef2885a5bf702b6570e1563625d10f68c7c6f1e78fc30ce8c`.
This verifies the committed Cards/frame/Outline increments, not subsequent
uncommitted bulk-selection work or human acceptance.

Optimized
source `2e3d22e535b62265c7049f7993b6b3099ccb70a9` was measured sequentially
on disposable copies of the retained 66-scene import (7,585-byte edited scene).
The executable SHA-256 was
`98478bb047bb5eb0f78aace0979ca85f36b889877ce48a4c70b538cefe77d7d8`.

| Local PTY measurement | Normal median / p95 / max (ms) | Debug median / p95 / max (ms) |
|---|---|---|
| Outline, 25 samples | 8.4 / 9.8 / 11.5 | 9.0 / 10.0 / 10.2 |
| Editing, 40 samples | 11.6 / 24.4 / 36.6 | 12.2 / 21.6 / 37.7 |
| Outline beside inactive Cards, 25 samples | 9.6 / 11.5 / 11.8 | 9.9 / 15.4 / 15.5 |
| Editing beside inactive Cards, 40 samples | 13.5 / 28.2 / 44.5 | 14.0 / 23.3 / 41.3 |

All four runs verified the exact inserted bytes and otherwise unchanged
manuscript, then reaped the production process. Peer runs also checked actual
inactive Cards framing/collections and focused Outline framing. Durable Save
after editing measured 206/211 ms normally/debug without a peer and 241/218 ms
with Cards; subsequent unchanged Save 72/74 ms and 74/72 ms respectively.
Exit measured 24/31 ms in both configurations. These are local samples, not
SSH latency or sustained author acceptance; the retained source was not edited.

Bulk selection, removed-scene/filter projections,
other inactive workspaces and legacy reference controls remain outstanding;
this is not completion of #79 or human acceptance. Frozen Alpha 87/88 packages
are unchanged.

### Historical Alpha 89 development package — retired 14 December 2026

Alpha 89 was frozen at `test-builds/alpha-uat-89-d627096`, from exact source
`d6270968d9c3aa0a204328625fae622e1f2742f2`. The package was retired on 14
December 2026 and must not be restored or rebuilt. Its archived diagnostic
evidence and separately preserved LibreOffice profile remain available.

The established packager built a clean Git archive with a private release
target, generated fresh synthetic projects using the bundled CLI, and verified
both project databases. Launcher/startup/exit, diagnostic capture and pane
creation/restoration passed before and after relocation. The production
diagnostic sidebar also passed initial/restored sessions and forced-termination
log flushing. Published checksums pass; a complete 28-file frozen inventory is
retained with private regression evidence outside Git.

The source-pinned 1,119-test workspace result and optimized measurements above
apply to this source. Strict workspace Clippy/formatting passed for its code.
Corrections include pane-local expansion and Cards selection, common focus
frames, inactive Cards rendering and Cards session identity restoration.
Global bulk selection, removed-scene/filter projections, other inactive-view
parity and legacy reference controls remain limitations of this package.
All wider v1.0 and sustained human authoring/SSH acceptance gates remain open.
It is not Beta 1, and does not contain the subsequent bulk-selection increment.
Alpha 87 remains the author's next baseline; Alpha 87/88 were not overwritten
or used as writable fixtures.

### Pane-owned bulk scene selection

Following the Alpha 89 freeze, bulk scene selection moves from AppState into
PaneState. Each Outline's marks and presentation-cache key use that pane's
selection, while Selected-scope operations use the focused pane's set. Existing
pane replacements retain it; new panes start independently. Session snapshots
persist each set by stable scene identity, validate restored identities without
reading manuscripts and report skipped invalid/unknown references. Older
sessions, which did not persist these sets, restore an absent field as empty.

Automated evidence: 128 pane/Outline/selected-scope units, two production PTYs,
strict workspace all-target Clippy and formatting pass. The new unit covers
Ctrl+Space, different cached marks, scoped commands, reopen, absent historical
fields and malformed/unknown snapshot identities. The extended production split journey
uses actual Ctrl+Space events to select Arrival and Later independently, checks
focused and inactive marks, then continues structural insertion, movement and
document editing/persistence. Existing search-to-Outline restoration also passes.

This increment is not included in frozen Alpha 89 or its full-workspace gate.
A later broader integration gate and human multi-pane/scoped-operation
acceptance remain required. Removed-scene/filter projection ownership, other
inactive workspaces and legacy reference controls remain priority-1 work;
#79 and the wider release gates stay open.

### Pane-local Removed Scenes and independent manuscript catalogs

A new regression reproduced another #79 ownership defect: opening Removed
Scenes replaced the global scene list with archived records, leaving another
pane's ordinary Outline showing zero scenes. The removed-list filter and
return context now belong to each pane. Active and archived metadata rows are
separate projections; refreshing an archive pane does not replace the active
catalog or another pane's filter. Archived records are loaded only while a
pane requests them, in the same catalog pass rather than a second manuscript
scan. These projections do not own or duplicate document buffers.

The common Cards renderer and selection resolver use the actual pane's filter,
including inactive peers. Removed cards now show each scene's own title rather
than repeating its chapter title. Navigation includes archived scenes excluded
from publication instead of silently skipping them. Session snapshots preserve
the filter and return context; restoration loads archived metadata even when
that pane is inactive. Historical snapshots default to the ordinary view.

Automated evidence: the baseline-red regression now checks active/removed
isolation, publication-excluded navigation, both complete rendered views across
focus changes, inactive restoration and the prior selection on return. All
94 pane-filtered units, the existing removed-view unit, nine production PTYs,
strict workspace all-target Clippy and formatting pass. The new production
journey drives actual menu/prefix/arrow dispatch, quits, launches a second
process, verifies both pane contents and the retained removed selection, and
returns through the named Outline action. Stored archival/inclusion flags and
active manuscript order remain unchanged. Existing empty-state/idle-Escape
and seven Cards production journeys also pass.

This is post-Alpha 89 work, not covered by its 1,119-test gate or included in
any frozen package. Broader integration and human acceptance remain required.
Other global Outline filters/narrowing and Search projections, inactive-view
parity and legacy reference controls remain priority-1 debt; #79 and the
wider release gates remain open. No author decision blocks this increment.

The serial workspace run on `de69ad6c1ac04dad05ac8c3b6b2d860885a8dabb`
completed with **1,121 passes, one PTY failure and one protected gate ignored**.
All 559 terminal units and 113 other active production PTYs passed. The
failed Cards journey could accept its target view's name from an open menu
before the pane had switched. It now requires the focused pane's actual
Included/Excluded contents, both scene names and synopsis, plus menu dismissal.
The isolated diagnostic journey passed before the assertion change; normal
and diagnostic repaired journeys passed against the unchanged post-build
executable SHA-256
`1e396eea6ac5a9856dff5a40921a69254de4152055886c7c46168e6959b24091`.
The build embeds its source commit, so the pre-build executable checksum is
not the newly compiled image's checksum. Cargo stopped before doctests after
the failed PTY target; this is not a clean full-workspace gate.

### Independent removed-prose and removed-structure Outlines

Source inspection found that the remaining global removed-prose and
removed-structure filters also changed peer Outlines. Both filters now belong
to the pane and its session snapshot, and the bounded presentation cache keys
the actual pane's filters. New panes start with normal filters; replacing a
pane's association preserves its navigation state. Historical sessions default
to ordinary Outlines. Existing archive and restore services are reused.

Removed prose rows previously looked up their titles only among active
documents, displaying a missing-object identifier. The named projection now
includes archived metadata when that pane requests it. A regression verifies
three simultaneous normal/prose-archive/structure-archive views, focus changes,
restart and the identities targeted by contextual restore actions.

Automated evidence: **all 560 terminal units**, strict workspace all-target
Clippy and formatting pass. Three removed-view production journeys pass twice
normally and once with permanent diagnostics. The new two-process journey
checks all three pane-local rendered projections, named restore dialogues and
cancellation after restart; canonical prose and archival state remain intact.
Initial broader focused runs exposed startup/menu synchronization assumptions
in the harness. These journeys now wait for the real initial pane, dismiss
the welcome panel when it actually appears, and only then send author actions.
The separate startup-input compatibility tests are unchanged. Optional
`WIDE_PTY_DEBUG=1` and `WIDE_PTY_TRACE_DIR` retain production diagnostics;
failure reporting understands compressed logs and bounds the displayed tail.

Committed source `d2061806166ea4079e8c4c8fdd88f3a80a49ae7d` subsequently
passed the complete serial offline workspace gate: **1,124 tests**, including
all **560 terminal units** and **115 active production PTYs**. One protected
corpus gate remains ignored; doctests completed. The tested production image
SHA-256 is
`2ab89ce14eaf6811259f18871f36bdb74c5390953c6a02c19911a73abc40c7de`.
The retained log is `wide-d206180-full-workspace.log` in session evidence.
This evidence is specifically for that committed source, not subsequent work.
Development did not write the frozen Alpha 87/88/89 packages. Human multi-pane
restoration and removed-item acceptance remain outstanding; #79 is not complete.
Global Outline narrowing/Search projections and legacy reference/layout
controls remain actionable debt. In particular, legacy layout/swap settings
currently change compatibility values rather than the common split geometry;
their old unit checks do not prove visible behavior. No release issue is closed.

### Pane-local Outline scope and scene-search projections

The next source increment retains the complete active scene catalogue instead
of replacing it during hoisting or scene search. Each pane owns an explicit
Outline root and optional ordered scene-search identities, persisted separately.
Outline > Narrow Outline to Selection and Widen Outline act on the focused
pane without UUID entry. Outline and Cards projections follow the live
structural subtree, including empty branches, and historical global narrowing
migrates on restoration. Outline construction uses placement metadata in
canonical catalogue order rather than loading and counting manuscript files.
Focused and inactive scene searches use a common result/detail renderer rather
than displaying a placeholder in peer panes.

Regression additions cover independent ordinary/narrowed/search panes,
rendered inactive peers, focus, restart, newly added descendants, Cards,
empty results, empty-branch legacy migration and the actual opened result.
Initial verification caught an unordered placement projection and a legacy
active selection index overwriting the focused Search pane's result index on
restart; both paths were corrected without weakening existing assertions.
Refreshing a scene search also preserves the selected surviving identity when
an earlier result is removed. Saved-query refresh and its existing empty-state
wording remain intact; registry palette prefixes stay unique.

Automated evidence: **all 561 terminal units**, strict workspace all-target
Clippy and formatting pass. The new two-process production journey passes
normally and with permanent diagnostics, verifying all three rendered peers,
restart, named widening, correct result opening and unchanged canonical prose.
Eight preserved split/search/archive/Cards production journeys also pass.
The completed `d206180` full-workspace run is preceding-source evidence, not a
full-workspace rerun of this increment. Its Python harness was held unchanged
until that pinned run finished.

Project-wide search hits, saved-query ownership and Find result navigation
remain global and require a further migration; this increment does not
complete #79. No frozen UAT package contains this work. Implementation is
committed and pushed as `96ce4f6f2f35ea61ede4b0227e715187b25eb3b7`.

Frozen-package verification still matches all 28 files in each Alpha 87/88
inventory. Alpha 89's binaries and other release assets match the original
inventory; its runtime preferences/data have changed during the author's
current UAT. Those author-owned changes are preserved, not reset or treated
as development writes. The original inventory remains retained unchanged.

### Alpha 89 authoring findings and approved editor refinement

Reviewed the new #77/#79/#53 author comments and full approved #81 at the
pane-scope milestone. The normative interaction specification now records
the additive keyboard, semantic formatting, ruler/width, native-table,
semantic/publication-style and Preview Publication requirements. Existing
scope, canonical Markdown/shared buffers, Compile IR, accepted pane chords
and release gates are retained. The traceability supplement distinguishes
existing foundations from outstanding production integration and human UAT.

The outstanding-work register now prioritises stale scene/ancestor counts
after paste/save/return and misleading explicit-save/project identity,
then unnecessary clean-project confirmation, valid scene type conversion
and the editable Selected Outline Item form. These are author-observed
defects/gaps, not yet independently reproduced fixes.

Reconciled the clipboard correction: cross-document Copy and menu Paste
human-pass; no Ctrl+V event was captured. Do not treat the superseded paste
report as demonstrated clipboard-lifetime loss. Cut/menu-paste fidelity,
undo/reopen and target-terminal delivery remain acceptance work. Insert scene,
Ctrl+Shift+Insert section and all three creation menus human-pass; proposed
Alt insertion alternatives remain unverified, not new defaults.
The author's #53 import/open/responsiveness observation is recorded as a
bounded human pass, not complete import fidelity or performance acceptance.
The authoring corrections continue within the existing implementation;
no architectural restart, scope reduction or issue closure follows.

The subsequent 12:10/13:00 Recent Projects comments distinguish a recoverable
picker/confirmation overlap from a hard lock; entering a recent target must
retire the picker before Save/Discard/Cancel receives input. The 13:09
spell-check report adds bounded human passes for shared manuscript editing,
detection and initial highlighting, but fails discoverable Word-style review,
exit and truthful source status. These refinements are in the blocker register.
Project transition/save-identity corrections continue first; full spell-review
integration remains approved scope, not a new independent implementation.

### Alpha 89 stale-count correction

An independent failing regression reproduced stale scene/chapter counts after
editing an initially empty manuscript. The catalogue retained its initial saved
counts, autosave/project Save did not update that projection, and the Outline
cache did not observe live buffer revisions. A structural refresh concealed
the defect by rebuilding the catalogue.

The correction derives displayed counts from canonical loaded buffers, caches
per-line counts and recounts only changed line ranges. Counts follow paste,
undo/redo and direct chapter prose; Outline cache keys include document
revisions. Section/chapter totals roll up prose and scenes through their
ancestors. Successful persistence updates only the changed catalogue row so
counts remain correct after the buffer closes. Outline/detail, Cards and scene
Search use live counts without replacing document buffers or refreshing every
manuscript file. Existing writing-count policies are preserved.

Metadata-only scene/policy application/storage reads replace file-reading
lookups on these render/count paths. A missing-manuscript fixture verifies
metadata/policy lookup does not read the file; ordinary text loading/saving
continues enforcing hashes and conflicts.

Focused units, strict workspace Clippy/formatting and the new two-process
production PTY pass: copy another document, Edit > Paste into an empty scene,
inactive Outline/Cards counts and ancestor totals, undo/redo, actual autosave,
explicit Save, contextual return, focus and restart. Exact source/destination
bytes and manuscript order are checked. The harness explicitly distinguishes
initial source-editor focus from restored pane-3 focus.

The clean serial gate passes **446 non-terminal workspace tests**, all
**564 terminal units**, three author-workflow integrations and the production
diagnostic/privacy integration. Nine preserved split/Outline/Cards/search/
archive journeys also pass, followed by the new count journey with `--debug`.
Strict workspace all-target Clippy and formatting pass. The original exact
non-fiction section-label assertion was updated to include the intentional
section word total, and strengthened to check its five-word prose roll-up;
no assertion was relaxed. This is not a full rerun of every production PTY.

Correction source is committed and pushed as
`e2698d5a587817e00d0a5c70f0795baa5b1d012b`.
The optimised production image SHA-256 is
`6d5a75069cfa7673300e3d70727b5ddab25da2b9bc3f94974877cb8f5fe55776`.
Four serial production PTY measurements used separate disposable copies of
the retained 66-scene imported project, editing its 7,585-byte largest scene.
Each run sampled 25 navigation and 40 insertion events and asserted exact
edited/surrounding persisted bytes:

| Optimised scenario | Navigation median / p95 / max (ms) | Editing median / p95 / max (ms) |
|---|---|---|
| Normal | 8.6 / 10.3 / 14.6 | 12.4 / 21.9 / 39.2 |
| Diagnostic | 9.3 / 14.3 / 14.5 | 12.2 / 22.1 / 35.3 |
| Inactive Cards peer | 10.5 / 11.8 / 12.3 | 14.7 / 22.1 / 36.8 |
| Diagnostic plus inactive Cards peer | 10.1 / 15.8 / 16.1 | 13.8 / 26.7 / 44.1 |

Explicit saves ranged from 67.8 to 220.0 ms and exits from 18.5 to 30.0 ms.
Raw evidence/private copies are retained outside Git. These are local,
shared-host PTY samples, not sustained SSH or human acceptance. No frozen
UAT package was changed; human UAT remains outstanding.
Separate effective-publication counts/profile-policy completeness remains
existing scope; correcting displayed written counts does not certify it.

### Alpha 89 Recent Projects confirmation correction

Independent failing regressions reproduce the picker retaining input above
Save/Discard/Cancel, and a second transition defect: if the selected destination
becomes unavailable after confirmation starts, Discard closes the current
project into a startup scratch workspace before discovering the failure.
This second finding demonstrates lost current-project context, not proven
permanent data loss.

Successful recent-project activation now retires the picker even when opening
is deferred for confirmation. Missing/invalid destinations retain the picker
and actionable error. Discard restores the explicitly saved baseline as chosen,
then prepares the destination before replacing the current application state.
A failed destination therefore leaves the restored current project open,
including staged projects. Temporary-project cleanup runs only after a
successful transition, sharing the existing close cleanup and retaining its
error reporting and Recent Projects removal.

Focused units cover immediate Escape/Save/Discard for temporary and permanent
projects, temporary Save As hand-off, and destinations becoming unavailable
before Save/Discard completes. The production menu journey cancels with the
first Escape, reselects the retained target, then exercises permanent Save,
permanent Discard and temporary Save As/cancel/Discard. Exact source and target
bytes and retirement of the discarded temporary copy are asserted.
Human target-terminal/mouse acceptance remains outstanding; no new keyboard
convention, package replacement or issue closure follows. Truthful global
project/save identity and untouched startup switching remain separate active
corrections.

The serial verification gate passes all **566 terminal units**, three
author-workflow integrations and the diagnostic/privacy integration. Five
production PTYs pass (Recent confirmation, existing Recent workflow,
temporary Open, live counts/restart and pane-scope/search restart); the new
three-scenario Recent journey also passes with diagnostics enabled.
Warnings-denied workspace all-target Clippy and formatting pass. This is
focused milestone evidence, not a full-workspace/all-PTY rerun or human UAT.

### Alpha 89 author diagnostic review

The author's [#79 review](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7412888524)
reports three normally completed sessions, 24,083 total events, zero dropped
events and no recorded persistence failures. The main 2h09m session includes
46 autosaves, five explicit saves, 46 manuscript saves, two discards, 710
checkpoints and 461 completed database commits. These are author-reviewed
operational observations, not a fresh independent private-log audit or proof
of manuscript integrity.

Human performance acceptance stands. Reported render/dispatch/persistence
p95 values are 29.2/69.9/20.4 ms; the Alpha 86 comparison is indicative because
its timing instrumentation differed. Six 589–3926 ms event-loop outliers,
including an 870 ms checkpoint, remain lower-priority investigation evidence,
not grounds for another general optimisation cycle.

Three paste-command dispatches without a decoded Ctrl+V event corroborate
menu functionality, not a specific interception/decoding cause. Insert,
Ctrl+Insert and Ctrl+Shift+Insert were received; contextual routing and the
separately unreceived chapter shortcut still need verification. Six rejected
outline operations corroborate type restrictions, not a complete diagnosis
of generic movement/conversion. Functional keyboard, outline, publication and
spell-review blockers remain ahead of diagnostic polishing.

Source inspection clarifies that `diagnostics::refresh` obtains
`peak_rss_bytes` from Linux `/proc/self/status` **VmHWM**, intended as a
process-lifetime high-water mark, not a project-local peak. Its project-change
branch does not reset that resource field. The reported decrease remains
unexplained pending process/sample correlation; no speculative peak reset or
memory-growth claim follows. Targeted diagnostic work remains registered:
safe raw/non-printable input correlation without manuscript content, actual
action outcome versus handler completion, transition/dialogue stages, count
cache revisions and final compressed shutdown filename.

### Alpha 89 project identity and explicit-save status correction

A failing rendered-view regression reproduces missing persistent project
identity after a manuscript working-state save. Source inspection confirms
the non-editor footers inferred "saved" from a clean focused buffer, rather
than the explicit project baseline. All footer branches now share one
baseline-aware project indicator, including Cards, Outline, dialogues and
contextual-help-disabled views. A permanent bottom row in the existing footer carries the
current project title, temporary state, location and indicator without
changing pane geometry or adding a pane. Footer content moves into the former
border row so full-height file dialogues cannot obscure project identity.

Autosaved working changes remain UNSAVED until explicit Save; failed
persistence remains visible. Dirty assembly drafts are project-owned working
changes. Scratch/named buffers remain distinct: the project may be SAVED
while the separate "buffers unsaved" notice remains. The cached storage
baseline comparison is reused; this does not add whole-manuscript hashing or
persistence to rendering.

Open, replacement browsers and Close now share the existing startup ownership
guard. An untouched application-owned startup scratch project no longer
requests Save/Discard merely because it is temporary. Dirty/recovered buffers
and named/imported temporary projects retain confirmation. Focused units
exercise clean and modified owned startup states, failed destinations,
baseline state across views/help/dialogues, independent scratch text and
unsaved assembly drafts. The production startup journey deliberately expects
no redundant confirmation while still asserting populated target structure
and exact manuscript text. Genuine temporary confirmation remains covered
by the separate Recent Projects Save As/cancel/Discard journey.

The broader gate exposed an older focused-buffer test that prohibited every
UNSAVED notice, including the newly required warning about an unrelated dirty
scratch buffer. Its assertions now distinguish the clean project's `[SAVED]`
and absence of project `[UNSAVED]` from the separate `buffers UNSAVED` notice;
the exact focused text and exclusion of unrelated text remain asserted.
The serial workspace run passed 569 terminal units (two intentionally
ignored generator tests), all earlier workspace suites and author/diagnostic
integrations, but its production PTY suite reported 116 passed, two failed
and one ignored. The permanent diagnostics showed the startup prefix was
received and armed, but the welcome overlay covered its status row. The same
overlay obscured a metadata validation message. Restricting the ordinary help
overlay by one row keeps the status visible; both original production journeys
now pass unchanged in a focused normal run. The latter also reports the
screen on a future failure rather than hiding diagnostic evidence.

The debug startup journey initially failed before project startup: the PTY
harness passed its no-project `-` sentinel as a literal project path whenever
diagnostics were enabled. The harness now omits that argument consistently;
the real no-project debug startup/Open journey passes. Live-count, Recent
confirmation and startup-prefix debug PTYs also pass, along with a repeat of
all 569 terminal units, strict workspace Clippy and formatting. These are
serial, source-specific results, **not** a single clean full-suite rerun or
human acceptance. One earlier intermittent initial-input readiness failure
in the Recent journey has not been root-caused; the harness now waits for
actual manuscript text and retains diagnostic context rather than treating a
title as readiness.

### Review-only Standard keymap proposal

Source `f7758e412a5b4846f90126bad89dd7f0287bccfb` is pushed. The author-editable
native configuration is `docs/default-keybindings-v1.0.proposed.toml`; its
configuration/registry-derived reference is `docs/default-keybindings-v1.0.md`.
The latter contains regeneration commands, menu/context tables, inherited
alternatives, coverage, terminal risks and unresolved implementation needs.
All 417 registry IDs have proposed routes, covering 414 distinct dispatch
actions after alias deduplication. This is 100% proposed allocation, not
100% functional shortcut availability: only 44 actions have explicit
non-menu bindings, and mnemonic traversal needs a dispatcher bridge.
Native schema/command/context/workspace validation, reference regeneration,
focused tests, strict terminal Clippy and formatting pass.

Approved Alt menu families and existing pane-prefix controls are retained.
No active defaults or live preferences were changed. Bare Insert/finer
contexts, reserved/unbind limitations, unregistered underline/line commands,
legacy key aliases and the proposed Ctrl+W role change are explicitly recorded,
not silently implemented. Individual assignments await author review and a
separate implementation issue; other authorised development continues.

### Spell Check activity safety increment

The checker now verifies that its application-owned activity pane actually
opened before attaching review state. A full four-author-pane workspace
returns an actionable error instead of attaching the checker to, or reporting
success over, an author pane. Escape closes only the temporary spelling
activity and returns to its originating pane; a maximised review first
restores its split layout. The breadcrumb names the review's source document
instead of saying "No manuscript open", and the footer puts **Esc Close**
before the abbreviated secondary actions.

An engine-injected unit covers successful and maximised dismissal, exact
surviving pane identities/geometry and a shared manuscript peer's cursor and
selection, plus four-pane failure without author-pane replacement. Production
Spell Check PTYs cover correction, ignore, undo/redo, save/reopen and now
Escape closing the temporary pane; three other existing scope/suggestion/
ignore-all journeys also passed. Eight spelling units, strict workspace Clippy
and formatting passed. The full Word-style review controls, automatically
following each selected finding, editable replacement/Change All design and
actual shared-two-author-pane PTY/human acceptance remain outstanding; this is
not #33 completion. Full-suite status above predates this increment.

### Author-approved menu review — 4 December 2026

**Update:** All thirteen menus have now been approved, including Outline and
Research; [#83](https://github.com/rdearman/WritersIDE/issues/83) consolidates
implementation. See [menu-design-v1.0.md](menu-design-v1.0.md) for the full
target specification. The historical eleven-menu snapshot below predates that
final approval. The review-only native proposal now uses approved single-letter
menu routes where candidate registry IDs exist; it is incomplete and its
generated reference identifies unmapped rows. Revised keymap review is still
required before default activation, while implementation and other release
work continue.

The serial offline workspace gate for the preceding spelling lifecycle
increment completed successfully: 570 terminal unit tests and 118 production
PTY tests passed, with two and one ignored respectively; the workspace's other
tests also passed. Workspace Clippy with warnings denied, formatting and diff
checks passed in the same gate. This verifies the pre-#83 code, not the
unimplemented approved menu design or human acceptance.

**Non-fiction amendments:** [#84](https://github.com/rdearman/WritersIDE/issues/84)
and [#85](https://github.com/rdearman/WritersIDE/issues/85) are mandatory
v1.0; the updated menu specification and non-menu inventory record their
object, index and generated-content requirements and unresolved mnemonic/
registry work. #86 (v1.1), #87 (v2.0) and #82 (post-v1.0) are not current
implementation gates. A read-only heuristic inspection of the two protected
non-fiction sources found embedded-picture controls and picture dimensions in
16 of 95 RTF documents, and fields in 29; historical reference EPUBs contain
image alt, width and height attributes. Checksums passed before and after.
Those are aggregate observations, not an exhaustive object inventory or
fidelity acceptance; reference EPUBs are not authoritative for current source.

Existing Scrivener import extracts supported embedded image assets and simple
tables, and the semantic Markdown projection recognises images, tables,
footnotes and horizontal rules. This does not establish preservation of source
dimensions, captions, stable object identities, boxes, equations, numbering,
generated references or editing/publication fidelity. Generic DOCX/ODT import
explicitly reports flattened tables and unsupported embedded images. Maintain
the public synthetic and private source-to-rendered-output acceptance gates.

The Scrivener inventory now records each supported picture occurrence's
source display dimensions, scaling and cropping when present, including
different layouts for repeated image bytes. The preview and persisted import
report explicitly warn that those properties are not applied to imported
images. This is diagnostic and source metadata, **not** preservation in the
editable document or compiled output; full #84 fidelity remains outstanding.
Synthetic import, application and CLI preview/import regressions and targeted
lint/format checks passed. The protected checksum-verified inspection found
display dimensions in all 16 picture-bearing RTF documents; it did not
establish complete object or property coverage.

The author has approved **File, Edit, Insert, Format, Navigate, View, Buffer,
Review, Publish, Tools and Help** in the dated [#31 comments](https://github.com/rdearman/WritersIDE/issues/31).
Outline and Research remain under review. These decisions supersede conflicting
earlier designs and individual assignments in the existing review-only
`docs/default-keybindings-v1.0.proposed.toml` and generated reference. Those
files are **not an approved default**; do not activate them or treat their
registry-derived two-letter menu sequences as approved visible menus.
Do not begin wholesale menu/keymap refactoring before review completion and a
separate consolidated implementation issue.

| Menu | Approved visible mnemonic/action sequence |
|---|---|
| File | N New Project, O Open Project, R Recent Projects, T Open Text File, I Import, S Series, P Project Properties, V Save Project, A Save As, B Backup, C Close Project, Q Quit, / Search |
| Edit | U Undo, R Redo, T Cut, C Copy, P Paste, S Paste Special, A Append Selection To, D Duplicate, J Join Paragraphs, L Select All, F Find and Replace, N Find Next, B Find Previous, V Convert Case, / Search |
| Insert | D Date and Time, F File, C Special Character, S Snippet, P Picture, T Table, N Footnote, L Link, B Break, / Search |
| Format | B Bold, I Italic, U Underline, S Strikethrough, C Character Style, F Clear Formatting, T Block Style, P Paragraph, A Alignment, L List, K Keep Together, R Reflow, M Remove Link, / Search |
| Navigate | M Manuscript, O Outline, R Reference, L Go to Line, G Go To, S Open Scene, P Previous Document, N Next Document, B Previous Position, F Next Position, H Last Search, K Bookmarks, / Search |
| View | W Switch Workspace, C Scene Cards/Outline Tree, F Formatting Marks, S Source, N Line Numbers, D Display Settings, R Open Reference Pane, P Pane Management, L Layouts, M Maximise/Restore, / Search |
| Buffer | L List, B Switch, P Previous, N Next, T New Scratch, S Save, A Save As, C Close, X Close Buffer and Pane, O Close Other Buffers, / Search |
| Review | S Spell Check, G Grammar, T Thesaurus, L Language, C Comments, I Writing Issues, D Track Changes, A Review Changes, H Revision History, N Snapshots, W Writing Analysis, F Resolve Save Conflict, / Search |
| Publish | C Compile, E Export, P Publication Profiles, I Document Inclusions, A Page Layout, S Publication Styles, M Publication Metadata, V Preview, R Compile Results, / Search |
| Tools | P Preferences, K Keybinding Manager, U Unicode Tools, E Text Expansion, S Snippets, M Manuscript Statuses, Q Quick Capture, N Name Generator, W Writing Statistics, G Goals and Targets, C Challenges, D Write or Die, V Version Control, A Automation, L Local AI, / Search |
| Help | H Context Help, T Tutorial, U User Guide, K Shortcut Reference, D Diagnostics, A About, / Search |

This table is an index, not a substitute for the detailed issue comments:
their dialogues, semantics, persistence, security and acceptance remain in
scope. The Format approval moves Convert Case to Edit and separates semantic
manuscript formatting from publication page settings. Find/Replace is one
dialogue with distinct Ctrl+F/Ctrl+H focus and non-destructive Append Selection
To destinations. Keep pane-local display state and the accepted
Ctrl+Backslash pane prefix; no F6 or arrow-based pane navigation. Insert
toggles insert/overtype in Editor and creates a scene in Outline. Navigation
between documents follows outline order, not buffer order. F1 becomes context
help, with Dashboard still available via View. Preserve the existing
underlying commands when consolidating menus into dialogues.

The later [publication/import correction](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7417160973)
**supersedes** the preceding MOBI-output requirement: MOBI/KF8 output is no
longer required, but legacy import remains required; PDF publication remains
required, while PDF manuscript import is not mandatory. The complete
Scrivener Windows/macOS compile/export baseline must still be verified against
the official manuals. Distinguish manuscript import, structured metadata/
outline import, reference attachments and publication output; document
platform, dependency and fidelity gaps. Native Scrivener project export
remains deferred under #75. The later separate #82 approves post-v1.0 plugin
work; it does not add a Plugins menu or runtime to the current release.

Implementation dependencies to carry into the consolidated issue:
registry IDs and dispatch for the new consolidated dialogues and missing
actions; flat, single-letter menu mnemonic dispatch including `/` and rapid
input, distinct from the full command palette; context-sensitive handling of
Insert and menu actions, safe dialog focus and correct disabled reasons;
keymap/schema support for effective contextual bindings, conflicts, unbinding
and individual bookmark commands without inventing IDs for absent actions.
Reconcile F1 Dashboard, Ctrl+G, F3/Cards, Ctrl+H/Backspace, Ctrl+V delivery,
Ctrl+W/Close Project, Ctrl+PgUp/PgDn and terminal/SSH/tmux encoding. The
author requires **100% keyboard routes for visible contextual menu items**
and **100% custom-bindable registry actions**; the separate 80% default
shortcut target must not inflate visible menus or count proposed routes as
implemented. Preserve #44/#76/#77/#79 acceptance gates.

## Alpha 82 keyboard navigation investigation

An isolated package at `test-builds/alpha-uat-83-92843e9` was built from
`92843e9`. Its launcher/startup/exit smoke and packaged pane regression passed
both before and after relocation. This is automated evidence only: the
reported Alpha 82 failure has not been reproduced or diagnosed, so this
package is not presented as a resolution or ready for renewed human UAT.
The later autosave clarification in `ff9dd0b` is not included.

The same expanded focus/input/restart journey was run against the packaged
Alpha 81 and Alpha 82 executables; both passed. Therefore this journey verifies
the broader pane workflow but does **not** catch the reported Alpha 82
regression and must not be represented as its regression test. The complete
prior Alpha 77 package/session and the human's exact terminal and interaction
context are unavailable here.

Human UAT was abandoned because Ctrl+Backslash then Tab reportedly stopped
moving pane focus. This is a release blocker; its root cause is not yet
established. The existing production PTY pane/buffer journey passed against
the Alpha 82 executable on a disposable synthetic project, but that does not
reproduce the human's restored session or prove their report incorrect. The
old packaged smoke only exercised startup and exit, and older PTY assertions
often checked status text rather than the focused pane and its contents.

The package script now requires a synthetic PTY regression against the
packaged executable both before and after relocation. It checks prefix byte
0x1c followed by Tab, Shift+Tab and numbered selection; manuscript, scratch
and Outline pane ownership; input routing; restored sessions; and surviving
non-primary panes after closing pane 1. The same journey runs in the terminal
PTY suite. This gate is automated evidence, not human acceptance, and the
reported Alpha 82 regression remains open pending reproduction and diagnosis.

The new journey exposed a separate defect: Ctrl+S in a focused scratch pane
reported that project changes were saved while leaving the scratch buffer
dirty. Saving now persists the scratch session before marking it clean, and
the PTY journey verifies its text after reopening.

Manuscript autosave normally writes after 500 ms idle, or at most two seconds
of sustained input. Closing or quitting without saving cannot undo manuscript
changes already autosaved. The close/quit command descriptions and unsaved
choices now state this; no destructive rollback was introduced. It remains
unknown which changes were already saved in the human UAT.

## Alpha UAT 82

The isolated package from `512a73cfe6e6928b1dd640a8689aefd75ec2826d` is at
`test-builds/alpha-uat-82-512a73c/run.sh`. It includes changes since UAT 81,
including shared semantic pane rendering, unsaved scene snapshots and the RTF
table boundary fix. The release build, sample database checks, checksums and
launcher/startup/exit smokes before and after relocation passed. The first
packaging attempt at `7c0ef7f` failed its post-relocation exit smoke while
the serial workspace suite was running; its cause remains unconfirmed despite
the successful retry. Human acceptance and release blockers remain open.

The subsequent serial workspace run did not pass: the PTY suite reported
97 passed, six failed and one opt-in private-corpus test ignored. Some tests
ran while packaging and later terminal rebuilds were in progress, so this is
not a clean single-revision acceptance run. All six failing journeys passed
individually afterward: four had outdated PTY assertions requiring a Quit
menu item outside the visible viewport, and two passed without a change.
This does not replace a clean full-suite run.

## Scrivener table boundaries

RTF tables separated by a paragraph or line break are no longer merged into
one Markdown table. A synthetic importer regression checks both distinct
headers and the separating blank line. A synthetic Scrivener project also
retains both tables through import, reopen and Pandoc HTML output, with its
source unchanged. Broader cross-format fidelity and human acceptance remain
open.

## Unsaved scene snapshots

Named scene snapshots now capture the current open draft without silently
saving it, including trailing blank lines. Snapshot creation rejects a stale
or externally modified saved base. The confirmation shows the snapshot name.
Storage and terminal tests cover persistence, conflicts and unsaved buffers;
a production PTY creates a snapshot before saving and verifies it after
reopening. Review > Show Revision History opens the comparison browser at the
current scene and reports when it has no snapshots; a production PTY follows
the menu through comparison and selective restore. For unsaved scene edits,
the comparison identifies itself as using the saved version and restoration
remains blocked until saving. Snapshot policies, other document types and
human UAT remain open.

## Shared semantic pane rendering

Inactive manuscript panes now use the same semantic text and styling renderer
as the focused editor, with their own cursor, selection, narrowing and scroll
state. Source view remains available. A production PTY alternated edits,
undo/redo and pane focus with both plain and formatted shared prose, then
saved and reopened exact Markdown. Renderer tests cover both focus directions,
source view, an inactive editor beside Outline, and independent scrolling.
The 517-test terminal unit suite passed before the final targeted scrolling
and mapping refinements; those refinements passed focused tests and terminal
Clippy. Human acceptance and the wider #79 architecture migration remain open.

## Alpha UAT 81

The isolated release package from commit
`f81be6c91c804820742f572eb4802fd1e1fbb497` is available at
`test-builds/alpha-uat-81-f81be6c/run.sh`. It includes the editor caret,
Scrivener import, backup-safety and contextual thesaurus improvements since
UAT 80. The package checksums, sample databases, launcher and PTY startup/exit
smokes passed before and after relocation. Human UAT and the outstanding
release blockers remain open.

## Protected import-to-EPUB regression

The full three-book local regression at commit `f9f10de` completed with the
working tree reported dirty. Source fingerprints and fixture checksums were
unchanged. All three generated EPUBs passed EPUBCheck 4.2.6 without errors
or warnings. All 149 checked manuscript bodies matched after the documented
import-policy normalisations, with no missing destinations or unexplained
body changes. Token comparisons against historical reference EPUBs still
show differences, and require source-revision/settings triage and human visual
review. This harness uses its own import plans, so it does not validate the
new proposed-plan mapping or establish the cause of the private UAT failure.

## Contextual thesaurus lookup

Review > Thesaurus now looks up a non-empty selection, otherwise the word
under the manuscript cursor, and prompts when neither exists. Replacement
remains explicit, checks the original source and supports undo. Spelling and
thesaurus replacements preserve trailing blank lines. Synthetic production
PTYs cover selection, cursor lookup, whitespace/manual lookup, replacement
and reopen; Unicode cursor lookup and undo are also covered. Human acceptance
and the wider proofreading workflow remain open.

## Trailing-line preservation

Session restoration now retains trailing line breaks in manuscript and
scratch buffers, and insertion, multi-cursor editing, Unicode cleanup and
challenge edits no longer discard trailing blank lines. Focused scene and
chapter-prose restore/edit/save/reopen tests, multi-cursor and Unicode tests,
and the 515-test terminal unit suite passed. A whitespace-only selection now
falls back to the cursor word for thesaurus replacement, covered by a
production PTY. Human acceptance remains open.

## Scrivener mapping and import exclusions

The proposed plan now treats nested text documents with children as structural
containers where needed, preserving their own prose rather than assigning a
scene an invalid scene parent. Importing into the current project honours
preview exclusions; excluded items are not added as editable or published
content, while Both mode retains the unchanged source copy. File now exposes
that workflow, and Enter on a `.scriv` folder starts it as the browser says.
Synthetic application and production PTY tests cover nested text
containers, import/edit/reopen/compile, and exclusion through the preview.
These cases do not establish the cause of the private Alpha 65 failure or
complete real-book fidelity and human acceptance.

## Editor feedback after pane changes

The focused manuscript pane now renders its insertion caret regardless of
pane identity, including an empty line or end of line. Editable Markdown
projection preserves authored trailing line breaks and their source mappings,
so Enter immediately displays the new line and Backspace can remove it.
Scratch views retain trailing empty lines and show their own caret. An
automated production PTY alternated edits across two views of one buffer,
closed the original pane, checked immediate newline feedback, and verified the
exact saved text after reopening. Terminal rendering and projection regressions
also passed. These checks do not establish human acceptance or resolve all
shared-pane rendering and #79 architecture work.

## Recoverable scene custom-field deletion

The Outline metadata actions can delete a custom field after confirmation and
restore it from Edit Metadata. Schema 56 retains its stable ID, original scene
values and entity links. Deleted fields are excluded from active metadata,
required-value checks and search; saved queries referring to one report that
it must be restored. Deleted field names remain reserved until restoration.
When restored, defaults are applied only to scenes created while it was
deleted; previously unset values stay unset. Storage tests cover reopen,
backup/restore, reference links, injected rollback, queries, search and
migration; a production PTY covers cancellation, deletion and restoration.
The full storage suite passed 126 tests and the terminal unit suite passed
512 tests; warnings-denied Clippy and formatting passed. The interrupted
Save As test fixture was corrected to reflect that archives now omit the
temporary-project marker. Human acceptance and the wider #68 scope remain
open.

## Current checkpoint — full terminal regression restored — 2 December 2026

The test-only active-buffer compatibility facade now follows the focused
registered document when tests open scenes or direct prose, change pane
identity, or retire a buffer. This fixes stale-facade assumptions in legacy
regressions without adding an active-buffer facade to the production binary.
The complete terminal suite passed: 510 unit tests, 3 author-workflow tests,
and 101 production PTYs; 1 protected-corpus PTY was ignored because its
private fixture was unavailable. Warnings-denied terminal Clippy, formatting,
and `git diff --check` passed. Human UAT and the remaining #79 architecture
work remain open.

## UAT packaging relocation correction

The previous packager seeded Resume Last Project with the staging directory's
absolute path. That path disappeared on atomic promotion, so its pre-promotion
smoke did not prove the published bundle could resume its sample. The packager
now seeds a sample path relative to the launcher's project directory, smokes
the bundle again after moving it to a different staging path, and resets the
seed after the smoke before final promotion. Existing UAT bundles are not
modified. Clean builds at `33d16d1`, `9fce38b`, and `f92ba49` failed the
initial Resume Last Project smoke, so none produced a package. Disposable
reproductions have both passed and failed at the same staging location.
On failure, the chooser recorded the Enter action but did not complete the
project switch within 15 seconds. A separate synthetic project creation was
observed waiting on filesystem journal I/O; whether that caused the smoke
failures is unconfirmed. A subsequent isolated build from commit
`300d428983dc8a0e04e5b3fce0e6d20c43025b07` passed both pre- and
post-relocation launcher and production PTY smokes and checksum verification.
It is available at `test-builds/alpha-uat-78-300d428`; launch with
`test-builds/alpha-uat-78-300d428/run.sh`. It includes the overnight backup,
metadata and saved-query improvements; human acceptance remains outstanding.
The package has a known first-Save defect for temporary projects: archive
filtering removes the staging marker that project promotion still expects.
The intermittent earlier startup failures remain unexplained.

## Alpha UAT 79 package

The isolated release package from commit
`6be7c12bcdc20e05d87f9c1fb0bdaac80e0ebef4` is checksum-verified at
`test-builds/alpha-uat-79-6be7c12`; launch with
`test-builds/alpha-uat-79-6be7c12/run.sh`. Launcher and sample-project PTY
smokes passed before and after relocation. The packaged terminal also passed
a synthetic temporary-project creation, first Save and reopen/continue PTY.
It fixes UAT 78's first-Save defect, but predates the backup privacy warning
in `926099d`. Human acceptance and the broader Beta backlog remain open.

## Alpha UAT 80 package

The isolated offline release package from commit
`693d007f5ad15ed0f7c7ec3421b787f0635bf584` is checksum-verified at
`test-builds/alpha-uat-80-693d007`; launch with
`test-builds/alpha-uat-80-693d007/run.sh`. It includes recoverable scene
custom-field deletion, the first-Save fix and the backup privacy warning.
Launcher and synthetic sample-project PTY smokes passed both before and after
relocation. Human acceptance and the remaining Beta scope are outstanding.

## Whole-project copy preservation

Save As, project archives and pre-upgrade rollback copies previously copied
only a fixed set of root directories, silently omitting other author-owned
files and folders. The shared copy now includes regular root entries and
nested directories, including empty folders; the SQLite database still uses
the online backup API. Storage regressions cover archive restore and schema
upgrade rollback copies, and the production Save As PTY verifies copied and
original content. Unsupported filesystem entries are still rejected.
Backup destinations are checked using the canonical parent directory and
reject existing entries, including dangling symlinks, preventing a project
alias from placing a backup inside the source tree. Focused storage tests
cover those cases and ordinary archive restoration. Archive publication now
uses an atomic no-clobber hard link, so a destination created during archive
generation is not overwritten; unsupported filesystems report an error.
Project-file copies, archive hashing and archive writing stream file contents
instead of loading whole assets into memory; a multi-megabyte attachment is
covered by the archive restore regression. Before publishing a project copy,
WIDE compares the copied file and directory inventory and file hashes with the
source, detecting changed or missing assets during copying and refusing the
copy. This is not a filesystem-wide atomic snapshot: external changes after a
file's comparison can still race it, and additional I/O is required.
Archive paths escape a project-owned root `manifest.json` so it cannot collide
with the backup manifest; file and directory cases round-trip through restore.
On Linux, project-copy and archive-restore directory publication now also
reject concurrently created destinations atomically; other platforms still
need equivalent race-free handling. Terminal Save As now uses the same
Linux no-clobber publication. First Save of a temporary project also handles
the intentionally omitted staging markers in the restored archive; its
production PTY now creates, saves and reopens a fiction project successfully.
Scheduled backups and the other #70
lifecycle requirements remain open. Archives currently include Git history
and arbitrary regular project files, which may contain secrets; a safe,
author-visible exclusion policy is still required before automated backups.
The manual backup browser now warns that all project files and Git history
are included and that backups should be kept private; its production PTY
checks the warning and restores the resulting archive.

## Alpha UAT 77 package

The isolated offline release package was built from commit
`0619ad001aac6970afde2a2579b2c149becfc2c1` and checksum-verified at
`test-builds/alpha-uat-77-0619ad0`. Launch with
`test-builds/alpha-uat-77-0619ad0/run.sh`. The launcher argument-forwarding
smoke, two generated sample-project database checks, and production PTY
chooser/open/clean-quit smoke passed. This package predates the later
test-and-documentation-only commit `70a29f1`; it includes the custom metadata
authoring and publication privacy changes. It is an intermediate UAT artifact,
not evidence of Beta readiness or human acceptance; the remaining #68 and #79
work is still open.

## #79 focused-buffer routing and shared-pane rendering checkpoint

The remaining editor, navigation, and recovery paths in this increment now
resolve document content and dirty state through registered buffer identity.
Shared-pane rendering and mouse hit testing read each pane's source buffer;
session cursor restoration, page bounds, undo/recovery, challenge completion,
and Save All/quit checks no longer trust the active-buffer compatibility
facade. The focused delete-word regression exercises the registered command
action with an unrelated scratch buffer active.

The production build no longer contains the global active-buffer dereference
facade: `DocumentBuffers.active_id` and its `Deref`/`DerefMut` compatibility
implementations are test-only, retained so regressions can deliberately make
the old facade stale. Production buffer setup now uses `ensure_buffer`; the
legacy `activate` operation exists only in tests. Selected-text byte offsets
now read the focused pane's registered buffer, and the challenge footer reads
the challenge's buffer ID.

The complete terminal suite passed: 510 unit tests, 3 author-workflow tests,
and 101 production PTYs; 1 protected-corpus PTY was ignored because its
private fixture was unavailable. Focused buffer regressions, warnings-denied
Clippy, production `cargo check`, formatting, and `git diff --check` passed. No
WIDE terminal test process remained. A production release PTY run on commit
`551ff30` with 100,013 synthetic bytes recorded edit latency median/p95/max
of 20.9/27.2/43.6 ms and navigation event-to-render of 29.7/32.1/45.1 ms
(60 samples each). Both p95 values are below 50 ms and maxima below 200 ms;
autosaves were 15.1–15.9 ms. Reproduce with
`cargo build --offline --release -p writers-ide-terminal -p writers-ide &&
python3 tools/measure_terminal_latency.py --characters 100000`. This synthetic
benchmark is not sustained human UAT. Alpha UAT 77 was packaged from commit
`0619ad0`; details are recorded below. The #79 migration is incomplete:
primary/secondary compatibility paths and pane-1 assumptions remain, and full
shared-buffer multi-view behavior still requires human acceptance. Human UAT
remains pending.

The production three-pane authoring PTY now also covers a dirty scratch buffer
in Pane 2 while Pane 1 is an Outline and Pane 3 contains a separate manuscript.
Enter opens the selected scene in focused Pane 1; Pane 2's unsaved scratch text
and Pane 3's document remain intact. The test explicitly discards its temporary
scratch buffer, restores the normal editor views, then completes its existing
save/reopen and multi-buffer workflow. The focused three-pane PTY and the
complete terminal suite passed after this regression was added.

## Ctrl+Backspace dispatches the registered delete-word action

The shortcut parser did not recognise the named Backspace key, so the
advertised Ctrl+Backspace command was unreachable and the editor deleted only
one character. Backspace now round-trips through keymap parsing; a regression
sends the actual modified key while an unrelated scratch buffer is active and
verifies that the focused manuscript word is deleted instead. The targeted
test, warnings-denied Clippy, formatting, and `git diff --check` passed. The
complete terminal suite passed immediately before this isolated parser change.

## #68 scene metadata editing includes core planning fields

The Outline action is now labelled Edit Metadata and exposes the existing
scene synopsis, purpose, goal, outcome, word target, POV character, and start
and end locations through one selectable metadata workflow. Entity choices
use author-facing names and can be cleared without exposing UUIDs. Word targets
preserve unset versus zero, reject negative or non-numeric input without
mutating metadata, and can be cleared explicitly. The regression covers the
menu route, command-palette route, persistence, validation, and clearing.

Existing project-defined typed fields are now included in the scene metadata
picker. Authors can edit text, long text, integer, decimal, boolean, date/time,
enum and entity-reference values; entity references resolve author-visible
names rather than UUIDs. Optional text/reference values distinguish unset,
empty and cleared states, while integer zero and false remain explicit values.
Invalid input and Escape leave the persisted value unchanged; required fields
cannot be cleared. Clearing uses one storage transaction for value and
relationship rows. The regression covers editing, empty/clear, zero, invalid
input, cancellation and persistence after reopen.

Authors can also add optional scene fields from the same Outline metadata
workflow. The type chooser supports text, long text, integer, decimal,
yes/no, date/time, choice, and single/multiple linked records. Choice values
are entered as semicolon-separated options; linked-record fields choose a
supported entity type. Regression coverage exercises text, enum and linked
field creation, and a production PTY creates a field through the visible
Outline menu and verifies text and choice field definitions after reopening
the project.
Normal Markdown and plain-text compilation now have a regression proving
custom scene values and field names, including private author notes, stay out
of publication output while scene prose is retained.

Scene plotline associations are now editable from the same metadata action:
authors can toggle multiple named plotlines, save the set together, or cancel
without changing saved relationships. Existing roles and word-share values
are retained for selected links; new links use the existing `advances` role.
If a change would invalidate author-defined word-share totals, the save is
rejected and the chooser stays open rather than silently changing attribution.
The metadata detail does not add database queries to the render path. A
production PTY exercises two associations and verifies they persist after
project reopen; the unit regression covers cancellation, storage, and
author-share validation.

Scene character participation is now editable from the same Outline metadata
workflow. Authors can add/remove named characters and cycle through POV, major,
minor, off-camera, and mentioned roles; the existing single-POV constraint is
validated on save. Replacing the complete participation set is transactional,
so a conflict with recorded character absence leaves prior links intact. A
storage/app regression covers replacement, removal, duplicate IDs, multiple
POVs, rollback and persistence semantics. The production PTY assigns two
different roles and verifies them after reopening the project.

Authors can also rename an existing custom field from its value-actions menu.
The rename is keyed by stable field identity, preserves every scene value and
rejects blank or duplicate names. A storage/app regression verifies value
preservation and reopen behavior; the production PTY renames a field through
the Outline and confirms the same field ID and value remain intact.

Choice options for an existing enum field can now be edited from the same
value-actions menu. The update is transactional, retains the field identity,
rejects duplicate/blank options, and prevents removal of choices used by scene
values or the field default. Storage tests verify rejected updates are atomic;
the Outline PTY exercises editing, rejection of a used choice, preservation of
the current value, and reopen persistence. All 117 storage tests and 82
application-service tests passed; the focused metadata unit test and production
PTY passed after the final input-validation refinement. Workspace
warnings-denied Clippy, formatting and diff checks also passed.

Authors can now change whether an existing custom field is required. Enabling
the constraint is atomic and requires both an explicit value on every existing
scene and a default for new scenes; otherwise creating a scene could leave the
project invalid and prevent backups. A required field's default cannot be
removed until the field is made optional. Multiple-reference defaults are not
yet supported, so those fields cannot yet be made required through this
workflow. Storage regression covers rejection, successful enablement, creation
of a new scene with its default, and persistence. Defining a required field
without a default is also rejected, including via project templates. Definition
and default values now commit together, with an injected-failure rollback test
and reference-default identity checks.
Saved-query text filters now recognize the actual stored datetime field type;
storage and terminal command-dispatch regressions cover matching and reopening.
The existing command still exposes field identifiers rather than the approved
author-friendly query builder, which remains outstanding under #15.
The production Outline PTY enables the requirement and verifies it after
reopening. Default values can also be edited or removed with type/enum/entity
validation; existing scene values are deliberately preserved. Storage tests
cover invalid defaults, removal and reopen behavior, while the production PTY
changes a choice default and verifies both the new default and original scene
value after reopening.

The most recent complete terminal suite passed 510 unit tests, 3 author
workflows, and 101 production PTYs; 1 protected-corpus PTY was ignored because
its private fixture was unavailable. That full run preceded these metadata
increments; focused production PTYs passed after each. Human UAT remains
pending.

This is a partial #68 implementation, not completion: editing field
definitions (recoverable field deletion; choice
editing now supports additions/removal of unused options, while used/default
options are protected, and requiredness can be safely toggled), character arc
associations, chronology, a dedicated
private-notes workflow, chapter/document metadata, configurable columns/views,
sorting/filtering and human UAT remain outstanding.

## #79 challenge penalties follow the challenge buffer identity

Kamikaze idle penalties now read, replace, dirty, and reset undo/redo on the
active challenge's registered buffer ID instead of the active-buffer
compatibility facade. Its regression makes that facade point to unrelated
scratch text and confirms only the challenge draft changes. The focused test
and full terminal suite passed (507 unit, 3 author-workflow, 101 production
PTYs; 1 protected PTY ignored), as did warnings-denied Clippy and diff checks.
No WIDE terminal debug processes remained.

## #79 session restore resolves document lines by identity

Session restoration and Save As cursor clamping now read lines from the
registered focused buffer. Recovery of externally changed documents replaces
the identified scratch buffer directly instead of mutating the active-buffer
facade. Focused session-restoration and Save As tests passed, followed by the
full terminal suite (507 unit, 3 author-workflow, 101 production PTYs; 1
protected PTY ignored), warnings-denied Clippy, and diff checks. No WIDE
terminal test process remained afterward.

## #79 spelling and viewport reads remain buffer-identity routed

Spell Check now reads text from the focused registered manuscript buffer.
Viewport visibility checks use explicit buffer lines rather than the
compatibility dereference. The bounded-parallel PTY run exposed a false positive
in the independent-scroll workflow: it waited for line 00 anywhere on screen,
although pane 1 already contained it. The assertion now waits for pane 2's
content specifically. The full terminal suite passed (507 unit, 3
author-workflow, 101 production PTYs; 1 protected PTY ignored); Clippy and diff
checks passed, and no WIDE terminal debug processes remained.

## #79 command reads use focused buffer identity

The register-save and cursor-add commands now resolve text and bounds through
the focused pane's registered buffer, not the active-buffer compatibility
facade. A regression keeps a shorter unrelated scratch buffer active while
saving a selected scene word and adding a cursor at the scene's final column.
The full terminal suite passed: 507 unit tests, 3 author-workflow tests, and
101 production PTYs; 1 protected PTY was ignored. Warnings-denied Clippy,
formatting, and diff checks passed; no WIDE terminal debug processes remained.

## PTY regression concurrency and cleanup checkpoint

The production PTY tests use isolated project, HOME, temporary, Screen, and
tmux paths, so the global serialization lock was replaced with a four-test
permit limit. The complete terminal suite passed: 506 unit tests, 3
author-workflow tests, and 101 production PTYs; 1 protected PTY was ignored.
The PTY test binary completed in 380.73 seconds, versus 1,455.97 seconds at
the preceding serialized run. Warnings-denied Clippy, formatting, and diff
checks passed. Both Screen and tmux were available, so the existing success,
assertion-failure, timeout, and interruption cleanup probes ran; no WIDE
terminal debug processes remained afterward.

## #79 pane-local editor cursor routing checkpoint

Editor line counts, cursor movement, and semantic-render cursor mapping now
read from the focused pane's registered document buffer rather than the
active-buffer compatibility facade. A focused regression makes the facade
point to a longer unrelated scratch buffer and confirms right-arrow remains at
the end of the actual scene. Full terminal regression passed: 505 unit tests,
3 author-workflow tests, and 101 production PTYs; 1 protected PTY was ignored.
The added stale-facade cursor regression passed separately, along with
warnings-denied Clippy, formatting, and diff checks. No terminal test process
was left running. Other active-buffer and pane compatibility paths remain.

## #79 buffer-close lifecycle and full terminal regression checkpoint

The View menu now offers Close Buffer and Close Buffer and Pane alongside
Close Pane. Closing a buffer replaces every editor view displaying it with an
independent scratch buffer; closing a pane alone leaves its document buffer
loaded and unsaved. Dirty manuscript buffers offer save, explicit discard, or
cancel; transient buffers require explicit discard or cancellation. The
production PTY workflow covers read-only buffer closure, dirty-buffer cancel
and discard, and closing a buffer with its pane.

The complete `cargo test -p writers-ide-terminal` run passed: 504 unit tests,
3 author-workflow tests, and 101 production PTYs; 1 protected PTY was ignored.
Warnings-denied Clippy, formatting, and `git diff --check` passed. A post-run
process check found no lingering terminal test instances.
A focused follow-up regression also verifies that Save Buffer persists dirty
manuscript text before retiring its buffer; that test and warnings-denied
Clippy passed.

The architecture migration remains incomplete: document compatibility
facades, primary/secondary routing, full shared-buffer view independence,
structured Outline metadata editing, and human acceptance are still open. No
new UAT package was produced.

## #79 loaded-buffer switching and full terminal regression checkpoint

The author interface now provides Switch Buffer, List Buffers, Next Buffer,
and Previous Buffer for loaded documents. Choosing an existing buffer reuses
the focused pane without creating another pane or saving its previous buffer;
dirty text remains available by document identity, and transient editor text is
included in session restoration.

That checkpoint passed 502 unit tests, 3 author-workflow tests, and 101
production PTYs; 1 protected PTY was ignored. The `story-core` suite passed
(38 tests) with warnings-denied Clippy, and the manuscript-regression Python
tests passed (25 tests). A release-build PTY
measurement on a synthetic 100,013-byte scene recorded editing median/p95/max
of 22.9/27.1/29.3 ms and navigation event-to-render of 25.7/31.9/51.9 ms
(60 samples each). Both measured p95 values are below 50 ms and maxima below
200 ms; this is a reproducible synthetic baseline, not sustained human UAT.
Persistence samples recorded autosaves between 2.5 and 15.7 ms. The PTY suite
left no observed terminal child processes running.

No new UAT package was produced because pane lifecycle and architecture
acceptance blockers remain. Human acceptance is still required.

## #79 mention preview uses pane cursor and focused scene text

Mention-preview byte offsets now use the focused pane's cursor and keyed scene
buffer instead of resolving text through the active-buffer compatibility
facade. The regression points the facade at an unrelated empty scratch buffer
while preserving the scene pane's cursor and confirms the indexed mention
still resolves. Focused test, warnings-denied Clippy, formatting, and diff
checks passed; complete regression verification remains pending.

## #79 conflict diagnostics read dirty state from the focused buffer

The save-conflict context now reports unsaved edits from the focused pane's
registered buffer, not the active-buffer compatibility facade. A regression
keeps dirty prose focused while activating a clean scratch facade and confirms
the diagnostic still reports unsaved text. Focused test, warnings-denied
Clippy, formatting, and diff checks passed; the complete suite remains pending.

## #79 indexed scene actions inspect dirty buffers by identity

Entity-mention navigation now refuses stale cross-scene index results when any
scene buffer is dirty. Mention and typography previews and passage comments
check the keyed target scene buffer rather than the active-buffer facade. A
regression exercises all four actions with the target scene dirty and an
unrelated clean scratch facade. Focused test, warnings-denied Clippy,
formatting, and diff checks passed; complete regression verification remains
pending.

## #79 tutorial navigation preserves dirty scene buffers

Restoring a tutorial writing lesson no longer blocks on a dirty different
scene. The target lesson opens while the previous scene's keyed buffer remains
dirty and its on-disk text is unchanged. The focused regression, warnings-
denied Clippy, formatting, and diff checks passed; the earlier full-suite run
predates this change, so complete regression verification remains pending.

## #79 grammar safety checks the target scene buffers

Both Review-menu Grammar Check and scoped command routes now check keyed scene
buffers they will analyze, not the active-buffer compatibility facade. The
regression gives the target scene unsaved edits while activating an unrelated
clean scratch buffer and verifies that both routes refuse to use stale saved
text. Focused test, warnings-denied Clippy, formatting, and diff checks passed.
The complete suite already running during this change does not include it;
full regression verification remains pending.

## #79 reference-library changes preserve unsaved manuscript buffers

Removing a reference no longer blocks on a dirty editor buffer because the
library operation does not modify manuscript text. The menu-path regression
now removes and restores a reference while scene prose is dirty, verifying
that the prose stays in memory and unchanged on disk. The focused test,
warnings-denied Clippy, formatting, and `git diff --check` passed; the full
terminal regression suite is running separately.

## #79 single-pane focus resolves through registered identity

The no-layout single-pane focus route now resolves the sole pane through its
focused registry identity instead of indexing the first pane positionally.
The existing regression covers a registered root whose stable pane ID is not
1. Its focused test, warnings-denied Clippy, formatting, and `git diff --check`
passed; production PTYs were not rerun.

## #79 outline navigation preserves dirty scene buffers

Opening an outline container no longer blocks on the active editor's dirty
flag. It opens the container's chapter-body buffer while retaining dirty scene
text in its registered buffer; the regression confirms the scene remains
unsaved on disk and intact in memory. The focused test, warnings-denied Clippy,
formatting, and `git diff --check` passed; production PTYs were not rerun.

## #79 opening an assembly preserves the current manuscript buffer

Opening an assembly draft no longer requires saving the focused manuscript
buffer first. The manuscript's dirty text stays in its registered document
buffer and is available when reopened; the assembly retains its own keyed
buffer. A focused regression verifies both in-memory preservation and that
opening the draft did not write the unsaved manuscript text to disk. The focused
test, warnings-denied Clippy, formatting, and `git diff --check` passed;
production PTYs were not rerun.

## #79 opening references no longer saves the replaced pane's buffer

Opening a read-only external reference in a focused author pane no longer
autosaves the pane's previous manuscript buffer. Its text and dirty state stay
registered for later reopening. Scratch-pane reuse now checks the scratch
buffer's own dirty flag and content rather than the active-buffer facade; a
dirty empty scratch remains visible even if another clean buffer is active.
The regression covers both cases alongside the existing populated-scratch
behavior. The focused test passed with warnings-denied Clippy, formatting, and
`git diff --check`; production PTYs were not rerun.

## #79 compile diagnostics navigate by source-buffer identity

Compile navigation no longer blocks on an unrelated dirty active buffer.
It opens the diagnostic's source document from its stable identity; if that
specific scene or chapter-content buffer is dirty, it preserves the edits and
avoids applying a potentially stale source range. Source-range selection now
reads the focused registered buffer explicitly. Regression coverage verifies
navigation with a dirty unrelated scratch facade and confirms dirty target
prose remains unchanged on disk with stale highlighting withheld. The focused
test passed with warnings-denied Clippy, formatting, and `git diff --check`.
Production PTYs were not rerun.

## #79 Find navigation preserves the source buffer

Find no longer blocks on or saves a dirty source document before navigating to
a match in another scene. The source remains cached by scene identity, and
the target scene opens independently. A regression starts with unsaved source
prose and an unrelated active scratch facade, then finds a match in another
scene and confirms the source is still dirty and disk content unchanged. The
focused test passed, along with warnings-denied Clippy, formatting, and
`git diff --check`; production PTYs were not rerun.

## PTY multiplexer tests clean up child processes and sessions

The Screen/tmux pane-prefix PTY harness now tears down its isolated
multiplexer session and process group from a `finally` path, also registering
cleanup for interpreter exit and SIGINT/SIGTERM. Screen sessions receive a
test-specific name, and tmux teardown uses the isolated test environment.
Regression coverage verifies no process remains for the temporary project
after normal completion, assertion failure, timeout, or SIGTERM interruption
under both wrappers. The focused production PTY passed, warnings-denied Clippy
and `git diff --check` passed, and a post-test process scan found no terminal
debug instances. Ten aged debug processes and their ten temporary multiplexer
parents from prior runs were terminated by exact PID after current tests
finished; the packaged Alpha 76 instance was not touched. The full terminal
suite was not rerun for this test-harness-only correction.

## #79 scene and workspace navigation preserve dirty buffers

Opening another scene from the focused-pane picker, switching a pane between
the editor and other workspaces, and opening another chapter's prose no longer
save or block on the previous document's dirty state. Document buffers remain
cached by stable identity and return intact when reopened. Regressions switch
between two unsaved scenes and between two unsaved non-fiction chapter
documents, verifying the database remains unchanged and both buffers can be
reopened. Both focused tests passed, with warnings-denied Clippy, formatting,
and `git diff --check`; production PTYs were not rerun.

## #79 pane retirement no longer saves the buffer registry

Temporary-pane cleanup no longer calls Save All before retiring application
panes. Dirty scene and content-unit buffers remain in the document registry and
can be reopened from another pane without writing them to storage; dirty
scratch/non-manuscript buffers keep their pane visible because they have no
backing document loader. The regression keeps both a dirty scene and unrelated
dirty scratch buffer while retiring the scene pane, then confirms storage is
unchanged and the dirty scene reopens from cache. The existing scratch-retention
regression also passed, along with warnings-denied Clippy, formatting, and
`git diff --check`. Production PTYs were not rerun.

## #79 background grammar results respect target-buffer dirtiness

Background grammar results are now discarded whenever their target scene
buffer is dirty, even if another buffer is active in the compatibility facade.
This prevents findings calculated from saved disk text from being presented
against unsaved in-memory prose. A regression injects a valid-generation result
while the target scene has unsaved edits and an unrelated scratch buffer is
active, then verifies that no review pane is opened and the dirty scene remains
untouched. The focused test passed, along with warnings-denied Clippy,
formatting, and `git diff --check`. Production PTYs were not rerun.

## #79 Unicode review reads document buffers by identity

Current-document and whole-manuscript Unicode inspection now read the focused
scene or content-unit buffer by stable identity, including unsaved edits; they
no longer read potentially unrelated text from the active-buffer compatibility
facade. Existing external-file inspection remains read-only and continues to
prefer the separately identified external snapshot. The regression deliberately
keeps an unrelated scratch buffer active while checking the focused dirty scene
through both scopes. The focused test passed, as did warnings-denied Clippy,
formatting, and `git diff --check`. Production PTYs were not rerun.

## #79 snippet commands follow buffer identity

Snippet preview and insertion now read and update the focused registered
document buffer rather than the active-buffer compatibility facade. A preview
captures its buffer identity and expires if focus moves to another buffer,
even when its text and cursor happen to match. Regression coverage keeps a
different dirty scratch buffer active while previewing, confirming, and
directly inserting a snippet into the focused dirty scene buffer. Both snippet
preview tests passed; warnings-denied Clippy, formatting, and `git diff
--check` passed. Production PTY coverage was not rerun for this increment.

## #79 bookmarks and temporary marks follow buffer identity

Named manuscript bookmarks and temporary marks now read their text from the
focused registered scene buffer rather than the active-buffer compatibility
facade. Jumping uses a cached target buffer when available and no longer
requires saving the current buffer; dirty target text remains in its document
buffer when focus moves to the passage. Regressions cover stale active-facade
state during bookmark/mark creation and navigating to an unsaved dirty buffer
without changing its persisted manuscript text. All 483 terminal unit tests
passed (271.16s), along with warnings-denied Clippy, formatting, and
`git diff --check`. Production PTY coverage was not rerun for this increment.

## #79 destructive macro previews retain buffer identity

Named edit-macro preview and repeated destructive execution now capture the
focused buffer identity, use that buffer's text/dirty state, and expire if the
author changes the pane to another buffer before confirming. Regressions verify
that a stale active-buffer facade leaves dirty scratch text untouched and that
a preview cannot be applied after its pane changes documents. Focused macro
tests, warnings-denied Clippy, formatting, and `git diff --check` passed.

## #79 multi-cursor commands target the focused buffer

Multi-cursor insertion and multi-selection replacement now read, preview, and
mutate the focused registered buffer by stable identity. Replacement previews
expire when their captured buffer changes or focus moves to another document;
dirty state, undo, and narrowing updates stay with the target buffer/view.
Regressions deliberately leave an unrelated dirty scratch buffer active in the
compatibility facade and verify that it remains unchanged. Formatting,
warnings-denied Clippy, and all 482 terminal unit tests passed (270.33s).

## Alpha UAT 76 — PTY failure follow-up and release evidence

The five failures from the preceding full terminal run are resolved. Move To
PTYs now verify the persisted hierarchy after reopen instead of expecting
Ctrl+S to display “Saved at” for immediate structural transactions or a
same-chapter no-op. The Outline PTY now verifies that idle Escape leaves the
editor in place and explicitly returns through Navigate > Outline, as required
by the approved interaction design. Session restore detects an externally
changed active manuscript before loading its buffer and leaves the project at
Outline for read-only inspection without adopting the external file.

The complete `cargo test -p writers-ide-terminal` run passed: 481 unit tests
(275.88s), 3 author-workflow tests (12.98s), and 101 production PTY tests
(1345.61s); one protected local Arrowmaking corpus PTY was ignored because
`WIDE_PRIVATE_ARROWMAKING_PROJECT` was not configured. There were no test
failures. Warnings-denied Clippy, formatting, and `git diff --check` passed.

Alpha UAT 76 was packaged from commit
`2a6c7212ecfaa94e5170762aa6d300d43ba4301c` at
`test-builds/alpha-uat-76-2a6c721`. The isolated offline release build,
two synthetic project database integrity checks, immutable-file checksums,
input-diagnostic launcher smoke, and packaged chooser/PTY launch smoke all
passed. Existing UAT 73–75 bundles were left untouched; private manuscripts
and regression publications were not included.

Launch with:

```sh
./test-builds/alpha-uat-76-2a6c721/run.sh
```

The PTY failures are no longer outstanding. The protected corpus workflow
remains unverified in this environment; the equal-pane migration under #79 and
human release acceptance under #44 remain open. Other approved v1.0 work and
acceptance dependencies remain tracked in `KNOWN_ISSUES.md`.

## #79 spelling navigation targets the source buffer without saving

Spell Check navigation now focuses the authoring pane showing the result's
stable document-buffer identity and reads the occurrence from that buffer. It
no longer blocks on dirty text in another buffer or reloads a document already
open in a pane. A regression verifies navigation against unsaved source text,
retains the review pane's focus, and confirms the stored manuscript is
unchanged. The regression and production Spell Check PTY passed; warnings-
denied Clippy, formatting, and `git diff --check` passed.

## #79 review actions target their source buffers

Unicode finding navigation and safe-normalisation preview, spelling
correction, and thesaurus replacement now resolve the source document by stable
buffer identity. They focus an existing author pane showing that buffer before
updating pane-owned cursor or selection state, rather than routing the content
through the active-buffer facade. Thesaurus review records its source buffer
identity when created.

Focused Unicode, spelling, and thesaurus unit/production PTY checks passed.
Warnings-denied Clippy and formatting passed. The full terminal run passed all
480 unit tests and all 3 author-workflow tests; its PTY group was non-clean:
96 passed, 5 failed, and 1 was ignored (1367.13s). The failures were same-
chapter Move To, Outline return, prose/structural Move To, and external Unicode
review startup. The external Unicode failure reports an existing scene-file
hash conflict while opening the project; the other failures are in unrelated
workflows. No clean full-regression result is claimed.

## #79 scoped replace undo checks and reloads document buffers by identity

Scoped multi-scene replacement undo now refuses to run while any manuscript
buffer is dirty, not merely when the active-buffer facade happens to be dirty.
After a successful rollback it reloads the affected focused scene buffer by
stable key, preserving unrelated active scratch text and its state.

A regression verifies that a dirty non-focused scene blocks the database
rollback; after it is clean, undo restores the target scene buffer and leaves
the scratch buffer unchanged. The full terminal unit suite passed (480/480,
269.95s); warnings-denied Clippy, formatting, and `git diff --check` passed.

## #79 Find and Ex substitution target the focused buffer

Single-scene Find/Replace and Ex-style substitutions now derive matches,
cursor positions, replacement text, dirty state, and undo from the focused
registered document instead of the active-buffer facade. Existing regressions
now deliberately leave an unrelated scratch buffer active and verify that
replacement and undo affect only the manuscript scene.

The full terminal unit suite passed (479/479, 284.55s); warnings-denied
Clippy, formatting, and `git diff --check` passed.

## #79 expansion, macros, and paste validation use buffer identity

Text expansion now inspects and replaces the focused document buffer, including
space/Enter-triggered authoring paths. Edit-macro preview and application,
command insertion, and inline formatting likewise use explicit document
identity. Yank-pop is bound to the exact buffer it modified, and pending
Unicode-paste review is invalidated when focus changes to another buffer.

Stale-active-ID regressions cover expansion, macro preview/application,
formatting, yank-pop isolation, and Unicode-review expiry. The terminal unit
suite passed (479/479, 263.58s); warnings-denied Clippy, formatting, and
`git diff --check` passed. Production clipboard/format PTY checks from the
preceding increment remain passing.

## #79 temporary edit workflows retain document-buffer identity

Inline formatting and command-driven text insertion now mutate the focused
buffer explicitly. Kill-ring yank-pop records and validates the stable buffer
key, preventing it from applying a prior yank to a different document.
Unicode paste review snapshots the source buffer key and expires if focus moves
to another document before confirmation.

Stale-active-ID regressions cover formatting, insertion, yank-pop isolation,
and Unicode-review expiry. The terminal unit suite passed (477/477, 268.86s).
Production clipboard-across-documents and Format-menu PTYs passed (2/2);
warnings-denied Clippy, formatting, and `git diff --check` passed.

## #79 selection and destructive commands use focused buffer identity

Sentence/word/paragraph selection, Select All, sentence deletion, adjacent
paragraph joining, duplication, selection-spacing deletion, and undoable text
insertion now derive text and byte ranges from the focused registered buffer.
Failed selection deletion and insertion rollback remove undo snapshots from
that same document rather than the active-buffer facade.

A stale-active-ID regression verifies sentence deletion and Select All against
the focused scene while leaving an unrelated scratch buffer unchanged. The
terminal unit suite passed (474/474, 255.94s); the production Edit-menu PTY
passed (1/1, 11.45s); warnings-denied Clippy, formatting, and `git diff
--check` passed.

## #79 text transformation ranges target the focused buffer

Editor operation-range calculation, paragraph indentation, reflow, case
transformation, and shared range replacement now read and mutate the focused
registered document buffer. Dirty state, undo snapshots, cursor movement, and
narrowed-passage updates follow that same buffer identity. A stale-active-ID
regression exercises case conversion and indentation while preserving an
unrelated scratch buffer.

The full terminal unit suite passed (473/473, 265.36s). Production Edit-menu
and Format-menu PTY workflows passed (2/2, 13.46s); warnings-denied Clippy,
formatting, and `git diff --check` passed.

## #79 basic text editing resolves the focused document buffer

Backspace, forward delete, line splitting, paste, selection reads, selection
deletion, and multi-cursor backspace now use the focused pane's registered
buffer identity. Their dirty-state updates and narrowed-passage adjustments
apply to that same buffer; cut rollback also removes undo state from the target
document rather than whichever buffer the compatibility facade marks active.

A stale-active-ID regression exercises all of these edits while an unrelated
scratch buffer is active, and verifies that scratch text and dirty state remain
unchanged. The full terminal unit suite passed (472/472, 253.31s); the
production mouse-selection/paste PTY passed (1/1, 2.38s). Warnings-denied
Clippy, formatting, and `git diff --check` passed. Broader PTY regression status
remains the historical non-clean run recorded below.

## #79 spelling navigation targets the manuscript pane by identity

Spell Check navigation now focuses an authoring pane before opening the result
document, applies the occurrence cursor, selection, and scroll to that pane,
then restores focus to the review pane. It no longer assumes the manuscript is
the second registered pane or writes view state into an unrelated pane.

The Spell Check production PTY workflows passed (2/2), including following a
finding while retaining review focus and applying a non-first suggestion.
Warnings-denied Clippy, formatting, and `git diff --check` passed. The full
regression suite has not been rerun since this change; the historical full run
remains non-clean and its other PTY failures are still outstanding.

## #79 prose insertion mutates the focused registered buffer

Character insertion and selection deletion now resolve the buffer from the
focused pane's `source_key`; they no longer mutate `DocumentBuffers` through
its active-buffer dereference. The test-only scene setup now registers the
scene-keyed buffer explicitly. A stale-facade regression proves typing changes
the focused scene while leaving an unrelated scratch buffer and its dirty state
unchanged.

The full terminal run passed all 471 unit tests and all 3 author-workflow tests.
The PTY group was not clean: 95 passed, 6 failed, and 1 was ignored (1371.19s).
The six failures were the same-chapter/prose/structural Move To save-message
expectations, Outline return after Escape, Spell Check source-jump visibility,
and external Unicode review startup conflict. Spell Check source-jump
visibility was corrected in the follow-up below and its production PTY now
passes; the other historical failures have not been rerun. The editor
mouse-selection and paste PTY passed independently (1/1, 1.99s);
warnings-denied Clippy, formatting, and `git diff --check` passed. The
historical run is not reported as a clean regression result.

## #79 writing challenges use a separate registered buffer

Starting a writing challenge now creates a stable `challenge:<id>` buffer
instead of replacing the active manuscript buffer's text, hash, dirty flag and
undo history. The focused pane temporarily points to the challenge buffer;
finishing or timing out restores the previous pane/document identity and
removes the challenge buffer. Session snapshots retain the prior document
identity, while challenge text continues through the existing recovery-draft
checkpoint. Pane, workspace, document-open and close transitions are blocked
until the challenge ends.

The challenge regression now starts from a non-root pane, verifies the
manuscript buffer remains unchanged and that session state refers to the
original document, rejects focus/close transitions during the challenge, then
confirms finish restores the buffer and undo state. Challenge recovery and
success/quit tests pass. The terminal suite passed 469/469 (280.69s), with
formatting and warnings-denied Clippy passing. Human acceptance remains
pending; #79 remains open. A production PTY regression also starts a challenge
through the command palette, edits and finishes its separate buffer, then
verifies after project reopen that the original scene is unchanged and the
challenge draft remains recoverable (1 passed, 14.22s).

## #79 cleanup and Outline bootstrap use registered pane identities

Temporary-pane cleanup no longer chooses its no-layout focus fallback from the
first element of the pane vector. It prefers the registered `preferred_other`
pane identity and falls back deterministically to a registered pane ID.
Editor Outline bootstrap now resolves the existing pane from `focused_id`
instead of assuming the first vector entry is the editor pane.

A regression reorders the registry and verifies cleanup focuses the designated
surviving author pane rather than a retained temporary pane. The targeted test,
formatting, and warnings-denied Clippy pass. This removes two positional
lookups only; legacy root/peer routing and the active-buffer facade remain
outstanding. Human acceptance remains pending; #79 remains open.

## #79 review and reference key dispatch follows focused-pane context

Editor key handling for external-text, thesaurus, Unicode, spelling,
proofreading, and shared-scene views now dispatches from the focused pane's
registered view state, without requiring that pane to be non-root. A focused
review-state regression verifies Down advances the selected finding and a
subsequent action mutates that same finding when the pane is the first
registered pane.

The focused regression, formatting, and warnings-denied Clippy pass. Other
root-based rendering, menu, and reference-focus branches remain for later
migration; #79 and human acceptance remain open.

## #79 closing a pane no longer saves its document buffers

Closing a pane now removes only that view; it no longer runs registry-wide
Save All, in either layout-backed or legacy pane paths. Dirty document buffers
remain loaded and retain their content and dirty state after their last view is
closed, so reopening the document in a surviving pane restores the in-memory
text. Dirty buffers in other panes are likewise left untouched.

Regressions verify closure does not persist another pane's dirty document and
that a closed dirty document can be reopened and explicitly saved without text
loss. A production PTY workflow also closes a dirty scene pane, reopens the
scene in the surviving pane, and saves the retained text. The terminal suite
passed 469/469 (249.99s), the targeted PTY test passed, and formatting and
warnings-denied Clippy pass. Human acceptance remains pending; #79 remains open.

## #79 Save uses the focused pane's registered buffer

Save no longer uses `DocumentBuffers.active_id` to decide whether content is
dirty, whether the focused buffer is unattached, or whether the workspace
should refresh. When a reference pane has focus, Save reports that no manuscript
document is selected and leaves dirty prose in another pane untouched. The
challenge checkpoint's dirty-state update also resolves the focused registered
buffer identity. The `active_id()` accessor is now test-only.

The regression verifies Save from a research reference does not persist or
clear a dirty scene in another pane. Focused-save and timed-challenge tests,
formatting, and warnings-denied Clippy pass; the full terminal suite passed
468/468 (249.35s). Human acceptance remains pending; #79 remains open.

## #79 editor focus follows registered authoring views

`focus_editor_pane` now resolves from the focused registered authoring view or
another registered authoring view, rather than `DocumentBuffers.active_id`.
Scene-backed proofreading/review panes are excluded from authoring-view
selection, while the initial `manuscript-editor` view remains a valid
destination for first-document navigation. Opening a scene reference preserves
the invoking pane instead of leaving focus on a second view of the same
document.

Regressions cover a stale active-buffer facade, independent same-scene cursor
and session state, focus restoration after opening scene references, and
reference-pane identity/order. The terminal unit suite passed 467/467
(249.37s); formatting and warnings-denied Clippy pass. Human acceptance
remains pending; #79 remains open.

## #79 undo, redo and cursor visibility resolve the focused buffer by identity

Undo checkpoint creation, undo and redo now resolve the buffer from the
focused pane's `source_key`, not `DocumentBuffers.active_id`. Cursor visibility
and scroll updates use the same focused-buffer identity, and opening an already
visible scene or prose document no longer requires the active facade to match
the pane before preserving its live state.

A regression keeps a different scratch buffer active while undoing and redoing
the focused scene, then verifies document text/history and scratch text remain
independent. Existing shared-document undo/redo and pane-state regressions pass.
The full terminal unit suite passed 466/466 (252.49s), with formatting and
warnings-denied Clippy passing. Human acceptance remains pending.

## #79 series book transitions Save All before switching projects

Opening another series book and creating a new series book now use the shared
registry-wide Save All preflight. Dirty manuscript buffers are persisted by
stable ID even when the active-buffer facade points at unrelated scratch text.
Unresolved dirty scratch or unattached buffers block the transition before a
new book folder is created; the author’s text remains available.

The series-open regression confirms a dirty scene is saved before switching
books. The create regression confirms a hidden dirty scene is saved, unresolved
scratch content blocks creation without creating a book, and creation succeeds
after the scratch buffer is resolved. The full terminal unit suite passed
465/465 (285.31s); focused series tests, formatting, and warnings-denied Clippy
pass.

## #79 content-unit archive preserves keyed text and detaches every view

Archiving a prose document now checks its `content-unit:<id>` buffer rather
than the active-buffer facade, both before opening confirmation and again when
confirming. A dirty document cannot be archived while its text is unsaved,
including if it became dirty after the dialog opened. After a successful
archive, every pane referring to that document moves to a fresh pane-local
scratch buffer; the saved document buffer is retained and unrelated active
scratch text is not cleared.

The regression covers hidden dirty text behind an unrelated active buffer,
the confirmation-time dirty-state race, and successful archive/detach without
changing the saved content. The full terminal unit suite passed 464/464
(268.51s); the existing section-prose removal/restoration test, formatting, and
warnings-denied Clippy also pass. Human acceptance remains pending.

## #79 authoring reads, navigation and replacement use document identity

Word counts, Find results, editor-location bookmarks and search-match cursor
movement now resolve the registered scene buffer instead of assuming the active
buffer facade belongs to the focused document. Search includes the in-memory
text of any loaded scene, while an open assembly draft retains precedence for
its own search scope. Multi-scene replacement refuses to proceed when any
target scene buffer is dirty, validates the preview against both live buffer
text and its saved hash, and refreshes each already-loaded affected document by
identity. Single-scene replacement updates only its keyed scene buffer.

Regressions place unrelated scratch text in the active facade while the focused
scene remains dirty, verify the word count, search hit, selection and cursor
remain tied to the scene, and confirm hidden dirty scene text blocks a
multi-scene replacement without changing either file. The terminal unit suite
passed 463/463 (251.78s); the production PTY Unicode-search navigation test
passed, as did the unsaved assembly search test, formatting, and warnings-denied
Clippy. Human acceptance remains pending; #79 remains open.

## #79 assembly and scratch Save paths use pane source identity

Saving an assembly draft now reads and clears dirty state on its
`assembly-draft:<id>` buffer; saving a scratch pane clears only the buffer
identified by that pane's source key. These actions no longer mutate dirty
state or parse text through whichever buffer happens to be active.

Verification: assembly open/save and unsaved assembly search/replace tests,
populated-scratch external-text test, warnings-denied Clippy and formatting
pass. Human acceptance remains pending.

## #79 assembly draft pane focus activates its document buffer

Assembly drafts are now classified as editable buffer identities during
focused-pane synchronization. Moving focus away from an assembly-draft pane
and back therefore reactivates its own document buffer instead of leaving the
last manuscript buffer active. The assembly isolation regression now checks
this focus cycle in addition to save/restore and unsaved draft retention.

Verification: assembly focus-cycle/session regression and reference-focus
cycling pass; warnings-denied Clippy and formatting pass. Human acceptance
remains pending.

## #79 assembly draft session restore reactivates its keyed buffer

Session restoration now reloads an assembly draft into its own stable
`assembly-draft:<id>` buffer instead of replacing whichever document buffer was
active during restore. Existing dirty assembly text is preserved if restoring
within a live session. The assembly isolation regression now saves a session,
switches back to its scene, restores the session and verifies the manuscript
buffer remains unchanged.

Verification: assembly open/restore/unsaved-retention and assembly search
regressions pass; warnings-denied Clippy and formatting pass. The complete
terminal unit suite passed 453/453 at `57f6c39`, before this follow-up change.
Human acceptance remains pending.

## #79 assembly drafts receive independent document buffers

Opening an assembly draft previously replaced whichever buffer happened to be
active, then relabeled the pane as an assembly draft. Opening a draft while a
clean manuscript scene was active could therefore replace that scene's cached
text with assembly markup without marking it dirty; reopening and saving the
scene could overwrite the manuscript. Assembly drafts now use
`assembly-draft:<id>` buffers, preserve already-dirty draft text across
switches, and report hidden dirty drafts as unsaved in Save All rather than
returning a success-shaped confirmation. Content-unit loading also initializes
text, saved hash, dirty state and history through its `content-unit:<id>` key.

Verification: a new regression covers scene preservation, unsaved assembly
draft retention and Save All failure reporting; existing assembly search,
direct-prose pane restore, dirty-scene switching and reference restoration
tests pass. Warnings-denied Clippy and formatting pass. Human acceptance
remains pending.

## #79 scene loading replaces text through the scene buffer identity

`open_scene` now reads the active/cached scene using its `scene:<id>` key and
initializes an uncached scene through the keyed buffer registry, setting its
saved hash, dirty flag and document-owned undo/redo stacks on that buffer.
It no longer replaces text or resets history through `DocumentBuffers`'
active-buffer dereference path.

Verification: dirty-buffer scene switching, shared-document undo and
reference switching/restoration regressions pass; warnings-denied Clippy and
formatting pass. Human acceptance remains pending.

## #79 undo/redo cursor visibility uses the same buffer identity

The undo/redo view-clamp path now computes cursor visibility from the same
explicit buffer ID used for the document history operation. The shared
scroll-calculation path accepts a buffer identity, while existing callers
resolve their active ID explicitly before delegating; pane-local scroll remains
separate from document text and history.

Verification: shared-document undo/redo and cursor visibility regressions
pass; warnings-denied Clippy and formatting pass. Human acceptance remains
pending.

## #79 undo/redo history mutates buffers through explicit identity lookups

Undo checkpoints, redo checkpoints, document-line replacement and dirty-state
updates now resolve the current document's stable buffer ID and use explicit
`get_buffer`/`get_buffer_mut` access. View-coordinate clamping reads the same
identified buffer, while cursor, selection, narrowing and extra cursors remain
pane-local. Added a loaded-buffer mutable lookup and an explicit line
replacement method on `DocumentBuffer`; the active-buffer Deref facade remains
in place for other callers and is not considered removed.

Verification: shared-document undo/redo with independent pane state and
document-switch/dirty-buffer regressions pass; warnings-denied Clippy and
formatting pass. Human acceptance remains pending.

## #79 production reference routing no longer uses peer-index helpers

Reference commands now confirm the newly opened view by focused stable source
identity and report its pane number, rather than deriving a pane number from
`focused_additional_index()`. The old `additional()` and
`focused_additional_index()` accessors are now test-only; production code has
no callers. If a reference command fails to register its requested pane, it
returns an explicit error instead of reporting a fallback ordinal as success.

Verification: stable scene-reference switching/restoration, plotline/event/
object reference restoration, reference-workspace focus cycling and legacy
session restoration regressions pass; warnings-denied Clippy and formatting
pass. Human acceptance remains pending.

## #79 pane-count and open-document routing use the full registry

Pane existence/count checks for split promotion, window limits, View-menu
availability, swap actions, editor split geometry and contextual pane hints
now use the complete registry instead of inferring pane count from
`additional()`. The open-scenes scope and tutorial Outline-presence check also
inspect all registered panes directly, so scene/workspace discovery no longer
depends on a privileged root-plus-secondary slice.

Verification: recursive split/close/restore, single-pane number focus,
Return-to-Writing identity and Switch View restoration regressions pass;
warnings-denied Clippy and formatting pass. Human acceptance remains pending.

## #79 no-layout reference rendering resolves focused panes by identity

The no-layout editor renderer now loads a maximized or compact focused view
directly from its registered pane ID instead of clamping a peer index into an
`additional()` slice. Its multi-reference projection filters the full pane
registry against the registered root, marks the active pane by identity, and
uses the pane's stable/layout number in its title.

Verification: remapped-root rendering, focus-mode and adaptive multi-reference
layout regressions pass; warnings-denied Clippy and formatting pass. Human
acceptance remains pending.

## #79 focused-pane routing compares against the registered root

Production routing and rendering no longer classify a focused pane by
comparing its ID to literal `1`. `PaneStates::focused_is_root()` compares the
focused identity with the first registered pane; View-menu availability,
window restore, writing challenges, review/external-text dispatch, focused
editor rendering, footer labels and reference-pane keyboard routing now use
that identity check. A production renderer regression remaps the root to ID
17 while a peer is open and confirms focus mode renders the manuscript rather
than treating the root as a reference pane.

Verification: remapped-root renderer and existing focus-mode regressions pass;
warnings-denied Clippy and formatting pass. Human acceptance remains pending.

## #79 peer ordering derives its IDs from the complete pane registry

The peer-order command now derives candidate peer IDs by filtering the
registered pane collection against the registered root identity. It no longer
depends on the `additional()` slice to find the focused peer or its neighbor;
the actual swap still resolves both identities back into the registry and
preserves focused identity.

Verification: the remapped-root reorder/state/session regression passes;
warnings-denied Clippy and formatting pass. Human acceptance remains pending.

## #79 legacy session restoration resolves peers by registered identity

The no-layout legacy-session restore path now identifies the root from the
registered pane collection, validates the saved peer identity against the
registered peers, and resolves the legacy focused-peer index to an identity
before restoring focus. Shared-document cursor restoration also uses the
focused pane's identity for reads and writes. Removed the mutable
`additional()` slice and index-based peer-selection helper; their remaining
test callers now use pane IDs. A regression converts a saved session to the
legacy snapshot shape and verifies distinct manuscript/reference buffers,
restored focus and pane-local cursor state.

Verification: terminal unit suite 452/452 (247.28s), warnings-denied Clippy
and formatting pass. Human acceptance remains pending.

## #79 focus-other routing no longer identifies panes by number

Renamed the old `focus_secondary_pane` route to `focus_other_pane` and removed
its pane-ID-1/`additional()` selection logic. It now leaves reference/tool
panes focused after they open and, when invoked from an editable manuscript
buffer, resolves the preferred other pane by stable registry identity. The
regression remaps the manuscript root to ID 17 and the peer to ID 23 and
verifies focus reaches the peer without reserved IDs.

Verification: 448/449 terminal unit tests passed in the full run; the sole
failure was the new test fixture lacking Editor workspace context, corrected
and re-run successfully. The focused case passes, all 3 author workflows pass,
and production PTYs for three-pane authoring (77.61s), independent
manuscript/reference focus (31.16s), and search-to-outline (15.92s) pass.
Warnings-denied Clippy, formatting and diff checks pass. No human acceptance
is claimed.

## Alpha 75 isolated UAT package

`test-builds/alpha-uat-75-558469e/` was atomically packaged from committed
source `558469e64504553b9fcc5a8a7b4a7ea0db3d1f99` using
`tools/package_uat.sh`. The clean offline release build, fresh synthetic
project generation and SQLite integrity checks, launcher argument-forwarding
smoke, chooser/resume/clean-exit production PTY, and package checksum checks
passed. The 72 MB package contains synthetic projects only; human acceptance
remains pending and it does not establish Beta 1 readiness.

## #79 peer-index selection respects the registered root

The legacy peer-index helper no longer decides that every pane whose ID is
not 1 is a peer. It now compares the focused pane with the first registered
pane's stable identity, so a remapped root with ID 17 still selects the
remembered peer ID 31 rather than treating the root itself as the focused
peer. This is a compatibility-path correction only; positional peer slices
and their helper names remain for subsequent migration.

Verification: focused registry regression passes; warnings-denied Clippy,
formatting and diff checks pass.

## #79 preferred other-pane target uses stable identity

Renamed the internal remembered-peer identity to `preferred_other_pane_id`.
Focus synchronization and pane-buffer opening now identify the root by the
first registered pane's stable identity, not the literal ID 1, before
updating the preferred peer. The registry regression covers a remapped root,
focused peer and remembered peer; existing reorder/close identity coverage
also passes. Legacy `additional()` slices and ID-1 presentation branches are
still present and remain migration work.

Verification: focused root-index, focus-other and reorder/close regressions
pass; warnings-denied Clippy, formatting and diff checks pass.

## #79 following scene cards refresh across the full pane registry

Context-following scene cards are now refreshed by collecting and re-resolving
stable pane IDs across the homogeneous registry rather than indexing only
`additional_mut()`. This prevents a followed card from becoming stale when
pane collection order changes and that pane occupies the former root slot.
The regression promotes a followed card pane to the first registry position,
changes the manuscript scene, and verifies the card's scene ID, source and
content all update.

Verification: new root-reordered regression and existing follow/pin/session
test pass; warnings-denied Clippy, formatting and diff checks pass.

## #79 peer reordering resolves the focused pane by stable identity

The reference-pane reorder action no longer maps the focused view through
`focused_additional_index()` and then mutates a positional slice. It resolves
the focused and adjacent peer IDs, then swaps their registry positions while
keeping the focused stable identity unchanged. The regression remaps the root
and both reference identities to 17, 23 and 31, then verifies reordered view
state and session restoration.

Verification: reorder/restore regression passes; warnings-denied Clippy and
formatting pass.

## #79 session restoration now selects the saved root by stable identity

New-format restoration no longer treats pane ID 1 as the root pane. It
reuses the initial registered slot for the first saved pane identity/layout
and reconstructs the remaining views from their identity-keyed snapshots.
New session writes no longer populate the obsolete primary/reference arrays;
those fields remain deserialize-only for older sessions. Removed the
`pane_one_mut()` accessor and converted its remaining fixture callers to
registry lookup.

Verification: 37 restoration-related terminal unit tests pass; the
non-primary root/named-layout restoration regression passes; the production
search-to-outline PTY passes after correcting its setup to reach Outline using
the visible View menu rather than expecting Escape to leave the editor.
Warnings-denied Clippy, formatting and diff checks pass. The complete PTY
suite was interrupted before completion, so full PTY regression status is
pending; no user acceptance is claimed.

## #79 editor Outline bootstrap preserves the existing pane

The editor-side Outline bootstrap now keeps the registered editor pane's
stable/layout identity when creating the first split. It remaps the generated
layout tree, allocates a collision-free identity for the new Outline pane, and
retains focus on the original editor without using `pane_one_mut()` or
positional `additional()` state. Regression coverage uses stable pane ID 17
with layout ID 2, forcing the allocator to avoid a collision with the generated
split leaf.

Validation: terminal unit suite 449/449 (0 ignored, 255.94s), production
three-pane authoring PTY pass (77.85s), focused outline/promotion regressions,
formatting, warnings-denied Clippy and diff checks pass. Legacy session
decoding and other compatibility accessors remain; #79 and human acceptance
are still open.

## Alpha 74 isolated UAT package

`test-builds/alpha-uat-74-ce028a5/` was atomically packaged from committed
source `ce028a5cdb8a117aa71aad24b1a276ce2835b62b` using
`tools/package_uat.sh`. The clean offline workspace release build passed; two
synthetic projects were generated with the bundled production CLI and their
SQLite integrity checks passed. Launcher argument-forwarding and chooser,
project-resume and clean-exit PTY smokes passed. The 72 MB package contains
only synthetic fixtures; private manuscripts and regression publications
were not included. `SHA256SUMS` was generated and verified. Alpha 74 is a
UAT candidate, not evidence of human acceptance or Beta 1 readiness.

## #79 legacy pane promotion uses stable registry identities

`ensure_manual_pane_layout` now seeds layout construction from the first
registered view's stable/layout identity, adds every other registered view by
its identity, and restores focus by the focused pane's layout leaf. It no
longer indexes `additional()` or assumes pane 1 is the root. Layout assignment
is by stable pane ID rather than source key, so duplicate views of the same
source cannot receive another view's layout slot. A regression promotes
registered IDs 17 and 23 with layout IDs 7 and 9 and verifies the tree and
focused view.

Validation: pane-focused tests 39/39; complete terminal suite 448/448
(254.28s); production three-pane authoring PTY pass (78.14s); formatting,
warnings-denied Clippy and diff checks pass. The later editor-outline
bootstrap checkpoint removes its primary-pane assumption; the legacy session
decoder and other compatibility paths remain open under #79.

## #79 editor focus follows active buffer identity

The `focus_primary_pane`/`focus_main_editor` routing has been replaced by
`focus_editor_pane` across its call sites. It resolves the registered pane
whose source key matches the active document buffer, independent of workspace
or pane number, then uses normal focus synchronization. This preserves
compile-diagnostic navigation from a non-Editor workspace and routes the
editor to the pane that owns the active manuscript. The unused read-only
`PaneStates::pane_one()` accessor was also removed. Session checkpointing now
updates the focused registered pane's scene/selection metadata uniformly
instead of branching on focused ID 1.

The first full run exposed a compile-diagnostic regression where the default
pane was not in the Editor workspace; matching the active buffer key directly
fixed it. Final terminal unit suite: 447/447 (238.56s); production three-pane
authoring PTY: pass (77.99s); stable-ID session/focus regressions, formatting,
warnings-denied Clippy and diff checks pass. Other primary/secondary routes and
the active-buffer compatibility facade remain; no human UAT was performed.

## Alpha 73 isolated UAT package

`test-builds/alpha-uat-73-a899e29/` was built by `tools/package_uat.sh` from
the clean committed archive at `a899e29a2322768ba0754fb2945e2e1105bb5e87`.
The isolated offline workspace release build passed; two synthetic sample
projects were generated with the bundled production CLI and their SQLite
integrity checks passed. The packaged launcher diagnostic, chooser/resume
workflow and clean exit passed, and the immutable bundle checksums were
reverified after atomic promotion. Alpha 73 does not include subsequent source
commits or establish #79 acceptance; human UAT remains pending. Earlier
bundles and the existing untracked `UAT/` directory were left untouched.

## #79 cumulative regression checkpoint at `971d41e`

After the named-layout restoration, Return to Writing, sole-pane focus/render,
and registry-based secondary-focus increments, the complete terminal unit
suite passes: 447 passed, 0 failed, 0 ignored (264.83s). Production PTY
authoring journeys pass for the three-pane outline/editor/clipboard/save/reopen
workflow (79.11s) and independent pane buffers with external-reference focus
(30.96s). Formatting and warnings-denied terminal Clippy also pass. No
production PTY suite beyond these targeted workflows was run; human UAT
remains required and #79 is not complete.

## #79 secondary focus resolved through the pane registry

The legacy secondary-focus route no longer selects a view by indexing the
positional `additional()` slice. It resolves the currently focused or
selected pane from the homogeneous registry, then focuses its layout leaf
while retaining stable pane identity. A regression changes the secondary
pane's stable ID to 23 and confirms focus still resolves it.

All 38 pane-focused unit tests pass; formatting, warnings-denied terminal
Clippy and diff checks pass. The full terminal and production PTY suites were
not rerun for this narrow change. Other primary/secondary routing and
positional compatibility accessors remain; #79 and human acceptance are open.

## #79 stable identity in the single-pane editor renderer

The no-layout editor renderer now labels the focused view using its registered
layout/stable identity rather than always printing “Pane 1”. Cursor-row
indicators and spelling-review highlights also follow the focused editable
view instead of being gated on pane ID 1. The single-pane regression remaps
the view to ID 17/layout 7 and checks the rendered pane label and cursor row;
the existing two-document pane-render regression remains passing. The same
regression now saves and reopens the project, verifying the sole pane retains
its stable ID, layout identity and scene source without synthesizing pane 1.

Focused renderer/session tests, formatting, warnings-denied terminal Clippy
and diff checks pass. Full unit/PTy suites were not rerun for this rendering slice.
Legacy primary-dependent rendering remains in the no-layout multi-pane
compatibility path; this increment does not complete #79.

## #79 pane-number focus without a primary pane

When no split layout exists and only one pane is registered, focusing pane 1
now targets that registered pane's stable/layout identity directly instead of
calling the primary-editor route. The regression uses a sole pane with stable
ID 17 and layout ID 7, confirming focus works without synthesizing pane 1.

The pane-number regression and Return to Writing routing regression pass;
formatting, warnings-denied terminal Clippy and diff checks pass. The full
terminal and production PTY suites were not rerun for this narrow change.
Other numbered-pane and primary/additional compatibility paths remain open
under #79; human acceptance is still pending.

## #79 Return to Writing pane routing

The View > Return to Writing action no longer assumes that the manuscript
editor is layout pane 1 or creates a replacement pane with that reserved ID.
It focuses an existing editable pane by registered pane identity; when none is
open, it changes the focused pane to the editor in place. Regression coverage
remaps the editor to stable pane ID 17, verifies focus returns to its layout
leaf, and verifies the no-editor fallback preserves the existing split without
creating pane 1.

The focused route and the existing final-reference-to-Outline behavior pass;
formatting, warnings-denied terminal Clippy and diff checks pass. The full
terminal suite and production PTY suite were not rerun for this narrow change.
This removes one concrete legacy route only; #79 remains open and human
acceptance is pending.

## #79 named pane-layout restore — stable identity checkpoint

Named window layout save/load now resolves every pane through the registered
pane collection and its layout identity, rather than treating layout ID 1 as
the manuscript or assigning views through positional `additional()` entries.
Loading focuses the saved layout pane uniformly. Session restoration now also
restores the saved layout ID on the former primary view; without it, a
remapped split tree could be rejected as unavailable on reopen. The regression
now reassigns that view the stable pane ID 17 and verifies both it and the
Outline pane reconnect to their saved layout leaves after reopening.

Validation: terminal unit suite 444/444 passed (250.03s); the enhanced
non-primary-identity layout/session regression passed separately (0.51s);
the production three-pane authoring PTY passed (79.72s); formatting,
warnings-denied terminal Clippy and diff checks pass. This does not complete
#79: `restore_session` still has a legacy primary-pane decoder for old session
records, and other primary/additional accessors and the active-buffer
compatibility facade remain. No human UAT was performed; acceptance remains
open. Pre-existing unrelated working-tree changes and UAT data remain
untouched.

## #79 focused-pane lifecycle migration — 1 December 2026

Removed the pane-ID-1 branch from split creation. Splitting any focused
registered pane now preserves its view state by stable pane identity and uses
the same scratch-pane construction and focus synchronization path. Opening
non-fiction content units now resolves the target registered pane through the
focused layout identity and updates it directly, rather than routing through
pane one versus positional `additional()` storage.

Added `splitting_a_registered_pane_preserves_its_identity_and_view_state`,
which remaps a focused pane to stable ID 17 and verifies split creation keeps
its document, cursor, selection, scroll and narrowing while retaining focus;
the other view remains intact and the new pane receives a scratch buffer.
Validation: all 444 terminal unit tests pass (242.40s); the production
three-pane author journey PTY passes (78.81s); the first-registered-pane
external-text PTY passes (6.89s); terminal warnings-denied Clippy and Rust
format checks pass.

This is a focused migration step, not completion of #79. Pane-one/additional
accessors and routing, positional session compatibility, and the active
document-buffer facade remain. The full PTY suite and human UAT were not run
for this checkpoint. Pre-existing changes in `unicode_hygiene.rs`, the
real-manuscript regression tools, `README_TMP.md`, and `UAT/` remain untouched
and unstaged.

## Frozen package history

Alpha 67 freezes commit `46e3dee` at
`test-builds/alpha-uat-67-46e3dee/`; it is superseded because text-only undo
lost semantic-format selection state. Alpha 68 freezes `780575d` at
`test-builds/alpha-uat-68-780575d/`. Its clean offline package, synthetic
project databases, startup/open/exit smoke and immutable-file checksums passed.
Alpha 68 predates the current #79 Escape/association correction and is not the
current acceptance candidate. Frozen bundles remain untouched.

Alpha 69 freezes the pushed source at `2e32476f23b10cf8b57df7cbb2b14dffc3b16b59`
in `test-builds/alpha-uat-69-2e32476/`. It was built from a clean Git archive
offline and atomically promoted after package smoke checks. The launcher
argument-forwarding diagnostic (`--diagnose-input`, Escape, clean exit),
synthetic sample chooser/open, normal sample open and Ctrl+Q clean exit all
passed. Bundle checksums were independently rechecked after promotion. Launch
with `./test-builds/alpha-uat-69-2e32476/run.sh`. Human acceptance is pending;
use the checklist in that bundle and specifically retest idle/repeated Escape,
the external-text-to-Outline pane reassignment/focus round-trip, and pane
number/focus behavior. Alpha 69 does not establish completion of #79.

For UAT, test opening a populated project, switching among Outline and two
independent manuscript panes, mouse and approved prefix focus, editing two
documents, cross-pane copy/paste, shared-document undo/redo without changing
either pane's cursor, selection, scroll, narrowing or extra cursors, Save All,
close/reopen and restored workspace. Also verify a Unicode review can apply a
correction without leaving its review pane, and check that no ordinary pane
switch saves or reloads document text.

## #79 Alpha 65 clarification and idle Escape regression — 1 December 2026

Read the latest comments on #79, #77 and #53 via the connected GitHub issue
integration. The normative interaction document now records Alpha 65's human
passes (four-pane session restore; two live views of one manuscript; independent
cursor/scroll; shared undo; external read-only copy/paste) as preserved
regression coverage, not overall acceptance. Outstanding #79 criteria include
peer-view caret placement and deletion, cross-pane redo, selection/view-state
isolation, focused-pane replacement on ordinary Open, safe buffer close actions,
source/formatted modes, literal-versus-semantic paste, visible focus frames and
multi-dirty recovery. #53's temporary-project import failure and truncated
mapping error are recorded as import acceptance criteria without displacing
the pane migration.

The author explicitly superseded the old editor `Esc`-to-Outline convention:
Escape now cancels a pending interaction and leaves all pane associations
unchanged when idle. Help, status hints, tutorial steps and PTY expectations
were aligned; the tutorial now teaches an explicit View switch. A production
three-pane PTY exposed the source defect: a broad Editor+secondary-pane Esc
branch always focused the primary editor, regardless of whether an activity
was pending. Removing that branch made the actual three-pane outline/editor,
shared-buffer, autosave, clipboard and restructuring journey pass (77.15 s).
The no-function-key workflow passed (13.41 s); focused direct-prose idle-Escape
and tutorial-state unit tests passed; the corrected tutorial PTY passed
(15.23 s). The 430-test terminal unit suite passed after correcting obsolete
Esc-based quit/view assertions. A final review found one more old Escape
shortcut in Removed Scenes; that handler is removed, its empty-state hint now
points to the named Outline action, and both focused unit and production PTY
tests passed (31.33 s). The external-reference PTY now changes Pane 2 from a read-only
external file to Outline, shifts focus to Pane 1, then verifies Pane 2 remains
Outline rather than restoring stale external text; the entire clipboard and
save/reopen journey passed (31.01 s). Earlier test attempts exposed invalid
menu expectations and a wrong test marker; the corrected workflow uses the
actual `View > Switch View… > Outline` action. A render-context slice now keys
redraw invalidation on the focused stable pane ID and registered pane count,
instead of the focused-secondary flag/index. Its regression test confirms the
same two-pane layout yields different render contexts when focus changes.
`cargo fmt --all --check` and warnings-denied terminal Clippy pass after these
changes. The full 430-test terminal unit run passed before the final Removed
Scenes and render-context refinements; the added render-context unit test and
Removed Scenes unit plus production PTY pass after them. The complete PTY suite
and workspace tests were not rerun at this checkpoint. Human acceptance remains
open; this corrects part of the UAT findings and does not complete #79.

## #79 migration checkpoint — buffer identity and view-state ownership — 1 December 2026

The current migration slice removes the remaining `open_scene` primary-pane
branch: scene opening now resolves the focused registered pane from its layout
identity and updates the homogeneous pane collection. It no longer writes the
legacy selected-additional slot, and peer-scene flags are updated over the full
registry. Focused identity tests and warnings-denied terminal Clippy pass. The
three-pane production clipboard journey initially failed once while the menu
remained on File, then passed on immediate rerun and again after the latest
changes (66.84s). Treat the first failure as an intermittent menu navigation
issue to monitor, not a proven resolution. This change does not complete the
primary/secondary migration.

This ownership slice removes the duplicate `AppState.extra_cursors` field.
Because normal field lookup previously preferred that global field over the
`Deref`-provided pane field, additional cursors could appear global despite
having a pane-state representation. They now resolve only to the focused
`PaneState`; shared-document undo/redo tests and the production three-pane
outline/editor/clipboard/save/reopen PTY pass. The active-buffer facade and
duplicated `editing_scene` identity remain; this is still an incremental
migration.

Scene opening now determines whether a buffer is already displayed from the
focused pane's stable source key, not the duplicated `editing_scene` and
`editing_content_unit` fields. The stale-identity unit regressions and the
production three-pane journey pass after this change. Other handlers still use
the compatibility active-document identity and active-buffer facade.

Post-Alpha-65 regressions found in the full terminal suite were checked against
the Alpha 64 source and were already present there. Two tests encoded invalid
viewports: resizing applied manuscript cursor visibility to a focused
reference pane, and the viewport fixture requested row 9 in an empty document.
Rendering now updates cursor visibility only for an editable manuscript pane,
and the test uses a populated document with an in-range cursor. The third
failure was a real source-save error when applying a Unicode review finding
while the review pane retained focus. Manuscript buffers now share an explicit
stable-ID persistence path used by Save, Save All and Unicode review; the
review remains focused and conflicts still preserve dirty data. The complete
terminal unit suite passes 429/429. Unicode-review PTY, three-pane
outline/edit/clipboard/save/reopen PTY, terminal Clippy with warnings denied,
format and diff checks pass.

Remaining #79 exit criteria added by the latest review are:

- shared-document undo/redo cannot change another pane's cursor, selection,
  scroll, narrowing or extra cursors;
- each item of editor view state has explicit pane ownership, while text,
  revision, undo/redo, dirty and persistence state have document-buffer
  ownership;
- focused-buffer lookup and duplicate active-document identity are removed as
  migration proceeds;
- multiple dirty documents are verified through Save All, bounded autosave,
  external conflict and recovery.

The first and fourth criteria have focused regression coverage, including the
production multi-pane save/reopen journey. The ownership model is still
transitional: `AppState` accesses the focused pane's cursor/selection/scroll/
narrowing through a `Deref` compatibility facade, and document editing still
uses a shared active-buffer facade. The separate `AppState.extra_cursors` copy
has now been removed; additional cursors resolve directly to the focused
`PaneState`. Duplicate active-document identities and implicit focused-buffer
access remain open exit criteria.

The shared-document undo/redo regression now exercises independent pane
selections and scrolling on different manuscript rows as well as cursor,
narrowing and extra-cursor state. It exposed and removed an editor visibility
check that only recalculated scrolling for pane ID 1. The focused regression
passes with both panes editing the same buffer; this removes one concrete
privileged-pane behaviour, but does not complete equal pane lifecycle or remove
all compatibility routing.

Alpha 61 has been packaged from commit `c4c79fc`; its launcher and distribution
checksums verify, but it predates the Save All conflict and pane-neutral scroll
corrections. Do not use it to accept those latest changes; a new candidate is
pending after the current verified commit.

The latest persistence regression extends Save All coverage: if one dirty
document conflicts with an external edit, Save All continues saving unrelated
dirty documents, reports the conflict, and keeps the conflicted in-memory
buffer dirty and recoverable. This avoids making an unrelated document's
successful save contingent on resolving another document first. Focused test
passes. Cross-process/session recovery with multiple dirty buffers remains an
open verification item.

The latest #79 acceptance additions are now tracked in implementation and
tests. An attempted text-only undo snapshot exposed a regression: after undoing
semantic formatting, the selection no longer followed the formatted passage.
The corrected `EditViewCheckpoint` explicitly tags cursor/selection context
with the pane that initiated the edit and only restores it when undo/redo is
performed in that same pane. Scroll, narrowing and extra cursors remain
pane-owned and are not in document history. The shared-document regression
verifies that another pane's view is unchanged. `AppState`'s duplicate global
`narrowed_passage` field and its focus-time copy paths have now been removed;
narrowing resolves directly to the focused `PaneState`. The duplicate
app-level extra-cursor field was already removed. This remains transitional
because the editor still uses a shared active-buffer facade and other duplicate
document identities remain.

After correcting the formatting selection regression, the complete terminal
unit suite passes 430/430. Semantic-format undo/redo, shared-document
view-state, passage-narrowing persistence and focused-buffer identity tests
pass. The production three-pane PTY verifies simultaneous dirty buffers,
autosave, cross-pane clipboard, outline restructuring, shared document view
and close/reopen; it passes against the narrowing ownership change (66.81s).

Multi-document persistence evidence is now grouped by path: a production PTY
edits two document buffers before the autosave debounce expires, verifies both
source files are still unchanged (both buffers are dirty), waits for production
autosave, verifies both files, then closes/reopens and verifies both texts.
Focused Save All tests persist multiple dirty buffers and ensure a conflict in
one does not block the others; conflict recovery preserves both the on-disk
competing version and the dirty in-memory manuscript. These checks do not yet
cover abrupt termination with multiple simultaneously dirty buffers.

Explicit Save now resolves its target from the focused pane's stable scene or
content-unit buffer key. A regression deliberately leaves the legacy
`editing_scene` identity pointing at a different document and verifies that
only the focused pane's document is saved. The legacy identity fields remain
used by other paths and are not yet removed.

Conflict diagnostics and “Keep My Changes” now resolve the document from that
same focused-pane key. The multi-buffer conflict regression changes the legacy
active identity to a different document before recovery, verifies that the
external revision is retained as a recovery file, and verifies that the
focused document receives the in-memory edits. Focused conflict/recovery tests
and terminal Clippy pass.

Follow-up migration slice: tutorial completion for “open a scene” and “write”
now checks the registered focused pane's manuscript identity and dirty buffer,
not `editing_scene` or the implicit active-buffer facade. A regression points
the facade at a different clean document while the focused pane's buffer is
dirty (and then reverses those states) to verify the check follows pane
identity. This removes two more compatibility reads; the wider active-buffer
facade and duplicate document IDs remain.

External text viewing no longer assumes it lives in a secondary pane. The
focused external buffer, its selection/copy handling and its mouse geometry
resolve through the same focused pane registry. Opening a reference in an
existing split reuses the selected pane without removing another view; with a
single manuscript pane, opening the first reference creates a separate pane
instead of replacing the manuscript. Unit and production PTY journeys verify
both placements, read-only text, clipboard use and preservation of the other
pane.

The production three-pane PTY now explicitly saves from Pane 2 after editing a
different scene, waits through the autosave window, closes and reopens the
project, and verifies both document texts. It passes. The test checks persisted
content rather than relying on a short-lived status-bar message.

A production three-pane PTY exposed a concrete identity defect: after focusing
Scene One in Pane 2, editing/copying, and returning from Pane 3, Pane 2 could be
relabelled as Scene Two. Focus restoration was applying the focused pane's
stable buffer key but then copying stale global `editing_scene` identity back
over the pane record. Focus now adopts manuscript identity from the destination
pane's source key and no longer rewrites that key from the shared editor facade.
The previously failing complete outline + two editors + cross-pane clipboard +
outline move PTY now passes.

Verified for this checkpoint: focused stable-identity regression, shared-buffer
undo/redo with independent cursor/narrowing/extra cursors, Save All across two
dirty scene buffers, dirty-buffer conflict preservation, dirty-buffer switching,
terminal unit checks for undo/redo, formatting and multiline paste, `cargo
check`, formatting, Clippy, and the production three-pane PTY. The PTY journey
passed after previously failing on Pane 2 identity drift. It now leaves both
scene buffers dirty simultaneously, waits for production autosave, reopens the
project, and verifies both edits persisted. Multi-buffer crash recovery still
needs end-to-end verification. Equal pane lifecycle, removal of
primary/additional compatibility routes, and full document-owned per-pane
interaction state remain incomplete; no UAT candidate or human acceptance is
claimed for this checkpoint.

## Current checkpoint — pane architecture work — 1 December 2026

UAT reported an empty outline and zero Included/Excluded scenes while the
temporary workspace was still awaiting project-open confirmation. No user
project path was supplied, so its contents cannot be independently verified.
Read-only checks found the packaged synthetic project databases intact. A new
production PTY journey confirms that accepting Open Project from a temporary
workspace activates the populated project outline and opens its persisted scene
text. It also guards against showing the superseded Included/Excluded layout
after the project is open. This is a migration acceptance criterion; it does
not establish the state of the author's unidentified project or human UAT
acceptance. The PTY outline selector now locates rows in a single full-width
pane as well as split panes, fixing a test-harness assumption that had hidden
this workflow.

After commit `fd7d2b0`, the current scratch-buffer slice stores scratch text in
the keyed document buffer through focus changes, session save/restore and
external-file viewing; editor pane records no longer act as a second scratch
text store. Focused tests pass for shared scene buffers, viewport state,
recursive split/restore, scratch restoration, populated-scratch preservation,
and cross-document clipboard in the production PTY. This remains an
incremental migration: pane-one/additional routing and focused-buffer
compatibility access remain outstanding.

Commit `85607dd` moves read-only external text into the keyed buffer store,
while its pane record retains navigation and selection state. Session
save/restore uses the stable external-text key, and the renderer, mouse
selection, keyboard navigation and internal clipboard read from that buffer.
The focused external-text unit tests and cross-document clipboard PTY pass. A
related conflict PTY had an outdated expected footer phrase; the test now
checks the stable visible `[SAVE FAILED]` marker and passes. Formatting and
Clippy pass. This is not yet a complete equal-pane migration or a UAT
candidate.

Commits `06d019c` and `4a0b2c3` remove the privileged pane-1 rendering path and
the pane promotion/truncation path from Switch View. The focused pane receives
the active workspace renderer by identity; other displayed panes resolve
through the registry, and editor viewport geometry follows the focused layout
leaf. The Pane 2 Scene Cards → Outline workflow changes the view in place and
retains Pane 2's registered identity. Temporary-project opening, populated
outline, former Scenes-sidebar focus, independent direct-prose panes,
shared-scene peer view, external-file clipboard, split Outline/Editor, and
last-pane Scene Cards→Outline production PTYs pass. These commits are not a
complete #79 migration or a UAT candidate; primary/secondary compatibility
routing and duplicate focus/workspace identity remain.

Next: remove remaining primary/additional lifecycle and dispatch assumptions
as part of the unified registry migration. Preserve the above end-to-end PTYs
as regression gates.

The migration history: `DocumentBuffers` now stores
manuscript text, dirty state, saved hashes and undo/redo by stable document key.
Pane focus activates a buffer without writing it; explicit Save/autosave writes
all dirty manuscript buffers using their own expected hashes. Rendering of
registered editor panes now reads the keyed buffer, so peer views display the
same unsaved document contents while retaining per-pane cursor and scroll.
Conflicts preserve the in-memory dirty buffer. The production three-pane PTY
journey passed after removing a flaky assertion that mistook normal timed
autosave for a focus-triggered write. Two focused pane tests initially exposed
old expectations that focus must save/refuse on conflict; they now assert the
approved no-write focus semantics and explicit conflict handling. Registered
editor panes render from the keyed buffer store, and compile-result navigation
now focuses the manuscript pane before opening/selecting its source. Save All
also records the verified tutorial Save action; Escape remains the editor's
return command while a tutorial card is visible. The complete terminal unit
run had 418/419 pass; its sole remaining failure was a test assertion placed
before the test actually selected Discard. That assertion is restored, and
the affected test passes individually. The five prior failures all pass in
focused reruns. Pane unit tests pass (38/38), pane-related production PTY tests
pass (8/8), the three-pane author journey passes (63.50s), and terminal Clippy,
format and diff checks pass. The whole 419-test run has not yet been repeated
after the last assertion-only correction.

This remains an incremental migration, not completion of #79: `AppState` still
has an active-buffer convenience facade, `PaneState` still carries text for
some view models, and pane-one/additional routing remains. Do not claim equal
lifecycle or complete independent pane architecture yet. Git status also contains
unrelated user-owned changes in `unicode_hygiene.rs`, the real-manuscript tools,
`README_TMP.md` and `UAT/`; never stage those as part of this migration.

Alpha UAT 60 is available at
`test-builds/alpha-uat-60-14ba0da/` (frozen source commit
`14ba0da24266063d2ff4236ea06695b72c5ba7f2`). Launch with
`./test-builds/alpha-uat-60-14ba0da/run.sh`. Its isolated release build,
synthetic projects, chooser/sample-open/clean-exit PTY smoke and immutable
checksums passed. This is a human-UAT candidate, not acceptance of #79.

Verified since that commit: terminal `cargo check`, format check, warnings-
denied Clippy, stable-pane-identity unit test, exact former-Scenes-pane PTY,
and the complete three-pane outline/editor/clipboard/save/reopen PTY journey
(passed twice; latest 48.92 seconds). A new no-project `--diagnose-input` mode and PTY test
send exact `0x1C`, Tab, `0x1C`+`1`, and Esc; Linux PTY passes and Crossterm
reports the prefix byte as `Char('4')` with Control. This does not resolve the
author's separate Windows Terminal over SSH report. GitHub CLI credentials are
currently invalid, so issue comments cannot be updated; Git push remains
available. Human UAT remains open.

The pane-layout module also contained unused direct-direction focus APIs and
geometry tests, despite the approved #79 input model rejecting arrow-based
pane navigation. Removed that dead, superseded path; the actual prefix+Tab and
numbered-focus routes remain covered. Eleven pane-layout tests, the production
global-dispatch test, format check and warnings-denied terminal Clippy pass.

The input-diagnostic argument check initially consumed the first normal project
argument. The production three-pane PTY caught this; argument peeking fixed it,
and the same journey then passed, verifying normal explicit-project startup is
unchanged. Formatting and terminal Clippy passed for this checkpoint.

Verified author workflows now cover the three-pane outline/editor journey,
cross-document clipboard, outline restructuring, same-document peer views,
unsaved edits across focus changes, shared undo, save/close/reopen and
external-text copying. The latest production three-pane PTY (62.58s) reopens
Scene One in Pane 4 while Pane 2 has an unsaved edit, confirms the edit remains,
then undoes it and checks persistence after reopening. A focused non-fiction
regression also proves that two chapter-prose panes render the same unsaved
text and share undo. Format, targeted terminal Clippy and both relevant unit
regressions pass.

The live-buffer corrections avoid focus-time disk writes for two panes showing
the same scene or direct-prose document, and opening a peer view no longer
reloads stale saved content or clears undo. Secondary direct-prose panes are
now editable. These are incremental repairs only: `AppState` still owns one
live editor cache, `PaneState` duplicates document text, and primary/secondary
compatibility routes remain. #79 is not complete and human UAT is still open.

Next implementation task: replace the focused-editor ownership/synchronisation
path with a stable-ID shared document-buffer store referenced by every pane,
then remove primary/secondary routing and test the full production author
journey before considering another UAT bundle. Preserve all unrelated working
tree changes; the current ones are listed in `git status` locally.

## Active handover — packaging safety and v1.0 authoring baseline — 30 November 2026

Current corrective task: replace the unsafe UAT package workflow. The previous
script copied from a used Alpha, deleted older Alpha directories automatically,
created the final candidate before verification, and had a too-shallow fallback
search for `project.toml`. These are unsafe because UAT projects are writable
author data. The corrected script now generates samples through the packaged
production CLI from committed synthetic text inputs, serializes package runs,
builds in a private staging directory, runs startup/resume/sample/clean-exit
PTY smoke checks and checksums, then atomically promotes the complete bundle.
It never removes or overwrites existing bundles. Validation and full regression
passed an empty-output-root build at commit `667c896`: isolated offline release
build, two generated sample databases with successful integrity checks,
packaged startup/resume/open/clean-exit PTY smoke, checksums before and after,
and atomic promotion to
`/tmp/wide-uat-empty-retry.Sy9ObM/alpha-uat-900-667c896`. The preceding run
failed its incorrect title assertion and left no numbered candidate or staging
directory. The complete workspace regression and hosted GitHub workflow run
remain outstanding.

The eight independent reports in `docs/audit/` have now been read. They
confirm the #79 pane defect at the state-ownership level, identify Unix-only
project locking as a portability limitation, and classify ZIP resource bounds
and hostile local path races as risks not reproduced by that audit. None of
the reports reproduced manuscript loss. A checked-in `.github/workflows/ci.yml`
now defines formatting, Clippy, workspace regression and isolated UAT package
smoke jobs; execution on GitHub is pending.

The 120-paragraph sustained-edit stress test previously exceeded 60 seconds.
After reducing full command-registry scans and avoidable per-character buffer
work, it passed in 20.65 seconds in isolation (120 paragraphs, 7,450 chars;
about five seconds per 30-paragraph key-handler batch and 0.04–0.05 seconds
per save/reopen). This unit test excludes actual terminal rendering; the full
suite and a production event-loop latency measurement remain outstanding.

`docs/KNOWN_ISSUES.md` is the concise continuation register for known v1.0
work, issue links, current evidence and next acceptance steps. GitHub CLI
authentication was previously reported invalid; retry before issue updates.
Git transport has worked in prior checkpoints. Continue #79 equal-pane state ownership after the packaging and
regression safety work; preserve all existing functionality and accepted mouse
focus. Do not package a new author-facing candidate solely for this repair.

### Independent UAT build procedure

Use [`BUILDING_UAT.md`](BUILDING_UAT.md) and `./tools/package_uat.sh`. It no
longer depends on a previous Alpha, retains all existing bundles, and verifies
the sample-opening path before atomically publishing a new directory. The
documented command set includes format, Clippy, full workspace tests and
packaging. Once the updated script is committed, test it with a fresh temporary
output root to prove it works independently of `test-builds/`.

## Current corrective work — pane focus and manuscript durability — 30 November 2026

The UAT 58 Scenes sidebar defect is reproduced and corrected in the production
terminal path: the old unregistered sidebar is migrated to a numbered Outline
pane in the common pane layout. Mouse hit-testing and Ctrl+Backslash focus
therefore address it through the same pane geometry as the editor. A production
PTY test covers the exact screen, clicking both panes, prefix+Tab and prefix+1.
Spell-check review now retains focus in the checker while the manuscript pane
scrolls to and highlights the selected finding; the PTY workflow exercises
review, pane focus, correction and reopened persisted content.

Session checkpoints now use a scene identity/placement projection instead of
loading every scene text and calculating its word count. Keystrokes schedule a
debounced session checkpoint bounded to two seconds. Manuscript autosave now
uses a short debounce with a two-second maximum protection deadline, so
continuous typing cannot postpone it. Unix project stores hold an exclusive
OS writer lock for their lifetime; a second WIDE process receives an actionable
already-open error. The complete story-storage suite passes (113 tests), and
focused terminal PTYs verify the sidebar, spell-check focus and bounded autosave
paths. The UAT packaging script built commit `11d4873` from a clean archive,
verified two sample databases and its SHA-256 manifest, and launched in a PTY;
the startup chooser resumed the seeded sample and Ctrl+Q exited cleanly. That
packaging check used `/tmp/wide-uat-package-test/alpha-uat-902-11d4873` and is
not a release candidate. Full workspace verification remains pending. Human
UAT remains required, especially for Windows Terminal over SSH.

Save As now releases the validation copy's exclusive lock before reopening it
after promotion. The rename preserves the lock-file inode, so retaining the
validation handle incorrectly blocked WIDE from opening the permanent copy.
The three temporary-project promotion/Save As tests pass. Tests now use the
author-facing Enter control with the correct focused field rather than the
superseded F5 shortcut. A full terminal run excluding the long sustained-typing
stress case completed 416 of 417 tests successfully; the sole failure was a
New Project test that sent only one Enter instead of traversing the title,
book-type and Create controls. That test has since passed after correction.
Formatting and warnings-denied Clippy pass. The 3 integrated production
author-workflow tests pass. A production PTY rerun reported 92 passed, 2
failures and 1 private-corpus skip: the first failure was a test process that
kept its own project lock while starting a second WIDE process, and that
workflow now passes after releasing the verification handle; the second was a
timing-sensitive history feedback assertion that passed when run alone. The
long sustained-typing unit stress case exceeded 60 seconds and was excluded
from the 416-test terminal run. Full workspace rerun remains pending. Do not
interpret this checkpoint as release acceptance.

## Current independent test build — Alpha UAT 59 — 30 November 2026

Frozen from pushed commit `bfc343e383773fb0d73731969c6d8f84def53dab` at
`test-builds/alpha-uat-59-bfc343e/`. Launch from the repository root with:

```sh
./test-builds/alpha-uat-59-bfc343e/run.sh
```

The clean-archive Linux release build completed. The package script validated
two synthetic sample databases and the immutable-file SHA-256 manifest. A real
80×24 PTY launch displayed the startup chooser, resumed *The Missing Coast*,
and exited cleanly with Ctrl+Q; checksum and SQLite integrity checks passed
again after launch. Private manuscript fixtures are not included. The manifest
excludes mutable sample-project and preference files so ordinary UAT edits do
not invalidate binary and launcher checksums. Human acceptance is pending.
`gh auth status` currently reports the saved GitHub token as invalid, so issue
comments could not be updated; the implementation and packaging commits were
pushed successfully using the configured Git transport credentials.

After Alpha 59 was frozen, a follow-up production PTY exposed that launching a
project already locked by another WIDE process printed a Rust debug error.
Startup now restores terminal mode and prints plain recovery guidance before
exiting with a failure status. The focused real-PTY regression passes. This
post-candidate correction is committed separately and is not present in Alpha
UAT 59.

The other full-PTY-run failure was a boundary feedback check in Previous
Position navigation. Its test previously sent text, palette activation,
command query and confirmation in one burst. It now waits for the palette and
types the command at the normal event cadence; diagnostics include the
rendered screen and output tail. The targeted PTY passes. A full PTY rerun is
still needed to verify stability under suite load.

Before freezing another candidate, rerun the full terminal suite and resolve
the remaining timing-sensitive previous-position PTY result. The 30 November
full PTY run had 92 passes, 2 failures and 1 opt-in private-fixture skip; both
failures passed when rerun individually after correcting the writer-lock test
setup. The long typing stress unit case exceeded 60 seconds and was excluded
from the terminal-unit rerun. See [`KNOWN_ISSUES.md`](KNOWN_ISSUES.md).

Independent UAT packaging is available through [`tools/package_uat.sh`](../tools/package_uat.sh),
with commands documented in [`BUILDING_UAT.md`](BUILDING_UAT.md). The script
builds a committed revision from a clean archive, retains the existing bundle
format and sample projects, validates manifests/checksums and project databases,
Historical note: Alpha 59 and earlier used the old mutable-seed and retention
cleanup procedure. That procedure is superseded and unsafe. The current script
never deletes or seeds from existing UAT bundles, uses a temporary source
archive and private Cargo target, builds in sibling staging, checks generated
sample databases and checksums, runs the packaged application in a PTY, and
atomically renames a verified result. Its fresh-empty-output-root test is
pending at this checkpoint.

## Latest frozen candidate — Alpha UAT 58 — 30 November 2026

Alpha UAT 58 is frozen from `0da5bbbe3e8d20dec03cc2b3a33d18309d9d6754`
at `test-builds/alpha-uat-58-0da5bbb/`. Launch from the repository root with:

```sh
./test-builds/alpha-uat-58-0da5bbb/run.sh
```

This candidate removes F6/Shift+F6 pane-navigation defaults and directional
prefix navigation. It verifies prefix+Tab/Shift+Tab, numbered focus, mouse
focus, preserved contextual F6 behaviour, and rejection of arrow keys as pane
commands. The exact release source was built from a clean Git archive. Bundle
SHA-256 verification, both sample SQLite integrity checks, and an isolated
80×24 PTY launch → Resume Last Project → Outline → clean exit passed. Full
workspace tests, 93 production PTYs (one private-corpus PTY skipped),
warnings-denied Clippy and formatting passed at the verified checkpoint;
focused unit and production PTY checks passed after the final hint/test-harness
updates. Windows Terminal over SSH still requires author verification. Human
acceptance under #79 remains open. Alpha 56 and 57 are the only older numbered
bundles retained.

## Latest frozen candidate — Alpha UAT 57 — 30 November 2026

Alpha UAT 57 is frozen from clean commit
`274cf24a7cb566a8ce516dbff8c07068879f9060` at
`test-builds/alpha-uat-57-274cf24/`. Launch from the repository root with:

```sh
./test-builds/alpha-uat-57-274cf24/run.sh
```

The bundle contains isolated preferences and disposable synthetic fiction and
non-fiction projects. Its checklist covers focused-pane external-file opening,
internal clipboard transfer, scratch-buffer preservation, independent
manuscript buffers, application-created review panes and terminal resizing.
The release build and 80×24 PTY launch/resume/exit smoke passed; both sample
databases pass `PRAGMA integrity_check`, and every bundle file is covered by
`SHA256SUMS`. Full regression, warnings-denied Clippy and formatting passed on
the code-identical `f66fae5` revision; the later frozen commits contain
documentation updates only. Human acceptance remains open. Alpha UAT 55 and 56
are the only older numbered bundles retained.

## Latest frozen candidate — Alpha UAT 56 — 30 November 2026

Alpha UAT 56 is frozen from clean commit `423a002d1b7ff61f171f8a07882b8d795537ee41`
at `test-builds/alpha-uat-56-423a002/`. Launch from the repository root with:

```sh
./test-builds/alpha-uat-56-423a002/run.sh
```

The bundle contains isolated preferences and disposable synthetic fiction and
non-fiction projects. Its start screen can resume the bundled fiction sample.
The focused pane workflow checklist is
`test-builds/alpha-uat-56-423a002/UAT-CHECKLIST.md`. Release build, 80×24 PTY
startup → resume → Outline → clean exit, SHA-256 verification and both sample
SQLite integrity checks passed. Full workspace tests, workspace Clippy,
formatting and PTY results are recorded in the build manifest. Human UAT under
#79 remains open. Alpha 55 and 54 are the only older Alpha bundles retained.

## Current checkpoint — conflict recovery and import/paste boundary regression — 30 November 2026

External-change recovery now handles the case where another WIDE process has
already recorded the on-disk version in SQLite: the editor still verifies the
current file and project state before adopting it, and “Keep My Changes” saves
the external version to recovery before replacing it. Import and clipboard PTY
expectations now match the project Unicode policy: safe spacing is normalised
on the configured path, remains undoable, and is reported after import. The
actual Scrivener import-to-edit-reopen-compile journey and cross-document plus
external-file clipboard journey pass through the production Linux PTY.

Verification: `cargo test --offline --workspace -- --test-threads=1` passed,
including 412 terminal unit tests, 3 integrated author workflows and 92
production PTYs; one opt-in protected ArrowMaking corpus PTY was ignored
because `WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset. All other workspace and
doc tests passed. `cargo fmt --all -- --check`, warnings-denied workspace
Clippy and `git diff --check` passed. This is automated acceptance evidence;
human UAT remains open. Commit `2059335` is pushed. Frozen Alpha UAT 55 is at
`test-builds/alpha-uat-55-2059335/`, launchable with
`cd test-builds/alpha-uat-55-2059335 && ./run.sh "The Glassmaker's Compass"`.
The bundle checksum manifest and both SQLite integrity checks pass; a real
80×24 PTY launch showed the sample Outline and exited cleanly. Alpha 52 was
removed so that Alpha 53 and 54 are the only two older bundles retained.
Continue the actionable v1.0 backlog; human UAT remains open.

## Current checkpoint — independent secondary workspace author workflow — 30 November 2026

A production Linux PTY now verifies that a secondary pane can switch from its
own Scene Two editor to Research, use the visible contextual Research menu to
create a note, restore the same scene editor, edit and save it, while pane 1
continues to show its distinct Scene One. The reopened project retains both
the independent manuscript contents and the Research note. This extends the
existing split-pane coverage; it does not claim complete human acceptance of
all pane types or workflows.

Verification: `cargo fmt --all -- --check` and workspace Clippy with warnings
denied passed. The complete terminal crate run passed 412 unit tests, 3
integrated author workflows, and 88 production PTYs; the remaining Screen/tmux
PTY passed on an authorised standalone rerun after sandbox socket denial. One
protected private corpus PTY was skipped because its opt-in path was unset.
Human UAT remains open. Alpha UAT 54 remains
frozen at its recorded source commit with verified checksums.

## Current checkpoint — optional local PDF text validation — 30 November 2026

Issue #78 generated-publication inspection now extracts text from PDF artifacts
with the optional local `pdftotext` utility when installed. PDF bytes are sent
over stdin; manuscript text is never written to a temporary extractor file or
sent to a service. Missing extractors produce an explicit informational
diagnostic, while extraction failures remain errors. RTF, AZW3 and MOBI still
report that generated text was not inspected; no runtime dependency was added.

Verification: all 73 `story-app` tests passed, including an actual PDF compile
and extraction when local Poppler/LaTeX tools are available, plus synthetic
available/unavailable extractor tests. Workspace warnings-denied Clippy,
formatting and diff checks passed. The full workspace and PTY suite passed on
the immediately preceding pane checkpoint; rerun the full suite before the
next frozen UAT build. Human publication acceptance remains open.

## Current checkpoint — independent-pane outline move workflow — 30 November 2026

The production three-pane PTY now completes the core U47-09 journey: keep the
unified Outline in pane 1, edit distinct scenes in panes 2 and 3, copy across
their buffers, move both scenes through Outline > Move To into Chapter Six,
save, close, reopen, and verify scene IDs, order, placement and prose. The PTY
also verifies the two editor panes still point to those same scenes after the
structural moves. This exposed a selection-index mismatch after moving a scene
from tree Outline; selection restoration now uses outline-row identity in that
view and Scene Cards order in the card view. Cancellation also restores the
selected scene.

Verification: full serial offline workspace tests passed, including 411
terminal unit tests, 3 integrated author workflows and 87 production PTYs; one
protected ArrowMaking corpus PTY was skipped because its opt-in environment
path was unset. Workspace formatting and warnings-denied Clippy passed. A
previous full-run prose Move To failure passed in isolation and in the complete
rerun; the Screen/tmux prefix PTY also passed with the authorised socket
permission. Human UAT remains open. Alpha UAT 54 is frozen and unchanged.
Continue with remaining independently focused view parity and contextual
command availability, then outstanding Issue #78 integration.

## Current checkpoint — post-render Unicode text validation — 30 November 2026

The production compile paths now scan generated Markdown/plain text/LaTeX and
extract readable text from HTML, EPUB, DOCX and ODT before returning an
artifact. XML entities are decoded before scanning; findings are attached to
the generated file and output text line and do not alter canonical manuscript
content. PDF, RTF, AZW3 and MOBI are explicitly reported as not inspected by
this built-in text extractor rather than being treated as validated. Source
Compile IR diagnostics remain distinct from generated-output findings.

Synthetic EPUB coverage verifies entity decoding and preserves French
non-breaking punctuation; renderer integration verifies generated HTML, EPUB,
DOCX and ODT diagnostics while source text remains unchanged. Workspace
formatting and warnings-denied Clippy passed. The serial workspace test run
passed all workspace tests through 409 terminal unit tests and 3 author
workflows; 83/84 PTYs passed and the protected corpus PTY was skipped. One
whole-document snapshot PTY failed once because its palette query did not
dispatch under suite load; the same test passed on immediate isolated rerun.
Treat this as a flaky acceptance test still requiring stabilization, not as a
clean full-suite pass. Human UAT remains open. Next Issue #78 work: review
Unicode at import and external-change boundaries and expose validation status
for formats without a built-in extractor.

## Current checkpoint — external reference actions use the Edit menu — 30 November 2026

Read-only external text panes now support Edit > Select All and Edit > Copy
Selection through the same registered command dispatch used by manuscript
views. Cut, paste, deletion and formatting remain unavailable in the source
pane. Copy transfers the selected reference text to WIDE's internal clipboard,
which remains usable after focusing a manuscript pane. The production PTY
selects all and copies a selected passage through the visible menu, pastes it
into a manuscript document, saves/reopens it, and verifies the external source
file is unchanged.

Verification: focused terminal state regression and production Linux PTY
passed; terminal Clippy with warnings denied and workspace formatting passed.
Commit `1793de2` is pushed. This is a narrow pane-context correction, not full
functional parity for every view. Human UAT remains open. Continue the
outstanding Issue #78 import/AI/external-change policy integration and generated
format validation, alongside independent-pane and editor parity work.

## Current checkpoint — semantic manuscript editing is the default — 30 November 2026

New projects now open in the rendered Markdown word-processor view by default;
the explicit source-view command remains available. Rendering preserves source
line breaks so vertical movement, sentence operations and pane scrolling keep
their intended document targets. Empty paragraphs retain their insertion
position, and unattached editor buffers continue using source coordinates.
The production PTY verifies rendered prose, hidden markup, unchanged canonical
source and save/reopen behaviour.

Verification: the full offline workspace suite passed with the authorised
loopback mock-socket permission: 408 terminal unit tests, 3 integrated author
workflows, 84 production PTYs, and the other workspace tests/doc tests passed;
one protected corpus PTY was skipped because `WIDE_PRIVATE_ARROWMAKING_PROJECT`
was unset. Workspace formatting and Clippy with warnings denied passed. The
Screen/tmux PTY ran with the required PTY/socket permission. Human UAT remains
required; Alpha UAT 54 is unchanged.

## Current checkpoint — Unicode policy controls and paste application — 29 November 2026

Issue #78's Preserve, Review (default), and safe Normalise policy is now
available through Tools > Unicode Input Policy. Authors can choose the project
default or language overrides, including inheritance. The active policy is
applied to clipboard paste and external-text insertion. A production Linux PTY
configures Normalise through the visible menu, copies unusual whitespace from
the manuscript, deletes and pastes it, and verifies the normalised text and
policy survive reopening. Focused dialogue/insertion tests and PTY passed.
Import, AI, external-change boundaries, and generated-format text validation
remain outstanding. Alpha UAT 54 remains frozen.

## Current checkpoint — pane outline selection follows document identity — 29 November 2026

Independent Outline and Scene Cards panes now preserve selection by stable
chapter, section, scene, prose-unit or card-chapter identity. Pane focus
restoration resolves that identity against the current hierarchy instead of
trusting a row number that may have shifted after structural edits. The
identity is also included in the project session snapshot, so split-pane
selection survives close and reopen. A production PTY inserts and reorders a
scene in pane 1, returns to pane 2, opens the previously selected scene and
verifies the resulting manuscript order and saved prose. A state regression
also verifies selection restoration after session reopen.

Verification: workspace `cargo fmt --all -- --check` and Clippy with warnings
denied passed. `cargo test --workspace --offline -- --test-threads=1` passed
with the previously authorised loopback socket permission for the Ollama test:
407 terminal unit tests, 3 integrated author workflows and 82 production PTYs
passed; one protected local-corpus PTY was ignored because
`WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset. The focused pane PTY passed
independently. Human UAT remains open. Next: continue full functional parity
for independently focused panes and shared contextual command dispatch.

## Current checkpoint — explicit Unicode review at paste boundaries — 29 November 2026

Clipboard paste and external text insertion now use the shared Unicode hygiene
scanner with the active manuscript document's effective language. Clean text
keeps direct-paste behaviour. If unusual spacing or invisible characters are
found, WIDE pauses before changing the manuscript and offers Insert unchanged,
an explicit safe-spacing option where every proposed edit is scanner-approved,
or Cancel. The safe option preserves findings inside Markdown code and
indentation; the default inserts the exact source. The review expires if the
editor buffer, cursor or document identity changes. Accepted insertion is
undoable and the file browser closes only after a successful insertion.

Verification: focused state test and cross-document clipboard production PTY
passed. The PTY copies a passage containing NBSP and a zero-width character,
reviews the visible dialogue, explicitly chooses safe changes, then continues
copying from a read-only external text pane and verifies persisted content.
`cargo fmt --all -- --check`, workspace Clippy with warnings denied, and the
full serial offline workspace suite passed: 406 terminal unit tests, 3
author-workflow tests, 82 production PTYs; 1 protected private-corpus PTY was
ignored because `WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset. The first
unsandboxed suite attempt was blocked by the known loopback-only Ollama mock
socket restriction; the rerun with the previously authorised socket permission
passed. This completes only the paste/external-text boundary increment for #78;
import/AI/external-change policy controls and generated-format validation
remain open. Alpha UAT 54 remains frozen, unchanged and verified at the build
record below. Continue next with functional parity of currently advertised
views in independently focused panes and shared contextual command dispatch.

## Current checkpoint — Unicode scanner protects Markdown code — 29 November 2026

Issue #78's reusable scanner now detects unusual whitespace inside fenced,
indented and inline Markdown code without proposing destructive automatic
normalisation there. These findings remain inspectable, but are marked
informational and have no suggested replacement; explicit normalisation rejects
them. Ordinary prose outside code retains its existing safe replacement
suggestions. The focused story-core scanner tests (7) and compile-preflight
language/inclusion test passed; formatting, workspace Clippy with warnings
denied, and `git diff --check` passed. The full workspace suite passed on the
immediately preceding pane fix revision, before this scanner-only change; run
the full suite at the next integration checkpoint. Import/paste/AI-boundary
policies, project controls and generated-format text validation remain open.

## Current checkpoint — independent pane document targeting — 29 November 2026

A new production PTY extends the secondary Outline journey: from pane 2 it opens
a different scene, edits and saves it, switches to pane 1 and back, and verifies
both manuscripts after reopening. The regression exposed stale pane identity:
opening that scene changed the global editor buffer but left the secondary
pane's saved target pointing to the scene it had displayed when split. Opening
a scene now replaces the focused secondary pane's scene key, title, content,
cursor/scroll state and workspace, so it restores the selected document. The
expanded focused PTY passes, including save/reopen and existing secondary
Outline-to-Chapter workflow. Full serial workspace verification passed: 405
terminal unit tests, 3 author workflows, and 82 production PTYs passed; one
protected private-corpus PTY was skipped because its opt-in path was unset. All
crate/doc tests, formatting and workspace Clippy with warnings denied passed.
This is a targeted correction; full pane parity and human UAT remain open.

## Unicode review and compile preflight — 29 November 2026

Issue #78's current-document Unicode inspector is being extended to offer
Current Document, Selected Branch and Entire Manuscript scopes. The workflow
uses a named scope chooser, keeps each finding associated with its source
document, navigates to the matching editor passage and only changes text after
an explicit preview/apply action. Dirty editor text is included for the active
document; inspecting and navigating do not modify the manuscript. Regression
coverage includes selected-branch filtering, whole-manuscript navigation in a
production Linux PTY, and the existing explicit normalisation workflow.

The Unicode scope checkpoint `c380e84` passed the full serial workspace suite.
The current increment connects the same Unicode scanner to effective Compile
IR diagnostics and publication preflight. Full serial verification now passes:
405 terminal unit tests, 3 author workflows and 82 production PTYs passed; one
protected local corpus PTY was skipped because its opt-in path was unset. All
crate and doc tests passed, and workspace Clippy with warnings denied,
formatting and diff checks passed. The focused compile-preflight test confirms
language-aware Unicode findings are navigable, excluded manuscript content is
omitted, generated Markdown preserves source text, and strict warning policy
blocks output without modifying prose. Remaining #78 work includes
import/paste/AI whitespace policy, per-project policy preferences and
generated-format text validation. Continue pane parity and contextual command
corrections alongside the remaining Unicode work.

### Unicode publication-preflight increment — in progress

Compile diagnostics now call the shared core scanner over included Compile IR
segments, use document language and honor explicit passage-language spans. Each
finding carries a stable code, document identity and UTF-8 source range, with
warning severity for conservative replacements and informational severity for
ambiguous characters. Existing diagnostic overrides can promote warnings to
errors, and French NBSP/NNBSP are preserved in their typographic context. Tests
verify Markdown output emits a warning without rewriting prose, excluded
private text produces neither a diagnostic nor output, and strict
warnings-as-errors stops artifact creation. The complete serial workspace
suite, formatting and warnings-denied Clippy pass. Human UAT remains open.

## Editable commands in secondary manuscript panes — 29 November 2026

A focused manuscript editor in pane 2 was incorrectly treated like a read-only
reference pane when checking whether Edit menu commands were available. A
shared focused-editor predicate now recognises the active pane's actual
manuscript buffer, so named selection/copy commands and Unicode inspection are
not rejected merely because the editor is secondary. Copy shortcut routing uses
the same distinction. The production PTY opens different scenes in two panes,
selects and copies the complete passage in pane 2 using the Edit menu, pastes
into pane 1, saves, and verifies both documents after reopening. The existing
per-pane edit/save/switch assertions remain. This is a targeted improvement;
full functional parity for every registered view is still outstanding and
human UAT remains open.

Verification: `cargo fmt --all -- --check`, workspace Clippy with warnings
denied, and the full offline serial workspace suite passed. Results: 404
terminal unit tests, 3 author-workflow tests and 81 production PTY tests passed;
one protected local-corpus PTY was ignored because its fixture path was not
configured. The newly extended independent-pane PTY passed in this full run.
The Ollama mock test ran with the previously authorised loopback socket
permission.

## Unicode hygiene inspection scopes — 29 November 2026

The Tools > Inspect Unicode workflow now lets an author inspect the current
document, the selected outline branch or the entire manuscript. Each finding
retains its source document and language. Enter returns to and selects the
reported source range; normalisation remains an explicit preview followed by
apply and save. Unsaved prose for the current editor document is included in
the scan, and inspection itself does not modify manuscript content. Branch
selection is limited to descendants of the selected structural item.

Verification: the full offline serial workspace suite passed, including 405
terminal unit tests, all 3 end-to-end author workflow tests, and 82 of 83
production PTYs; the opt-in protected ArrowMaking corpus PTY was skipped because
`WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset. The suite also includes the
current-document preview/cancel/apply journey, branch-scope filtering and
whole-manuscript result navigation. `cargo fmt --all -- --check`, terminal
Clippy with `-D warnings`, and `git diff --check` passed. Real-project
publication preflight and import/paste whitespace policies remain outstanding
for #78. Human UAT remains open. The next implementation task is to continue
production-pane parity and contextual command coverage rather than treating
this verification milestone as completion.

## Alpha UAT 54 — verified checkpoint — 29 November 2026

Frozen Linux x86_64 bundle: `test-builds/alpha-uat-54-e4f1613/`, built from
`e4f1613feefb6796d1bf0a91c36d5dced6ee304a`. Launch the fiction sample with:

```sh
cd test-builds/alpha-uat-54-e4f1613
./run.sh "The Glassmaker's Compass"
```

The non-fiction sample is `./run.sh "Chapter-Based Sample"`. The bundle has
isolated preferences and copied disposable synthetic projects; private
manuscripts and generated publications are excluded. The release binaries were
built offline, both sample databases pass SQLite integrity checks, checksums
pass, and a real 80×24 PTY opened the sample, returned to Outline with Escape
and exited cleanly with Ctrl+Q. The verified full suite is the run recorded
below for `cc3c591` (404 terminal unit, 3 author-workflow and 81 production PTY
tests passed; one opt-in protected corpus PTY was skipped); formatting and
warnings-denied workspace Clippy passed. Human UAT is pending. This package
does not claim full independent-pane parity; continue that work after packaging.

At most two older Alpha bundles are retained alongside this candidate: Alpha
52 and 53. Alpha 51 was removed from the local test-build directory to honour
the disk-retention limit. The user's separate `UAT/` directory was not touched.

## View menu pane-action discoverability — 29 November 2026

Pane-management actions in View remain listed before any split has been made.
Actions that require another pane show an unavailable reason instead of being
hidden, removing the discoverability loop while retaining direct menu access.
The menu-list regression, all five View-menu unit tests, the production PTY
split/navigation workflow, formatting and workspace Clippy with warnings denied
passed. The subsequent full offline serial workspace run passed (404 terminal
unit tests, 3 author-workflow tests and 81 production PTYs; one protected local
corpus PTY skipped because its opt-in path was unset). The three intermittent
PTY failures observed on the earlier commit all passed in the complete rerun.
Run log: `target/workspace-cc3c591.log` (exit status 0).

## Structural branch duplication — 29 November 2026

Outline > Duplicate now supports selected sections and chapters in both the
tree and Scene Cards views. The copy receives new structural, scene and prose
document identities, retains text, planning metadata and inclusion state, and
is inserted next to its source. Storage persistence/reopen and production PTY
tests verify the copied hierarchy and that excluded prose stays excluded from
compilation. The PTY selects the heading through normal visible outline
navigation and confirms the copied branch is selected.

The storage suite passed (107 tests), the new branch-copy PTY passed, formatting
passed, and workspace Clippy with warnings denied passed. The first full serial
workspace run passed 404 terminal unit tests and 3 author-workflow tests; of 82
production PTYs, 78 passed, one protected local fixture test was skipped, and
three failed intermittently: Scene Cards Shift+Insert creation, the menu-driven
New Section workflow, and project-dictionary spelling review opening Grammar
Settings instead of results. All three subsequently passed in isolation. The
PTY harness now waits for the menu category and Scene Cards render before
sending the next action; after that change, the complete workspace rerun on
`cc3c591` passed 404 terminal unit tests, 3 author-workflow tests and 81
production PTYs; one protected local corpus PTY was skipped because its opt-in
path was unset. Formatting and warnings-as-errors workspace Clippy also pass.
Human acceptance of the outliner and Alpha 48/49 remains open.

## Menu context correction — 29 November 2026

Moved comment creation and comment listing from Edit to Review, and reference
library removal from Edit to Tools. The visible menu inventory regression
asserts these placements; the existing menu-driven reference removal/restore
workflow still verifies recoverability and leaves the source file unchanged.
This is a small #54 rationalisation increment, not completion of the menu
audit or human acceptance.

## Unicode hygiene scanner foundation — 29 November 2026

Issue #78 now has a reusable `story-core` scanner for selected unusual spaces,
line endings, invisible characters, bidi controls and embedded controls. It
reports exact UTF-8 ranges, code points, names and one-based locations without
changing text. It preserves French no-break typography and classifies joiners
as review-only; only explicit, source-validated selections can be normalised.
Synthetic coverage verifies CRLF/CR, ordinary spaces/tabs, French punctuation,
combining marks, emoji, joiners, bidi controls, exact control code points and
stale-preview rejection. Core Clippy and all core tests pass (30 tests).

This is a foundation only: Tools > Inspect Unicode, navigable UI results,
ingestion/paste boundary policies, project preferences and publication
preflight remain outstanding. Do not describe issue #78 as complete.

## Duplicate prose documents from the unified outliner — 29 November 2026

The generic Outline > Duplicate action now copies a selected prose document
in addition to a scene. The copy receives a new document identity and Markdown
file, appears immediately after its source, and retains the source text,
language, word target and Included/Excluded state. The source remains
unchanged. Position updates include removed siblings so duplication cannot
collide with preserved recovery entries. A storage persistence test covers
reopen and inclusion, a terminal state test covers selection/dispatch, and a
production PTY verifies the visible Outline action and resulting copy.
Copy-file writes clean up partial files on failure and sync the containing
directory for both scene and prose-document duplicates.

Verification on 29 November 2026: `cargo fmt --all -- --check`, workspace
Clippy with `-D warnings`, and `cargo test --offline --workspace --
--test-threads=1` passed. This included 400 terminal unit tests, all three
author-workflow integration tests, and 75 production PTY tests; the one
protected private-corpus PTY test was skipped because its local fixture
variable was not set. After the final copy-file cleanup change, formatting,
workspace Clippy, and focused storage persistence and production PTY tests
passed again. Duplication of chapter/section branches remains outstanding;
human UAT is required.

## Generic Rename in Scene Cards — 29 November 2026

Outline > Rename now applies to a selected chapter heading in the Scene Cards
presentation as well as to selected scenes. The action retains the chapter's
stable identity and inclusion state, returns to the same card heading, and
persists its title. A focused state regression and production PTY exercise the
visible menu action and verify the renamed chapter after reopening.

Verification: `cargo fmt --all -- --check`, workspace Clippy with warnings
denied, and the full serial workspace suite passed. Results include 399
terminal unit tests, 3 end-to-end author workflows, and 74 production PTYs
passed; one protected private-corpus PTY was ignored because its opt-in fixture
path was not configured. The suite required the previously authorised local
loopback socket permission for the Ollama mock-server test. Human UAT remains
open; this is a targeted consistency fix, not acceptance of the outliner.

## Format menu consolidation — 29 November 2026

Added the normative `Format` root between `Insert` and `Navigate` and moved
bold, italic, paragraph indentation, reflow and case operations out of `Edit`.
The Edit menu retains selection, clipboard, undo/redo and search operations.
Production PTY coverage opens Format, activates Indent Paragraph, saves, exits
and confirms the tab-indented prose after reopening. Focused menu inventory and
formatting tests also pass. This is an implementation increment; human UAT is
still required, and the broader Alpha 48 authoring defects remain open.

Final verification passed on 29 November: `cargo fmt --all -- --check`,
`cargo clippy --offline --workspace --all-targets -- -D warnings`, and
`cargo test --offline --workspace -- --test-threads=1` (with the previously
authorised loopback permission for the Ollama test). The workspace run passed
all unit, integration, workflow and PTY tests; the PTY suite reports 73 passed
and one protected local-corpus test ignored because its fixture path was not
configured.

## Outline scene duplication increment — 29 November 2026

Outline > Duplicate now makes an adjacent copy of the selected scene. It has a
new scene identity and manuscript file, keeps the source prose, authoring fields,
scene relationships and Included/Excluded state, and becomes selected. The
storage operation writes the copy safely, clones the scene-owned planning
records, and restores sibling ordering around the inserted copy. Passage
annotations, snapshots and import provenance remain with the original draft.

The storage regression verifies prose, relationship values, exclusion and
scene order after reopen. A production PTY selects the scene, runs the named
Outline > Duplicate action, observes the confirmation and selected copy, then
reopens the project to verify content, identity, order and inclusion. Focused
storage and PTY tests pass. `cargo fmt --all -- --check` and workspace Clippy
with warnings denied pass. The complete serial workspace suite passed: 398
terminal unit tests, 105 storage tests, 3 author workflow tests and 72
production PTYs passed; one protected private-corpus PTY was skipped because
its local fixture path was not configured. All other crate and doc tests
passed. The first default-sandbox run stopped only at the Ollama test's
loopback bind; the full rerun with the previously authorised socket permission
passed.

This is a partial implementation of Duplicate: duplication of selected chapter
or section branches and standalone prose documents remains outstanding. Human
UAT is also pending. Do not claim the generic Duplicate acceptance criterion
complete until those types have equivalent persistence and workflow coverage.

## Alpha UAT 52 — outline and authoring corrections — 29 November 2026

Frozen Linux x86_64 build from commit
`9c7dc253cf6cb0463e081eccbf7b7129cf7b42f5` is at
`test-builds/alpha-uat-52-9c7dc25/`. Launch the fiction sample with:

```sh
cd test-builds/alpha-uat-52-9c7dc25
./run.sh "The Glassmaker's Compass"
```

Use `./run.sh "Chapter-Based Sample"` for non-fiction. This candidate has
isolated preferences and disposable sample projects; private source manuscripts
are not included. Both sample databases pass SQLite integrity checks, the
checksums in `SHA256SUMS` pass, and the release binary rendered the sample
manuscript and exited cleanly in an 80×24 PTY. Binary hashes and tested commit
are in `BUILD-MANIFEST.md`; `UAT-CHECKLIST.md` includes the newly added prose
Move To workflow. Human acceptance is pending. Alpha UAT 50 and 51 are the two
older bundles retained.

The attempted latest-comment read and implementation-status update for #77 could not reach `api.github.com`; the direct issue page was also unavailable to the browser fetch. No issue comment was posted from this checkpoint.

## Post Alpha UAT 51 — prose document Move To — 29 November 2026

The live outline Move To action now also rehomes visible section-prose
 documents between compatible sections. The storage operation is transactional,
 validates owner types, preserves the content-unit identity and manuscript file,
 retains text and target words, and compacts sibling positions. Cancel leaves the
original parent/order untouched. This change is after the frozen Alpha UAT 51
commit and is not included in that bundle.

Verification: storage persistence/compatibility test, focused terminal outline
regression, and a production Linux PTY which selects a section prose document,
moves it through Outline > Move To, saves, closes, reopens and verifies its
owner, order, identity and text all passed. Formatting, workspace Clippy with
warnings denied and `git diff --check` passed. The complete serial workspace suite subsequently passed on this checkpoint: 398 terminal unit tests, 104 storage tests, 3 author-workflow tests and 71 production PTYs; one protected local-corpus test remains opt-in and was skipped because its path was not configured. Prose in a chapter is attached to its chapter
heading and is moved with that heading; the standalone Move To chooser is for
separately addressable section prose documents.

## Alpha UAT 51 — post Alpha 48 authoring corrections — 29 November 2026

Frozen Linux x86_64 bundle: `test-builds/alpha-uat-51-08a6c9d/`, built from
`08a6c9d501744e1b6eb0a4d96c18d8ad58604be2`. Launch the fiction sample with:

```sh
cd test-builds/alpha-uat-51-08a6c9d
./run.sh "The Glassmaker's Compass"
```

Use `./run.sh "Chapter-Based Sample"` for the non-fiction project. The bundle
contains isolated preferences and disposable sample projects. Both project
databases pass `PRAGMA integrity_check`; all bundle checksums pass. A release
binary launch was exercised in an 80×24 PTY, showing the sample manuscript and
exiting cleanly. The executable SHA-256 is recorded in the bundle manifest.

Verification on the frozen source commit: formatting and workspace Clippy with
warnings denied passed. The serial workspace suite passed, including 398
terminal unit tests, 3 author-workflow tests, and 70 production PTY tests; one
protected local ArrowMaking import PTY was ignored because its private fixture
path was not configured. The loopback-only Ollama test passed on the authorised
socket-enabled rerun. Human acceptance remains pending.

Alpha 48 findings addressed by automated implementation/regression evidence:
Outline menus consolidate author-facing Rename, Move To…, Change Outline
Type…, Delete, Include / Exclude and Set Status actions; Shift+Insert and
Ctrl+Shift+Insert create chapters and sections via actual terminal input;
project-title and rename fields support in-place editing; panes retain distinct
interactive document/cursor state; external text opens read-only and selected
text can be copied into manuscript prose; chapter insertion order is covered;
and empty chapter/section prose opens as attached editable content. Scene and
outline pointer selection are covered, and visible unwrapped editor text
supports mouse selection.

Remaining implementation gaps for the broader approved authoring backlog:
outline-branch Duplicate is not implemented, Move To does not yet handle
prose-only content units, and mouse cursor placement/selection on wrapped editor
lines is intentionally not guessed. These limitations are called out in the
candidate checklist. Human UAT remains open; this build does not establish
sustained usability or publication acceptance. Alpha UAT 50 is the sole older
Alpha bundle retained.

## Post Alpha UAT 50 authoring corrections — 29 November 2026

Commits `78928c6` through `89434bf` add selectable/copyable text in read-only
external reference panes, correct chapter insertion after the selected sibling,
and make project titles, rename fields and direct file-browser paths editable
in place with a grapheme-aware cursor and WIDE clipboard operations. The
single-line inputs support cursor and word movement, selection, deletion and
paste; the New Project title field now has sufficient height to render its
editable line and hints.

The Outline **Move To…** action now also supports moving selected sections and
chapters into the top level or a valid visible section destination. Chapter
headers in Scene Cards use the same destination chooser. The move appends within
the destination, rejects self/descendant destinations, preserves subtree IDs
and prose, keeps selection with the moved chapter, and can be cancelled without
changing the outline. Scenes retain their chapter destination chooser. Direct
Move To for prose-only content units and a complete Duplicate operation for
outline branches remain outstanding. Shift+Up/Down chapter-boundary navigation
in Scene Cards now wraps in both directions, matching its advertised behaviour
and regression test.

The full serial workspace suite passed after these changes: 398 terminal unit
tests, 3 author-workflow tests and 70 production PTYs passed; one protected
ArrowMaking corpus PTY is opt-in and was ignored in this general run. Focused
tests also passed for external-reference copying, selected-sibling chapter
insertion, Unicode in-place title/path editing, and structural Move To through
the production PTY with close/reopen verification. `cargo fmt --all -- --check`,
workspace Clippy with warnings denied and `git diff --check` passed. Human
acceptance remains open. Alpha UAT 50 remains frozen at its original commit and
has not been modified.

## Alpha UAT 50 — Alpha 48 authoring corrections — 28 November 2026

Frozen Linux x86_64 candidate from commit
`cada701585a48b2f6652d3904eb7dd29ddafdcd5` is at
`test-builds/alpha-uat-50-cada701/`. Launch with:

```sh
cd test-builds/alpha-uat-50-cada701
./run.sh "The Glassmaker's Compass"
```

Use `./run.sh "Chapter-Based Sample"` for the synthetic non-fiction sample.
Preferences and both projects are isolated in the bundle; private manuscripts
are not included. `UAT-CHECKLIST.md` covers project creation and editing,
generic outline actions, keyboard shortcuts, empty heading prose, independent
panes, mouse text selection, internal clipboard, read-only references,
inclusion, publication and recovery. SHA-256 entries are in the bundle's
`SHA256SUMS`; checksums passed after packaging. Both included SQLite projects
passed `PRAGMA integrity_check`. The release executable hash is
`5a94320518777177d975259973f3c9a95fb9b00365e9dd2666cfe5bf89f8e468`.

Changes since Alpha UAT 47 include generic author-facing outline operations,
persistent prose for empty structural headings, actual Shift+Insert and
Ctrl+Shift+Insert chapter/section dispatch, pane-aware mouse focus and outline
selection, and mouse drag selection of visible unwrapped manuscript text. The
new production PTY selects a word with a real SGR drag, copies through WIDE's
internal clipboard, pastes, saves and verifies the reopened document. External
read-only text selection and cross-document clipboard are covered by existing
production PTYs.

Verification on the frozen source commit: `cargo test --offline --workspace --
--test-threads=1` passed after rerunning the Ollama loopback test with the
authorised socket permission (396 terminal unit tests, 3 author-workflow tests,
69 PTYs passed; one protected corpus case is opt-in). The protected ArrowMaking
Scrivener import PTY passed separately and verified its source was unchanged.
`cargo fmt --all -- --check`, `cargo clippy --offline --workspace
--all-targets -- -D warnings`, offline release build and isolated 80×24 launch
smokes for both sample projects passed. Human UAT is pending; this candidate
does not establish acceptance. Generic Duplicate and destination-based Move To
for every compatible outline type remain incomplete. Mouse hit-testing
deliberately refuses wrapped text where display-to-source mapping would be
ambiguous. The two older candidates retained are Alpha UAT 48 and 49.

Alpha UAT 48's reported basic workflow failures have automated coverage for
text-field renaming, interactive split-pane editing and independent cursor
state, read-only external text, internal clipboard copy/paste, outline order,
chapter/section shortcuts, and opening and saving empty heading prose. These
items are implementation/regression-test results only; author-facing
acceptance remains open under #77 and its linked UAT issues. The remaining
known implementation gaps for this corrective batch are generic Duplicate and
universal destination-based Move To; see the checklist for supported paths and
limitations.

## Alpha UAT 49 — Alpha 48 usability corrections — 28 November 2026

Frozen Linux x86_64 candidate: source commit
`8dc3134a405deb7fe8a04b5600389b31d50d87d0`, bundled at
`test-builds/alpha-uat-49-8dc3134/`. Launch from the repository root:

```sh
cd test-builds/alpha-uat-49-8dc3134
./run.sh "The Glassmaker's Compass"
```

Use `./run.sh "Chapter-Based Sample"` for the non-fiction sample. Preferences,
HOME and both synthetic projects are isolated in the bundle. SHA-256 checksums
are in `SHA256SUMS`; the terminal executable checksum is
`2d27973ef173b54f69ec320fc1f9b6580f8ba6811a809b814076345ccd804d5e`.
The launch script opened both fiction and chapter-oriented non-fiction at
80×24 in PTYs and exited cleanly. The UAT checklist is
`test-builds/alpha-uat-49-8dc3134/UAT-CHECKLIST.md`.

Verification: formatting and warnings-denied workspace Clippy passed. The
serial full workspace suite passed before the mouse-only terminal change; the
full terminal package suite passed after it (396 unit tests, 3 author-workflow
tests, 68 PTYs; one opt-in private test skipped by default). GNU Screen's PTY
passed on an authorised socket-enabled rerun. The protected ArrowMaking PTY
also passed separately with the local fixture configured and verified the
original source fingerprint stayed unchanged. The full three-book private
publication comparison suite was not rerun for this UI-only batch.

Human UAT remains pending. Known limitations are documented in the bundle:
mouse cursor placement/drag selection inside prose, generic Duplicate and
destination-based Move To across all compatible node types are still
incomplete. Alpha UAT 47 and 48 are the only older Alpha bundles retained;
Alpha 46 was removed to meet the two-older-build limit.

## Outline mouse selection — 28 November 2026

Terminal mouse capture now remains enabled across workspaces. Clicking a pane
focuses it through the shared pane controller; clicking a visible row in the
unified Outline selects the corresponding manuscript item. This is limited to
pane focus and Outline row selection: mouse cursor placement or drag selection
in manuscript prose is still not implemented. A production PTY checks that a
click selects the intended second chapter, and the fragmented SGR-input PTY
confirms mouse events still never enter manuscript text.

Verification after this change: the full terminal package run reported 396
unit tests, 3 author workflows and 68 PTYs passing after the Screen rerun; the one protected corpus
test was explicitly ignored by default and then passed separately. GNU Screen's
PTY failed in the sandbox due to its temporary socket bind and passed on an
authorised rerun. Formatting, warnings-denied workspace Clippy, and the complete
workspace test suite had passed immediately before this terminal-only change.
The focused production mouse tests and post-change workspace Clippy passed.

## Alpha 48 rejection repairs — 28 November 2026

The first corrective batch after Alpha 48 consolidates the manuscript Outline
menu around author-facing **Rename**, **Move To…**, **Change Outline Type…**,
**Delete**, **Include / Exclude**, and **Set Status…** actions. Redundant
scene-specific rename/removal entries are no longer shown there; their
registered implementations remain available where appropriate. Generic Delete
dispatches to the existing recoverable removal flow for the selected scene,
structural heading or prose document. Outline inclusion now uses the selected
item's own inclusion service. Opening an empty chapter or section creates and
opens a persistent prose document owned by that heading, instead of an
unattached editor buffer.

The Outline creation PTY now sends the actual Shift+Insert and
Ctrl+Shift+Insert terminal sequences and verifies a chapter, section and saved
section prose. Production PTYs cover the generic rename/delete/conversion flows
and independent pane editing, read-only external text, internal cross-pane
clipboard, scene movement, and close/reopen persistence. The protected local
ArrowMaking Scrivener PTY was enabled and passed after its assertions were
corrected to test editing the actual imported manuscript rather than assuming
the source contained a document named “Chapter One”. It verified the source
fingerprint was unchanged and the edit survived project promotion and reopen.

Verification: `cargo fmt --all -- --check`, workspace Clippy with warnings
denied, and `cargo test --offline --workspace -- --test-threads=1` passed. The
workspace run includes 396 terminal unit tests, 3 author-workflow integration
tests and 67 production PTY tests; the protected-corpus case is opt-in and was
run separately, passing. The default sandbox denied two local socket tests
(Ollama and GNU Screen); both passed when rerun with the already-authorised
socket access. One ignored private test in the general PTY suite remains an
explicit opt-in; the ArrowMaking one was run directly. No Alpha 49 bundle has
been packaged yet.

Outstanding Alpha 48 requirements include mouse cursor placement and drag
selection in manuscript prose, and generic duplicate/move-to operations for all
compatible hierarchy node types. The menu consolidation is implemented only
for the operations whose existing services and safe workflows are available;
these remaining gaps must not be presented as completed. Human UAT remains open
under #77 and the linked issues.

## Outline scene metadata inspector — 28 November 2026

The unified Outline's selected-item pane now shows a selected scene's current
status, publication inclusion, actual/planned word counts, synopsis, purpose,
goal and outcome. Outline → **Edit Scene Planning…** presents a keyboard
selector for those four planning fields and opens an editor labelled with the
selected scene and field; it is available from the Outline menu and Search All
Commands, with no scene UUID or command syntax. Metadata updates remain
transactional and are verified after closing and reopening.

Verification after this change: formatting, the outline presentation test,
the production PTY metadata-edit/save/reopen workflow, and warnings-denied
workspace Clippy passed. Search All Commands dispatch and the chooser path are
also covered by a focused unit regression. The immediately preceding full offline workspace run
passed with 388 terminal unit tests, 3 end-to-end author workflows and 58
production PTY tests; one protected private-corpus PTY was skipped because its
local fixture path was unset. The workspace test run preceded this metadata
change, so only the focused tests above verify the new interaction. Human UAT
remains required; #68's broader typed metadata inspector and editing coverage
are still incomplete.

## Staged project recovery after SSH hangup — 28 November 2026

Added a production Linux PTY test that types a draft into a staged project,
waits through the two-second idle autosave, delivers `SIGHUP`, restarts WIDE,
and verifies both the earlier prose and the autosaved draft are present before
explicitly discarding the test project. The existing abrupt-`SIGKILL` recovery
test remains intact. The focused SIGHUP PTY passes. This validates staged
project journal recovery on a terminal hangup; rolling whole-project backups,
retention and close/exit backup policy in #70 remain outstanding.

## Search results no longer hide manuscript items — 28 November 2026

Fixed a shared-state defect where returning from a narrowed quick-search view
could leave the manuscript outline or scene cards backed by only the matching
scene subset. Search state is no longer saved as intentional outline narrowing;
leaving Search for either outliner reloads all scenes while retaining the
matched scene selection. Reopening Search also restores selection by stable
scene identity rather than a stale list index.

Regression coverage includes a unit test and a production Linux PTY journey:
search one of 12 scenes, switch through Scene Cards back to the Outline, verify
the selected result and chapter count, navigate to the last scene, then close
and reopen to verify all scene identities, order and text. Verification passed:
formatting, warnings-denied workspace Clippy, and the complete terminal package
suite (388 unit tests, 3 author workflows, 57 PTY tests passed; one protected
private-corpus PTY was skipped because its local path was not configured). This
is a code fix, not human UAT.

## Alpha UAT 47 candidate — 28 November 2026

Frozen from code commit `b746778` at
`test-builds/alpha-uat-47-b746778/`. Launch from the repository root with:

```sh
cd test-builds/alpha-uat-47-b746778
./run.sh "The Glassmaker's Compass"
```

Use `./run.sh "Chapter-Based Sample"` for the non-fiction project. The Linux
x86_64 bundle includes fresh synthetic fiction/non-fiction projects, isolated
preferences, launch script, manifest, concise Previous/Next navigation
checklist and SHA-256 checksums. The release executable opened the fiction
sample and exited cleanly through a PTY; checksums passed after the smoke
launch. Full verification passed: formatting, workspace Clippy with warnings
denied, and `cargo test --offline --workspace` (387 terminal unit tests, 3
author workflows, 56 PTY tests; one protected private-corpus test intentionally
ignored because its local path was not configured; all other workspace/doc
tests passed). Human acceptance remains pending. Only Alpha UAT 46 and 47 are
retained; Alpha 45 was removed to limit disk use. Checklist:
`test-builds/alpha-uat-47-b746778/UAT-CHECKLIST.md`.

## Bidirectional manuscript position history — 28 November 2026

Navigate now provides paired **Return to Previous Position** and **Return to
Next Position** actions. Each restores the document and cursor left by the
opposite action. New jumps clear forward history; a missing or ambiguous
passage leaves the current content unchanged. Dirty buffers require an explicit
save before a history move. Empty boundaries remain non-fatal and preserve
unsaved text. The production PTY journey verifies search across two scenes,
previous/next round trips through menu and shortcut paths, empty-boundary
feedback, save and reopen.

Verification: formatting, warnings-denied workspace Clippy, all workspace unit
and integration suites, and the 57-case terminal PTY suite. The workspace run
showed two transient PTY failures (chapter creation and empty previous history);
both passed individually, and a complete serial PTY rerun passed (56 passed,
one protected private-corpus test intentionally ignored). The private fixture
was not enabled. Human UAT for #62 remains open.

## Previous Position boundary coverage — 28 November 2026

Added a production Linux PTY journey for populated navigation history: search
from one scene to another, return to the recorded scene, consume that history
entry, then retry at the empty boundary while text is unsaved. The app reports
the boundary without discarding the edit; saving and reopening confirms it
persisted. Together with the existing empty-history menu test, both focused
PTY tests pass.

Verification passed: `cargo fmt --all -- --check`, warnings-denied workspace
Clippy, and the complete offline workspace suite. Results: 386 terminal unit
tests, 3 author workflows, 56 PTY tests passed, 1 protected private-corpus PTY
ignored because its local fixture path was unset; all other workspace and doc
tests passed. The default sandbox run could not bind the Ollama mock loopback
socket; the full suite was rerun with the previously authorised socket access
and passed. Human UAT remains pending for #62.

## Alpha UAT 46 candidate — 28 November 2026

Frozen at `bfc28d0110cfd30f2ea5a1abf54520bd85710d16`. The isolated Linux
x86_64 bundle is `test-builds/alpha-uat-46-bfc28d0/`; launch it from the
repository root with:

```sh
cd test-builds/alpha-uat-46-bfc28d0
./run.sh "The Glassmaker's Compass"
```

Use `./run.sh "Chapter-Based Sample"` for the non-fiction sample. The bundle
contains isolated preferences and disposable synthetic projects. Its
`SHA256SUMS` passed verification after the release executable smoke launch.
Release compilation passed with
`cargo build --workspace --release --offline`; full workspace tests passed
(386 terminal unit tests, 3 author-workflow tests and 55 PTY tests; one
protected private-corpus PTY is intentionally ignored without its configured
local path). The production application launched under a PTY and exited
cleanly. The six-point retest checklist is in the bundle's
`UAT-CHECKLIST.md`. Human acceptance is pending; this is not a claim of
publication fidelity or general authoring readiness.

The latest verified corrective increments cover safe sentence deletion,
outline node conversion, Enter-based replace confirmation, Escape navigation
from the Reference Library, and safe handling when Move Scene to Chapter is
given its current chapter. Commits: `6f92b0d`, `5005478`, `b17d855`,
`ebb364b`, `bfc28d0`.

## Safe sentence deletion through the production terminal — 28 November 2026

Added a Linux PTY regression for the reported multi-line Delete Sentence hazard.
The test creates a four-line unpunctuated passage, selects Edit → Delete
Sentence through the visible application menu, confirms only the caret's line
is removed, saves, exits and reopens the project to verify exact persisted
text. The production PTY test passes. This verifies the safe fallback for
unpunctuated multiline text; it does not establish broader editor usability or
human acceptance of sentence-selection semantics.

The same checkpoint adds a production PTY regression for Outline → Convert
Selected Section or Chapter. It selects an actual section in the rendered
outline, chooses Chapter in the conversion dialogue, confirms the visible
change, closes the application and reopens the project. The assertion verifies
that the converted node retained its stable ID, title and sibling position.
Both new focused PTY workflows pass; full-workspace verification is pending for
this test-only increment.

The replace-preview confirmation test previously used F5 for applying the
preview, despite Enter already being the supported ordinary confirmation key.
It now explicitly previews and applies with Enter, guarding against an
accidental function-key-only workflow. The focused test passes. The complete
terminal binary unit suite also passes (386/386); the workspace integration
suite was not conclusively completed in this run.

Reference Library navigation now has a two-step Escape route: Escape closes an
open reference back to its library list, then Escape returns to the actual
originating workspace. The production PTY test navigates from the manuscript
outline into a reference, closes both levels with Escape, verifies Outline is
restored, opens the selected scene and verifies its manuscript text. This
replaces the test's previous manual Navigate → Manuscript route and prevents
assuming the editor was the origin when it was not.

The Outline → Move Scene to Chapter chooser now handles selecting the scene's
current chapter as a clear no-op, with guidance to use Move Earlier/Later.
Previously the UI included the moving scene in the destination count and sent
an out-of-range position to storage. A production PTY regression selects a
scene, chooses its current chapter, confirms the visible guidance, exits and
reopens to verify sibling order and both scene texts are unchanged. The focused
workflow passes.

## Confirm revision-hunk restoration before applying — 27 November 2026

Revision history previously restored a highlighted hunk immediately when the
author pressed `r`. It now opens a focused confirmation naming the snapshot and
hunk; Enter or `y` applies only that hunk, while Escape or `n` cancels and
leaves the current diff/text unchanged. Confirmation re-reads the selected
snapshot diff and current document hash before writing. The existing restore
service still creates a safety snapshot of the pre-restore text. Unit coverage
verifies both cancellation and confirmation, and the production Linux PTY
journey performs cancel-then-confirm, exits and reopens to verify the restored
text and safety snapshot.

Focused unit tests and the production Linux PTY test pass. Verification on
27 November 2026: `cargo fmt --all -- --check`,
`cargo clippy --offline --workspace --all-targets -- -D warnings`, and
`cargo test --offline --workspace -- --test-threads=1` all passed. The test
run included 39 PTY tests; one protected private-corpus test was intentionally
ignored because its local fixture path was not configured. An initial test run
exposed a collision with the existing chapter-title input mode; revision
confirmation now uses a distinct mode, and the full suite passes after that
correction. Both selective and whole-document restoration now have explicit
confirmation and safety snapshots. Snapshot rename/retention policy and human
UAT remain outstanding.

The Revisions diff also exposes `R` to restore the entire document from the
selected snapshot. It previews the current and snapshot character counts,
requires Enter/`y` confirmation, and supports Escape/`n` cancellation. The
existing optimistic hash check and journalled restore service preserve the
current text in a safety snapshot. A unit regression covers preview,
cancellation, full restoration and safety snapshot creation. Follow-up
verification on 27 November 2026 passed workspace formatting, warnings-denied
workspace Clippy, and the full offline workspace test suite, including 39 PTY
tests (one protected private-corpus test was intentionally ignored because its
local fixture path was not configured). A separate production PTY test now
covers whole-document preview, cancellation, confirmation, clean exit/reopen,
restored prose and the pre-restore safety snapshot. Human UAT remains open.

## Scrivener inherited section-type profile suppression — 27 November 2026

Compile profiles previously applied a Scrivener layout's `Include Text=No`
only when a binder item had an explicit `SectionType`. Scrivener also assigns
section types by binder category through `LevelTypes`; the presentation
translator already honoured those defaults, but profile assembly did not.
Profile creation now uses the same effective section-type resolver, preserving
explicit per-item overrides while applying inherited per-format body
suppression. The synthetic import-to-profile test now omits per-item section
types and verifies the inherited mapping, source exclusion, retained heading
and private canonical body.

Verification passed on the current change: `cargo fmt --all -- --check`,
warnings-denied workspace Clippy, and the complete offline workspace suite
(including 358 terminal unit tests, 3 author workflows, and 38 PTY tests; one
protected-corpus PTY intentionally ignored). The Ollama loopback mock ran with
the author's prior socket permission. The exact-commit Book 03 production run
is `reports/level-types-inherited-872013c-20261127/`, with its imported
project under `generated/level-types-inherited-872013c-20261127/book-03-project/`.
It retained all 70/70 manuscript and 10/10 research bodies after reopen, left
the protected source unchanged, and the standard generated EPUB passed
EPUBCheck 4.2.6 with zero errors or warnings. The separately compiled
Scrivener `DEFAULT` profile is
`generated/level-types-inherited-872013c-20261127/book-03-project/exports/inherited-profile.epub`;
it also passes EPUBCheck with zero errors or warnings, but reports 14 missing
or unavailable layout assignments. Its content/heading presentation therefore
remains provisional and is not evidence of source-layout fidelity. The full
report records source/reference text discrepancies and 3 unresolved variables.
Fixture SHA-256 validation passed before and after. No human acceptance is
claimed.

## Manual whole-project backup workflow — 27 November 2026

The existing consistent project archive service is now exposed as File → Back
Up Project and through Search All Commands. The shared file browser starts in
the user's home folder with a sensible `.wide.zip` filename. Creating the
archive first saves pending manuscript text, then uses the existing SQLite
online-backup, project-tree copy, SHA-256 manifest, same-filesystem staging and
atomic publication path. Before publishing, the staged ZIP is reopened and its
entry set and each file hash are verified using bounded-memory streaming.
Existing archive files are never overwritten; failures leave the browser open
with an actionable message.

A production PTY regression exercised the visible File menu, created the
archive, restored it into a separate directory, reopened and validated the
project, checked manuscript text and attachment bytes, and confirmed the
source attachment was unchanged. Archive creation now preserves author
configuration and recovery data while omitting the writer lock, generated
processing outputs/cache, and temporary-project lifecycle markers; storage
regressions verify both those boundaries and rejection of archive contents
that disagree with the manifest. This improves
the manual-backup foundation in #70, not its entire contract. Rolling
schedules, preference controls, retention, backup destination policy,
close/exit prompts, failure retry and SSH/SIGHUP recovery remain outstanding.
All 118 storage tests, the production File-menu backup/restore PTY, and
warnings-denied workspace Clippy passed. Human UAT remains required.

## Revision snapshot author workflow — 27 November 2026

The existing snapshot service is now covered through the production terminal
interface as well as service and UI-state tests. The PTY journey creates a
labelled scene snapshot from the command palette, edits and saves the prose,
opens the Revisions workspace, reads the changed text in its diff, restores the
selected hunk, and exits. Reopening verifies the original prose and confirms
that the restored pre-change text was itself snapshotted. The revision list now
shows the scene and author-provided label without placing a UUID and raw Unix
timestamp ahead of the useful description; this keeps labels legible at 80
columns.

Focused production PTY verification passed. The full offline workspace suite
passed, including 358 terminal unit tests, all three author workflows, 37
production PTY tests (one protected-corpus test intentionally ignored), and
all workspace library, CLI, integration, and documentation tests. The
Ollama-only localhost mock test passed with the previously authorised socket
permission. `cargo fmt --all -- --check` and workspace Clippy with warnings
denied also passed. This does not complete #69: restore still executes immediately
from the inspected diff without a separate confirmation step, and whole-document
restore, rename/retention policy, and human UAT remain outstanding. No
interaction-design proposals awaiting author approval were implemented.

## #38 expected external-edit conflict through the production PTY — 27 November 2026

A new PTY regression launches the real terminal with a saved scene, atomically
replaces that scene file from an external writer while WIDE is open, types a
separate in-memory edit, and waits for autosave. WIDE reports the conflict,
keeps the in-memory edit available, offers Quit Without Saving, exits cleanly
when that explicit choice is selected, and leaves the externally written file
byte-for-byte intact. On reopen, the unchanged metadata hash still causes
conflict detection; the test intentionally verifies the file bytes rather than
using a normal load that would suppress that integrity warning.

This demonstrates the expected concurrent-edit safety path; it does **not**
reproduce the author's earlier spontaneous conflict or explain the separately
reported disappearance of 11 outline scenes. Do not disable conflict checks or
close #38 on this evidence. Existing empty-project idle-startup PTY coverage
also confirms no conflict appears without a selected document. Human
reproduction and the missing-scenes root cause remain outstanding.

## Protected ArrowMaking Scrivener import through the TUI — 27 November 2026

The previously ignored production PTY test was explicitly run with
`WIDE_PRIVATE_ARROWMAKING_PROJECT=fixtures/back-catalogue/scrivener/ArrowMaking.scriv`
and Rust's `--ignored` selector. It passed through the file browser, normal
automatic import path, outline, direct prose edit/autosave, permanent Save,
reopen, profile compile and source-fingerprint check. The imported structure
and automatically proposed scene count remained available after reopening.
Fixture SHA-256 validation passed before and after the run. The private source
was not modified and remains excluded from Git. This is automated workflow
evidence, not author acceptance; import progress feedback and publication
fidelity gaps remain open.

## Scrivener format-level scene separator — 27 November 2026

Scrivener `.scrformat` files can define the separator between consecutive text
documents at format level (`SeparatorSettings/TextSeparators/Between`). WIDE
now imports this value as typed format metadata and applies it to the compile
presentation only when selected scene layouts provide no scene separator.
An explicit layout separator retains precedence; an incomplete or unsupported
setting produces a warning. This remains subject to the source-format mapping
limits recorded in `REAL_MANUSCRIPT_REGRESSION.md` and human publication UAT.

Synthetic regression coverage verifies the XML import, the format-level
fallback, the layout-level precedence and separator rendering between two
scenes within one chapter. The full offline workspace suite passed against the
implementation committed as
`4e8f471b91f068d5976a48f2eab984a71aba0099`: 358 terminal unit tests, three
author-workflow tests, 35 PTY tests, all workspace library, CLI, integration
and doc tests; one protected private-corpus PTY was intentionally ignored.
Workspace formatting and warnings-denied Clippy passed.

The exact-commit production three-book regression is
`reports/format-separator-4e8f471-20261127/`; generated EPUBs are
`generated/format-separator-4e8f471-20261127/book-01.epub`,
`generated/format-separator-4e8f471-20261127/book-02.epub`, and
`generated/format-separator-4e8f471-20261127/book-03.epub`. Fixture checksums
passed before and after. Source fingerprints remained unchanged, all 149 included
manuscript/research bodies (41+4, 38+4, 70+10) survived persistence and
reopening exactly, and excluded Trash bodies remained excluded. EPUBCheck
4.2.6 reported zero errors and warnings for all generated EPUBs. The run remains
provisional: all three imports are classified incomplete, and the recorded
source/reference publication discrepancies remain material. This regression
does not establish human publication fidelity.

## Scrivener statistics metadata and three-book regression — 27 November 2026

The Scrivener profile investigation corrected an earlier interpretation of
`ExcludeFrontMatter` and `ExcludeBackMatter`: in `.scrformat` these values are
inside `Statistics`, where they control word/statistics totals. They are not
publication inclusion flags. The importer now retains each optional boolean on
its typed per-format settings. A regression confirms that selected front and
back matter remains publishable even when both statistics exclusions are on.
Compile inclusion continues to come from binder flags and the selected
front/back matter folders in `compile.xml`.

Authoritative Scrivener 3 documentation also confirms that section layouts are
assigned to section types in the project compile overview. A format with no
assignments can still compile, but its section-layout presentation is not
applied. WIDE preserves explicit assignments and reports missing or
unavailable ones; it does not copy assignments from another format or infer
them from binder names. In the current Book 03 source, the selected custom
format has no section-layout assignments, while the separate `DEFAULT`
settings name built-in layouts that are not present in the project's custom
layout definitions. That is a source configuration gap, not evidence that the
custom layout names should be guessed. The resulting presentation remains
provisional pending source settings clarification and human review.

The production three-book run at commit
`798abe95a9403a0805174a7fe62475872d322ec4` is
`reports/scrivener-stat-layout-798abe9-20261127/`; EPUBs for local review are:

- `generated/scrivener-stat-layout-798abe9-20261127/book-01.epub`
- `generated/scrivener-stat-layout-798abe9-20261127/book-02.epub`
- `generated/scrivener-stat-layout-798abe9-20261127/book-03.epub`

All source fingerprints were unchanged. Exact import/reopen body preservation
was 41/41 manuscript and 4/4 research for Book 01; 38/38 manuscript and 4/4
research for Book 02; and 70/70 manuscript and 10/10 research for Book 03.
Trash body records were intentionally excluded (3, 4 and 0 respectively), no
body destinations were missing or changed, and EPUBCheck 4.2.6 reported zero
errors and warnings for all three generated EPUBs. Import status remains
incomplete for all three, and these metrics do not establish publication
fidelity: semantic comparison discrepancies remain and the reports remain
provisional. Fixture SHA-256 verification passed before and after the exact-
commit run.

The first full workspace run found a flaky production PTY authoring test: its
sentence was sent as one burst, and the terminal dropped the final characters
under load. The test now emits that sentence at a human typing cadence. The
formerly failing PTY passed in isolation and in the complete workspace run.
`cargo fmt --all -- --check`, workspace Clippy with warnings denied, and the
full offline workspace test suite passed; the terminal suite passed 358 unit
tests, 3 author-workflow tests and 35 production PTY tests, with the protected
ArrowMaking PTY intentionally ignored without its local fixture variable. The
loopback-only Ollama test passed with the author's previously authorised local
socket permission. This changes test input pacing only, not terminal behaviour.

## #38 project-copy completeness regression — 27 November 2026

The reported UAT symptom that Save As omitted `attachments/`, `templates/`, or
`exports/` was not reproduced in the current implementation. Save As uses the
project archive/restore path, which includes those managed trees and a
consistent SQLite backup. A new terminal application-state regression
populates attachments, a nested template, an existing export and research
content, selects Save As through the registered File command and browser, then
checks source and destination bytes, project identity, manuscript prose, and
the reopened database. A production Linux PTY test now exercises the same copy
through the visible File menu and Save As browser, then reopens and validates
both projects. The focused state and PTY tests pass. This is verification
coverage, not a claimed root-cause fix. The reported false external-change
conflict and missing scene rows remain unreproduced; preserve conflict
detection and leave #38 open for continued reproduction and human UAT.

Follow-up P0 startup check: a production Linux PTY now opens a genuinely empty
project, dismisses first-run help, waits beyond the two-second autosave window,
and verifies that no save-conflict/save-failed state appears and no unattached
editor is opened. The test also checks that Insert Date and Time is unavailable
without a document and exits normally. It passed. This rules out the reported
spurious conflict for that idle empty-project path only; it does not reproduce
the author's dirty-buffer conflict, establish its trigger, or explain the
missing scene rows. Conflict detection remains enabled and #38 stays open.

Verification for this batch: `cargo fmt --all -- --check`, workspace Clippy
with warnings denied, and the complete offline workspace test suite passed.
The terminal suite passed 358 unit tests, all 3 author-workflow tests, and 34
production PTY tests; the protected ArrowMaking PTY is intentionally ignored
unless its private fixture path is configured. The full suite includes the
localhost-only Ollama mock-server test run with the author's authorised socket
permission. A first full-suite attempt exposed that the tutorial PTY sent its
entire sample sentence as one artificial burst and intermittently lost the
tail; the harness now sends those characters at a human typing cadence, and
the test passed both in isolation and in the complete PTY run. This test-harness
adjustment does not change application input behaviour.

## Recent project author workflow — 27 November 2026

The command audit found that `File > Recent Projects` had service/state tests
but no production terminal journey. A new PTY test seeds an isolated recent
project list, opens a different project through the visible menu, confirms its
fiction outliner is active, opens a scene, and checks its saved prose and
identity after exit/reopen. This exposed that projects without a saved session
were landing on Dashboard. The application now selects the established fiction
Scene Cards or non-fiction Outline as the default on startup/project switch,
then restores any saved per-project workspace over that fallback. The
production Recent Projects PTY passes. Editor-to-outliner navigation now tracks
the latest Scene Cards or Outline presentation, including across first Save
promotion, so Esc returns to the view the author was using. PTY coverage
verifies scene/chapter renaming, Scrivener import through edit, autosave,
promotion, reopen and compile, and the fiction create/save/reopen/continue
journey. Final verification passed: `cargo fmt --all -- --check`, workspace
Clippy with warnings denied, and `cargo test --offline --workspace
-- --test-threads=1`. The run passed 358 terminal unit tests, 35 production PTY
tests (one private fixture PTY intentionally ignored), 3 full author workflows
and all other workspace tests. The Ollama test's local loopback socket ran with
the user's previously authorised permission. Human UAT remains necessary.

## Scrivener `LevelTypes` profile mapping — 27 November 2026

The importer now retains Scrivener binder-category section defaults from
`.scrivx` `LevelTypes`. The shared compile-profile mapping gives an explicit
document `SectionType` precedence, then resolves the `Folders`, `Containers`,
or `Files` default from the binder type. Per-format layout references resolve
by exact source layout ID or one unique exact layout name. Ambiguous names are
reported; missing definitions are not guessed from document titles.

Focused importer and app tests pass. Formatting, workspace Clippy with warnings
denied, and the full offline workspace test suite pass (one protected private
ArrowMaking PTY is intentionally ignored unless its local path is configured).
The exact-commit Book 03 production regression is
`reports/level-types-book03-ab42c04-20261127/`; its EPUB is
`generated/level-types-book03-ab42c04-20261127/book-03.epub`. Commit
`ab42c04760397d7be109125e5eab9481e6d02a5a` preserved 70/70 manuscript and
10/10 research bodies through import/reopen, did not modify the source, and
passed EPUBCheck 4.2.6 with zero errors/warnings. Fixture checksums passed
before and after. The regression harness marks the worktree dirty because the
author's untracked `README_TMP.md` and `UAT/` are present; `git status` showed no
modified tracked files. The earlier working-tree run
`reports/level-types-book03-20261127-02/` remains local and provisional.
Profile fidelity remains provisional: the default profile has three selected
types with no layout assignment and eight assignments whose built-in layout
definitions are absent; the alternate profile has thirteen unassigned selected
types. Do not invent mappings. Issues #7/#53 remain open for further profile
recovery and human publication acceptance.

The latest author-proposed interaction model remains under review and is not
approved. Do not undertake interface restructuring from that proposal.

## Dependency, licence and coverage-tool audit — 27 November 2026

The independent Rust tooling is available on this machine: cargo-audit 0.23.0,
cargo-deny 0.22.1, cargo-machete 0.10.1, and cargo-llvm-cov 0.9.2. `cargo
machete --with-metadata --skip-target-dir` passed and found no unused
dependencies. The feature hardening and audit refresh are committed and pushed
as `7ad9ab81244d3a2f1272539b28f559919fce2f52`.

`cargo audit` ran against a locally fetched RustSec database (1,568 advisories)
and reported 24 advisory instances across 645 locked package records after
WIDE's direct `zip` 0.6.6 dependency was restricted to the Deflate feature. This
removes unnecessary AES, bzip2, zstd and time codec support from that path and
eliminates its zstd decoder warnings without changing package versions. Audit
findings still cover ZIP versions 0.6.6, 7.4.0 and 8.6.0, bundled SQLite
(`libsqlite3-sys` 0.35.0), and URL 2.5.8. They require reachability and
compatibility review; the advisory count is not a count of confirmed exploitable
WIDE paths. WIDE's ZIP 0.6.6 call sites read entries rather than invoking ZIP
extraction. The bundled SQLite advisory is relevant when opening an untrusted
project database and sibling WAL. The package upgrade needed to include patched
SQLite was not made because the existing project constraint forbids automatic
dependency upgrades. `bincode` and `paste` are reported as unmaintained, not as
vulnerabilities.

`cargo deny` still has no repository policy file; its default license policy is
not a meaningful compatibility verdict, and locked platform-specific package
metadata has previously been unavailable in this restricted registry. No
license allowlist was invented.

The workspace Cargo manifests declare `MIT`, but the repository has no tracked
root `LICENSE` or `COPYING` file. This declaration is an unresolved release
documentation/licensing consistency issue; do not present WIDE as MIT-licensed
or make an open-source claim until the author resolves it. No dependency was
package version was upgraded and no runtime dependency was added. `cargo
machete --with-metadata --skip-target-dir` passes. cargo-llvm-cov is installed;
coverage was not measured in this checkpoint. The first workspace test attempt
could not link because the workspace volume was full. Only the rebuildable
`target/debug/incremental` cache was removed; the retry with incremental
compilation disabled passed. `cargo fmt --all -- --check` and
`cargo clippy --offline --workspace --all-targets -- -D warnings` passed. The
full `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 cargo test --offline --workspace
-- --test-threads=1` run passed all 753 tests across the workspace, including 356
terminal unit tests, 3 author workflows and 30 PTY tests; one protected private
ArrowMaking PTY remains intentionally ignored without its private fixture
environment variable. All doc tests passed. No runtime/network service was
needed; the test requiring a temporary loopback listener ran with the separately
authorised local-socket permission.

## Scrivener profile warning scope — 26 November 2026

Scrivener profile warnings about missing section-layout assignments now apply
only to documents actually selected for the publication: mapped manuscript
documents included by the source, plus front/back matter explicitly selected
by that format. Private research, compile-excluded documents, and alternate
matter not selected for the format no longer produce irrelevant layout
warnings. The rule uses source destination and compile settings, not binder
names. Selected documents without source layout assignments remain warnings;
WIDE does not infer how they should print.

Regression: `scrivener_layout_rules_translate_using_import_roles_and_report_gaps`
covers included manuscript layout gaps while also ensuring private research
and compile-excluded content do not add warnings. The existing
`scrivener_selected_matter_is_imported_as_editable_private_by_default_content`
test verifies that format-selected back matter still receives its configured
heading behavior and included body. All 64 `story-app` tests pass. The full
offline workspace suite passes with the authorised loopback socket permission:
356 terminal unit tests, 3 author-workflow tests, and 30 PTY tests passed; the
protected ArrowMaking PTY is the single intentional ignore without its local
fixture environment variable. Workspace Clippy with warnings denied and
`cargo fmt --all -- --check` pass.

A fresh Book 03 import/save/reopen/compile run is
`reports/scrivener-layout-warning-20261126/`; its EPUB is
`generated/scrivener-layout-warning-20261126/book-03.epub`. All 80 body-bearing
source records reconcile (70 manuscript, 10 research), with no missing or
changed bodies; fixture checksums pass before and after; EPUBCheck 4.2.6 reports
zero errors/warnings. The imported profile now presents three unresolved
layout warnings tied to selected source entries, down from unrelated warnings
across private/unselected entries. This remains provisional: profile fidelity
and exact intended rendering of those source section types are unresolved, and
human publication review is still required.

The exact-commit compile-only validation is
`reports/scrivener-layout-warning-a599ba3-20261126/`; the EPUB for local
Calibre review is
`generated/scrivener-layout-warning-a599ba3-20261126/book-03.epub`. It was
compiled at commit `a599ba355abe7e2136065442ec58f9a24ad91270`. Its comparison is
still provisional and requires investigation of source/reference differences
and human review.

## Book 03 regression-harness classification correction — 26 November 2026

The earlier 68/68 manuscript and 10/12 research-body counts were a harness
classification error, not two missing imported source bodies. Two source
documents have both a canonical manuscript destination and a secondary
reading-index record; the verifier chose the reading record first and compared
it with the complete source body. The verifier now gives manuscript
destinations (`scene` or `content_unit`) precedence and treats the reading
index as a research destination only when there is no manuscript destination.
The production project itself was not changed.

Synthetic coverage now exercises unknown-area front matter, research
destinations, unmapped bodies and mixed manuscript/reading destinations. The
Python regression tests passed: 23 tests. The corrected offline compile-only
report is `reports/scrivener-profile-fidelity-rerun-20261126/`; its EPUB is
`generated/scrivener-profile-fidelity-rerun-20261126/book-03.epub`. Against the
persisted Book 03 project from the same-day fresh import, all 80 body-bearing
source items reconcile: 70/70 manuscript bodies and 10/10 research bodies;
zero missing or changed bodies, zero Trash bodies. The source checksum
manifest passed before and after. EPUBCheck 4.2.6 reports zero errors and
warnings. Overall publication acceptance remains provisional: this was a
targeted compile-only run, the import still reports unresolved Scrivener
layout assignments, and human publication review remains outstanding.

The expanded private corpus remains excluded from Git. Do not attach or publish
the local content-bearing reports or generated EPUB.

## P0 #62 — empty previous-position command safety verified, 26 November 2026

The production terminal already handles empty location history as a non-fatal
status result. It preserves the editor buffer, cursor and dirty state; the
command dispatcher keeps the application running. The terminal unit test
`previous_position_without_history_is_a_nonfatal_menu_action_and_preserves_unsaved_text`
and the production Linux PTY
`empty_previous_position_from_navigate_menu_keeps_the_terminal_running`
both passed in this checkpoint. The PTY selects the command through Navigate,
checks the visible nonfatal message, reopens the menu and exits cleanly.

This verifies the reported empty-history failure automatically; it does not
establish human UAT. The issue's populated-history/boundary and ordinary
terminal acceptance criteria remain open for the author's retest. Continue to
the next independent P0 defect rather than waiting for that acceptance.

## UX interaction design proposal — awaiting author review, 26 November 2026

`docs/WIDE_UX_INTERACTION_DESIGN_v1.0_PROPOSAL.md` is a proposed, unapproved
interaction design for the author's review. It incorporates the manuscript-
centred direction supplied on 26 November: a hierarchical document editor
with integrated novel-development tools; common author-facing document nodes;
GrandView-inspired structural editing; Scrivener-informed document
organisation; WordPerfect-style semantic editing/Reveal Codes; Emacs-style
flexible panes; compact menus; and a shared focus/selection/identity model to
investigate. It offers alternatives, trade-offs, terminal mock-ups and explicit
decisions for review. No interface redesign or behavior change is authorized
by that draft, and the implementation remains unchanged pending approval.

GitHub's current open issue list and latest comments were refreshed through
`gh` on 26 November. #76 remains the P0 production terminal workflow/release
gate, and its human acceptance is still pending. Issues #7/#53 retain
actionable Scrivener profile fidelity work. Issue #75 is explicitly post-
freeze/vNext and is excluded from the v1.0 goal. Other open issues remain in
the persistent backlog and should be assessed against their latest comments.

The immediately actionable continuation is Scrivener publication-profile
mapping, without changing the terminal interaction model. Latest GitHub
comments report that the research-body fidelity improved to 12/12 in a fresh
Book 03 run, while two source section types still lack profile layout mappings;
the earlier 10/12 figure in the checkpoint below is superseded. Confirm this
from the local regression artifacts before relying on it. Human publication
acceptance remains open.

## Current checkpoint — Scrivener compile profile mapping, 26 November 2026

The current follow-up adds translation for a simple Scrivener chapter title
layout prefix containing one automatic chapter counter (for example,
`Chapter <$t>`). It becomes WIDE's shared `Chapter {number}` presentation rule;
the canonical binder title, scene names and prose remain unchanged. A
synthetic production import/profile test verifies sequential chapter headings,
scene separators, source preservation and no visible source variable. The same
batch fixes a relative-output-path bug in the profile compile service, with a
regression asserting that output is written beneath the canonical project
root exactly once.

Verification on this working tree:

- `cargo fmt --all -- --check` — passed.
- `cargo clippy --offline --workspace --all-targets -- -D warnings` — passed.
- `cargo test --offline --workspace -- --test-threads=1` — passed: 356
  terminal unit tests, 3 end-to-end author workflows, 30 production PTYs,
  remaining workspace/integration/doc tests; one private-corpus PTY is
  intentionally ignored unless its protected fixture path is configured.
- Focused relative-project profile output test — passed.
- Fresh Book 03 regression `scrivener-numbered-layout-20261126` — fixture
  checksums passed before and after; 68/68 manuscript bodies and 10/12
  research bodies matched the current source on import/reopen; 0 Trash bodies
  were imported. The import status remains **incomplete** because two research
  bodies are not exact.
- A real imported `DEFAULT` profile EPUB was generated at
  `generated/scrivener-numbered-layout-20261126/book-03-project/exports/book-03-default-layout.epub`.
  EPUBCheck 4.2.6 reported zero errors and warnings, and the EPUB contains no
  literal unresolved Scrivener placeholders. Its fidelity remains provisional:
  seven source section-layout assignments remain unmapped and are reported to
  the author. They have not been guessed from binder names. The local details
  are in the ignored run directory `reports/scrivener-numbered-layout-20261126/`.

Human publication acceptance remains outstanding. Continue investigating
generic Scrivener per-format layout assignment recovery and the research-body
discrepancies, then return to the remaining v1.0 author-workflow and publication
backlog. This checkpoint does not supersede the Alpha UAT 36 build record or
claim that the broader #76 end-to-end journey audit has passed human review.

## Current checkpoint — Alpha UAT 36, issue #76 workflow audit, 26 November 2026

The focused command/workflow repair batch is frozen at commit
`328109b11be804d87b05ac383e8571a2aa6cc85f`. The isolated Linux x86_64 UAT
bundle is `test-builds/alpha-uat-36-328109b/`; launch it from the repository
with:

```sh
cd test-builds/alpha-uat-36-328109b
./run.sh "Authoring Audit Project"
```

`UAT-CHECKLIST.md` contains the acceptance steps. The bundle includes two
synthetic sample projects and sanitised synthetic Scrivener fixtures, with
preferences and HOME isolated inside the bundle. It does not include private
manuscript regression fixtures. `SHA256SUMS` was generated and verified after
packaging; SQLite integrity checks passed for all bundled sample projects.
The binary SHA-256 values and frozen source revision are in `BUILD-MANIFEST.md`.

The production Linux PTY authoring-audit workflow passed against the release
terminal executable. Formatting, workspace Clippy with warnings denied, and
the complete offline workspace suite passed at the frozen commit. The audit
covers section/chapter/scene creation, inclusion feedback, manuscript editing
and save, return to the originating outline by identity, searchable story-link
selection, and editable book type. Remaining registered commands are inventoried
in `docs/COMMAND_WORKFLOW_AUDIT.md`, with their individual verification status
made explicit. Human UAT is pending; no human-acceptance issue is closed.

Known limitation: Scrivener import is synchronous and may appear idle during a
long import. This remains open for #53/#76. Next implementation task is to
resume Scrivener per-format layout/inclusion integration with the shared compile
presentation controls, then continue the remaining actionable v1.0 backlog.

## Current checkpoint — issue #76 command/workflow audit, 26 November 2026

The current working batch audits the Alpha UAT 35 author-facing command
failures and preserves the in-progress Scrivener format-profile integration.
`docs/COMMAND_WORKFLOW_AUDIT.md` inventories 384 current or historically
advertised command entries, their expected effect, context, entry point and
verification status. Seven core actions are directly exercised by the new
production PTY workflow; the remaining registered commands are explicitly
marked as not individually exercised by this focused audit. Existing
issue-specific tests continue to cover other workflows.

The focused audit PTY creates a section, chapter and scenes through menus,
checks included/excluded feedback, edits and saves manuscript text, creates a
story link by selecting existing entities, and changes the book type through
File → Book Type. Regression coverage also verifies stable direct-prose
breadcrumbs and Escape navigation, persisted book-type changes without
restructuring, and menu-driven chapter prompts. The previously hard-coded
Outline return has been corrected to return to the originating outline view
(including Scene Cards) while restoring the selected document by identity.
Date/time insertion without an active manuscript identity is disabled with a
plain-language reason.

Automated verification on the current candidate working tree:

- Formatting and workspace Clippy with warnings denied — passed.
- Focused authoring PTY, direct-prose identity test, and three previously
  mismatching production PTY journeys — passed after updating their assertions
  to match the author-facing prompts and inclusion indicator.
- `cargo test --offline --workspace` — passed: 356 terminal unit tests, 3
  author workflow tests, 30 active production PTYs, all other unit/integration
  tests and doc tests. One protected-corpus PTY is ignored unless its private
  fixture path is configured. The run used the user's previously authorised
  loopback access for the local Ollama test.
- The earlier full run found four stale PTY expectations; those assertions were
  updated to recognise the explicit chapter prompt and the separate inclusion
  indicator. The rerun above passed.
- Synchronous Scrivener import still does not expose incremental progress; the
  import eventually completes in the tested fixture, but long imports may
  appear idle. This remains an open #53/#76 limitation.

The implementation is ready for an isolated Alpha UAT 36 build from its
verified commit. The release will exclude private manuscripts and use bundle-
local preferences and disposable synthetic projects. After recording and
packaging that commit, resume the persistent v1.0 backlog with the Scrivener
per-format layout/inclusion work already in progress. Human UAT remains
pending.

## Current checkpoint — Alpha UAT 35 and lifecycle integrity, 26 November 2026

Frozen Linux x86_64 release build from commit `b55c981b88d5702c769178964fa7506219ba0738` is available at `test-builds/alpha-uat-35-b55c981/`. Launch with:

```sh
cd /home/rick/Development/Active/WritersIDE/test-builds/alpha-uat-35-b55c981
./run.sh
```

The bundle has isolated preferences/HOME, disposable fiction and non-fiction
projects, and sanitised synthetic Scrivener fixtures. Its acceptance checklist
is `UAT-CHECKLIST.md`; SHA-256 entries are in `SHA256SUMS` and were verified
after packaging and after release-binary PTY runs. Release-binary PTYs passed
the fiction and non-fiction project-creation workflows. No private manuscript
corpus is included.

Verification on commit `b55c981`:

- `cargo fmt --all -- --check` — passed.
- `cargo clippy --offline --workspace --all-targets -- -D warnings` — passed.
- `cargo test --offline --workspace -- --test-threads=1` — passed with
  loopback permission; includes 352 terminal unit tests, 3 author workflows,
  29 production PTYs (one protected-corpus PTY intentionally ignored unless
  its private fixture path is configured), all crate/integration tests and
  doc tests.
- Frozen release executable PTY smoke: fiction and non-fiction project
  creation/write/save paths passed. Bundle manifest and binary hashes are
  recorded in `test-builds/alpha-uat-35-b55c981/`.
- The protected ArrowMaking import PTY remains separately verified on the
  prior code commit `2dff9e0`; its fixture checksums passed before and after.
- Human acceptance of the Alpha UAT 30 lifecycle findings remains pending.

The latest #38 investigation found an edge case where a dirty buffer without a
document identity could be treated as a successful no-op Save. Save now fails
explicitly while preserving the buffer, and a rejected paste does not schedule
autosave. This does not reproduce the reported false external-hash conflict or
confirm why eleven scene rows disappeared. Hash-based conflict detection is
unchanged; those findings remain open for reproduction and human UAT.

The previous UAT 33/34 entries below are retained as historical build records.

Frozen Linux x86_64 release build from commit `f5bad1b93f878db4b409ae1e4fb3ae8920b47a0e` is available at `test-builds/alpha-uat-33-f5bad1b/`. Launch it with:

```sh
cd /home/rick/Development/Active/WritersIDE/test-builds/alpha-uat-33-f5bad1b
./run.sh
```

The bundle has isolated preferences/HOME data, disposable fiction and
non-fiction projects, and sanitised synthetic Scrivener fixtures. Its UAT
checklist is `UAT-CHECKLIST.md`; SHA-256 checksums are in `SHA256SUMS` and were
verified after packaging and frozen-binary PTY checks. The release executable
passed production PTY workflows for creating/writing/saving a fiction project
and creating/writing/autosaving/promoting a non-fiction chapter-only project.
The isolated bundle contains no private manuscript corpus.

Verification on commit `f5bad1b`:

- `cargo fmt --all -- --check` — passed.
- `cargo clippy --offline --workspace --all-targets -- -D warnings` — passed.
- `cargo test --offline --workspace` — passed, including 351 terminal unit
  tests, 3 author-workflow tests, 29 production PTYs and all other workspace
  and documentation tests; one protected-corpus PTY is intentionally ignored
  unless its private fixture variable is configured.
- Focused PTYs for fiction, non-fiction, staged Scrivener import/edit/reopen/
  compile, and abrupt-exit recovery — passed.
- Protected ArrowMaking import PTY and fixture checksums — passed in the
  preceding checkpoint; original source remained unchanged.
- Alpha UAT 33 bundle checksums and frozen release executable workflows — passed.

Human acceptance is pending. The reported false external-change conflict and
eleven disappearing outline scenes from #38 still have not reproduced, and
their root cause is not established. Hash-based conflict detection remains
enabled. Issues #37, #38, #44, #46, #52, #53, #54 and #55 remain open for
human verification and any further author findings. Next, continue the
Scrivener per-format layout and inclusion integration, then the outstanding
approved v1.0 backlog.

Updated: 2026-11-26

## Current checkpoint — Alpha UAT 32 and direct Scrivener import, 26 November 2026

Frozen Linux x86_64 release build from commit `1c41b9e` is available at
`test-builds/alpha-uat-32-1c41b9e/`. Launch it with:

```sh
cd /home/rick/Development/Active/WritersIDE/test-builds/alpha-uat-32-1c41b9e
./run.sh
```

The build has isolated preferences and HOME data, synthetic fiction and
non-fiction samples, and a sanitised Scrivener fixture. Its acceptance
checklist is `UAT-CHECKLIST.md`; the frozen files verify against `SHA256SUMS`.
The launcher rendered a recognisable WIDE screen in an 80x24 PTY. The bundle
does not contain private manuscript fixtures.

In the normal Scrivener import browser, pressing Enter on a selected `.scriv`
project now starts automatic import to staging immediately and opens the
normal outline/editor workspace; no intermediate mapping confirmation is
required. F5 remains available. The production PTY test exercises this path,
then edits, saves, compiles and reopens the imported project. The isolated
protected ArrowMaking corpus PTY also passed, with fixture checksum manifests
verified before and after.

Runtime build commit `1c41b9e`; the expanded regression suite was run on the
current working tree (test-only changes after the frozen build):

- `cargo fmt --all -- --check` — passed.
- `cargo clippy --offline --workspace --all-targets -- -D warnings` — passed.
- `cargo test --offline --workspace` — passed: 351 terminal unit tests, 3
  author-workflow tests, 29 active production PTY tests, and all other
  workspace and doc tests; one PTY is intentionally ignored without private
  corpus input.
- Protected ArrowMaking import via production PTY — passed; source checksums
  remained valid.
- Alpha UAT 32 checksums and 80x24 launcher rendering — passed.

Human acceptance remains pending. A stronger Scrivener PTY regression now
edits and autosaves a chapter-body document while the import is still
temporary, navigates to a scene, promotes the project, reopens both documents,
and compares the persistent scene count with the automatic import plan. The
synthetic and protected ArrowMaking workflows passed; private source checksums
were valid before and after. The reported false external-change conflict and
missing eleven scene rows from #38 still have not reproduced, and their root
cause is not established. This exercises a representative body row, not the
reported Introduction-specific interaction. Conflict detection remains
enabled. Issues #37, #38, #44, #46, #52, #53, #54 and #55 remain open for
further reproduction and human checks.
Next actionable development is the already-planned integration of Scrivener
per-format layouts and inclusion into persistent WIDE compile profiles, then
the remaining approved v1.0 backlog.

### #38 persistence reproduction follow-up — 26 November 2026

## Current checkpoint — Alpha UAT 30 and imported Scrivener profile fidelity, 26 November 2026

### Alpha UAT 30

Frozen Linux x86_64 release build from commit
`db7fec355569d6a76cc96057f820ba3f71fdf3a4` is available at
`test-builds/alpha-uat-30-db7fec3/`. Launch with
`cd test-builds/alpha-uat-30-db7fec3 && ./run.sh`. Its HOME, preferences,
projects and synthetic Scrivener fixtures are isolated in the bundle. The
checklist `test-builds/alpha-uat-30-db7fec3/UAT-CHECKLIST.md` focuses on staged
project creation/import, editing and compiling before Save, first Save/Save As,
unsaved close choices, crash recovery and Scrivener Trash/Project Notes/folder
classification. `SHA256SUMS` was generated and verified. No private manuscript
fixtures or generated publications are in the bundle. Human UAT is pending.
The isolated release executable was launched and exited through an 80×24 PTY
smoke check. The disposable projects were restored to their pristine template
state afterwards, and the bundle checksums were regenerated and verified.

### Imported Scrivener profile implementation in progress

The shared Compile IR now applies source `IncludeInCompile=No` to ordinary
manuscript entries in imported format assemblies. Scrivener layout
`Include Text=No` now suppresses only the corresponding Compile IR body while
preserving the configured title and the canonical editable text. The policy is
saved in the imported profile's `CompilePresentation`, keyed by stable assembly
unit IDs. Older serialized presentations default to no suppressed bodies.
Implementation details are in [Engineering Design v2.45
addendum](engineering-design-v2.45-addendum.md).

The new synthetic import-to-profile regression passes, including profile
artifact generation and confirmation that the ordinary project still contains
the editable source prose. `cargo fmt --all -- --check`, `git diff --check`,
workspace Clippy with `-D warnings`, and the full offline workspace suite
passed: 346 terminal unit tests, 3 author-workflow tests, 28 Linux PTYs (one
private-corpus PTY ignored), all other unit/integration tests, and doc tests.
The full run required the previously authorised loopback permission for the
local Ollama test.

A fresh production import/reopen/EPUB run of controlled book-03 is recorded
locally as `reports/profile-binding-20261126/`; source checksums were verified
before and after, 68/68 manuscript bodies and 12/12 research bodies matched
after import, and the generated EPUB passed EPUBCheck 4.2.6 with zero errors
and warnings. This run remains provisional. Compiling both imported profiles
exposed unresolved layout mappings for two Scrivener section types; the output
still includes internal Manuscript and Title Page headings. The report and
generated outputs contain private manuscript material and remain ignored and
local. This is concrete remaining #7/#53 work, not a fidelity pass.

## Current checkpoint — persistent working projects and deferred Save As, 26 November 2026

Design details: [Engineering Design v2.44 addendum](engineering-design-v2.44-addendum.md).


New projects and standalone Scrivener imports now open from WIDE-managed,
persistent staging storage. Authors can edit, autosave, navigate and compile
before choosing a permanent folder. The first explicit Save or Save As opens
the existing destination browser; it creates a validated independent copy,
then switches the open workspace to that copy. The original staged copy stays
available if saving fails. Linux uses `$XDG_DATA_HOME/writers-ide/staging`
(or `~/.local/share/writers-ide/staging`); macOS and Windows use their normal
per-user application-data locations. Staged directories are private on Unix.

Startup resumes staged projects after an abrupt exit. Save As writes a durable
promotion intent before copying; on restart WIDE verifies project identity
before cleaning up a duplicate staged copy. A missing destination clears the
intent and keeps the stage. An identity mismatch preserves both projects and
reports the conflict. New Project and import cancellation do not create a
permanent destination. Import remains separate from publication configuration.

The Scrivener automatic mapping also now propagates Trash exclusion to all
descendants, retains Project Notes roots as private research rather than
promoting them to manuscript sections, and does not flag normal empty
organizational folders as missing prose. The import PTY workflow exercises
source selection, default mapping, immediate editing, first Save As, reopen
and compilation. A separate PTY test simulates SIGKILL and verifies staged
work reopens; synthetic tests cover promotion recovery and identity conflicts.
The private real-project PTY command is:
`WIDE_PRIVATE_ARROWMAKING_PROJECT="$PWD/fixtures/back-catalogue/scrivener/ArrowMaking.scriv" cargo test --offline -p writers-ide-terminal --test pty_smoke protected_arrowmaking_project_imports_through_the_production_pty_without_source_changes -- --ignored --nocapture`.
Automated verification passed on the final working tree:

```text
cargo fmt --all -- --check
git diff --check
cargo clippy --offline --workspace --all-targets -- -D warnings
cargo test --offline --workspace
```

The workspace run passed (346 terminal unit tests,
3 author-workflow integration tests, 28 Linux PTY tests passed; 1 private-corpus
PTY is separately run and 1 PTY is intentionally ignored without its private
fixture). The protected ArrowMaking import/edit/compile PTY also passed with its
source fingerprint unchanged. Fixture checksum verification passed before and
after.

The same batch includes #61's locale-aware date/time insertion controls and
their menu listing. These are automated results only; #44, #46, #52 and #53
remain open for human acceptance.

## Current checkpoint — Scrivener layout selection in Publish, 26 November 2026

Imported Scrivener compile layouts are now selectable from the curated
Publish menu through **Compile with Imported Layout…**. The author chooses a
readable layout name, then uses the existing Save As browser to choose the
WIDE output format and destination. The selected profile is passed through the
shared Compile IR pipeline and the resulting artifact is written to the
chosen location. The status message confirms the layout and output path. The
terminal no longer requires a CLI command or a binder UUID for this workflow.

Regression coverage verifies layout selection, visible chooser controls,
format selection, output-file selection and generated manuscript content.
The real Scrivener import PTY test now continues through this Publish workflow.
It passes with the protected `ArrowMaking.scriv` source; a synthetic Scrivener
project also passes import → layout selection → DOCX compile in the production
terminal. Workspace format, Clippy (`-D warnings`) and tests passed on the
current working tree: 341 terminal unit tests, 3 author-workflow integration
tests, 27 PTY tests (1 ignored), plus the other workspace and documentation
tests. The run also verified private fixture checksums before and after.

This is implementation evidence, not publication acceptance. The expanded
corpus still needs per-format inspection to confirm that all Scrivener layout
constructs have an equivalent WIDE presentation, and the author must verify
that the Publish workflow is discoverable and produces acceptable output.
Issues #7, #53, #68 and #73 remain open for further fidelity work and human
UAT. Alpha UAT 29 is frozen at commit `79739f05faa2bd2a2a3dbc404b689ab703081488`
in `test-builds/alpha-uat-29-79739f0/`. Launch it with
`test-builds/alpha-uat-29-79739f0/run.sh`; isolated preferences and disposable
fiction, non-fiction and synthetic Scrivener fixtures are bundled. SHA-256
checks are in that directory's `SHA256SUMS`; bundle checksum verification and
both sample project validations passed. The bundle contains no private
regression corpus content.

### Scrivener profile follow-up — 26 November 2026

Fresh book-03 regression at `reports/alpha34-profile-test-20261126/` confirms
that the normal compile path preserves all 68 manuscript bodies and produces
an EPUB passing EPUBCheck 4.2.6 with zero errors and warnings. The imported
project offers two saved Scrivener profiles; compiling the source's selected
EPUB profile applies its selected matter and document inclusion settings.
The profile still reports two source section types without layout assignments,
and the independent extraction report identifies two research bodies without
destinations. Those remain unresolved; the successful compile is not a fidelity
pass.

That real-profile exercise also exposed a CLI failure when a project is opened
using a relative path: its project-relative output was joined to the relative
input path and rejected by absolute-path safety validation. The publisher now
joins project-relative output against its already canonical absolute project
root. A regression test compiles a Scrivener-style profile from a relative
project path and verifies both the generated Markdown and its absolute output
path. The profile's missing section mappings remain an open publication task.

Verification for the path fix: targeted story-app regression passed; formatting
and workspace Clippy with warnings denied passed. The first parallel workspace
run hit a transient `ETXTBSY` while starting a temporary Pandoc mock; that test
passed in isolation, and the complete workspace suite passed on a serial rerun
(`--test-threads=1`), including 351 terminal unit tests, 3 author-workflow
tests, and 29 production PTYs (one protected-corpus PTY ignored by default).

## Current checkpoint — selected Scrivener matter import safety, 26 November 2026

Selected Scrivener front- and back-matter documents are now classified as
typed WIDE content units instead of falling through the `unknown` binder area
to Research. They remain editable in the project and are excluded from the
ordinary compile by default, preventing alternative edition matter from
leaking into a publication. The terminal import-mapping chooser exposes both
destination types. When multiple Scrivener formats assign conflicting front
or back roles to the same source document, the import plan leaves that item
unmapped for an explicit author decision.

Synthetic importer and application tests cover typed mapping, conflicting
roles, persisted prose and default compile exclusion. Verification passed:
`cargo fmt --all -- --check`, workspace Clippy with warnings denied, and the
full offline workspace suite with loopback permission for the existing local
Ollama test (339 terminal unit tests, 3 author-workflow tests and 26 PTY
tests, plus all other crate, integration and doc tests).

The fresh real-manuscript run is
`reports/scrivener-matter-compile-20261126/`; generated projects and EPUBs are
under `generated/scrivener-matter-compile-20261126/`. All current source
fingerprints were unchanged, manuscript bodies survived exactly (39/39,
36/36, 68/68), research bodies survived exactly (6/6, 6/6, 12/12), and all
three generated EPUBs passed EPUBCheck 4.2.6 with zero errors and warnings.
The run remains provisional and all three imports report incomplete; the
historical comparisons remain discrepant. Fixture checksums passed before and
after the run.

This does not complete the next publication task. Per-format layout proposals
are inspectable, but source-format inclusion overrides and selected matter are
not yet bound to named WIDE edition assemblies/configurations. The imported
matter is intentionally excluded until an author chooses it. Do not claim
publication fidelity or close #7, #53, #68 or #73; their latest comments still
require full source-format-to-edition integration and human publication UAT.
The next implementation step is to connect each reviewed Scrivener source
format to a persistent, user-selectable WIDE assembly/profile, applying its
per-document inclusion and matter ordering in the shared Compile IR without
changing canonical project inclusion or prose.

The GitHub issue register currently has 72 open v1.0 issues; #75 remains
outside the feature freeze. Latest issue bodies and the latest available
comments were refreshed on 26 November. Continue with the P0/data-integrity
and author-workflow priority order after the Scrivener profile integration.

## Current checkpoint — terminal offline thesaurus workflow, 26 November 2026

The offline MyThes foundation is now reachable as Review → Thesaurus. The
terminal prompts for a word, selects a locally installed dataset based on the
project language (or `WIDE_THESAURUS_DATA`), and displays read-only results in
the integrated Reading workspace. British English looks for `en_GB`, then
Australian and US English with a visible fallback notice. The implementation
does not call a network service or change manuscript content. A Linux PTY
regression exercises the menu, prompt, local lookup results and clean exit;
targeted terminal unit coverage verifies menu registration and locale selection.

This is still partial #33 work: dictionary definitions, broader locale filename
discovery and full author acceptance criteria remain. `cargo fmt --all -- --check`,
workspace Clippy with warnings denied, and the complete offline
workspace suite passed for this checkpoint. The suite included 339 terminal
unit tests, 3 author-workflow tests and 26 Linux PTY tests. The thesaurus only
supports locally available MyThes-compatible synonym data; human menu and
authoring acceptance remains outstanding.

## Current checkpoint — offline MyThes lookup foundation, 26 November 2026

Issue #33 now has an optional offline MyThes-compatible data reader in
`story-analysis` and a developer CLI lookup command:
`writers-ide thesaurus <local-MyThes-data.dat> <word>`. It parses senses,
parts of speech and synonyms, validates record counts where the source format
provides them, and decodes the encoding declared in the data file. No runtime
service or network call is used. The command was exercised against the
installed English US UTF-8 and Australian ISO-8859-1 datasets. Synthetic tests
cover lookup, multiple senses, case-insensitive terms, legacy encoding and
malformed files.

The author-facing lookup is documented in the newer checkpoint above. There is
no bundled dictionary data or dictionary-definition source; continue #33 after
this foundation and retain en-GB as the project language default.

## Current checkpoint — explicit Scrivener layout translation, 26 November 2026

Added an application-level translation from one selected Scrivener compile
format to WIDE's existing compile heading/separator controls. Translation uses
the import plan's explicit Section/Chapter/Scene assignments and project-local
section-type and layout IDs; it never classifies documents from their titles.
Unmapped layouts, conflicting heading policies, unsupported separator kinds,
layout title/body prefixes or suffixes, body-text suppression, and Scrivener
front/back-matter defaults are surfaced as warnings rather than silently
discarded or guessed. A synthetic application test verifies chapter and scene
heading suppression, a custom scene separator, unchanged source titles, and
warnings for an unmapped section type.

The translation is now exposed in `inspect-scrivener`, the import-plan preview
and the final Scrivener import report, so authors and testers can inspect a
proposal for every source format. This is still not completion of Scrivener
profile integration: proposals are not persisted as named WIDE edition
recipes, format-level body inclusion and front/back matter are not yet applied
to the shared Compile IR, and the terminal does not yet offer a profile
creation workflow. Issues #7, #53, #68 and #73 remain open.

Verification after the CLI exposure: `cargo fmt --all -- --check`, workspace
Clippy with warnings denied, and `cargo test --offline --workspace --
--test-threads=1` passed. The full run included 338 terminal unit tests, 3
author-workflow integration tests, 25 Linux PTY tests, all crate and CLI tests,
and all doc tests. The current source tree also contains unrelated user-owned
changes in `.gitignore`, `README_TMP.md`, `UAT/` and `tools/__pycache__`; do not
stage those paths.

This is the handover note for ongoing implementation. GitHub issues remain the
authoritative source for approved requirements and human UAT findings.

## Current checkpoint — expanded-corpus RTF and EPUB resource regressions, 26 November 2026

The expanded local corpus was used to target `fixtures/back-catalogue/scrivener/BowString.scriv`, which contains a real 8-row, 2-column RTF table and embedded illustrations. Its best automated publication match is `fixtures/back-catalogue/epub/How_To_Make_a_Bowstring.epub`; the relationship remains an **unconfirmed candidate**, not an asserted edition match.

This run exposed and repaired three general defects:

- Relative project resource roots were passed to Pandoc before the process changed into its temporary render directory. Images were left as unresolved EPUB references. The renderer now canonicalises the root before launching subprocesses; a synthetic relative-root EPUB test verifies image packaging.
- Scrivener RTF table row and cell controls were treated as ordinary formatting. Simple rectangular tables are now represented as Markdown tables at extraction time. A synthetic 2×2 RTF table test verifies row and cell preservation.
- Scrivener list indentation after list markers could be interpreted as a nested Markdown code block. RTF alignment whitespace following the list marker is now removed while preserving the list body; a synthetic regression test covers the nested-code failure.

`tools/expanded_scrivener_regression.py` now provides a repeatable one-project
extension of the controlled regression harness. It requires a reviewed mapping,
uses only the production import and compile CLI, fingerprints the fixture tree,
and writes a machine-readable source-fidelity and full EPUB differential report
to ignored local directories. Usage is documented in
`docs/REAL_MANUSCRIPT_REGRESSION.md`.

A fresh production import, save/reopen and EPUB compile for BowString is at:

- Project: `generated/back-catalogue-targeted-20261126/BowString-WIDE-repaired-import/`
- EPUB: `generated/back-catalogue-targeted-20261126/BowString-WIDE-repaired.epub`
- Latest harness EPUB: `generated/back-catalogue-targeted/bowstring-harness-20261126b/publication.epub`
- Local comparison report (contains manuscript-derived material): `reports/back-catalogue-targeted-20261126/bowstring-structural-comparison.json`
- Detailed differential report: `reports/back-catalogue-targeted/bowstring-harness-20261126b/summary.json`
- Import inventory and mapping: `reports/back-catalogue-targeted-20261126/`

The repaired EPUB preserves 11 image placements backed by 9 unique embedded assets, 8 table rows/16 cells, and has zero `pre`/`code` blocks. EPUBCheck 4.2.6 reports zero errors and warnings. The candidate historical EPUB has 8 rows/16 cells and 11 image placements, but its pairing with the Scrivener project is unconfirmed; the detailed local comparison records 23 changed paragraph regions, character evidence, CSS, metadata and navigation differences. The current source bodies are exact in the imported project (20/20), ruling out extraction or persistence for those mapped bodies; compile selection/layout and historical revision remain unresolved. These differences are investigation leads, not automatic WIDE defect classifications. Publication acceptance remains provisional.

The original three controlled books were then run through the production full regression harness at `reports/expanded-corpus-bowstring-fix-20261126/`; their EPUBs are in `generated/expanded-corpus-bowstring-fix-20261126/`. Source checksums and fingerprints remained unchanged; imported manuscript-body verification was exact for 39/39, 36/36 and 68/68 bodies after persistence/reopen. Each generated EPUB passed EPUBCheck 4.2.6 with zero errors and warnings. All three import reports remain incomplete, and the run remains provisional pending discrepancy triage and human publication review.

Targeted verification completed: RTF table extraction, RTF list-indentation regression, RTF Unicode fallback regression, relative-root EPUB image packaging, and the existing renderer artifact test passed. All 21 Python tooling tests passed. Workspace `cargo fmt --all -- --check`, `cargo clippy --offline --workspace --all-targets -- -D warnings`, and the full offline workspace suite passed after retrying the localhost-only Ollama test with the previously authorised socket permission: 338 terminal tests, 3 author-workflow tests, 24 Linux PTY tests, and all other workspace unit, integration and doc tests. The controlled regression run preceded only the additional warning for unsupported merged/nested RTF tables; table conversion and list whitespace code were included in that run. Fixture checksums passed before and after the regression runs. No candidate reference match has been promoted to confirmed.

## Current checkpoint — Scrivener compile variables, 26 November 2026

Scrivener project metadata is now carried into new standalone imports when it
is explicitly present in the source inventory. Project title metadata is used
as the suggested import title unless the author supplies a title; available
author, language, genre and synopsis fields are also retained. Missing author
data remains empty, and an invalid or absent source language falls back to the
configured writing language. Importing into an existing project does not
replace its metadata.

The shared Compile IR renderer now resolves the supported Scrivener variables
`<$PROJECTTITLE>`, `<$TITLE>`, `<$FULLNAME>`, `<$AUTHOR>` and sequential
`<$n>`/`<$N>` without changing canonical manuscript text. Unresolved supported
variables and unsupported variables produce source-mapped diagnostics. The
current implementation does not yet recover every Scrivener format-specific
variable or numbering rule. In particular, the current Les Retraités-Pirates
output still exposes structural binder headings (`Manuscript`, sections,
ellipsis chapter placeholders and event headings); resolving variables does
not complete the Scrivener compile-layout mapping in #7/#53/#73.

Fresh production import/reopen/compile run on the working tree:

- Reports: `reports/compile-vars-full-20261126/`
- Projects and EPUBs: `generated/compile-vars-full-20261126/`
- EPUBs: `generated/compile-vars-full-20261126/book-01.epub`,
  `generated/compile-vars-full-20261126/book-02.epub`,
  `generated/compile-vars-full-20261126/book-03.epub`
- All three generated EPUBs pass EPUBCheck 4.2.6 with zero errors and warnings.
- Source body text is exact after persistence/reopen: book-01 39/39 manuscript
  and 6/6 research items; book-02 36/36 and 6/6; book-03 68/68 and 12/12.
- All three source fingerprints are unchanged. Import remains marked
  incomplete for each project; no publication fidelity acceptance is claimed.
- Historical EPUB comparison remains materially different (719/79,
  1040/156 and 1657/1568 missing/additional token instances respectively).
  These are investigation leads, not a classification or acceptance metric.
- The generated book-02 retains all 44 inventoried images; the run also reports
  the existing content/navigation differences for continued investigation.
- Fixture checksums passed before and after the complete run.

Verification for the compile-variable batch: `cargo fmt --all -- --check`,
`cargo clippy --offline --workspace --all-targets -- -D warnings`,
`cargo test --offline --workspace -- --test-threads=1`, and
`python3 -m unittest discover -s tools -v` all passed. The workspace suite
included 337 terminal unit tests, 3 author-workflow integration tests and 24
Linux PTY tests. The Ollama localhost-only test required the previously
authorised loopback socket permission. This automated evidence does not
replace human UAT; #7/#53/#73/#44 remain open for acceptance.

The differential harness now includes source-body evidence in each detailed
paragraph discrepancy. For an imported project, compile-only comparisons also
recheck extracted Scrivener body hashes against the persisted project. Reports
state which pipeline stages are supported or ruled out by those checks, instead
of labeling every difference with the same generic cause. They also enumerate
added/removed CSS declarations and font settings and field-level metadata
differences. This narrows investigation; it does not infer that a historical
edition difference is a WIDE defect or fully render the browser CSS cascade.
All 21 Python tooling tests pass.

An exact-commit compile-only rerun of the three imported projects is at
`reports/diff-stage-20261126/`; its latest EPUBs for local visual review are:

- `generated/diff-stage-20261126/book-01.epub`
- `generated/diff-stage-20261126/book-02.epub`
- `generated/diff-stage-20261126/book-03.epub`

The rerun verified 39/39, 36/36 and 68/68 manuscript bodies against their
persisted source bodies, with zero missing or changed destinations. Each
generated EPUB passed EPUBCheck with zero errors and warnings. Material
paragraph, typography, metadata, heading, navigation and inclusion differences
remain in the local reports. Fixture checksums passed. This comparator
instrumentation batch does not change generated publication content and does
not constitute human acceptance.

## Current checkpoint — 26 November 2026

The author expanded the local private corpus under `fixtures/back-catalogue/`.
The latest inventory is
`reports/back-catalogue-20261126-expanded-v4/manifest.json`, generated by
commit `7720ed9`. It re-inspected all 26 Scrivener manifests (including one
nested project), 45 publication candidates and two supporting image assets;
there were no inspection failures. The matcher returned candidate rankings,
not confirmed edition links. The three controlled projects have exact
normalized extracted-text counterparts in the expanded corpus; their source
tree fingerprints are separately recorded. Similarity leads among related
archery manuscripts are not proof of revision lineage. The protected fixture
checksum manifest passed before and after inventory.

The regression reader previously lost paragraph-level evidence when a
historical EPUB chapter was not well-formed XML. Commit `e4ac09e` adds a
tolerant HTML recovery pass for analysis while retaining each XML parse error
as a reported defect. This does not repair or rewrite the reference EPUB. The
same report now records per-paragraph character edits, UTF-8 source ranges,
and missing/additional Unicode codepoints with names. All 19 Python tooling
tests pass. Exact-commit compile-only comparison from the persisted imports is
`reports/e4ac09e-exact-diff/`; generated EPUBs are under
`generated/e4ac09e-exact-diff/`. All three generated EPUBs pass EPUBCheck
4.2.6 with zero errors and warnings. The historical references remain
separately reported with error counts 2/2/0. The reader recovered paragraph
structure from 16, 13 and 26 malformed reference XHTML documents, exposing
paragraph totals 1298/979, 648/279 and 1813/1284 (reference/generated). These
differences are not yet classified as source revision, compile settings or
WIDE defects; use current Scrivener source, import reports and compile settings
to resolve them. The comparison remains provisional and requires human
publication acceptance.

The fresh import/full run at `reports/7720ed9-full-diff/` used commit
`7720ed9` before the tolerant comparison-reader change. It preserved every
checked manuscript body (39/39, 36/36, 68/68) and research body (6/6, 6/6,
12/12) exactly across import and reopen, and all Scrivener source fingerprints
remained unchanged. The exact-commit compile-only run at `e4ac09e` used those
persisted projects. It adds publication comparisons, not a fresh import.

The inventory harness now distinguishes publication candidates from image
assets and records binder depth and nested Scrivener projects. Its local
manifest at `reports/back-catalogue-20261126-expanded-v2/manifest.json`
contains 26 inspectable `.scrivx` projects, 45 candidate publication documents
and 2 supporting image assets. One manifest is nested within another project.
The 26 includes the three controlled Scrivener fixtures. Creator tags are
source metadata hints, not verified desktop-version compatibility. Match
rankings and related-project similarities are unconfirmed leads; zero exact
normalized-text duplicate groups were found. The originals passed
`fixtures/SHA256SUMS` before and after inventory. No private data is tracked.

Targeted testing with an explicit local mapping (not an author-approved
publication layout) found a compiler defect not present in the three
controlled manuscripts: repeated
structural and manuscript heading titles could be emitted with duplicate
XHTML IDs, causing EPUBCheck failures and invalid navigation. The shared
Pandoc path now adds deterministic, distinct heading IDs derived from Compile
IR source identities for HTML-family output only. Plain Markdown and TXT
remain unchanged. The repeated-title synthetic EPUB test passes. The local
renderer smoke-test output (not a fidelity-approved publication)
`generated/back-catalogue-adderand-anchor-fix-20261126/Adderand.epub` passes
EPUBCheck 4.2.6 with zero errors and warnings, and each XHTML document has
unique IDs. The explicit test mapping is retained in local reports and does
not establish the right compile layout for that project. The earlier,
intentionally retained failing artifact is
`generated/back-catalogue-adderand-20261126/Adderand.epub`; do not treat it as
the corrected output.

The controlled fresh import/reopen/compile regression at
`generated/back-catalogue-anchor-control-20261126/` preserved 39/39, 36/36 and
68/68 manuscript bodies plus 6/6, 6/6 and 12/12 research bodies. All three
Scrivener source fingerprints were unchanged and all generated EPUBs passed
EPUBCheck 4.2.6 with zero errors or warnings. Its differential reports are
under `reports/back-catalogue-anchor-control-20261126/`; these results were
produced from the working tree immediately before the renderer fix was
committed. An exact-commit compile-only rerun at
`reports/e2dd238-controlled-recompile-20261126/` used `e2dd2387bf77bd47485c0ec81dce3cce43b60176` and confirmed all three source fingerprints unchanged and all generated EPUBs EPUBCheck-clean. Publication fidelity remains provisional: each historical EPUB comparison still has paragraph-level differences, import previews still report incomplete mappings, and human UAT has not passed.

Latest controlled generated EPUBs for local inspection (not human-accepted):

- `generated/e2dd238-controlled-recompile-20261126/book-01.epub`
- `generated/e2dd238-controlled-recompile-20261126/book-02.epub`
- `generated/e2dd238-controlled-recompile-20261126/book-03.epub`

The expanded-corpus DOCX candidate also produced a detailed local report at
`reports/back-catalogue-20261126-expanded/adderand-docx-diff-detailed.json`.
RTF-extracted canonical text and persisted scene text matched exactly. After
excluding the generated metadata title and two structural headings, the 205
source paragraphs and generated DOCX body paragraphs match exactly in order
and content (NFC plus whitespace normalization; boundaries retained). The
historical DOCX has 417 paragraphs (204 non-empty); it differs from the
current source in 30 paragraph-change regions. The source revision and
historical formatting/spacing differences remain unresolved; they are not
evidence of WIDE body corruption. This candidate is not an author-approved
edition or a human publication acceptance result.

For the renderer/inventory batch, `cargo fmt --all -- --check`, workspace
Clippy with `-D warnings`, all 16 Python tooling tests, and the full offline
workspace suite passed. The workspace suite included 337 terminal unit tests,
3 author-workflow tests and 24 Linux PTY tests, plus all crate, integration
and documentation tests. The Ollama localhost-only test ran under the
previously authorised local-socket permission. Fixture checksums passed after
both the expanded inventory and the complete controlled regression.

GitHub open issues and recent comments were refreshed using the REST API at
this checkpoint. #7, #53 and #73 carry current compile/import/publishing
requirements; #15, #33, #44, #67 and #68 remain open with the approved
diagnostic, acceptance, assets and outliner updates. #75 is outside the v1.0
feature freeze. Continue the v1.0 backlog; do not begin v2.0 work.

## Current checkpoint — 25 November 2026

The first-run Guided Tour navigation defect has a verified implementation
regression. While the tutorial is on its Save step, editor input remains
available after the first verified character; Help-menu arrow navigation can
reach **Resume Tutorial**; and the visible instruction and paused footer now
give the exact `Help > Resume Tutorial` route. A Linux PTY workflow exercised
first launch, lesson navigation, typing and saving in the disposable sample
project, pausing, resuming through Help, advancing to lesson 2, pausing and
resuming there, then exiting. It verified the saved sentence after reopening
the isolated sample project and verified the author's original project stayed
scene-free. This automated evidence does not replace human UAT for #41/#59.

Verification for this checkpoint: `cargo fmt --all -- --check`,
`cargo clippy --offline --workspace --all-targets -- -D warnings`, and
`cargo test --offline --workspace -- --test-threads=1` all passed. The full
workspace run included 336 terminal unit tests, 3 author-workflow integration
tests, 22 Linux PTY tests, and all other workspace unit, integration and
documentation tests. The first-run tutorial PTY journey passed. Keep #41 open
for author verification; continue with the next highest-priority open v1.0
repair after this batch is pushed.

A second outliner repair adds Edit > Rename Selected Section or Chapter. The
field starts with the current heading, Ctrl+A replaces it, Enter persists the
new name, and Esc cancels. Storage tests confirm stable node identity, parent,
position, and dependent scene placement; a Linux PTY journey renamed a chapter,
exited, reopened the project, and verified the heading and unchanged prose.
`cargo fmt --all -- --check` and workspace Clippy passed. The complete
`cargo test --workspace --offline` initially hit the sandbox restriction on the
Ollama crate's localhost-only test socket; rerunning with the previously
authorised socket permission passed, including 337 terminal unit tests, 3 author
workflow tests, and 24 Linux PTY tests.

The latest human publication UAT reports material EPUB fidelity failure despite
EPUBCheck passing. The new priority is to trace RTF decoding corruption from
Scrivener extraction through generated XHTML and fix private-planning-material
leaks in the shared Compile IR. Treat the current Scrivener source as authoritative;
historical EPUBs are comparison evidence, not exact text baselines. Before making
changes, refresh issues #7, #35, #44, #53, and #73 and verify fixture checksums.
Keep all manuscript-bearing output and detailed reports local.

The 25 November follow-up audit found that binder `IncludeInCompile` was being
read from recursively flattened metadata. A folder could therefore inherit a
child's flag. Import inventory now reads each item's own metadata and records
its `SectionType` separately. It also inventories project publication metadata,
content scope, format-level section layout mappings and default front/back
matter switches from `Settings/compile.xml`. Synthetic regression coverage
verifies parent and child flags remain independent. The private inspect-only
run `reports/20261125T224346Z/` read all 70/64/118 binder items, recovered the
available project metadata and two compile format records per project, and left
fixture checksums unchanged. This is an inventory correction only: these
source compile rules are not yet applied to the shared Compile IR, WIDE
publication profiles, or semantic document presentation. Publication privacy
and fidelity therefore remain failed acceptance gates.

The follow-up outliner repair separates scene-title editing from save-conflict
review, which previously shared the same key-input mode. Scene > Rename now
opens a focused field prefilled with the current title; Ctrl+A clears it,
Enter saves, and Esc cancels. A Linux PTY test navigates from the editor back
to Outline, opens the Scene menu, renames the selected scene, exits, and
reopens the project to verify the title persisted while manuscript prose stayed
unchanged. Formatting, workspace Clippy, the full workspace tests, and all 23
Linux PTY tests passed for this batch. This fixes rename input only; the
author-approved single unified outliner and metadata inspector remain
outstanding in #55/#68 and still require human UAT.

The root README is now an author-facing alpha introduction. Supporting
documents are [Getting Started](GETTING_STARTED.md), the [developer guide](DEVELOPMENT.md)
and the [CLI reference](CLI.md). The README screenshots were captured from the
running terminal application in a PTY using only the synthetic “The Lantern
House” demonstration project. `README_TMP.md` remains the supplied, untracked
draft and must not be staged. The author has also requested a later docs-folder
consolidation; schedule it after higher-priority reliability, editing, import
and publishing work, and audit references before removing any documents.

Independent verification tools checked on this host:

- EPUBCheck 4.2.6; Aspell 0.60.8.1; Hunspell 1.7.2.
- Hunspell dictionaries: British and American English, French, Italian,
  German, Spanish, Portuguese and Russian. Aspell dictionaries include
  English, French and Italian.
- qpdf 11.9.0; Poppler utilities 24.02.0; SQLite CLI 3.45.1; libxml2/xmllint
  2.9.14; unzip 6.00.
- cargo-audit 0.23.0; cargo-deny 0.22.1; cargo-machete 0.10.1;
  cargo-llvm-cov 0.9.2.

Availability does not mean every audit has passed. These are optional
development checks, not runtime dependencies. The EPUBCheck wrapper at
`/usr/bin/epubcheck` fails under the restricted shell, but the installed JAR at
`/usr/share/java/epubcheck.jar` runs successfully through Java.

The latest completed real-manuscript run is
`reports/list-marker-all-books-20261125/` (projects and publications under the
matching `generated/` directory). It used the production importer, persistence,
reopen and compiler based on `a21dc27a3b51599076ccbace486ea5946529520b` with
uncommitted importer/harness changes. Fixture checksums passed after testing.
Manuscript bodies survived persistence exactly: 44/44, 41/41 and 76/76;
research bodies survived 1/1, 1/1 and 4/4. All three Scrivener source
fingerprints were unchanged and SQLite integrity checks returned `ok`. The RTF
list-marker fix restored the affected book's measured list items from 36 to 45.
All generated EPUBs had zero EPUBCheck errors and warnings; historical
references had 2/2/0 errors. A compile-only rerun of all three persisted
projects is at `reports/list-marker-compile-correct-status-rerun-20261125/`.
The full-run JSON acceptance wording was stale, so use the compile-only report
for validator status. Neither report establishes fidelity acceptance: source
compile inclusion mappings and material text/structure differences remain
unresolved, and human publication review is outstanding. See
[the regression guide](REAL_MANUSCRIPT_REGRESSION.md) for exact details.

Targeted Rust importer tests (23), the importer integration test (1), the
synthetic Python regression tests (6), `cargo fmt --all -- --check`, workspace
Clippy with warnings denied, and the full workspace suite passed after the RTF
list repair and unused dependency cleanup. The latest full workspace run
included 334 terminal unit tests, 3 end-to-end author workflows, 21 PTY tests,
and all workspace unit/integration/doc tests. The Ollama loopback test passed
with the previously authorised local socket permission. The PTY suite also
confirmed that Previous Position with empty history leaves the app running;
#62 remains open for human UAT, not because implementation is unverified by
automation.

`cargo audit` completed after fetching a local RustSec database (1,568
advisories) and reported 26 vulnerabilities plus 10 allowed warnings in the
lockfile. Relevant dependency paths include `rusqlite`/`libsqlite3-sys`,
`url`, `zip` and `zstd`; the concrete advisory list should be reviewed before a
release. No automatic dependency upgrades were made. `cargo deny check` could
not download all locked platform-specific crate metadata in the restricted
environment. `cargo-machete` initially found two unused direct dependencies;
both were removed, and a repeat check passed. `cargo llvm-cov` could not run
because `llvm-tools-preview` is not installed and rustup could not write or
download it here. Do not claim dependency-policy or coverage checks passed.

Next: finish source compile-section mapping and accurate inclusion semantics,
compare the semantic imports/publications against the current source rather
than assuming historical EPUB equality, then continue the highest-priority
open v1.0 issue. The feature freeze remains active. Documentation-folder
consolidation remains queued behind the reliability, editing, import and
publication priorities.

## Priorities

1. Protect manuscript data and fix regressions that block ordinary writing.
2. Consolidate Outline and Scene Cards into the one hierarchical outliner
   approved in #55, coordinated with #20 and #68.
3. Continue the terminal word processor work in #61 and the remaining UAT
   workflow corrections under #44.
4. Complete import, publishing, recovery and other approved work in dependency
   order. The feature freeze in #44 remains in force.

## Recent verified commits

- `66be93e` — preserve Scrivener RTF hyperlinks during import.
- `1d2e165` — structural removal Undo/Redo outside the manuscript editor.
- `4519221` — Tools > Writing Statistics opens the author-facing dashboard.
- `97b8878` — safe sentence deletion and visible editor caret after selection.

All three commits are pushed to `origin/master`.

## Current editor regression work

Commit `97b8878` addresses UAT-19 and UAT-20 in #61:

- Plain arrow navigation clears Select All while preserving editor focus and
  displays the insertion point without changing manuscript content.
- Ambiguous unpunctuated multiline Delete Sentence falls back to the current
  line; a punctuated sentence on its own line removes only that sentence line.
- Both deletion paths use the existing undoable source-range replacement.

The full workspace suite passed for the latest batch: terminal unit tests
333/333, author workflows 3/3 and serialized Linux PTY tests 20/20, along with
the workspace crate and doc tests. Workspace Clippy with `-D warnings`,
formatting and `git diff --check` passed.

## Current architectural finding

GitHub #55 was amended on 25 November to require one author-facing outliner,
with optional card/table presentations sharing canonical selection and order.
The View menu now exposes Scene Cards as a presentation of Outline; switching
between tree and cards preserves chapter/scene selection and does not add a
second navigation-history or Tab destination. The Scene menu, inclusion toggle,
scene creation, metadata edits and scene movement now work from the tree.
Insert > New Chapter from the tree creates an empty sibling/child at the
selected structural boundary, refreshes immediately, and selects the new node;
the fresh-project PTY workflow now verifies this. The Removed Scenes flow
returns to the original outliner presentation and selection. The underlying
`Workspace::Cards` renderer remains a separate projection, so this is an
integration step, not completion of #55. Next is consolidating the hierarchy
and metadata inspector around the unified outline while preserving
Included/Excluded and Unplaced distinctions, stable records, recovery and
compile behaviour.

## Latest outliner and real-manuscript work

The terminal outline now treats Enter on a section/chapter as “open its first
manuscript document”: direct prose is preferred by outline order, otherwise the
first descendant document is opened. Empty headings open an empty manuscript
context with a useful creation hint. Returning from the editor restores the
selected scene or prose document. Space expands/collapses headings and toggles
a scene between Included and Excluded; Ctrl+Space remains available for
multi-selection. The card renderer is reached from View as another Outline
presentation, with shared selection, actions and return context. The metadata
inspector and full structural integration remain outstanding; #55 is open for
human UAT.

Verified for this batch: formatting, workspace Clippy with warnings denied,
the complete workspace tests (335 terminal unit tests, 3 author workflows,
21 PTY tests, and all other workspace unit/integration/doc tests), and real PTY
menu, empty chapter creation, scene creation, removal, structural undo and
outliner presentation checks passed. The Ollama loopback unit test required the
previously authorised local socket permission.

The #56 rendering regression now exercises an actual PTY transition from
manuscript prose to an imported synthetic reference and back, checking that
neither view leaks text into the other and that both remain contiguous through
80×24 and 201×60 resizes. It also verifies the reference source remains
unchanged and the manuscript bytes survive reopen. The historical scattered-
glyph screenshot still has not been reproduced; this is added regression
coverage, not a proven root-cause fix. #56 remains open for human verification.

The #58 shortcut-precedence fix now also has a real-PTY regression in the same
smoke workflow. It sends the visible File-menu `n` mnemonic and the terminal
Ctrl+N byte, confirms each opens New Project, cancels both dialogues, and
checks that the manuscript screen remains active and unchanged. The focused
Linux PTY test passed; human verification of terminal/key-delivery variants
remains outstanding.

Private real Scrivener regression fixtures were checked read-only on 2026-11-25.
`(cd fixtures && sha256sum --quiet -c SHA256SUMS)` passed before and after each
run. Git tracks no files under `fixtures/`, `generated/`, `reports/` or
`baselines/`; the four root-relative exclusions are present. The three projects
use Scrivener 3.1.5.1 Windows manifests (manifest revision 2.0): book 01 has 70
binder items and RTF/PDF assets; book 02 has 64 items, nested structure and 44
embedded RTF picture groups; book 03 has 118 items and RTF/plain-text assets.
EPUBCheck is installed as `/usr/share/java/epubcheck.jar` (v4.2.6) and is invoked
with Java because the `/usr/bin/epubcheck` wrapper cannot find its interpreter
inside the restricted shell. Calibre and Pandoc are also present.

The private production-pipeline harness is `tools/real_manuscript_regression.py`.
It defaults to repository-relative fixtures and writes all project copies,
publications and content-bearing reports under ignored `generated/` and
`reports/`. Commands:

```sh
python3 tools/real_manuscript_regression.py --phase inspect
python3 tools/real_manuscript_regression.py --book book-02 --phase import
python3 tools/real_manuscript_regression.py --phase compile \
  --project-root generated/IMPORT_RUN_ID
python3 tools/real_manuscript_regression.py --phase full
```

Latest complete three-book run: `reports/clean-commit-d3381a4/`, with generated
projects and EPUBs under `generated/clean-commit-d3381a4/`. It used the
production importer/storage/compiler and reopened projects before compilation.
The tested source revision is `d3381a462e9a103f86701c69333838e00e524ab5`; the
harness marked the tree dirty because user-owned `.gitignore`, `README_TMP.md`
and `UAT/` files were present, while application sources matched the commit.
A local provisional result is preserved at
`baselines/provisional-d3381a4/`; the earlier provisional run remains in
`baselines/provisional-9c5c887/`. Neither is an accepted publishing baseline.

For all three books, extracted manuscript bodies survived persistence/reopen
(44/44, 41/41 and 76/76), research bodies survived (1/1, 1/1 and 4/4), Trash
bodies were excluded, and fixture fingerprints matched before/after. All
imports remain incomplete due to unresolved warnings/items. These checks
establish extraction-to-storage consistency, not complete fidelity.

The RTF image import repair now preserves all 44 reference illustration payloads
byte-for-byte for the illustrated non-fiction book; its generated EPUB has 44
images and zero broken references. A separate non-fiction source contains two
images absent from its historical reference publication; this is unresolved and
may reflect a source/revision/compile difference. EPUBCheck was unavailable for
this historical run; later runs validated generated EPUBs with the installed
EPUBCheck JAR, as recorded above.

The next importer correction preserves safe Scrivener RTF hyperlink fields as
Markdown links, retains visible text while omitting unsafe destinations, and
reports unsupported targets. Synthetic importer tests cover a safe web link and
a rejected `javascript:` URI. The three-book production run at
`reports/hyperlink-before-commit-20261125/` confirmed the source bodies remain
exact after persistence/reopen (44/44, 41/41, 76/76), all source fingerprints
remain unchanged, and generated publications contain 63, 170 and 63 links
respectively, with zero broken internal links. Historical references contain
45, 149 and 26 links. Those count differences remain unresolved: the generated
links correspond to non-Trash source RTF fields, but the reference EPUBs are
historical outputs and source/compile settings may differ. Text, paragraph and
navigation differences also remain substantial; no publication acceptance is
claimed. Reference/generated paragraph counts are 1298/358, 648/408 and
1813/1430. The current fixtures have zero reference table rows, so they do not
validate table preservation. Next: investigate remaining text, paragraph,
navigation, image-scope and historical-link differences, then run a standards
validator and continue the other open v1.0 requirements.

The user supplied `README_TMP.md` as the draft for an author-facing product
landing page. It remains queued in documentation/release preparation after the
current high-priority import/publication regression; audit its capability
claims, licence, links, developer documentation and genuine synthetic-content
screenshots before replacing the root README.

The post-commit three-book regression for `66be93e307489f53f1d5368290c1c040c0b962d8`
is stored locally in `reports/clean-commit-66be93e/`; a provisional local copy is
in `baselines/provisional-66be93e/`. The run completed and fixture checksums
passed. Source-body persistence was exact for manuscript bodies (44/44, 41/41,
76/76) and research bodies (1/1, 1/1, 4/4), and all three source fingerprints
were unchanged. Generated EPUBs contain 63, 170 and 63 links, with zero broken
internal links; references contain 45, 149 and 26. Generated/reference image
counts are 2/0, 44/44 and 0/0; all generated references resolve. Text sequence
similarities remain 0.951104, 0.872523 and 0.909124; paragraph counts remain
1298/358, 648/408 and 1813/1430. Imports are incomplete. EPUBCheck was not run
for this historical baseline; later validation results are recorded above.
These results are provisional, not fidelity acceptance. The earlier note about
pending GitHub comments is superseded by subsequent REST updates.

The user also provided `README_TMP.md` for replacing the product README. This is
queued in documentation/release preparation after current high-priority import
and publication regressions; it must be capability-audited, preserve accurate
engineering guidance in developer docs, verify the licence and use only genuine
screenshots made with synthetic content.

## Latest publication work checkpoint — 25 November 2026

Human Calibre UAT rejected the recent EPUBs for fidelity despite successful
EPUBCheck validation. Commit `5de1f5e` fixed RTF `\\uN` fallback parsing and
made content outside recognised Draft/Research/Trash containers private by
default. Commit `c2adcbb1490b956f313c2ae88bb34501227316b2` then fixed
per-binder-item metadata scoping and added inventory of project metadata,
`SectionType`, compile scope, format layout mappings and front/back matter
switches. These source compile settings are not yet applied to WIDE's shared
Compile IR or named publication profiles. Do not claim publication acceptance:
chapter numbering, hidden structural headings, scene separators, variables and
alternative publication matter remain incomplete.

The latest exact-commit local EPUB set, for provisional Calibre review, is:

- `generated/20261125T230034Z/book-01.epub`
- `generated/20261125T230034Z/book-02.epub`
- `generated/20261125T230034Z/book-03.epub`

The exact-commit machine and human reports are in
`reports/20261125T230034Z/`. Fixture checksum and source fingerprint checks
passed. Source body persistence was exact (manuscript 39/39, 36/36, 68/68;
research 6/6, 6/6, 12/12). All generated EPUBs passed EPUBCheck 4.2.6 with
zero errors/warnings. Historical references separately had 2/2/0 errors and
zero warnings. Historical token comparison has missing/additional counts
918/1084, 1081/205, and 2643/2494. These are unresolved edition comparisons,
not proof of current-source omissions; semantic fidelity and privacy acceptance
remain open. The import report still marks each import incomplete. See
[the regression log](REAL_MANUSCRIPT_REGRESSION.md#25-november-2026--scrivener-compile-metadata-inventory-correction)
for the current limits and exact classification.

Verification for `c2adcbb` passed: `cargo fmt --all -- --check`, workspace
Clippy with warnings denied, the full offline workspace suite (including 337
terminal unit tests, 3 author journeys and 24 Linux PTY tests), and 7 Python
regression-harness tests. The full test suite required the previously
authorised localhost socket permission for one Ollama test. Fixture SHA-256
verification passed after the exact-commit private run.

Next: apply source compile inclusion/layout and metadata to the shared Compile
IR and named publication profiles, then repeat the full real-manuscript run.
Keep the feature freeze and continue the open v1.0 backlog afterward. `.gitignore`,
`README_TMP.md` and `UAT/` remain user-owned/unrelated and must not be staged.

## Verification commands

```sh
cargo fmt --all -- --check
cargo clippy --offline --workspace --all-targets -- -D warnings
cargo test --offline -p writers-ide-terminal --bin writers-ide-terminal
cargo test --offline -p writers-ide-terminal --test author_workflows
cargo test --offline -p writers-ide-terminal --test pty_smoke -- --test-threads=1
cargo test --offline --workspace -- --test-threads=1
```

The full workspace includes an Ollama test that binds a loopback-only local
socket. Run that test with the user-authorized socket permission if the sandbox
denies binding; it does not require an external service or network access.

## Working tree notes

At the last check, `.gitignore` had an unrelated user change and `UAT/` was
untracked/user-owned. Do not stage, modify or remove either as part of unrelated
implementation work.

## Human acceptance

Automated coverage is not human usability acceptance. Keep author-facing issues
open when UAT is required, including #44, #55, #61 and #63. Do not treat this
status note as an issue closure or as evidence of human UAT.

## Current working checkpoint — RTF paragraph indentation and EPUB differential tooling

The current working batch fixes an importer defect confirmed by Calibre UAT:
some Scrivener RTF paragraph indentation was emitted as leading Markdown
whitespace (including mixed space-plus-tab runs), so prose became `<pre>` code
in the exported EPUB. The production importer now serializes leading RTF
indentation without Markdown code-block semantics. Added synthetic regression
coverage; original prose and internal tabs are preserved.

The earlier paragraph-indentation check outputs are retained locally:

- `generated/rtf-indent-full-20261125/book-01.epub`
- `generated/rtf-indent-full-20261125/book-02.epub`
- `generated/rtf-indent-full-20261125/book-03.epub`

Full per-book discrepancy report: `reports/rtf-indent-full-20261125/` (private,
content-bearing, do not commit or share publicly). Fixture SHA-256 validation
passed before and after. Persisted source bodies are exact (39/39, 36/36,
68/68); generated preformatted-block counts are 0/0/0; book 02 retains all 44
illustrations; generated EPUBCheck 4.2.6 results are zero errors/warnings.
The `cargo test --workspace --offline` suite passed after the production fix,
including all unit, author workflow, PTY and documentation tests. Python
regression harness tests, formatting and Clippy also passed.

The differential harness now inspects per-document paragraph/character
differences and reports CSS declarations, typography, headings, pre/code,
lists, tables, assets, links, navigation and metadata. It reports likely
pipeline context and keeps all content-bearing details local. Historical EPUBs
are not exact source baselines. Overall fidelity remains failed human UAT; this
repair only addresses the verified unintended code-block defect.

The differential tooling, punctuation repair and inventory are separate
checkpoints; latest outputs and reports are recorded below. The next work is
Scrivener compile selection/layout integration in the shared Compile IR and
named publication profiles. Keep all private manifests, generated output and
detailed reports out of Git. The root `.gitignore`, `README_TMP.md` and `UAT/`
are user-owned changes; do not stage or alter them.

## Expanded private regression corpus — 26 November 2026

Commit `3db2360` added the read-only expanded-corpus inventory tooling. Its latest
The refreshed report `reports/back-catalogue-20261126-expanded-final/manifest.json`
inspected 26 Scrivener manifests and classified 47 publication/resource files
(13 EPUB, 16 MOBI, 4 ODT, 4 RTF, 2 DOCX, 2 HTML, 2 TXT, 1 DOC, 1 PDF and 2
image files). It records Creator/version hints, manifest revisions, binder
structure counts, candidate language, SHA-256 hashes, publication metadata,
uncertain project/publication matches and possible related editions. Source
Creator hints identify 24 `SCRWIN-3.1.5.1` tags, one `SCRWIN-3.1.1.0`, and one
`SCRWIN-1.0.0`; these are not independently verified compatibility claims.
The classifier suggests English for 24 projects, one unclassified Latin-script
project and one uncertain CJK-script project. The corpus has 941 Text, 284
Folder, 26 DraftFolder, 26 ResearchFolder, 26 TrashFolder, 15 PDF and 4 Image
binder items; maximum binder depth ranges from 1 to 4. Exact normalized-text
duplicate groups: 0. The matcher ranks 130 project/publication candidates and
85 possible related-project pairs; these remain unconfirmed. The controlled
fixtures have close/exact normalized-content candidates, but lineage is not
established. The controlled fixture checksum manifest passed before and
after, no symlinks were found, and Git tracks no private corpus files. The
tool does not execute corpus files. Focused tooling tests are synthetic; the
expanded private projects are targeted compatibility data, not accepted
publication references.

## RTF punctuation repair — 26 November 2026

The expanded corpus uncovered a confirmed defect: the production Scrivener RTF
decoder dropped named punctuation controls including `\endash`. The importer
now preserves en/em dashes, typographic quotation controls, bullets, NBSP,
non-breaking hyphen and discretionary hyphen. Synthetic unit coverage passes.

The latest three-book results are in
`reports/rtf-punctuation-all-20261126/`, with exact local EPUB paths:

- `generated/rtf-punctuation-all-20261126/book-01.epub`
- `generated/rtf-punctuation-all-20261126/book-02.epub`
- `generated/rtf-punctuation-all-20261126/book-03.epub`

The harness report records base commit `3db2360` and a dirty working tree
because the punctuation change was being exercised. Commit `895d71f` contains
the tested importer patch and is the resulting source revision.

Source body persistence matched exactly (39/39, 36/36 and 68/68; research
6/6, 6/6 and 12/12). Book 02 retains the reported date-range en dash, all 44
illustration placements and 43 distinct embedded payloads. All three generated
EPUBs passed EPUBCheck 4.2.6 (zero errors/warnings) and contain no unintended
preformatted blocks. Fixture checksum validation passed before and after.
`cargo fmt --all -- --check`, workspace Clippy with warnings denied, full
`cargo test --workspace --offline` (337 terminal tests, 3 author workflows,
24 PTY tests and all other workspace/doc tests), and all 14 Python regression
tests passed. The Ollama test used the previously authorized loopback-only
socket access; no external network service was used.

Next: integrate Scrivener's imported compile inclusion/layout and metadata into
the shared Compile IR and existing named publication profiles, with synthetic
tests and the controlled three-book regression. Issues #53, #7 and #73 now have
sanitized status comments; all remain open for human acceptance. Publication
fidelity remains failed human UAT. Never commit the private reports or generated
EPUBs. Do not stage the unrelated root `.gitignore`, `README_TMP.md` or `UAT/`.

## RTF emphasis whitespace repair — 26 November 2026

Fresh Calibre inspection of book 01 exposed literal Markdown bold markers around
Scrivener bold runs whose content began or ended with whitespace. The production
RTF importer now keeps leading and trailing whitespace outside the emphasis
delimiters, preserving semantic emphasis without visible `**` artefacts. The
focused regression and all 31 `story-import` tests pass.

Full fresh import, persistence/reopen and compile results are in
`reports/rtf-emphasis-all-20261126/`; private EPUBs for further local inspection
are:

- `generated/rtf-emphasis-all-20261126/book-01.epub`
- `generated/rtf-emphasis-all-20261126/book-02.epub`
- `generated/rtf-emphasis-all-20261126/book-03.epub`

All 143 checked manuscript bodies survived persistence exactly (39/39, 36/36,
68/68); all 24 checked research bodies did also (6/6, 6/6, 12/12). Generated
EPUBCheck 4.2.6 results are zero errors and warnings, and no generated book
contains `<pre>` blocks. Book 01's visible prose contains no literal asterisk
formatting delimiters. Book 03 contains one `***` paragraph as literal source
content in the imported Markdown; it is not introduced by the emphasis fix and
requires a separate semantic scene-break/layout decision. Fixture checksums
passed before and after the run. The EPUBs remain provisional; overall
publication fidelity has not passed human UAT.

The regression JSON identifies base commit `a55a0f2` and a dirty tree because
the tested whitespace correction was not yet committed when the run started.
Next: run formatting, Clippy and the full workspace suite, then commit/push the
small importer correction and update #53/#7/#73 with sanitised test evidence.
Continue with shared Compile IR inclusion/layout/profile integration; do not
stage private reports/EPUBs or the user-owned root `.gitignore`,
`README_TMP.md` and `UAT/`.

## Scrivener compile-excluded document retention — in progress

The importer previously mapped any binder item with `IncludeInCompile=No` to
`Skip`, which discarded it from the editable WIDE project. Import planning now
keeps the document and its provenance. For mapped scenes, the application also
sets the existing persistent scene exclusion so the prose remains editable but
is absent from default compilation. Synthetic application and importer tests
cover retention and compile omission. This does not yet apply compile flags to
section/chapter headings or chapter-level prose, nor does it recover per-format
overrides; those still require shared Compile IR and publication-profile work.
The targeted importer tests pass. A fresh three-book run and full workspace
verification now pass. The synthetic application test confirms a source scene
marked `No` remains editable, carries an excluded compile status and is absent
from the default Markdown artifact. The source fixture is unchanged.

The fresh controlled run is `reports/scrivener-inclusion-retain-20261126/`
with outputs under `generated/scrivener-inclusion-retain-20261126/`; all source
checksums passed before and after. All source/reopened manuscript and research
bodies matched exactly and all generated EPUBs passed EPUBCheck 4.2.6 with zero
errors/warnings. The current controlled books mark all binder items included,
so the `No`-flag path is verified synthetically rather than by these three
sources.

Verification passed: `cargo fmt --all -- --check`, workspace Clippy with
warnings denied, and the full offline workspace test suite (337 terminal unit
tests, 3 author-workflow tests, 24 real-PTY tests and all other workspace and
documentation tests). The locally authorised Ollama test bound only its
loopback fixture socket; no external network was used. The 14 Python regression
tests passed in the preceding batch.

## Pandoc quote preservation — in progress

A local visual comparison of matching book-01 passages traced a second
compiler-introduced difference: Pandoc's implicit `smart` Markdown extension
converted ASCII quote pairs (`''`) to curly quotes while leaving the legacy
opening double-backticks unchanged. The production renderer now disables that
implicit conversion, and a synthetic HTML-render test verifies literal quote
pair preservation. A compile-only run of all three persisted books passed
EPUBCheck 4.2.6 with zero errors/warnings; generated book-01 XHTML retains 209
ASCII quote pairs, and the matched passage page has the source's five ASCII
closing pairs with no curly double quote substitutions.

The local visual inspection report is
`reports/no-smart-quotes-compile-20261126/visual-book01.md`; rendered PDFs and
page images remain in ignored `generated/visual-book01-20261126/`. That report
also records that WIDE's current book design uses Georgia while the reference
uses Times New Roman, and that heading/section pagination differs. These are
not random font changes; matching the author's intended compile layout remains
unresolved. The compile-only three-book regression passed EPUBCheck 4.2.6 with
zero errors/warnings for every generated EPUB. `cargo fmt --all -- --check`,
workspace Clippy with warnings denied and the full offline workspace test suite
passed, including 337 terminal unit tests, 3 author workflows, 24 Linux PTY
tests and all library/CLI/doc tests. The Ollama test used only the previously
authorised local loopback socket. This renderer correction is ready to commit;
human visual and publication acceptance remain outstanding.

## Scrivener content-unit compile inclusion — implementation in progress

The next #68/#53 fidelity gap was that `IncludeInCompile=No` was retained for
scenes but ignored for prose stored directly on section/chapter content units.
Migration 52 adds recoverable per-content-unit inclusion state (included by
default). The unified outline now displays this state and Space toggles it
without removing the prose. The shared Compile IR omits excluded content units
from ordinary compilation, while named assembly item selection remains an
independent, explicit way to include selected text in an alternate edition.
The Scrivener importer maps an explicit `No` flag on section/chapter prose to
that state. Heading visibility and structural container inclusion remain
separate and are not conflated with body inclusion.

Focused storage, application, pipeline, importer, and outline-key regressions
pass, including reopen persistence, default compile omission, explicit assembly
inclusion, and synthetic Scrivener chapter-prose exclusion. Migration downgrade
tests were updated and rerun. Workspace Clippy and the final full offline
workspace suite passed: 338 terminal unit tests, 3 author workflows, 24 Linux
PTY tests, and all library, CLI, import, storage, Ollama and documentation tests.
The suite required the previously authorised permission for the Ollama test's
loopback-only fixture socket. This is not yet a complete per-profile Scrivener
compile-settings mapping or human-accepted workflow.

The full private three-book regression then ran at the dirty working revision
based on `ed6a40d`: `reports/content-inclusion2-20261126/`, with generated
projects and EPUBs under `generated/content-inclusion2-20261126/`. Output EPUBs:

- `generated/content-inclusion2-20261126/book-01.epub`
- `generated/content-inclusion2-20261126/book-02.epub`
- `generated/content-inclusion2-20261126/book-03.epub`

All three source trees were unchanged and fixture checksums passed. Import body
fidelity was exact for the 39/39, 36/36 and 68/68 manuscript bodies and 6/6,
6/6 and 12/12 research bodies respectively. Imports remain marked incomplete
because source mapping/unsupported-content review is unresolved. Generated
EPUBs each passed EPUBCheck 4.2.6 with zero errors and warnings. The run is
provisional: it does not establish that all Scrivener compile exclusions or
historical publication differences are correctly resolved, and human visual
publication acceptance remains outstanding.

## Proofreading command discoverability — implementation complete, UAT pending

The Review menu now exposes the existing offline spellcheck, grammar check and
grammar settings commands directly. Spellcheck is categorised with Review and
Proofreading & Diagnostics rather than Tools. Regression assertions verify both
the command taxonomy and its visible inclusion in the curated Review menu. A
real Linux PTY check now opens Review at 80x24, sees all three actions, selects
Spellcheck and verifies its prompt opens. The full terminal package passed:
338 unit tests, 3 author workflow tests and 25 real PTY tests; formatting and
terminal-package Clippy with warnings denied passed. This improves access to
existing checks; offline dictionary definitions and thesaurus support remain
unimplemented, and human menu usability verification remains outstanding.

## EPUB differential emphasis detail — implementation and targeted real comparison complete

The local EPUB XHTML comparison now records source-located semantic emphasis
from actual markup, including bold, italic, underline, strikethrough, subscript
and superscript. Equivalent XHTML forms (for example `<b>` and `<strong>`) are
normalised for comparison while original element paths remain in the detailed
report. Differences identify missing or additional emphasized text; manuscript
content is never altered. The full Python tooling suite passes (24 tests) and
all tooling modules compile. Regenerate reports during the next relevant real
manuscript run so they include this new field; earlier local reports do not.
The new comparator was then applied to the existing BowString candidate pair
without re-importing or modifying fixtures. Its fresh local report is
`reports/back-catalogue-targeted/bowstring-semantic-format-20261126c/differential.json`.
The candidate reference remains unconfirmed; the report found 1 reference and
2 generated semantic emphasis runs. This is a discrepancy lead requiring
source-side investigation, not a confirmed formatting defect or acceptance
result. This refreshed comparison reused the already imported/generated private
artefact; it did not repeat import, reopen or EPUBCheck. Fixture checksums passed
before and after comparison. The comparison keys now include the reading-order
document and containing paragraph, so emphasis moved to another paragraph is
reported instead of being counted as preserved.

## Current checkpoint — RTF underline and CSS-aware EPUB comparison, 26 November 2026

RTF underline controls were missing from the Scrivener importer. The importer
now converts underline runs into semantic Pandoc underline spans and composes
them with bold/italic/strike runs. The production renderer test checks HTML,
DOCX and LaTeX representations. The actual controlled-book EPUB comparison
also identified one underline recovered from book 02's RTF source; book 01
and book 03 contain no newly detected underline runs from this import path.

The differential tool now interprets simple direct CSS class rules for
semantic formatting. This prevents a historical EPUB's class-styled emphasis
from being treated as absent merely because WIDE emits semantic elements. It
does not simulate the full CSS cascade or establish visual equivalence.

Verification and outputs for the fresh three-book production run:

- Reports: `reports/rtf-underline-all-20261126/`
- EPUBs for local inspection: `generated/rtf-underline-all-20261126/book-01.epub`,
  `generated/rtf-underline-all-20261126/book-02.epub`,
  `generated/rtf-underline-all-20261126/book-03.epub`
- Fixture checksum verification passed before and after. All three source
  fingerprints remained unchanged.
- Mapped manuscript body counts preserved exactly after persistence/reopen:
  39/39, 36/36, and 68/68; research bodies 6/6, 6/6, and 12/12.
- EPUBCheck 4.2.6: each generated EPUB passed with 0 errors and 0 warnings.
- No unintended `<pre>` or `<code>` blocks were found.
- Historical semantic formatting comparison remains materially different:
  missing/additional semantic runs 177/115, 92/7, and 86/84 respectively.
  This is not a fidelity pass; differences still require investigation against
  the authoritative Scrivener sources and compile layout.
- `python3 -B -m unittest discover -s tools -v`: 25 tests passed.
- Focused importer and production renderer tests passed. Focused Clippy passed
  for `story-document` and `story-import`.
- `cargo fmt --all -- --check`, workspace Clippy with warnings denied, and
  `cargo test --offline --workspace -- --test-threads=1` all passed. The first
  non-escalated test run hit the sandbox's loopback bind restriction in the
  Ollama-only test; the full suite passed on retry with the previously
  authorised local socket permission. This included 338 terminal unit tests,
  3 author-workflow tests, 25 Linux PTY tests, all other workspace tests and
  doc tests.
- Sanitized implementation updates were subsequently posted to #7, #53, #61
  and #73 via GitHub REST, with the checked commit recorded.

The private regression run tested the dirty tree based on `622328c`, and must
not be attributed to a later source commit. Commit/push only the importer,
renderer test, comparator, regression tests and documentation. Do not stage
user changes in `.gitignore`, `README_TMP.md`, or `UAT/` and do not commit any
private corpus, generated files or reports.

## Terminal rendering of imported underline — implementation and workspace verification, 26 November 2026

The previous importer change stored Scrivener underline as a semantic Pandoc
`{.underline}` span, but the terminal's CommonMark projection could not parse
Pandoc attributes. This made the author-facing editor show the delimiters and
did not style the text. The projection now lowers only recognized underline
spans in temporary parser input, maps all resulting grapheme ranges back to
the untouched canonical Markdown, and renders underline distinctly from
strikethrough. Inline code and escaped literal markers are excluded from this
projection. Regression tests cover nested bold/underline, combining Unicode,
source ranges, and literal spans.

Verification: `cargo fmt --all -- --check`, workspace Clippy with warnings
denied, and `cargo test --offline --workspace -- --test-threads=1` passed.
The workspace run included all unit, integration, author-workflow and 25 Linux
PTY tests. No private manuscript files were used for this projection-only
change; the preceding real three-book import/compile evidence belongs to the
prior importer commit and is not claimed as verification of this editor fix.
The new behavior is implemented and automated verification passed; visual
human UAT remains outstanding.

## Configurable compile heading presentation — in progress, 26 November 2026

Implementation commit: `365c098` (pushed); the accompanying regression
documentation is `e3b1ca8` (pushed). Current repository HEAD at this checkpoint
is `e3b1ca8`.

The shared Compile IR and named edition recipes now support generated-output
rules for showing or hiding section, chapter, generic group, scene and matter
headings. Edition recipes can replace chapter titles with a sequential
`{number}` template and insert a configured separator between consecutive
scenes when scene headings are hidden. These settings only affect generated
output; canonical titles and prose remain unchanged. This provides a general
mechanism for internal container headings, numbered chapter placeholders and
scene-boundary presentation without matching literal binder names.

Focused document and application tests pass, including a saved named
configuration that suppresses internal section and scene titles, numbers two
chapters, inserts scene separators, and verifies the stored prose is unchanged.
The full workspace suite passed (338 terminal unit tests, 3 author-workflow
tests and 25 Linux PTY tests, plus all other workspace and doc tests). Workspace
Clippy with warnings denied and formatting passed. A focused re-run against the
final template-validation code passed. The full run was based on commit
`968316e` with the compile-presentation changes in a dirty working tree.

Fresh production regressions for all three controlled books are recorded in
`reports/compile-presentation-20261126/`; generated EPUBs are
`generated/compile-presentation-20261126/book-01.epub`,
`generated/compile-presentation-20261126/book-02.epub`, and
`generated/compile-presentation-20261126/book-03.epub`. Import bodies survived
save/reopen exactly (39, 36 and 68 manuscript bodies; 6, 6 and 12 research
bodies); all source fingerprints were unchanged. EPUBCheck 4.2.6 reported zero
errors and warnings for all three generated EPUBs. The run is provisional: all
three imports report `incomplete`, and historical publication discrepancies
remain. The generated EPUBs use default presentation; the new policy itself is
verified by synthetic output tests, not by Scrivener-specific profile mapping.
Fixture checksums passed before and after.

Scrivener's source format/layout settings are still inventoried but are not
translated automatically into these WIDE presentation rules; the user must
configure a named recipe. Per-Scrivener format profiles, front/back matter
selection and a guided terminal configuration editor remain outstanding. This
is partial #7/#53/#68/#73 work, not a claim that Scrivener publication mapping
is complete. The human publication fidelity gate remains failed/pending review.

## Scrivener format assemblies — implementation in progress, 26 November 2026

Imported Scrivener compile formats now create separate WIDE manuscript
assemblies. Each profile retains the source-format identifier, translates
heading and scene-separator presentation rules, selects the configured default
front/back matter, and applies Scrivener's recoverable binder inclusion and
layout body-suppression settings without changing canonical inclusion. Profile
configuration is stored project-locally under
`.writers-ide/scrivener-profiles/`; each assembly remains editable through
WIDE's existing assembly operations. The CLI can list profiles and compile a
selected profile after the author explicitly chooses a WIDE output format and
project-relative destination. A Scrivener format ID is never guessed to mean
EPUB, DOCX, PDF or another WIDE renderer.

Synthetic application coverage verifies distinct retailer-style front/back
matter selection, private matter remains absent from ordinary compilation,
the selected assembly compiles through the standard publication pipeline, and
the result is saved to the selected destination. Remaining work includes
exposing profile selection and output choice in the terminal publishing
workflow, mapping all source layout constructs that WIDE cannot yet represent,
and exercising the profiles against real Scrivener projects whose compile
settings contain usable section-layout mappings. The three controlled golden
projects and expanded private corpus must be rerun before this integration is
ready for publication UAT.

### Imported Scrivener layout warnings in compile diagnostics — 27 November 2026

Warnings retained on an imported Scrivener edition profile now flow into the
shared compile artifact and recorded compile result as `SCR001` warnings. The
diagnostic names the profile in author-facing terms, explains that its source
format selections need review, and avoids exposing UUID-like layout identifiers
in the primary message. Profile compilation and ordinary compile-result
recording now use the same artifact path, so warnings are not lost between
preview and publication. The original source-layout IDs remain available in
the import report for detailed investigation; missing or uncertain layout
assignments remain warnings and are not guessed.

The synthetic regression test verifies warning propagation to a Markdown
compile result and checks that UUIDs are redacted from its diagnostic text.
Verification on this revision: the focused profile test, full offline workspace
tests (753 passed, 1 ignored; the ignored protected-project test requires the
private ArrowMaking fixture variable), workspace Clippy with warnings denied,
`cargo fmt --all -- --check`, and `git diff --check` passed. This diagnostics
change does not alter the Scrivener importer or renderer, so the private real
manuscript publication harness was not rerun for it. Publication-profile
fidelity remains incomplete and awaits further automated and human verification.

## Standalone Scrivener import UAT repair — verified in automation, 26 November 2026

The ordinary File → Import Scrivener as New Project workflow now proposes a
validated automatic mapping for supported binder structures, keeps ambiguous
planning content private, preserves empty outline placeholders, and treats
format-selected front/back matter ancestry as organisational sections so that
valid selections do not fail parent-kind validation. The author can choose an
explicit destination through the shared directory browser; the destination
path is shown, and source-subtree, symlink-alias, non-writable and existing
destination cases are rejected before creating a project. On success the
terminal opens the imported project in the unified Outline with an imported
scene selected. Import errors are translated to binder paths for the primary
message, with technical detail available separately.

Regression evidence on this revision: the synthetic PTY workflow completes
source selection → automatic mapping → explicit destination → import → edit
and save → compile DOCX → exit/reopen and content verification. The protected
`ArrowMaking.scriv` corpus project also completes the production terminal
workflow; its source fingerprint is identical before and after. Root-level
fixture SHA256SUMS verification passed before and after. These results verify
automation only; #53/#44 still require author UAT. The import PTY harness was
adjusted to accept the actual indented outline row marker, and an outdated
terminal assertion/XML fixture was corrected.

Verification on the same code revision: `cargo fmt --all -- --check`,
`git diff --check`, workspace Clippy with `-D warnings`, and the offline
workspace suite passed (including the loopback-only Ollama test with the
author-authorised socket permission). Focused protected-project command:

```sh
WIDE_PRIVATE_ARROWMAKING_PROJECT="$PWD/fixtures/back-catalogue/scrivener/ArrowMaking.scriv" \
  cargo test --offline -p writers-ide-terminal --test pty_smoke \
  protected_arrowmaking_project_imports_through_the_production_pty_without_source_changes \
  -- --ignored --nocapture
```

The source remains the authority; a successful import does not establish
publication fidelity. Scrivener per-format layout and inclusion settings have
also been translated into WIDE named assemblies and are available to the CLI,
but selection/output destination still need to be integrated into the
terminal Publish workflow and verified against the expanded private corpus.

### Regression planner parity for format-selected matter — 26 November 2026

The private controlled-book harness now applies Scrivener's explicit
format-selected front/back matter IDs when building its reviewable mapping.
Items selected under a private Project Notes root retain their private parent
classification while the selected documents receive their publication-matter
roles. Conflicting front/back role assignments remain Unmapped, and Trash
always remains excluded. This brings the harness mapping in line with the
production import planner instead of losing valid matter during review.

`python3 -m unittest discover -s tools -p 'test_real_manuscript_regression.py'`
passed 20 tests. A fresh book-03 full regression at
`reports/profile-matter-harness-20261126/` records selected FrontMatter and
BackMatter mappings, unchanged source fingerprints, and EPUBCheck 4.2.6 with
zero generated EPUB errors or warnings. Fixture SHA256SUMS passed before and
after the run. The import remains incomplete with unsupported mappings and
publication fidelity remains provisional; this harness correction does not
resolve Scrivener's missing section-layout rules or establish acceptance.

### Alpha UAT 30 project lifecycle repair — 26 November 2026

The immediate authoring priority has shifted from publication-profile work to
project creation, writing, saving and reopening. The New Project interaction
now opens a compact title and Fiction/Non-fiction chooser; Fiction is the
default. Creating a project allocates persistent application-managed staging
storage and opens the normal workspace without requiring a permanent folder.
The first explicit Save promotes the staged project through the existing
collision-safe Save As flow; later saves use that permanent location.

Open Project treats a folder containing `project.toml` as one project object.
Enter opens it rather than showing its internal files, and F5 uses the
currently focused file-browser selection. If an uncommitted or temporary
project is active, selecting a different project first offers Save, Discard or
Cancel; the target is validated before changing workspaces, and Cancel keeps
the current project open. The Scrivener automatic-import path continues to
create and open a staged project without compulsory mapping review.

Production PTY regression now exercises a new fiction project from its
title/type dialog through chapter and scene creation, prose editing, autosave,
first Save promotion, exit, reopen and another edit/save. A second PTY journey
creates a Non-fiction project, writes directly into chapter prose without
creating scenes, autosaves and promotes it; persistence is then verified by
reopening through the application service. Existing synthetic Scrivener PTY
coverage exercises import, editing, saving, reopen and compile. Unit tests
cover atomic project-folder opening, temporary-project Open cancellation, and
staging lifecycle; the reported false external-change conflict and missing
scene rows have not reproduced in the direct chapter-prose navigation/import
PTY regression. Conflict detection remains enabled. These are automated
results only; issues #37, #38, #44, #46, #52, #53, #54 and #55 remain open for
the author's requested UAT.

The report of an external-change conflict while switching to direct chapter
prose and the reported disappearance of eleven scene rows have not reproduced
in the new/import/save/reopen PTY journeys or the persistence suite. No root
cause is confirmed, and conflict detection has not been weakened. These two
reports remain open for further reproduction and source-project comparison.

Scrivener scene statuses are also resolved through the project's status-ID
table when binder metadata stores a numeric identifier instead of its label.
Recognised source labels map to WIDE's typed statuses; absent/empty source
status does not classify already-written prose as an idea. The raw imported
status field remains in provenance metadata. Synthetic importer coverage
verifies ID lookup and status classification. This corrects the Alpha UAT 30
outliner status presentation; human confirmation remains outstanding.

Verification on the lifecycle candidate:

- `cargo fmt --all -- --check` — passed.
- `cargo clippy --offline --workspace --all-targets -- -D warnings` — passed.
- `cargo test --offline --workspace` — passed; 29 production PTY tests passed,
  one protected-corpus test is ignored by default, and doc tests passed.
- `WIDE_PRIVATE_ARROWMAKING_PROJECT=fixtures/back-catalogue/scrivener/ArrowMaking.scriv cargo test --offline -p writers-ide-terminal --test pty_smoke protected_arrowmaking_project_imports_through_the_production_pty_without_source_changes -- --ignored --exact --nocapture`
  — passed separately; fixture SHA256SUMS passed before and after.
- Fiction, non-fiction and synthetic Scrivener import workflows were exercised
  through the production terminal PTY. The private ArrowMaking project was
  imported via PTY into isolated staging storage and its source fingerprint
  remained unchanged.

The real user-managed Alpha UAT 30 directory was not modified. Frozen Alpha
UAT 31 is available at `test-builds/alpha-uat-31-84b3b05/`, built from
`84b3b0562cca3c63ff9e7d81f9066a89e52c672b`. Its launcher PTY smoke passed,
the 41-entry `SHA256SUMS` manifest verifies, and the acceptance checklist is
`test-builds/alpha-uat-31-84b3b05/UAT-CHECKLIST.md`. Preferences and project
data are isolated within the bundle. Scrivener's per-format presentation and
inclusion controls remain outstanding and resume as the next publication
task; author UAT for the lifecycle changes remains open.

Frozen Alpha UAT 34 is available at
`test-builds/alpha-uat-34-1073cf3/`, built from
`1073cf34fccab773cf998540cd5b2cd66e40a2e8`. It includes the imported
Scrivener status-ID resolution change. The offline workspace suite, formatting,
Clippy, release build, release-fiction PTY workflow and bundle checksum
verification passed. The complete workspace PTY suite covers both fiction and
non-fiction lifecycle workflows; a separate release-binary non-fiction run was
not verified because the creation-only PTY helper assumes an initial empty
scene view. Checklist: `test-builds/alpha-uat-34-1073cf3/UAT-CHECKLIST.md`.
Human verification remains pending. Launch with `./run.sh` from the bundle
directory; preferences and disposable project data are bundle-local.

### Issue #76 PTY verification — date/time insertion — 27 November 2026

The command audit now distinguishes menu registration from production workflow
evidence for Insert Date and Time. Two Linux PTY tests exercise the actual
terminal: with an active scene, the menu action inserts text, reports success,
and the saved text survives reopen; with an empty project, the action explains
that a manuscript document must be opened, does not report success, and exits
without creating a scene or mutating manuscript content. Other date and time
variants remain covered by application unit tests; they are not claimed as
individually PTY-verified.

Verification on the implementation revision: the complete offline workspace
suite passed (755 passed, 1 ignored protected ArrowMaking fixture test), all 32
runnable production PTY tests passed, workspace Clippy with warnings denied,
`cargo fmt --all -- --check`, and `git diff --check` passed. The PTY script
failed twice while being developed because it first expected an off-screen menu
entry to be visible without scrolling, then sent Escape and quit without
allowing the terminal event loop to process the first key; both test-harness
assumptions were corrected. No production behavior was changed in this batch.
Human workflow acceptance for #76 and related UI issues remains open.

Next actionable priorities remain: complete the author-facing Scrivener
publication-profile path and its real-corpus mapping, then continue the open
v1.0 defects and workflow verification. The proposed UX design remains pending
author review; no broad interaction redesign is authorised by these tests.

### Find and Replace field focus and caret — 27 November 2026

Find and Replace now displays a visible `▏` insertion marker in the focused
Find, Replace, or editable scope field. Left/Right, Home/End, insertion, and
Backspace operate at Unicode grapheme boundaries. Focus remains visibly
highlighted independently of the caret. A production PTY opens the panel via
Edit, types replacement text before running a search, moves to Find with Tab,
and closes with Escape; project content remains unchanged. A unit regression
places the caret within an accented grapheme sequence and verifies mid-field
editing and empty-field caret display.

Verification: focused editor test and production PTY passed; the complete
offline workspace suite passed (757 passed, 1 ignored protected ArrowMaking
test); workspace Clippy with warnings denied, `cargo fmt --all -- --check`, and
`git diff --check` passed. The PTY exercises the standard 80×24 terminal. The
broader Find/Replace workflow and other terminal sizes still require author
UAT; issue #43 remains open for that acceptance.

### Approved interaction contract — implementation checkpoint, 27 November 2026

The author-approved `interaction-design-v1.0.md` is now authoritative. The
previous proposal is retained for history and marked superseded. Current
implementation gaps are recorded here to guide code changes without delaying
authoring reliability on another large design document:

| Requirement | Current status | Evidence / next implementation step |
|---|---|---|
| HIER-01, HIER-02 | Partial; schema conflict | `NodeKind` is Section/Chapter/Group, scenes have chapter-only placement, and prose is in separate content units. Plan a data-preserving adapter/migration before enabling arbitrary typed nesting or interleaved prose. |
| HIER-03 | Partial | Existing transactional create/move/archive/restore operations cover current types; complete typed-tree operations and structural undo integration. |
| OUT-01, OUT-02 | Partial | Outline and Cards are separate presentations over shared data; columns/presets and effective aggregate word counts need completion. |
| OUT-03 | Partial | Inclusion and expansion are independently visible; complete mixed inclusion, unplaced, diagnostics, unsaved and ASCII indicators consistently. |
| OUT-04 | Partial | Hoisting/filtering and presentation-only sorting require a unified-tree audit. |
| OUT-05 | Partial | Cards share identities/order/inclusion with the outline but remain a distinct workspace; consolidate presentation state without losing the card layout. |
| WS-01, WS-04 | Partial | Recursive split geometry exists; enforce the four-pane limit and test minimum sizes, collapse/restore on resize, swap and close-last-pane behavior. |
| WS-02, WS-05 | Partial | Existing workspace/session persistence exists; add approved presets and verify multi-project isolation/restoration. |
| WS-03 | Partial | Reference panes and pinned/following views exist; prove multiple editors share one buffer, undo and dirty state. |
| KEY-01, KEY-02 | Partial | Registry and user bindings exist; audit proposed global keys, add Standard/WordStar/custom profiles and conflict-safe migrations. |
| KEY-03 | Partial | Outline/card key actions exist; reconcile pane Tab behavior, selection, structural editing and visible effective bindings. |
| KEY-04, KEY-05 | Partial | Shared registry/dispatcher exists; verify modal → prefix → global → view → application → printable precedence and terminal protocol fallbacks. |
| MENU-01, MENU-02 | Partial | Menus are flat; persistent roots and context roots are not yet the approved set, and dynamic roots beyond Outline remain. |
| MENU-03 | Implemented in part | This checkpoint moves section/chapter/scene/document structure creation, renaming, movement and inclusion into the Outline menu; Insert retains prose insertion. Remaining structural actions and other context roots need migration. |
| MENU-04 | Partial | Command palette preserves advanced commands; complete command-to-route classification and contextual availability tests. |
| ED-01, ED-04 | Partial | Markdown-backed rendered presentation, formatting marks and Unicode editing exist; semantic editing coverage, Reveal Codes, inline diagnostics and document language controls remain. |
| ED-02, ED-03 | Partial | Individual and direct chapter prose editing, journalled autosave and revision restore exist; continuous multi-unit editing, stable cursor return and shared-buffer guarantees remain. |
| PUB-01, PUB-02 | Partial | Named profiles, inclusion previews and Compile IR exist; complete profile overrides, front/back matter selection, variables and preview/output workflow remain. |
| PUB-03 | Partial | Privacy boundaries and Scrivener mapping exist; real-corpus profile fidelity and unsupported-setting diagnostics remain. |
| SHELL-01, SHELL-02 | Implemented with UAT open | Temporary project creation/import, autosave, promotion, recovery and direct project opening are automated; keep #44/#53 human acceptance open. |
| SHELL-03, SHELL-04 | Partial | Identity/save indicators and progress/error feedback exist in key workflows; complete narrow-screen priority, long-operation progress and cancellation. |
| ACC | Partial | Production PTYs cover core fiction, non-fiction, import, save/reopen, compile and restore paths; broaden the approved workflow matrix and keep human acceptance separate. |

Dependency order under #77: (1) integrity and shared active-document/buffer
identity; (2) command-dispatch precedence and project lifecycle regressions;
(3) safe typed-hierarchy migration plus unified outliner over existing services;
(4) dynamic flat context menus; (5) four-pane workspace and keyboard profiles;
(6) semantic/continuous editing; (7) named publication profiles and compile
presentation; (8) full PTY/regression and human UAT. A new menu checkpoint has
begun with Outline ownership of structural actions; it is not a completed menu
redesign.

### Outline menu ownership regression repair — 27 November 2026

Section, chapter, scene and direct-prose document creation are no longer listed
under Insert. They are available through the context-sensitive Outline menu in
both Outline and Scene Cards, for fiction and non-fiction workspaces. Structural
rename, movement, inclusion and recoverable removal actions are exposed there;
the ordinary Edit menu is reduced accordingly. Empty-state guidance now names
the Outline menu. The non-fiction chapter reorder test and heading rename test
use the Outline menu; an editor menu test verifies that structural creation is
absent from Insert and reachable from Outline. Focused menu unit tests passed
(49/49), and individual PTYs passed for scene rename, heading rename and the
production menu authoring journey. The initial full test run exposed two stale
PTY assumptions: the removed-scenes command was still sought under Scene, and
the heading-rename script relied on a transient toast. Both now follow Outline;
the rename test checks the visible changed heading and its Rust wrapper checks
persisted state after reopen. Formatting and warnings-denied workspace Clippy
passed. Workspace unit and service integration tests passed; the final full
terminal PTY run passed 39 tests, with one protected private-corpus test ignored
because its opt-in path was not configured. This change is automatically
verified and remains awaiting human acceptance under #54/#77.

### New Project mnemonic dispatch regression coverage — 27 November 2026

Extended the production authoring PTY journey for #58: File-menu lowercase and
uppercase N mnemonics, Ctrl+N while the File menu is focused, and Ctrl+N from
the manuscript workspace must all open the same New Project dialogue; each
cancel path preserves the active manuscript. The expanded PTY journey passed.
The author's terminal/SSH key-delivery UAT remains outstanding.

### Frozen author test build — Alpha UAT 37, 27 November 2026

Alpha UAT 37 is frozen at source commit `322a044735937e793c4708a6d9413c687f189031` in
`test-builds/alpha-uat-37-322a044/`. Launch with:

```sh
cd test-builds/alpha-uat-37-322a044
./run.sh "Authoring Audit Project"
```

The bundle uses isolated preferences and four disposable synthetic projects;
private manuscripts and publications are excluded. `UAT-CHECKLIST.md` covers
the Outline menu, structure changes, inclusion/recovery, New Project keyboard
dispatch, editing, persistence, non-fiction and publishing. The release binary
passed production PTY journeys for fiction creation/write/autosave/first Save
and the menu-driven authoring audit. All four bundled project databases passed
SQLite integrity checks and bundle `SHA256SUMS` verified. Executable SHA-256:

```text
91b509fea3e2ca2c3dad3b404d575310a8195e7068664ca6f07cc56f72ab3143  bin/writers-ide-terminal
befdae533576d1d9616de3c86b1476f76ec8250d6739cd0329b87b337b444d67  bin/writers-ide
```

Workspace formatting and warnings-denied Clippy passed. Workspace unit and
service integration suites passed; after repairing two stale PTY assertions,
the production PTY suite passed 39 tests and ignored one private-corpus test
because its local fixture path was not configured. The expanded #58 shortcut
PTY journey passed for lowercase/uppercase N and Ctrl+N both inside and outside
the File menu. Human UAT remains required for #44, #54, #55, #58 and #76. Alpha
UAT 36 is retained as the only older Alpha bundle; Alpha UAT 37 brings the total
to two. Continue the v1.0 backlog after this checkpoint; the next priority is
the outstanding P0 rendering and key-delivery defects, then the remaining #77
interaction requirements.

### Editor render-span regression repair — 27 November 2026

Inspection of the live editor renderer found that, despite the earlier rendering
addendum describing coalesced style runs, the implementation still emitted one
Ratatui span per grapheme. Adjacent graphemes with identical styles are now
combined, while cursor, selection, semantic formatting, mention decoration and
formatting-mark style boundaries remain separate. A focused unit test verifies
both coalescing and those style boundaries. The production full-screen PTY test
passed its manuscript/reference transition and resize checks at 80×24 and
201×60. Formatting and warnings-denied workspace Clippy passed. The complete
offline workspace suite passed: 359 terminal unit tests, 3 author-workflow
tests, 39 PTY tests (one protected private-corpus test skipped because its
opt-in path was unset), and all other workspace unit, integration, CLI and doc
tests. The first focused PTY attempt captured only an Escape byte before the app
rendered; its immediate rerun passed, and the full PTY suite also passed. This
repair removes an implementation mismatch and reduces per-character terminal
render spans; it does not prove the exact cause of the author's scattered-glyph
screenshot. Issue #56 remains open for human verification. No Alpha bundle was
created at that checkpoint; Alpha UAT 36 was subsequently removed to keep the
number of retained Alpha builds within the requested limit.

### Alpha UAT 38 and production PTY harness correction — 27 November 2026

Alpha UAT 38 is frozen at product commit `0a50253800a0276ce8744bde45198a0306598bca`
in `test-builds/alpha-uat-38-0a50253/`. The bundle has isolated preferences and
four disposable synthetic projects; private manuscripts and publications are
not included. Its launch command is:

```sh
cd test-builds/alpha-uat-38-0a50253
./run.sh
```

The fiction-creation PTY harness now accepts both supported entry states: the
first-run Start screen and an already-open blank project's File menu. It emits
the captured screen and output tail when project-type selection or first-save
promotion fails, which makes future workflow failures diagnosable. Both the
updated harness and the release binary completed the fiction creation, scene,
write, save and exit journey. The full production PTY suite passed 39 tests;
one opt-in private-corpus test was skipped because its local fixture path was
not configured. Formatting, workspace Clippy and the full offline workspace
suite passed at the frozen product revision. The PTY harness-only changes do
not alter the runtime binary. Bundle checksums, shell syntax and all four
sample-project SQLite integrity checks passed. Alpha UAT 37 is the only older
numbered Alpha bundle retained, so there are two numbered Alpha builds total.

Human checks in `test-builds/alpha-uat-38-0a50253/UAT-CHECKLIST.md` remain
outstanding, especially resizing and manuscript/reference rendering. Issue
#56 remains open: span coalescing is a verified implementation improvement,
but the screenshot's exact rendering cause has not been reproduced.

## Alpha UAT 37 keyboard, outline and editor corrections — 27 November 2026

The latest uncommitted authoring repair batch addresses the Alpha UAT 37
regressions covered by the current interaction notes and terminal tests. Fiction
and non-fiction now enter the same unified Outline presentation; chapter rows
show total words including direct prose and descendant content; Outline refresh
retains the selected structural identity; and direct chapter prose opens from
the chapter instead of exposing its storage-only content row. Structural
creation, reordering, promotion/demotion, rename and removal remain available
from the Outline workflow, with named key shortcuts correctly parsed by the
shared command dispatcher. The file browser now hides dotfiles by default and
provides visible direct-path and hidden-file controls. A long-document PTY test
checks cursor visibility, insertion while scrolled, terminal resize and saved
content.

The production test run found no failures after aligning older PTY expectations
with the approved Outline interactions. Verification passed on this working
tree: `cargo fmt --all -- --check`,
`cargo clippy --offline --workspace --all-targets -- -D warnings`, and
`cargo test --offline --workspace`. Results include 362 terminal unit tests,
3 end-to-end author-workflow tests, and 40 production PTY tests passed; one
protected private-corpus PTY was ignored because its opt-in fixture variable was
not set. The Ollama loopback test passed with the author's previously approved
socket permission. The workspace test run completed successfully. GitHub was
unavailable from this session while attempting to read current issue comments,
so issue status has not been updated from stale data.

This is automated evidence only. Alpha UAT 38 remains the latest frozen human
test build at commit `0a50253800a0276ce8744bde45198a0306598bca`; no UAT 39
bundle has yet been made from this working tree. The author should retest
U37-01 through U37-19 using the next frozen candidate. The exact human outcomes
for each numbered finding remain to be entered after UAT, and #77/#44 remain
open for human acceptance. Keep the current changes uncommitted until the
corresponding verified commit and UAT bundle are produced.

### Alpha UAT 39 — Alpha UAT 37 authoring fixes — 27 November 2026

Frozen Linux x86_64 release build from commit
`88c8ea546b87879825aae38495011fbc9ff31656` is available at
`test-builds/alpha-uat-39-88c8ea5/`. From the repository root, launch with:

```sh
cd test-builds/alpha-uat-39-88c8ea5
./run.sh "The Glassmaker's Compass"
```

`UAT-CHECKLIST.md` has concise checks U37-01 through U37-19 covering the
unified outline, structural operations, inclusion and recovery, counts,
editor viewport, panes, persistence, file browser and proofreading. The bundle
contains isolated preferences and four synthetic disposable projects copied
from UAT 38; it contains no private regression manuscripts. `SHA256SUMS`
verifies both executables, launch script, manifest and checklist. The release
launcher was opened in a PTY, the menu was displayed and the application exited
cleanly. All four bundled SQLite databases passed `PRAGMA integrity_check`.
Automated implementation verification is recorded above; human acceptance is
pending. Alpha UAT 37 was removed so Alpha UAT 38 and Alpha UAT 39 are the only
two retained numbered Alpha bundles.

## Production PTY coverage for independent split-pane navigation — 27 November 2026

Added a terminal-level author workflow for #25/#77: open the View menu, split
the active manuscript window side by side, scroll the new pane, switch focus
through View → Next Window, then scroll the original editor pane. The test
reconstructs the rendered 80×24 terminal and verifies each pane retains its
separate visible position; reopening confirms the manuscript bytes were not
changed. The focused PTY passed. Follow-up verification passed `cargo fmt --all
-- --check`, workspace Clippy with warnings denied, and the full offline
workspace test suite: 362 terminal unit tests, 3 author-workflow tests, 41
production PTY tests and all other workspace/integration/doc tests passed; one
protected ArrowMaking PTY was intentionally ignored because its local fixture
path was not configured. This demonstrates independent scrolling and focus in
the tested split layout. It does not establish complete pane navigation parity
or human usability; those remain open for UAT.

## Review-menu proofreading workflow — 27 November 2026

Added a production PTY workflow that opens a scene, runs Review → Grammar
Check, accepts a suggested correction, saves, exits and verifies the corrected
text after reopening. Exercising the workflow found that manual checks ran
synchronously and could hold the terminal while the embedded grammar engine
worked. Manual single-document checks now reuse the existing background worker,
return immediately with progress feedback, preserve passage-language
overrides, and show their results in a focused review pane. The pane is labelled
as a review rather than read-only, and its footer exposes the apply, ignore and
return keys. The full verification run passed: formatting, workspace Clippy
with warnings denied, workspace tests (including 363 terminal unit tests, 3
author workflows and 42 production PTY workflows; 1 private-corpus test was
ignored because its path was not configured). The new proofreading PTY test
verified correction, saving and reopening. Human UAT is still required for the
review interaction.

### Current-document spelling review — 27 November 2026

Review → Spell Check now uses the open scene or direct-prose document, inherits
its language, and displays candidates in a focused results pane instead of
scanning unrelated manuscript documents and placing a long summary in the
status line. The operation leaves prose unchanged. A production PTY test uses
two scenes with distinct misspellings to verify the current-document scope and
reopens the project to verify persistence. The current implementation lists
candidate words and counts; interactive misspelling navigation and replacement
remain outstanding under #33 and U37-11.

Verification passed: formatting, warnings-denied workspace Clippy, and the
full offline workspace suite (363 terminal unit tests, 3 author-workflow tests,
43 production PTY tests passed; 1 opt-in protected-corpus PTY ignored). The
first full run had one transient scene-rename PTY with an empty screen; it
passed immediately in isolation and passed in the final full run. The document
export test that failed in the preceding run also passed in isolation and in
the final full run. This evidence is automated; human UAT remains open.

### Alpha UAT 40 — proofreading scope and responsiveness — 27 November 2026

Frozen Linux x86_64 release build from commit `d8fa071` is available at
`test-builds/alpha-uat-40-d8fa071/`. Launch from the repository root:

```sh
cd test-builds/alpha-uat-40-d8fa071
./run.sh "The Glassmaker's Compass"
```

The bundle uses isolated preferences and disposable synthetic projects; it
contains no private manuscript material. Its checklist covers U37-01–U37-19
and adds an explicit two-document Spell Check scope exercise. Checksums passed,
four sample project databases passed SQLite integrity checks, and the release
binary completed a PTY Review-menu launch and exit smoke test. Verification at
the frozen source commit passed formatting, workspace Clippy with warnings
denied, and the full workspace suite (363 terminal unit tests, 3 author-workflow
tests, 43 PTY workflows; 1 protected-corpus PTY skipped because its local path
was not configured). Human UAT remains pending. Alpha UAT 38 was removed to
retain only Alpha UAT 39 and Alpha UAT 40.

### U37-11 spelling-result navigation — implementation in progress

Review → Spell Check now lists each occurrence with a one-based line and
grapheme-column location. Enter returns to the source document, scrolls a
misspelling below the viewport into view, selects its exact source range, and
marks the affected line with `!` while preserving the surrounding prose.
Navigation refuses stale source text. A production PTY regression now checks a
misspelling on line 41, verifies it is visible and marked in context, and
reopens the project to confirm both documents are unchanged. A unit test covers
repeated Unicode words, combining-mark columns and UTF-8 source ranges. This
advances U37-11; interactive suggestion/replace/ignore and dictionary controls
remain outstanding under #33.

Verification passed formatting, warnings-denied workspace Clippy, the new
Unicode occurrence unit test, and the full offline workspace tests apart from
one load-sensitive fiction reopen PTY timeout. That workflow passed when run
alone; its autosave wait was raised from five to fifteen seconds. The complete
production PTY suite then passed serially (43 passed, 1 protected-corpus test
ignored because its private path was not configured). The full workspace run
had 364 terminal unit tests, 3 author workflows, and all other crate and
integration tests pass. Human acceptance remains open.

### Alpha UAT 41 — spelling navigation candidate — 27 November 2026

Frozen Linux x86_64 release build from pushed commit `87156d5` is available at
`test-builds/alpha-uat-41-87156d5/`. Launch it from the repository root with:

```sh
cd test-builds/alpha-uat-41-87156d5
./run.sh "The Glassmaker's Compass"
```

The bundle has isolated preferences and disposable synthetic projects. Its
checklist covers U37-01 through U37-19, including the new occurrence-level
Spell Check navigation. The release PTY smoke opened the bundled Glassmaker
sample at 80×24, verified the rendered title and prose, and exited cleanly via
Ctrl+Q. `SHA256SUMS` verifies both release executables, launcher, manifest and
checklist; all four sample project databases pass SQLite `integrity_check`.
One attempted test reused an assertion for a different sample manuscript and
was invalid; the replacement sample-specific PTY smoke passed. The complete
workspace suite had one load-sensitive PTY timeout under parallel load; that
workflow passed in isolation, the PTY timeout was increased, and the complete
PTY suite passed serially (43 passed, 1 protected-corpus test ignored). The
workspace suite was not rerun after that test-only timeout change. Human UAT is
pending. Alpha UAT 39 was removed; Alpha UAT 40 and 41 are the two retained
numbered builds.

### Alpha UAT 40 follow-up — new authoring priorities

The author’s consolidated UAT 40 report confirms that vertical editing,
word-count totals, layout persistence, pane switching, scene renaming, direct
chapter prose, date/time and special-character insertion, Spell Check and
offline thesaurus improved. Preserve these results. New top priorities are a
global directional pane controller, dependable internal copy/paste across
SSH panes, generic outliner operations, read-only external text viewing,
formatting-mark/tab display correctness, interactive proofing and configurable
document statuses. Human acceptance remains open. The immediate next task is
to route the approved Alt+Arrow, F6/Shift+F6 and View-menu pane navigation
through one global command path, with regression coverage for focus and
independent pane state. This direct Alt+Arrow default was superseded by the
author's later Ctrl+Backslash prefix proposal below.

### Window prefix compatibility and notation — historical implementation record

**Superseded by the UAT 57/#79 author decision recorded below:** directional
pane focus and F6/Shift+F6 pane-navigation defaults are not approved. The
following paragraphs describe the earlier implementation and its historical
test evidence, not the current pane-navigation contract.

The author subsequently proposed a GNU Screen-style prefix, replacing direct
Alt+Arrow pane navigation as the default. WIDE now uses Ctrl+Backslash followed
by a separate key: directional arrows, stable pane numbers 1–4, Tab/Shift+Tab,
H/V split, X close, M maximise/restore, P saved layout, ? help, or Esc cancel.
The same actions remain available from the View menu and F6/Shift+F6. Direct
Alt+Arrow commands remain user-bindable but have no default assignment. A
user-defined binding for the prefix event takes precedence over the default.

**Terminal byte detail:** the conventional terminal encoding of Control+Backslash
is ASCII 0x1C (FS). In raw mode, Crossterm's Unix input parser decodes this as
`Ctrl+4`; conventional Ctrl+4 uses the same byte and cannot be distinguished.
WIDE accepts `Ctrl+4` as a configuration alias and displays the canonical
`Ctrl+\` spelling. A person who needs Ctrl+4 for another command must rebind
the window prefix. `Ctrl+\` is the simultaneous two-key chord; a comma denotes
the following independent key (for example, `Ctrl+\, 1`). A literal plus is
never part of the prefix. Ctrl+/ remains a separate simultaneous chord.

| Environment | Evidence and result |
|---|---|
| Linux PTY, Crossterm raw mode | **Tested:** injected byte 0x1C activates the prefix and the next independent arrow/number key moves focus; Esc cancels, invalid keys (including a literal `+`) are consumed without editing, and shutdown restores ISIG and VQUIT. |
| GNU Screen and tmux | **PTY integration passed:** the production prefix test traversed the installed GNU Screen and tmux layers, including Escape cancellation, directional and numbered focus, and clean teardown. This verifies the tested Linux PTY setup only; it does not establish compatibility with arbitrary host bindings or other terminal emulators. GNU Screen defaults to C-a and tmux to C-b; defaults alone do not establish behavior under custom host bindings. |
| Terminator | **Not interactively tested:** its documented defaults use Ctrl+Shift+O/E for splits; those chords are no longer WIDE's defaults. The current session has no usable X display for this terminal GUI. |
| GNOME Terminal, Konsole, XTerm, Windows Terminal, PuTTY, macOS Terminal, iTerm2, native Linux/BSD consoles | **Not interactively tested.** Konsole and the macOS/Windows environments are unavailable here; the presence of a command or protocol documentation is not an interaction test. Windows Terminal permits configurable keybindings, so a host mapping can still consume keys. |
| SSH and keyboard layouts | **Not interactively tested:** no SSH PTY or physical UK/US/international keyboard is attached. The PTY regression checks bytes received by WIDE, not which physical key a remote client emits. |

The production PTY workflow has passed for the bare Linux PTY and the installed
GNU Screen/tmux PTY layers. It creates two editor panes, verifies independent scrolling, sends raw 0x1C and
separate arrows/numbers (with an explicit assertion for the independent bytes
0x1C then 0x31 selecting pane 1), tests help/cancel/invalid/literal-plus
sequences, maximise/restore, F6/menu fallback and close/split, then verifies
manuscript text and terminal mode after exit. A separate startup test verifies
0x1C alone visibly activates the prefix after raw mode is active without
raising SIGQUIT. Unit tests cover `Ctrl+\\`/`Ctrl+4` parsing, TOML keymap
round-trip, canonical shortcut formatting, menu label, user-binding
precedence, `Ctrl+Shift+O` simultaneous modifiers and comma-separated sequence
notation. Formatting and Clippy passed. The latest full workspace run passed
all suites, including 377 terminal unit tests, three author-workflow tests, and
46 production PTY tests; one optional private-corpus PTY test was ignored
because its local path was not configured. The nested Screen/tmux prefix test
passed on this run. The author has not human-accepted these changes.

## Application-wide keyboard consistency checkpoint — 27 November 2026

Implemented the approved keyboard interaction standard across the shared command
router, window-management prefix, authoring dialogues and editing keymap profiles.
The `Ctrl+\\` prefix is centrally decoded and cancellable, with arrows, numbered
pane focus, next/previous pane, split, close, maximise, layout selection and help
commands. The production PTY sends ASCII `0x1C` and then a separate ASCII `0x31`
and verifies the visible result `Focused pane 1`; it sends no literal plus key.
The same prefix route is exercised from non-modal workspaces and on startup,
including verification that terminal signal and VQUIT settings are restored.

Global Save now remains available from the outliner: temporary projects open the
first-save destination browser, while permanent projects acknowledge their
transactionally saved structural changes. Standard global shortcuts take
precedence over WordStar editor defaults. No-function-key PTY coverage exercises
editing, save, find, menu, return to outline, quit and persistence using ordinary
keys. Dialogue/file-browser controls expose Enter, Esc, Tab/Shift+Tab, arrows
and Space paths; function-key bindings remain optional alternatives.

Verification at this checkpoint: `cargo fmt --all -- --check` and
`cargo clippy --workspace --all-targets --offline -- -D warnings` passed.
Focused tests passed for global Save from the outline, prefix activation in all
non-modal workspaces, prefix layout selection, raw Ctrl+/ terminal decoding,
keybinding precedence, project keybinding persistence, file-browser import
controls, no-function-key authoring PTY, and Screen/tmux PTY prefix workflow.
`cargo test --workspace --offline` passed: 377 terminal unit tests, 3
author-workflow tests, 46 production PTY tests passed and 1 optional private
fixture PTY test was ignored. Human UAT remains required; other terminal
emulators have not been interactively tested.

### Frozen Alpha UAT 42 — 27 November 2026

The Linux x86_64 release bundle is `test-builds/alpha-uat-42-dac9c35/`, frozen
from product commit `dac9c3530ada24b5d8693a07626cdfcf558e9757`. Launch from the
repository root:

```sh
cd test-builds/alpha-uat-42-dac9c35
./run.sh "The Glassmaker's Compass"
```

Use `./run.sh "Chapter-Based Sample"` for the synthetic non-fiction sample.
The bundle has isolated HOME/preferences, disposable projects, a concise
`UAT-CHECKLIST.md` and `SHA256SUMS`; checksum verification passed. A release
binary PTY smoke at 80×24 rendered the sample prose and exited cleanly using
the visible Quit Without Saving action. No private manuscript content is
included. Alpha UAT 41 and 42 are the two retained numbered Alpha builds.
Human acceptance remains pending.

Next implementation priorities from the latest author direction: verify and
complete cross-document internal clipboard use (including external text), then
compatible node conversion, bulk structural insertion, project-configurable
statuses, remaining command-syntax prompts, and interactive spelling and
selected-text thesaurus workflows. Skip work already fully implemented and
verified. Publication-profile fidelity, new import formats, reusable templates
and nonessential features are deferred until after the allowance reset.

### Post-UAT-42 clipboard workflow correction — 27 November 2026

The production PTY now exercises copying from one manuscript document into a
second, then selecting text from an external read-only file and pasting it into
the manuscript. It exposed that Ctrl+Backslash + Tab cycled reference buffers
without restoring manuscript focus when no explicit pane layout existed.
`focus_window_next` now promotes open reference buffers to the shared pane
layout before cycling. The focused production PTY passed, including save/reopen
verification and proof that the external file remains unchanged. Two prefix
unit tests, the reference-window menu test, terminal Clippy with warnings
denied, and formatting passed. The full workspace suite has not yet been rerun
for this post-UAT-42 change. The existing UAT 42 remains frozen at its declared
source commit; this correction is in the next development checkpoint.

### Compatible outline conversion checkpoint — 27 November 2026

Added a guarded schema migration and transactional conversion service for
section, chapter and group node kinds. SQLite rejects conversions that would
make child hierarchy, placed scenes or heading prose invalid. The Outline menu
now offers **Convert Selected Section or Chapter…** with a keyboard-selectable
dialogue. The current author-facing outliner supports section/chapter targets;
Group remains unavailable there because the outliner does not render Group
nodes. Failed conversions leave the dialogue open and the hierarchy unchanged.

Verification: storage tests passed (98), app tests passed (64), terminal unit
tests passed (379), author workflow tests passed (3), and the production PTY
suite passed 46 tests with one optional protected private-fixture test ignored.
The full PTY run's Screen/tmux test was denied temporary socket creation by the
sandbox; rerunning that test with the previously authorised socket access passed.
Formatting, targeted Clippy with warnings denied, and `git diff --check` passed.
No new UAT build has been made; Alpha UAT 42 remains frozen at `dac9c35`.
Conversion has automated verification but has not had human UAT.

### Bulk outline insertion checkpoint — 27 November 2026

The Outline menu now has **Insert Multiple Items…** for numbered chapter and
section runs, and can create a numbered run of scenes in the selected chapter
or as unplaced scenes. Its visible dialogue accepts item type, quantity
(1–100), a `{n}` naming pattern and starting number. Structural and scene
batches are transactional; sibling positions are compacted safely, manuscript
files are staged and cleaned on failure, and invalid input leaves the outline
unchanged.

Focused verification passed for transactional storage insertion/persistence
and the terminal dialogue, rendering, sequential chapter names, nested section
names, scene type selection and invalid-count rollback. A production 80×24 PTY
test used the Outline menu to create five chapters and five scenes, exited,
reopened the project and verified their names, order and chapter placement.
Storage scene-batch tests, the focused terminal test, formatting and targeted
Clippy with warnings denied passed. Human UAT remains pending. No new Alpha
build has been generated; Alpha UAT 42 remains frozen at `dac9c35`.

### Project manuscript status choices — 28 November 2026

Schema migration 54 adds ordered status choices to each project with
author-facing default labels. The Outline menu now provides a status picker for
the selected scene. Tools > Manuscript Statuses lets authors rename,
enable/disable, reorder and add custom choices to the project's statuses; existing scene status codes
remain stable, including imported and archived states. At least one choice must
remain enabled, and changes are saved transactionally.

Migration 55 extends project status definitions with stable custom status IDs.
The status settings workflow now supports adding named stages, and the status
picker can assign them. Regression coverage verifies project persistence,
scene assignment after reopen, and direct SQL rejection of malformed custom
status codes. Outline, Scene Cards and related result views render configured
status labels instead of internal custom IDs. The storage suite passed (102
tests), the production status-configuration PTY and focused label-rendering
test passed, and targeted Clippy with warnings denied passed.
Human UAT remains pending; Alpha UAT 42 remains frozen.
The production PTY also assigns “Third Draft” through Outline > Set Scene
Status, then reopens the project and verifies the assignment persisted.

### Author-facing argument prompt correction — 28 November 2026

Registered commands that need free-form arguments now keep the internal
dispatch prefix out of the visible input line. The screen presents the
command's author-facing description and only displays the details the author
types. Backspace cannot erase the hidden dispatch prefix; Enter still routes
the same arguments through the existing command dispatcher, and Esc cancels.
Scene move and planning-field palette actions route to their existing
selection workflows instead of requesting command syntax.

Verification passed with a rendered terminal regression test asserting the
internal command name is absent while user input remains visible, the scene
status production PTY regression, formatting and terminal Clippy with warnings
denied. This does not replace dedicated forms for every advanced command;
advanced command-palette operations remain available, while broader dialog
work is still outstanding.

### Interactive spelling correction — 28 November 2026

Spell Check results can now correct the selected occurrence with `C`, using
the first suggestion from the configured Aspell language. The correction
validates the reviewed source and exact occurrence before replacing text,
adds the change to the editor undo stack, and returns focus to the manuscript.
It does not silently change prose; the author explicitly accepts the action
and can undo it before saving.

The production Linux PTY regression checks the current-document result,
applies a custom correction, saves, and verifies the persisted text after
reopening while confirming another scene remains unchanged. Press `C` accepts
Aspell's first suggestion; `R` opens a custom replacement prompt. Both edits
are undoable. The subsequent selectable-suggestions checkpoint below
supersedes that limitation. Production PTY, formatting and terminal Clippy
checks passed.

### Selected-text thesaurus — 28 November 2026

Review > Thesaurus now uses an active manuscript selection automatically and
opens local results in a second pane. `[` and `]` choose among the displayed
synonyms; `R` applies the current choice to the original selection. The edit is
undoable and remains in the normal save flow. Without a selection, the existing
word-entry and standalone results workflow remains available. A production PTY
regression selects “colour”, looks up the local dictionary, applies “hue”,
saves and verifies reopening; a focused test cycles to and applies a non-first
synonym. Formatting and terminal Clippy passed. Human UAT remains open.

### 28 November terminal regression checkpoint

After the spelling correction and selected-text thesaurus increments, the full
terminal package suite passed: 381 unit tests, 3 author-workflow tests and 50
production PTY tests passed; 1 private-corpus PTY test was skipped because its
local fixture path was not configured. The nested Screen/tmux PTY gate first
hit the sandbox socket restriction, then passed when retried with the
previously authorised socket permission. `cargo fmt --all -- --check`,
terminal Clippy with warnings denied and `git diff --check` passed. The frozen
Alpha UAT 42 bundle at `test-builds/alpha-uat-42-dac9c35/` passed its SHA-256
manifest verification; its source remains frozen at `dac9c35`.

### Multiple spelling suggestions — 28 November 2026

Spell Check now offers `S` to open an author-facing suggestion selector. Up/Down
chooses among local Aspell candidates, Enter applies the selected correction,
and Esc cancels. The chosen replacement follows the existing source/range
validation, undo and save path; `C` remains the quick accept-first action and
`R` remains custom replacement. A production Linux PTY selected a non-first
suggestion, saved it, reopened the project and verified another document stayed
unchanged. The existing production PTY custom-correction regression also
passed. Targeted terminal Clippy with warnings denied and formatting passed.
Human UAT remains open.

### Switch View availability outside the editor — 28 November 2026

The View menu now keeps the named **Switch View…** action available outside the
Editor. A production 80×24 PTY journey switched Outline → Scene Cards →
interactive Outline using only the View menu and selector, then verified the
Outline menu was available and manuscript prose survived reopening. The view
menu state test, focused PTY test, formatting and terminal Clippy with warnings
denied passed. This restores full-screen destination discoverability; it does
not address the outstanding requirement for fully functional independent
views in every split pane (U47-08/09/11, #77).

### UAT 47 startup, rendered tabs, mouse input and pane findings — 28 November 2026

The startup chooser, rendered tab-stop indentation and cursor-report timeout
handling were committed and verified in `ae7bc19`. UAT 47 follow-up comments
identify a P0 multi-view pane limitation (#77 U47-08/09/11), a potential saved
mouse-report contamination defect (U47-10), and additional P1 issues covering
contextual help, scene selection, read-only text copying, and discoverable View
menu actions. These author findings remain open for human retest.

Commit `7e64da9` limits terminal mouse capture to Planning Boards. A production
Linux PTY injected an SGR mouse report while a manuscript was open, saved and
reopened the project, and confirmed the prose was unchanged. Terminal Clippy,
formatting and this focused PTY test passed. This is a tested mitigation; the
author's screenshots do not independently establish the original byte source,
and unsupported/fragmented report injection still needs coverage.

The main split-window implementation still treats pane 1 as the only full
workspace and secondary panes as reference buffers. Split and Switch View are
also restricted to Editor context. Therefore the U47-08/09/11 requirement for
independent, fully interactive views in any pane is not complete. It remains the
next P0 implementation task; no Alpha UAT bundle has been made from these
changes yet.

### Approved pane/menu invariants and recovery from a lone reference pane — 28 November 2026

The author approved explicit interaction-design clarifications: every
registered author-facing view must retain full functionality in split panes;
read-only projections are supplementary and cannot substitute for a selected
view; named menu actions remain available and shortcuts only supplement them.
These are now normative in `interaction-design-v1.0.md`.

The focused-pane view dispatcher now lets a lone reference pane return to the
full interactive workspace instead of returning “that view cannot be opened in
a manuscript window yet”. It carries the referenced scene selection into the
outline when possible. A scene reference in a multi-pane layout can be promoted
to an editable scene editor in that focused pane, preserving its pane identity
and layout. State tests and the full workspace test suite passed after this
change: 392 terminal unit tests, 3 author-workflow tests, and 63 production PTY
tests passed (one protected-corpus PTY test skipped because
`WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset); all other workspace and doc tests
passed. Workspace Clippy with warnings denied and formatting checks passed.
A production PTY regression now follows the U47-11 path: split from View,
switch the second pane to Scene Cards, close the first pane, return through
Switch View to the full Outline, and verify the Outline menu is active. The
focused test passes. The first 65-test PTY rerun had one intermittent failure
in the existing snapshot scenario because its harness sent the palette query
before confirming that the palette had opened; the harness now waits for the
palette and both that test and the new pane recovery test pass individually.
The full 65-test PTY rerun found a second timing issue in the new scenario's
menu-navigation helper: it advanced faster than the terminal poll interval and
could overshoot Outline. The helper now waits at least 220 ms per menu step;
the pane-recovery scenario passed three consecutive focused PTY runs. The next
full PTY run exposed two additional harness races: the production authoring
journey sent all four story-link form fields in one burst, and the dictionary
workflow sent its action immediately after asynchronous spelling results
appeared. The harness now waits for each visible form step and for a settled
result pane. Focused runs passed, followed by the complete serial production
PTY suite: 64 passed, 0 failed, 1 protected-corpus test ignored because its
private fixture variable was unset. Formatting and terminal Clippy with
warnings denied passed. A subsequent `cargo test --offline --workspace` at
`c86fe73` also passed: all workspace unit, integration, production PTY and doc
tests passed; the same single protected-corpus PTY case was ignored because its
private fixture variable was unset. Full per-pane independent view state remains
outstanding. This is partial progress on U47-08/09/11, not completion of the
pane acceptance criteria.

### UAT 47 corrections — 28 November 2026

Restored the first-run Welcome chooser for users with an explicit project
launch, while explicit launch still opens the requested project underneath.
Users can persistently disable the chooser and resume the last valid recent
project; Help can restore it. The editor now visibly expands literal tabs to
the configured tab stops in both formatting-mark states without changing
saved manuscript text. Resize redraws no longer request a terminal cursor
position, avoiding CPR timeouts; delayed and missing CPR replies were exercised
through the production PTY.

Verification: `cargo fmt --all -- --check`,
`cargo clippy --offline --workspace --all-targets -- -D warnings`,
`git diff --check`, and `cargo test --offline --workspace -- --test-threads=1`
passed. The full run included 390 terminal unit tests, 3 author workflow tests,
and 62 PTY tests; the protected private-corpus PTY remained skipped because its
opt-in fixture path was not configured. The non-serial PTY suite had one
transient same-chapter navigation failure under contention; it passed both in
isolation and in the serial full run. Human acceptance is pending.

### Alpha UAT 47 checkpoint notes — superseded 28 November 2026

The implementation and verification state above supersede the earlier
checkpoint totals in this section. No Alpha UAT 47 bundle is being replaced;
the next frozen bundle will contain these tested changes.

### Frozen Alpha UAT 43 — 28 November 2026

The current authoring fixes are packaged at
`test-builds/alpha-uat-43-c2bc4d0/`, frozen from
`c2bc4d05aa388b7867795bbc0a943d1b94b9ad0f`. Launch from the repository root:

```sh
cd test-builds/alpha-uat-43-c2bc4d0
./run.sh "The Glassmaker's Compass"
```

`UAT-CHECKLIST.md` covers cross-document and external-file clipboard use,
outline conversion and bulk insertion, custom status assignment, spelling
suggestions, selected-text thesaurus replacement, save/reopen and publishing.
The release binary was launched in an 80×24 PTY, displayed the bundled sample
workspace and exited cleanly. `sha256sum -c SHA256SUMS` passed for the binary,
launcher, manifest, checklist and disposable sample projects. At generation,
UAT 42 and UAT 43 were retained; UAT 42 was later removed when UAT 44 was
packaged, leaving only UAT 43 and UAT 44. Human acceptance remains pending.

Workspace verification: formatting and workspace Clippy with warnings denied
passed. The first offline workspace test run was blocked by the sandbox's
loopback socket restriction; the Ollama test passed when retried with the
authorised socket permission. In the elevated full-workspace rerun, all
reported crate tests passed except one terminal project-creation PTY test that
could not find its outline menu; the same PTY test passed immediately when run
alone, and the complete terminal package suite had passed. Treat workspace
tests as not yet clean in aggregate; investigate the intermittent PTY result
before claiming a full workspace pass.

The flaking project-creation PTY check was tightened to wait for the Outline
workspace, title-dialogue dismissal and the new chapter's selected state
instead of accepting stale prompt text. Its focused production PTY passed
twice after that change. The complete workspace suite has not yet been rerun
after the test-harness correction.

### Spell Check Ignore Once — 28 November 2026

The Spell Check results pane now accepts `I` to dismiss only the selected
occurrence from the current review; it does not change manuscript text or add a
persistent dictionary entry. The visible result count and list update, and the
80×24 footer exposes the shortcut. A production PTY ignored the first of two
same-document occurrences, corrected the second, saved/reopened, and verified
the ignored prose and a different scene were unchanged. The focused state test,
PTY, terminal Clippy, formatting and diff checks passed. Human UAT remains
open.

### Frozen Alpha UAT 44 — 28 November 2026

Alpha UAT 44 is at `test-builds/alpha-uat-44-e92f21e/`, frozen from
`e92f21ebf1f5ddeef5a7ed99f6aa04b133dace61`. Launch from the repository root:

```sh
cd test-builds/alpha-uat-44-e92f21e
./run.sh "The Glassmaker's Compass"
```

The checklist includes the new Ignore Once proofreading action. The bundled
release binary launched the synthetic sample in an 80×24 PTY and exited
cleanly; its checksum manifest passed. Only Alpha UAT 43 and 44 are retained.
The Ignore Once state and production PTY tests passed, but a complete workspace
test run has not yet passed cleanly in aggregate; see the verification note
above. Human acceptance remains pending.

### Project spelling dictionary — 28 November 2026

The current-document Spell Check results pane now accepts `D` to add the
selected word to a language-specific project dictionary at
`.writers-ide/dictionaries/<language>.txt`. Matching results disappear from
the current review, and the pane confirms the change without altering prose.
Later Spell Check runs load the saved list. Dictionary writes use a synced
same-directory temporary file and atomic replacement; invalid language tags,
multiword entries and symlinked dictionary paths are rejected.

Focused state tests, the spelling correction PTY and a production PTY that adds
a word, exits, reopens the project and confirms the word is no longer flagged
passed. Terminal Clippy with warnings denied, formatting and diff checks passed.
The full workspace suite was not rerun for this increment; human UAT remains
pending.

### Workspace verification and spelling-test correction — 28 November 2026

`cargo test --workspace --offline` passed after correcting a stale PTY
expectation in the non-first spelling suggestion test (the test's fixture
contains `Baad word.`, not a second occurrence). Results: 386 terminal unit
tests, 3 end-to-end author workflows, 52 PTY tests passed, 1 protected
private-corpus PTY test skipped because its local fixture path was not set; all
other workspace and doc tests passed. Workspace Clippy with warnings denied,
formatting and `git diff --check` passed. The skip is not reported as a pass.
Human UAT remains pending.

### Frozen Alpha UAT 45 — 28 November 2026

Alpha UAT 45 is at `test-builds/alpha-uat-45-0017fcc/`, frozen from
`0017fcc9c0517df62fc9bfaccb32f68876a7d6ff`. Launch from the repository root:

```sh
cd test-builds/alpha-uat-45-0017fcc
./run.sh "The Glassmaker's Compass"
```

The bundle includes isolated preferences and disposable synthetic fiction and
non-fiction projects. It adds the project dictionary workflow to the Alpha 44
proofreading actions. The release executable passed the production PTY fiction
creation/write/save/exit smoke workflow, and all bundle checksums verified.
Alpha 43 was removed after Alpha 45 passed, leaving only numbered Alpha 44 and
45 bundles. Human acceptance remains pending.

### Outline custom metadata visibility — 28 November 2026

The unified outline's selected-scene detail pane now shows typed custom field
values alongside core planning metadata. Unset and empty values remain distinct;
booleans are readable labels and entity references resolve to display names
rather than UUIDs. The scene detail layout was compacted so metadata is visible
in a standard 80×24 terminal. Storage persistence, outline rendering, selector
navigation and production PTY checks passed. This is read/display support only;
editing custom values and configuring metadata columns remain outstanding for
#68. `cargo clippy --offline --workspace --all-targets -- -D warnings`,
formatting, diff checks, and the focused storage, state, and production PTY tests
passed. `cargo test --offline --workspace` passed through the importer and then
stopped at the Ollama localhost test because this sandbox denied binding its
loopback test socket; this is an environment failure, not a code test failure.
Human UAT remains open.

### Switch View access and terminal regression — 28 November 2026

`View > Switch View…` now remains available by name in every workspace, not
only while editing. A production PTY test switches from Outline to Scene Cards
and back to Outline, then verifies the unified outline is interactive and the
manuscript survives reopening. The full terminal package suite passed at
`1b5d7a7`: 65 passed, 0 failed, 1 private-corpus test ignored because
`WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset. `cargo fmt --all -- --check`,
terminal Clippy with warnings denied, and the focused unit and PTY tests passed.
The full workspace suite had passed at the preceding checkpoint, but has not
been rerun after this terminal-only change. This resolves view-switch menu
discoverability, not the outstanding requirement that independent panes host
fully functional views and editing contexts. Human UAT remains open.

### Independent manuscript documents in editor panes — 28 November 2026

The editor can now open a different scene in the focused split pane using the
named `Navigate > Open Scene in Focused Pane…` action. Each editor pane retains
its scene identity, cursor and scroll position across focus changes and session
restore; edits save to the pane's selected scene. A failed save leaves focus in
the original pane and reports the conflict. A production PTY journey opens two
scenes, edits and saves one, switches between panes using the raw
Ctrl+Backslash prefix plus pane numbers, and verifies both persisted texts. An
independent-scroll PTY regression also verifies that changing focus does not
reset either viewport.

Verification on this checkpoint: `cargo fmt --all -- --check`, workspace
Clippy with warnings denied, and `cargo test --offline --workspace` all passed.
The terminal package contains 394 passing unit tests, 3 passing author-workflow
tests and 66 passing PTY tests; its one private arrow-making corpus test is
ignored because `WIDE_PRIVATE_ARROWMAKING_PROJECT` is not configured. The
workspace test required the already-authorised elevated loopback permission for
the Ollama crate's localhost-only test. `git diff --check` also passed.

This checkpoint extends the split workspace to the interactive Outline. A
focused pane now owns its workspace and selection; switching that pane to
Outline renders the normal interactive outline and retains its selection when
focus moves away and returns. The View menu exposes Split Side by Side and
Split Top and Bottom outside the Editor, so authors can split an outline and
use its named structural actions. Pane-management entries are conditioned on
the current layout where appropriate. This is an incremental step toward
WS-01, not proof that every registered view has passed full-screen/split-pane
parity. Other views and wider workflows still need production PTY coverage.
Human UAT remains open.

Verification on this checkpoint: `cargo fmt --all -- --check`,
`cargo clippy --offline --workspace --all-targets -- -D warnings`, and
`cargo test --offline --workspace` passed. The workspace run included 395
terminal unit tests, 3 author-workflow tests and 67 PTY tests; one private
arrow-making fixture test was ignored because
`WIDE_PRIVATE_ARROWMAKING_PROJECT` was not configured. The new PTY test creates
a third pane from the Outline's named View menu, closes it, creates a chapter
through the split Outline and verifies the persisted hierarchy and original
scene text after reopening. Human UAT remains open.

### Split Scene Cards remain interactive — 28 November 2026

Extended the split-workspace PTY journey to switch the focused Outline pane to
Scene Cards, toggle the selected scene's publication inclusion, and return to
Outline through the named View menu. After exit and reopen, the regression
checks that the scene remains excluded and its prose is unchanged. The focused
production PTY, formatting, workspace Clippy with warnings denied and diff
checks passed. The complete workspace suite passed on the immediately
preceding pane-workspace checkpoint; this test-only extension was verified
with the focused PTY. Human UAT remains open, as does full-screen/split-pane
parity testing for the remaining registered views.

### Registered workspaces and author-facing reference labels — 28 November 2026

The View menu's Switch View selector now includes every registered workspace
command, in accordance with the approved requirement that an author-facing
view remain available in panes. A production PTY switches the focused split
pane through Outline, Scene Cards and Characters, verifies character
participation content, then returns to Outline and continues pane management.
The test fixture explicitly links Mira Vale to the Arrival scene so the
Characters matrix has meaningful data. Outline, timeline and search reference
text no longer exposes internal entity UUIDs; a regression test covers those
projections.

Verification: `cargo test --offline -p writers-ide-terminal` passed with 396
unit tests, 3 author workflows and 67 PTY tests; 1 private-corpus PTY test was
ignored because `WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset. Formatting and
terminal Clippy with warnings denied passed. These results verify availability
and visible data in the split view. Full functional parity for every registered
workspace remains outstanding; the split implementation still uses reference
pane state for some views, and this checkpoint does not claim that requirement
is complete. Human UAT remains open.

### Fragmented terminal mouse-input regression — 28 November 2026

Extended the production PTY manuscript-integrity test to inject SGR mouse press,
release and wheel reports in multiple writes, in addition to the existing
mouse-capture-disabled check. The application then saves, exits and reopens the
project; the original prose remains byte-for-byte unchanged. The focused PTY,
terminal Clippy with warnings denied, formatting and `git diff --check` passed.
This verifies the reproduced terminal-input path; the original Alpha UAT
observation still awaits human confirmation against a fresh build.

### Alpha UAT 48 verification — 28 November 2026

Frozen candidate: commit `b067f9cbc8906464affffc8c419af9a2538c0f5a`, packaged
at `test-builds/alpha-uat-48-b067f9c/`. It contains isolated preferences and
disposable synthetic fiction/non-fiction projects; private manuscripts and
reference publications are not included. Launch from the repository root with
`cd test-builds/alpha-uat-48-b067f9c && ./run.sh "The Glassmaker's Compass"`.
Bundle checksums are in that directory's `SHA256SUMS`.

Verification: `cargo fmt --all -- --check`,
`cargo clippy --offline --workspace --all-targets -- -D warnings`, and
`cargo test --offline --workspace -- --test-threads=1` passed. The final
workspace run included 396 terminal unit tests, 3 author-workflow integration
tests and 67 production PTY tests; one protected private-corpus PTY was
intentionally skipped because `WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset.
The serial rerun was necessary after the sandbox denied the Ollama test's
loopback socket and a parallel test run hit a transient mock-executable
`Text file busy` error. The serial full run passed, including the loopback
test. The release executable launched in an 80×24 PTY, opened the selected
sample's editing workspace and exited cleanly.

Alpha 48 extends the production pane workflow through interactive Outline,
Scene Cards and registered workspaces, and protects manuscript text from
fragmented SGR mouse reports. Split-pane functional parity for every view is
not complete. Human UAT remains open; the checklist prioritises independent
panes, cross-pane clipboard, editing, navigation and persistence.

### External text selection and clipboard follow-up — 28 November 2026

External read-only text panes now provide a visible character caret, grapheme-
aware keyboard selection, select-all, and exact-substring copy into WIDE's
internal clipboard. Copy/cut/paste shortcuts are routed to the focused external
view before the manuscript editor command registry: copying uses its text
selection, while edits are refused with read-only feedback. Mouse selection is
pane-bounded so a drag crossing into another pane cannot extend the selection.
The production PTY journey copies selected text from an external file, pastes
it into a different manuscript document, saves and reopens, and verifies that
the external source is unchanged.

Verification: `cargo test --offline --workspace -- --test-threads=1` passed
with the previously authorised local loopback permission for the Ollama test;
the terminal package had 396 unit tests, 3 author-workflow tests and 69 PTY
tests pass, with the protected private-corpus PTY skipped because
`WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset. Workspace Clippy with warnings
denied and `cargo fmt --all -- --check` passed. This verifies external text
selection/copy and cross-document persistence in automated production PTY
workflows; independent pane usability and read-only behaviour still await
human UAT. Alpha UAT 50 remains frozen at `cada701` and was not modified.

### Selected-sibling chapter insertion order — 28 November 2026

Shift+Insert now creates a chapter immediately after the selected chapter in
its parent's outline. Creating from a selected section still appends a child;
unplaced insertion and explicit before/after operations keep their existing
semantics. The production PTY regression creates Alpha, Beta and Gamma in
sequence, checks their rendered order, moves Beta later with Shift+Down, then
checks the persisted order after reopening. The corresponding unit test also
verifies that insertion retains selection on the new chapter.

Verification: the focused unit test and
`cargo test -p writers-ide-terminal --offline --test pty_smoke
empty_chapters_created_from_the_scene_outliner_persist_in_a_real_pty --
--exact --nocapture` passed. This corrects insertion relative to the selected
sibling; broader structural operations and human UAT remain outstanding. The
Alpha UAT 50 bundle remains frozen and unchanged.

### In-place Unicode-aware title editing — 28 November 2026

Scene, outline-heading, manuscript-document rename and New Project title
fields now use the same grapheme-aware editing rather than only appending or
deleting the final character. They support Left/Right, Ctrl+Left/Right word
movement, Home/End, Shift selection, Backspace/Delete, select-all, and WIDE
clipboard copy/cut/paste. The field shows its cursor and selection. A
production PTY replaces “Scene” in “Original Scene Ending” while preserving
the prefix and suffix, then verifies the rename and recoverable-delete
cancellation. Another production PTY edits the prefilled New Project title and
completes project creation. A unit workflow replaces a decomposed-accent word
without splitting its grapheme and persists the result. The New Project field
layout now allocates an interior row; its previous two-row bordered field
rendered blank.

Verification: the Unicode title-field unit test, scene-rename production PTY,
heading-rename production PTY, terminal Clippy with warnings denied, formatting
and diff checks passed. This addresses the reported prefilled rename-field
editing defect for those authoring fields. Other independent text-entry
dialogues still need a shared audit; human UAT remains open. Alpha UAT 50 is
frozen and unchanged.

### Direct file-browser path editing — 28 November 2026

The F3/direct-path field now uses the same grapheme-aware line editor and
internal clipboard as project-name and rename fields. Authors can move within
the path, select text, replace a segment, and keep the caret visible in a
longer entry; Enter opens the edited directory and Esc cancels. The file
browser regression edits the end of a real directory path in place, renders
and checks the path-entry view, then opens it successfully.

Verification: focused direct-path and New Project rendering unit tests, the
full fiction-creation PTY, warnings-denied terminal Clippy, formatting and diff
checks passed. Specialized search/metadata dialogues are still separate; no
claim of universal dialogue consolidation is made.

### Unicode hygiene inspection in the terminal — 29 November 2026

`Tools > Inspect Unicode` now scans the open manuscript document and opens
navigable findings in a separate reference pane. Findings show the code point,
Unicode name and source location. A safe whitespace change can be previewed
for one occurrence, cancelled without changing the manuscript, or explicitly
applied as an undoable edit. The operation preserves language-specific
spacing and leaves review-only characters unchanged. The production PTY test
inspects a synthetic document containing NBSP and zero-width space, cancels a
preview, normalises only the selected NBSP, then verifies the saved document
after reopening. Menu navigation in the PTY test waits for each root key so
it cannot queue delayed menu transitions.

Verification: terminal unit tests passed (401/401); integrated author workflow
tests passed (3/3). The 77-test PTY batch had 74 passes, one protected local
fixture test ignored because `WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset, and
two failures under parallel PTY load. Both failures (Unicode menu navigation
and cross-document clipboard) passed when rerun individually; Unicode menu
root navigation was made sequential in the harness. Workspace formatting and
warnings-denied Clippy passed. The attempted full workspace test command was
interrupted during the terminal test phase and is not recorded as a complete
workspace pass. Human UAT remains required. The change is a partial foundation
for #78; manuscript-wide scope, ingestion boundaries and project policy remain
outstanding.

### Outline insertion shortcuts in Scene Cards — 29 November 2026

The approved `Shift+Insert` chapter and `Ctrl+Shift+Insert` section bindings
were only exposed in the tree Outline presentation. The primary Scene Cards
presentation is part of the same unified outline, so this made the shortcuts
unavailable there. Effective outline shortcuts now apply consistently to both
presentations and dispatch through the shared command registry. A production
PTY test sends the actual xterm key sequences from Scene Cards, creates a
chapter and section, exits, reopens the project and verifies both persisted
nodes. The existing tree Outline workflow remains covered.

Verification: focused shortcut unit test and Scene Cards production PTY passed;
terminal Clippy with warnings denied, formatting and diff checks passed. Human
UAT must still confirm the physical shortcuts in the author's terminal. Other
Alpha 48 findings (text-field consistency, independent panes, read-only source
view, generic movement/menu consolidation) remain outstanding; no UAT gate is
closed by this correction.

### Change Outline Type from Scene Cards — 29 November 2026

The generic `Change Outline Type…` command now applies to a selected chapter
header in Scene Cards as well as to a selected section or chapter in tree
Outline. Since Scene Cards selects chapter headers, converting one to a
section returns to tree Outline and selects the same stable node. The dialogue
is labelled with the author-facing command name. Regression coverage verifies
the converted kind, unchanged identity/title, visible selection and reopened
project state.

Verification: the Scene Cards conversion production PTY and existing Outline
conversion production PTY passed. Terminal Clippy with warnings denied,
workspace formatting and diff checks passed. Human UAT remains open.

### Generic Delete from Scene Cards — 29 November 2026

The generic Outline > Delete action previously treated every Scene Cards
selection as a scene, even when the selected item was a chapter heading. It now
routes scenes to reversible scene removal and chapter headings to the shared
structural-removal dialogue, returning to tree Outline with the same heading
selected. The production PTY selects Delete from the visible Outline menu and
checks that Esc cancels without removing the chapter; a state test verifies
that the selected chapter identity is the target.

Verification: focused command-state and production PTY tests, terminal Clippy
with warnings denied, formatting and diff checks passed. Human UAT remains
open.

### Scene Cards outline keyboard consistency — 29 November 2026

Scene Cards now follows the approved unified-outline bindings: Shift+Up/Down
reorders the selected scene or chapter, while Shift+Left/Right promotes or
demotes a selected chapter. The same central commands operate in tree Outline
and Scene Cards; the old conflicting chapter-boundary/move handlers were
removed. Promotion from a section to the manuscript root is now handled as a
valid destination. Selection remains on the same chapter after the operation.

Verification: 404 terminal unit tests and all three author-workflow tests
passed. In the 81-test production PTY suite, 79 passed, one private arrow-making
workflow was ignored because `WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset, and
the pre-existing generic Delete PTY failed to create its initial chapter in
that full run. The cause was test coupling: the deletion workflow used
Shift+Insert to create its target, overlapping the separate shortcut test.
The test now creates that chapter through the visible Outline menu and then
tests Delete. The revised Generic Delete PTY passed independently, as did the
outline-rename PTY in the full run and the new promote/demote PTY. The full PTY
suite has not yet been rerun with this harness correction. Formatting,
warnings-denied terminal Clippy and `git diff --check` passed. Human UAT
remains open.

### Alpha 48 outline-key correction verification — 29 November 2026

The complete serial workspace suite passed on source commit `1bd1cd0` after
the Generic Delete PTY was decoupled from Shift+Insert setup. Totals for the
terminal package were 404 unit tests, 3 author-workflow tests, and 80
production PTYs passed; one protected local ArrowMaking PTY was ignored because
`WIDE_PRIVATE_ARROWMAKING_PROJECT` was not configured. All other workspace
tests and doc tests passed. `cargo fmt --all -- --check` and
`cargo clippy --offline --workspace --all-targets -- -D warnings` passed.

This is automated verification only. Alpha 48's human-reported defects remain
open for retest, and full interactive parity for every view/pane is not
claimed. The next UAT candidate should use fresh isolated preferences and
synthetic projects and keep the two previous numbered bundles only.

### Alpha UAT 53 — Alpha 48 usability corrections — 29 November 2026

Frozen Linux x86_64 bundle: `test-builds/alpha-uat-53-3180fda/`, built from
source commit `3180fda5ef6898e87920c93298fd2a6bd2ca6848`. Launch the synthetic
fiction project from the repository root with:

```sh
cd test-builds/alpha-uat-53-3180fda
./run.sh "The Glassmaker's Compass"
```

Use `./run.sh "Chapter-Based Sample"` for non-fiction. Preferences and sample
projects are isolated within the bundle; private manuscripts and publications
are not included. The release binary rendered the selected fiction project in
an 80×24 PTY and exited cleanly on Ctrl+Q. Both sample databases passed
`PRAGMA integrity_check`; `SHA256SUMS` passed. Build details and executable
hashes are in `BUILD-MANIFEST.md`; the concise Alpha 48 retest steps are in
`UAT-CHECKLIST.md`. The first-run tutorial is marked seen only within these
sample-bundle preferences so the launch command opens its chosen sample
directly. Human acceptance remains pending. Alpha UAT 51 and 52 are the only
older numbered bundles retained; Alpha UAT 50 was removed to reduce disk use.

### Alpha UAT 54 and Unicode import feedback — 30 November 2026

Alpha UAT 54 is the frozen Linux x86_64 bundle at
`test-builds/alpha-uat-54-e4f1613/`, from source commit `e4f1613`. It includes
isolated preferences and disposable fiction/non-fiction projects; run it with
`./run.sh "The Glassmaker's Compass"` from the bundle directory. The manifest
and `SHA256SUMS` record the frozen build. This bundle is not modified by later
development.

Unicode hygiene policy is now applied at both staged text and Scrivener
manuscript import boundaries. Review preserves source text and reports findings
in the import run; Normalise applies only scanner-approved spacing changes.
Original source fingerprints and files remain unchanged. The terminal now
shows a concise Unicode review instruction after import rather than allowing it
to be hidden by a long success message.

Focused verification passed: `story-core` import-policy tests, all 70
`story-app` unit tests, all 3 terminal author-workflow tests, the production
Scrivener import/edit/reopen/compile PTY (including visible Unicode feedback),
warnings-denied workspace Clippy, formatting, and the complete serial offline
workspace suite passed: 410 terminal unit tests, 3 author workflows, and 84
production PTYs passed; one protected ArrowMaking PTY was skipped because
`WIDE_PRIVATE_ARROWMAKING_PROJECT` was unset. The first sandboxed full-suite
attempt was blocked by the Ollama test's local socket permission; the complete
suite passed when rerun with the previously authorised loopback permission.
Alpha 54 human acceptance remains pending.

### Issue #78 — external manuscript Unicode review — 30 November 2026

External manuscript changes remain conflicts for ordinary text loading, saving,
and compilation, but authors can now inspect the external UTF-8 version without
adopting or normalising it. Project metadata and the outline remain available;
if the saved active document changed externally, startup restores to the outline
with a recovery message. Tools > Inspect Unicode displays its findings in a
visible secondary pane even when invoked from the outline.

Verified the focused story-app regression, production PTY flow (including
session reopen, external modification, visible U+200B finding, clean exit, and
unchanged external bytes), the existing external-save-conflict PTY, all 107
story-storage tests, workspace Clippy with warnings denied, and formatting.
Alpha 54 remains frozen and unchanged. External conflict resolution itself and
human usability remain open for UAT.

### Independent pane author workflow — 30 November 2026

Added a production Linux PTY journey that keeps the unified Outline in pane 1,
opens separate Scene One and Scene Two manuscript editors in panes 2 and 3,
copies between those buffers with the local clipboard, saves, exits, and starts
the application again to verify that all three pane contexts and both edits
return. The workspace reordering and other #77 acceptance requirements remain
open; this test is targeted evidence, not human acceptance.

### Contextual Research menu — 30 November 2026

Added a flat Research menu root that appears only in the Research and Reference
Library workspaces. It groups the existing research and reading operations;
those actions are no longer repeated in Tools and Review. Unit coverage checks
context availability and command registration. A production PTY workflow opens
Research through Switch View, creates a research note from the visible menu,
exits and verifies persistence after reopening. Human acceptance and the wider
menu rationalisation work remain open. Verification: all 412 terminal unit
tests and 3 author-workflow tests passed; 87 production PTYs passed and the
protected ArrowMaking PTY was skipped. The GNU Screen/TMUX PTY was blocked by
sandbox socket permissions in the suite, then passed when rerun separately with
the previously authorised local socket access. Warnings-denied terminal
Clippy, formatting and diff checks passed.

### Issue #78 — RTF and Kindle publication text inspection — 30 November 2026

Generated RTF text is decoded with the existing RTF import parser and checked
by the shared language-aware Unicode hygiene scanner. Optional local Calibre
`ebook-convert` now inspects generated AZW3/MOBI artifacts through isolated
temporary input, output and configuration paths. If Calibre is absent or
cannot read an artifact, compilation keeps the publication and emits an
informational diagnostic instead of claiming the text was checked. No external
service or mandatory runtime executable was added.

Verification: all 40 `story-import` tests and all 78 `story-app` tests passed,
including synthetic RTF Unicode, rendered RTF output, fake converter success
and failure paths, and an actual EPUB-to-AZW3-to-text round trip through local
Calibre. Workspace warnings-denied Clippy, formatting and diff checks passed.
At the point this entry was written, MOBI had only been exercised through the
synthetic converter path. A real production MOBI round-trip is documented in
the later 30 November regression entry below. Private three-book regression
and human publication acceptance remain open.

### Fresh three-book regression and real MOBI inspection — 30 November 2026

The production real-manuscript harness completed in
`reports/unicode-output-inspection-20261130-01/`, with imported projects and
EPUBs under `generated/unicode-output-inspection-20261130-01/`. The fixture
checksum manifest passed both before and after. For books 01, 02 and 03,
respectively, all 41/41, 38/38 and 70/70 manuscript bodies matched the current
Scrivener extraction after persistence/reopen; all 4/4, 4/4 and 10/10 research
bodies matched; no source fingerprint changed. All three generated EPUBs
passed EPUBCheck 4.2.6 with zero errors and warnings. Import remains marked
incomplete and publication fidelity remains unresolved; this is not human
acceptance.

WIDE then compiled book 01 through the production CLI to
`generated/unicode-output-inspection-20261130-01/book-01-mobi-roundtrip.mobi`.
Calibre 9.17.0 extracted the MOBI text for the generated-artifact Unicode
scanner, and a local EPUB-versus-MOBI text check found the complete extracted
EPUB text as a prefix plus a 1,014-character suffix. The source EPUB has 55
navigation links in its navigation document; the MOBI round-trip EPUB has a
Calibre-generated in-spine navigation list with the same 55 links. This
accounts for the suffix as converted navigation text, not manuscript loss.
The app test `generated_kindle_text_round_trips_through_local_calibre_when_available`
now exercises actual local EPUB-to-AZW3 and EPUB-to-MOBI conversions when
Calibre is installed. Its focused run passed with Calibre 9.17.0. The
historical MOBI/reference discrepancies and human publication acceptance
remain open.

The generated archive extraction path also has a renderer-backed DOCX/ODT
regression: both formats are compiled from a synthetic manuscript containing
U+200B, the shared scanner reports the finding against the correct package
part, and canonical prose remains unchanged. The focused test passed with
local Pandoc; all 79 `story-app` tests now pass. The full workspace suite
passed immediately before this test-only addition at `0301d1b`; workspace
warnings-denied Clippy and formatting are being rerun for this checkpoint.

### Alpha UAT 40 scene-card identity display — 30 November 2026

The scene-card reference now renders the configured manuscript status label and
the character's preferred/full name for POV instead of enum spellings and
internal character UUIDs. A production PTY verifies the visible status/name
and absence of the POV identifier. Focused terminal tests, warnings-denied
terminal Clippy, formatting and diff checks passed; human UAT remains open.

### Full workspace regression after MOBI coverage — 30 November 2026

The complete serial offline workspace suite passed at source commit `0301d1b`:
all unit, integration, author-workflow and documentation test targets passed.
The terminal package passed 412 unit tests, all 3 author workflows and 88
production PTYs; the protected ArrowMaking PTY was ignored because
`WIDE_PRIVATE_ARROWMAKING_PROJECT` was not set. This complements the full
workspace warnings-denied Clippy pass and the real three-book import/reopen/
EPUBCheck run recorded above. Human UAT and publication fidelity acceptance
remain open.

### Issue #79 pane-state and lifecycle checkpoint — 30 November 2026

Pane state is now stored in one homogeneous collection keyed by stable layout
IDs; pane ownership is persisted as lifecycle metadata. Author splits and
author-opened external text files remain persistent. Application-created
reference/result panes are temporary: opening another activity retires only
obsolete application-owned panes, and returning to Outline retires the current
temporary activity. Focus changes do not clean panes. Cleanup saves dirty
manuscript state first and defers if it remains dirty. This preserves the
author-approved equal-pane model and does not implement the deferred #33
cursor-word spell/thesaurus enhancements. #79 remains open for human UAT.

Focused verification: 12 pane-layout tests and the 21-test `reference` filter
passed. The lifecycle unit test passed. Two production PTY workflows passed:
opening external UTF-8 text, moving its visible caret, copying through WIDE's
internal clipboard into a manuscript pane, saving and explicitly closing
panes; and independently using external text, manuscript and scratch panes.
The full terminal/workspace suites and warnings-denied Clippy are pending.
Human acceptance under #79 remains open; do not package a UAT build before the
remaining gates pass.

The PTY work exposed a state-ownership defect in `save_session`: it copied the
focused editor cache over every focused secondary pane, so external/tool pane
cursors were immediately lost after each input event. Checkpointing is now
restricted to manuscript-backed panes, and `focus_manual_pane` applies the
same rule when saving a pane being left. The resize/focus test also now passes.
The full regression suite is still required before this checkpoint is
verified.

### Direct prose pane identity and targeted regression — 30 November 2026

The pane audit found that opening chapter/section direct prose did not assign
that buffer identity to the focused pane. Consequently, switching focus could
leave the other pane's prose active, and the primary pane could not reliably
reopen its direct-prose buffer after restart. `open_content_unit` now updates
the focused pane's source identity, title, content and editor state. Focus
restores a pane from its own content-unit identity; session snapshots now
persist and restore the primary pane's content-unit identity as well as the
secondary pane identities already stored. A regression creates two nonfiction
chapter bodies, edits them in separate panes, saves, restarts, and verifies
both contents and pane identities remain independent.

Passed focused test: `independent_panes_restore_and_save_distinct_direct_prose_buffers`.
Passed production Linux PTYs: three-pane outline/editor/clipboard journey,
independent editor/Research contexts, independent scene editing and save, and
external-reference/scratch/editor buffers. Earlier full terminal run remains
414 unit tests, 3 author workflows, 85 PTYs passed, 8 PTYs failed, and 1
private-project PTY ignored. The research and three-pane PTYs that failed in
that run have since passed targeted reruns after correcting their pane-focus
setup and outline selection helper. Six unrelated spelling, recovery and
Unicode PTY failures remain untriaged. The Screen/tmux layer test could not
create its nested socket/PTY in this sandbox. A split-editor save PTY that was
intermittent in the full run passed when rerun alone. Full terminal/workspace
tests and warnings-denied Clippy remain required. No UAT build or human
acceptance is claimed.

Verification follow-up: all 415 terminal binary unit tests passed serially;
terminal-package warnings-denied Clippy, `cargo fmt --all -- --check` and
`git diff --check` passed. Four focused production Linux PTYs passed: the
three-pane author journey, independent editor/Research panes, independent
scene editing/save, and external-reference/scratch/editor buffers. The prior
full terminal run is not fully green: 85 PTYs passed, 8 failed and 1 private
project PTY was ignored. Two setup-related pane failures have since passed
targeted reruns; the independent scene-edit PTY was also rerun successfully.
Six spelling/recovery/Unicode PTY failures remain, plus one intermittent
split-save failure that passed alone; the Screen/tmux nested PTY/socket test is
blocked by sandbox restrictions. A fresh full workspace + PTY rerun remains
the next verification gate. Human UAT under #79 remains open.

### Issue #79 UAT 55 follow-up — 30 November 2026

The latest #79 comments add three checks: closing/replacing temporary result
panes must not leave a surviving pane with mismatched content and input
handler; the Scenes/Outline list must visibly identify focus and be reachable
from an editor pane; pane cycling must use Ctrl+Backslash then Tab/Shift+Tab,
not simultaneous Ctrl+Tab chords intercepted by terminal hosts. Active compact
view hints and the normative key requirements now use the prefix sequence or
F6 fallback. The pane PTY now sends separate prefix + Tab and prefix +
Shift+Tab input events and observes focus changes.

The committed full terminal rerun completed with 415 unit tests and all 3
author-workflow tests passing; 86 production PTYs passed, 7 failed and 1
protected-corpus PTY was skipped. The pane-setup PTYs and independent
scene-edit PTY now pass in the full run. Six remaining failures concern the
project spelling dictionary, spell correction selection/reopen, two temporary
project recovery cases, and whole-manuscript Unicode navigation. The seventh
failure is the Screen/tmux wrapper test, whose nested socket/PTY creation is
denied by this sandbox. The new pane rendering fix ensures an inactive pane 1
reads its own scene/direct-prose identity and buffer rather than the focused
editor cache; a rendered TestBackend regression verifies two distinct
nonfiction chapter bodies occupy their own screen panes. The temporary-pane
lifecycle test now closes a review tool pane and checks the surviving
author-owned pane's identity/content and absence of stale spelling actions.
Those focused tests, terminal Clippy, formatting/diff checks and the production
clipboard PTY with actual prefix+Tab/Shift+Tab input pass. A fresh complete test
run after these latest source changes is still required. No human acceptance
or UAT release is claimed.

### Focused-buffer replacement and pane context — 30 November 2026

Review of the external-text PTY found that opening a source file from Pane 2
always created Pane 3. The workflow now reuses the already focused author pane
when it is safe to replace that view; it retains the pane ID and leaves the
other manuscript pane untouched. A non-empty or actively edited scratch buffer
is preserved and causes a new pane to be used instead. Focus transitions now
checkpoint scratch text into its owning pane, fixing a data-loss path exposed
by this test. Spelling review panes use a concise title and show source document
and language in their content so narrow split headers do not hide context. The
staging-recovery PTY now explicitly dismisses the first-run chooser before
asserting recovery.

Targeted unit/PTY verification passed for focused-pane external-file reuse,
non-empty scratch preservation, external clipboard transfer and manuscript
save, spelling correction/dictionary flows, Unicode result navigation, and
abrupt-exit/SIGHUP recovery. These focused runs do not replace the pending full
workspace and terminal regression suites. #79 human UAT remains open; no new
UAT build is claimed.

The terminal binary suite first exposed a test-fixture error: the recursive-
window test directly changed stored pane content instead of typing into the
active editor. It now enters scratch text through the editor cache and passes,
confirming pane transitions preserve actual author input. Full verification
at `f66fae5` passed with `cargo test --offline --workspace --
--test-threads=1`: 416 terminal unit tests, 3 author-workflow tests, 93
production PTYs and all other workspace tests passed; one protected
ArrowMaking PTY was skipped because `WIDE_PRIVATE_ARROWMAKING_PROJECT` was
unset. The Screen/tmux wrapper PTY passed. Workspace warnings-denied Clippy,
`cargo fmt --all -- --check` and `git diff --check` passed. Human UAT under #79
remains open; no UAT build is claimed.

### UAT 57 pane-navigation correction — 30 November 2026

The author explicitly rejected directional pane navigation and removed F6 /
Shift+F6 as pane-navigation defaults. The normative controls are Ctrl+Backslash
then Tab/Shift+Tab, Ctrl+Backslash then pane number, and mouse click. F6 remains
available for unrelated contextual operations such as Find and Replace. The
prior prefix-arrow implementation and its passing assertions followed stale
UAT 40/design wording; they did not match the later #79 author decision.

Dispatch audit found that registered global pane commands were additionally
gated on `Workspace::Editor`. This prevented default global routing when a
Research or other non-editor view occupied the focused pane. That workspace
gate has been removed. Ctrl+Backslash remains handled before view-specific
handlers; an unsupported prefix key is consumed and reported with its decoded
key name, giving the next UAT a simple way to distinguish “prefix not received”
from “following key not received”. A Linux PTY test had already sent the exact
0x1C then Tab sequence from Spell Check and changed focus successfully, so the
Windows Terminal over SSH failure remains unreproduced here and is not
dismissed. UAT 57's executable is confirmed built from the pane-refactor source
at `274cf24`; the binary checksum matches the workspace release executable.

Regression updates remove directional prefix focus expectations, verify those
sequences do not change focus/content, exercise prefix+Tab through Research and
Spell Check panes, assert no default F6 pane shortcut, and retain the existing
production mouse-click focus/copy path. The focused unit tests passed (help
guidance, prefix cycling from a Research view, and Find/Replace F6 behavior).
Focused production PTYs passed for split navigation, independent Research/editor
contexts, spelling correction, and external-file clipboard use; the pane-buffer
workflow also passed. The full workspace regression suite passed before the
last status-hint-only edit (417 terminal unit tests; 93 PTYs passed, 1 private
corpus PTY skipped; workspace tests and Clippy passed). Formatting and diff
checks pass after the final edit. Re-running split navigation exposed an old
PTY setup that tried to dismiss the new-user startup chooser with Escape; it
now explicitly chooses Resume Last Project, and the split and Research PTYs
pass with that corrected journey. Windows Terminal over SSH remains a human
verification item: Linux PTYs and installed Screen/tmux wrappers pass, but
those results do not establish behavior in the author's Windows Terminal host.

### Verification checkpoint — 1 December 2026

The reproducible UAT packaging workflow and repository CI are implemented and
the isolated package smoke succeeded from an empty output root. The latest
full `cargo test --offline --workspace -- --test-threads=1` rerun passed,
including 95 production PTYs (one ignored); `cargo fmt --all -- --check` and
`cargo clippy --offline --workspace --all-targets -- -D warnings` also passed.
Recent editor performance work avoids rebuilding the command registry per key
and joining the entire document during ordinary text expansion. Typing undo
coalescing was removed after it broke the established character-level undo
contract; the undo and Enter-triggered expansion regressions pass. The focused
sustained-edit stress case completed in 20.74s for 120 paragraphs / 7,450
characters. This measures handler/storage work, not full interactive latency.

These checks do not resolve #79. `AppState` still owns live editor state in
parallel with `PaneState`; `PaneStates` still exposes pane-one/additional and
secondary-index compatibility paths, and focus code still checkpoints and
restores editor state. Pane migration remains the next substantive task. UAT
57's Windows Terminal over SSH prefix failure also remains unverified in the
author's environment. No human acceptance is claimed.

### Pane focus state step — 1 December 2026

The independently stored non-primary pane index has been removed. Actual
focus remains the pane ID; the last selected non-primary view is now retained
by stable pane identity and its current list position is derived after reorder.
Session snapshots write that stable identity and continue reading older
index-only snapshots. This closes the order-dependent index drift within the
existing code, but it is only one migration step: `PaneStates` still uses a
primary/additional split, pane 1 removal is special, and editor content and
undo state still live in `AppState` and are copied during focus changes. Those
remain explicit #79 blockers; this change does not establish equal-pane
buffer ownership or human acceptance.

Targeted checks passed: stable identity/reorder/close unit test, session
restore/reorder unit workflow, production PTYs for independent panes, numbered
Outline mouse/keyboard focus and independent scene edit/save, plus terminal
Clippy and formatting. The full workspace run remains the earlier 1 December
checkpoint; it has not been repeated after this narrow focus-selection change.

### Pane registry module boundary — 1 December 2026

Moved the pane record, lifecycle ownership and registry implementation into
`apps/terminal/src/pane_registry.rs` as the first source boundary for the #79
migration. This is organization only: primary/additional accessors, special
pane-1 removal and duplicated editor state remain, so no architectural exit
criterion is claimed. Terminal check, formatting, warnings-denied Clippy, the
stable-identity unit test and the actual numbered Scenes-pane PTY passed.

### Focused scene-open workflow correction — 1 December 2026

The three-pane production PTY exposed that opening a scene through the focused
pane picker assigned its target twice and re-entered the legacy secondary-focus
path. Scene opening now updates the registered pane once and keeps the focused
identity mapped from the layout leaf to the stable pane record. The PTY had
also treated a clipped narrow-pane title as proof that the scene had not
opened; it now verifies unique manuscript text and shared edits inside the
numbered pane region.

The production journey passed: a populated Outline and two independent scene
buffers remained usable while a fourth pane opened the same scene; edits were
visible through both panes, shared undo worked, and the saved project reopened
with the expected content. The project-open confirmation/outline PTY also
passed. A read-only SQLite integrity check of available local UAT databases
found no corruption. The author's screenshot project and tested build identity
were not available locally, so that specific project's state remains
unverified; the empty-outline/opening report remains mandatory regression and
human-acceptance criteria. No source project or private fixture was modified.

These results improve the production acceptance evidence but do not complete
#79. Primary/additional routing, duplicated editor interaction state and
focus-time restoration remain migration work. Human acceptance remains open.

Pane layout synchronization now resolves each layout leaf through an explicit
registry lookup and then uses the registered stable pane identity. The same
lookup is used when opening a scene in the focused pane; the path no longer
updates the target twice or re-enters the secondary-focus compatibility
handler. The registry mapping unit test and the three-pane authoring PTY passed.

### Focus checkpoint state migration — 1 December 2026

The departing pane's workspace, outline selection, cursor, scroll, and editor
selection are now checkpointed through its stable registry identity in one
path. The comparison uses the previous layout leaf ID rather than assuming it
equals the stable pane ID. Pane-1 and additional-pane checkpoint branches have
been removed from this part of focus handling. The independent editor/reference
PTY, three-pane edit/copy/shared-undo/save journey, populated project-open
outline PTY, formatting, and terminal Clippy passed. Remaining target-pane
restoration still contains primary/secondary branches; #79 is not complete.

The target workspace, selected row and stable outline key are also now restored
from the registry entry resolved by the focused pane identity, with no separate
Pane 1 branch. The same production three-pane and populated project-open PTYs,
formatting, and terminal Clippy passed after this follow-up.

Direct-prose restoration now reads the focused document identity and view
state from the registry, rather than selecting Pane 1 versus the secondary
accessor. A synthetic non-fiction focus test verifies that two section prose
buffers and the second pane cursor survive switching away and back. The focused
test and terminal Clippy/format checks passed. The production three-pane PTY
passed on repeat; one preceding run failed to reopen the Edit menu after the
Select All action. Treat that as an unresolved PTY/menu timing reliability
observation, not as data-loss evidence or a code regression conclusion.

Scene buffer restoration now likewise reads the focused registry pane's scene
identity and view state, removing the Pane-1-versus-secondary peer comparison
from this path. The three-pane shared-scene editing/undo/copy PTY, independent
external-reference PTY, project-open/outline PTY, numbered Outline PTY,
non-fiction direct-prose focus test, formatting and terminal Clippy passed.

### Explicit Reference Library exit and Alpha 65 criteria — 1 December 2026

Refreshed the latest #79, #77 and #53 issue comments. Alpha 65's passing
shared-buffer synchronization, independent cursor/scroll, shared undo, external
copy/paste and four-pane restoration remain protected acceptance criteria.
The Scrivener temporary-project import failure remains recorded for later #53
work and does not interrupt #79. The Reference Library still had a legacy idle
Escape handler that closed the selected reference or navigated workspace
history. It now leaves the view and reference buffer intact; returning to
Manuscript uses View > Switch View. The production reference/manuscript PTY
passed this two-Escape and explicit-switch workflow (30.69s). The broad
primary/secondary accessors and global editor facade remain and the pane
migration is still incomplete; no UAT candidate was generated for this narrow
correction.

### Pane-owned active workspace checkpoint — 1 December 2026

Removed `AppState.workspace`; existing view dispatch now resolves through the
focused pane's registered `PaneState.workspace`. This eliminates one duplicate
active-view identity instead of mirroring it during focus changes. Legacy
session JSON still reads/writes its workspace field for older project-session
compatibility, while pane records remain authoritative when present. The
focused-view and split-workspace save/reopen unit tests passed, as did the
production independent-pane/reference/clipboard/save-reopen PTY (30.89s).
The broad `primary()`/`additional()` registry accessors, primary-pane session
fields, and `DocumentBuffers.active_id` compatibility facade still remain;
this is an incremental ownership step, not completion of #79. The initial full
terminal suite caught three ordering regressions because view-switch code
changed a pane's workspace before the transition logic could capture the old
view. Transitions now run before replacing the focused pane view. The complete
terminal unit suite then passed (431/431), including the three repaired cases;
the external-reference PTY passed (30.78s), as did the three-pane authoring
journey (77.01s), formatting, and terminal Clippy with warnings denied.

The following checkpoint removes the duplicate live `AppState.editing_content_unit`
identity; direct-prose identity now comes from the focused registered pane's
stable buffer key. Legacy session records remain readable and are serialized
from that identity. Direct-prose identity, focus restoration, and independent
prose-buffer tests passed. Production PTY checks passed for independent
manuscript/external panes with clipboard and save/reopen, plus the three-pane
outline/editor/clipboard journey. A further scroll-retention PTY caught a real
dispatch bug: the global caret-visibility wrapper was moving the viewport when
the Ctrl+Backslash prefix (or its rejected key) was consumed. Prefix handling
now bypasses that editor-only visibility adjustment. The scroll-retention PTY
and independent-pane PTY pass after the fix; formatting and warnings-denied
terminal Clippy pass. A broad primary/secondary registry, `editing_scene`,
legacy session fields and active-buffer facade still remain; #79 is incomplete.
The code checkpoint is pushed as `e5b94bf`. Normative WS-06 now explicitly
forbids prefix input from changing pane-local caret, scroll, selection or
buffer association; issues #79 and #77 record the verification evidence. No
UAT package was created for this focused checkpoint.

The current identity migration removes the live `AppState.editing_scene`
duplicate as well. Scene identity is now derived from the focused pane's
stable `scene:` buffer key; session snapshots keep the historical field only
for compatibility. Stale scene restoration clears the focused pane identity,
and assembly drafts retain their own source identity. The complete terminal
unit suite passed (431/431). Production PTY checks are running for independent
manuscript/external panes, a three-pane outline/editor/clipboard journey, and
pane-local scroll retention; all three passed. `cargo fmt --all --check` and
warnings-denied terminal Clippy also passed. This removes one duplicate
identity but leaves legacy primary/secondary pane registry accessors and the
active-buffer facade; #79 remains in progress.

The next identity slice removes `AppState.assembly_draft`. Open assembly-draft
identity is derived from the focused pane's `assembly-draft:` source key, so
changing focus no longer synchronises a separate draft pointer. The assembly
open/edit/search/save unit tests pass (4/4), as does the full terminal unit
suite (431/431), formatting and warnings-denied terminal Clippy. This does not
remove the active editor buffer facade or primary/secondary registry/session
paths; #79 remains in progress.

The next state-ownership step removes duplicate `AppState.selected`; existing
selection operations now resolve directly to the focused `PaneState`. Focus
transitions already checkpoint the outgoing selection and use the destination
pane's stored selection, so no global selection copy is needed. The exact
legacy Scenes-pane production PTY passed, as did the three-pane outline/editor/
clipboard/save/reopen PTY. The complete terminal unit suite passed (431/431),
and formatting plus warnings-denied terminal Clippy passed. This is not a
UAT candidate: the primary/secondary registry/session representation and
implicit active document buffer facade remain to be removed.

Alpha 65's reported peer-view editing defect is now a production PTY acceptance
case: two panes open the same scene, pane 2 edits it, pane 1 repositions its
caret and deletes text, then pane 2 undoes and redoes that edit after moving its
own caret to the document start. Both rendered views synchronise, pane 2's
caret remains independent through shared undo/redo, and Save plus reopen
confirms persisted text. The focused Linux production PTY passed. Broader
selection/narrowing/extra-cursor isolation and multi-dirty conflict/recovery
remain open. This test-only checkpoint does not complete the architecture
migration or constitute human acceptance.

Pane focus no longer checkpoints the departing pane's cursor, scroll,
selection, narrowing or extra cursors into a second state path, nor restores
those values into the arriving pane. Cached manuscript buffers are reused;
focus only invokes document loading when the registered view has no loaded
buffer. This exposed a session-restore defect: the legacy scalar active-pane
scroll was being applied to pane 1 before the saved pane layout was restored,
overwriting its own viewport. Restore now leaves that ambiguous scalar unused
and relies on per-pane scroll values. Targeted focus, Save All, shared undo/redo
and scroll-restoration tests pass. The complete terminal unit suite now passes
(432/432); the production peer-edit/undo/redo PTY and three-pane author workflow
also pass. Formatting and warnings-denied terminal Clippy pass. The active-buffer
facade and primary/secondary session fields still remain, so #79 is incomplete.

Follow-up regression coverage now saves and reopens two views sharing one scene
with different narrowed passages while pane 2 is focused. Restore keeps each
pane's own narrowing and stable focus. The test passed alongside the existing
independent-scroll, split-session, named-layout and shared-document undo/redo
tests. This removes another active-view scalar from session restoration; the
remaining parallel primary/reference session fields still require migration.
New session snapshots no longer serialize ambiguous top-level `scroll` or
`narrowed_passage` values. The regression test checks their absence so those
legacy active-view values cannot regain authority; older session JSON remains
readable because unknown legacy fields are ignored.
For layouts stored with pane identities, restore now derives the selected
pane's outline bookmark from the registry's focused identity and skips the
legacy primary/additional cursor-transfer block. Non-layout historical session
snapshots still use that fallback. Shared-scroll, split-project-reopen and
different-narrowing restore tests pass after the change.

Following the Alpha 65 #79 clarification, undo/redo view checkpoints are
explicitly scoped to their initiating pane identity. Same-pane undo/redo may
restore that pane's own cursor and selection, preserving semantic formatting
workflows; cross-pane undo/redo cannot overwrite another pane's cursor or
selection. Scroll, narrowing and extra cursors remain per-pane and are clamped
only as needed after text shape changes. The full terminal run found one
semantic-formatting regression when the checkpoint was initially removed;
the identity guard preserves the approved behavior. The subsequent full run
reached 432/433, with its only failure being an incorrect assertion in the new
same-pane test; it now correctly expects restoration of the initiating pane's
own checkpoint. That test, the semantic-formatting regression, cross-pane
view-state unit test and production PTY workflow pass individually. #79 remains
incomplete, with registry compatibility accessors, the active-buffer facade
and legacy primary/reference session representation still present.

Session snapshots now write pane-view records keyed by stable pane ID,
covering buffer association, workspace selection, cursor, scroll, text
selection, narrowing, extra cursors, transient scratch/external text and
lifecycle metadata. Restore rebuilds views from these identities and overlays
them by ID rather than array position. New snapshots no longer serialize the
legacy primary/reference cursor and parallel view arrays; those fields remain
deserialization fallbacks for older session files. A regression reverses the
serialized records before reopening two panes sharing one scene and verifies
their distinct cursors/narrowing and focused identity. Reference-buffer
restore and split-layout reopen tests also pass. Remaining session layout
compatibility and registry paths are still tracked under #79.

Restore now reconstructs reference views from the stable-ID pane records,
including transient scratch/external buffer contents, instead of positional
reference arrays. New writes omit the legacy per-pane arrays while the
deserializer retains them for existing user sessions. The broad terminal
suite exposed focused Search selection being reset to its stale result-list
index. Restore now retains the selected manuscript identity and persists a
stable focused PaneId even without a recursive split layout. Reordered-view,
search selection, shared-view narrowing, reference-buffer and split-layout
reopen tests pass. The complete terminal unit suite now passes (433/433). A
production independent-scenes PTY workflow (open, edit, save and reopen)
passed. Terminal Clippy, formatting and diff checks pass. The overall #79
migration remains in progress; legacy readers remain for old sessions, and
registry plus buffer ownership compatibility paths still need migration.

The production independent-scenes PTY now leaves both scene documents edited
in separate panes and invokes the ordinary Ctrl+S action once. The existing
post-exit checks reopen the project and verify both resulting documents, so
this journey covers multi-buffer Save All through the author interface rather
than only the storage helper. The updated PTY passes (1/1).

The complete production three-pane author journey was rerun after the
stable-ID session serialization migration. It reorders outline scenes, edits
two distinct manuscript buffers, creates a second view of a shared scene,
undoes from the peer view, exits, relaunches WIDE, and verifies the restored
three-pane outline/editor/clipboard workflow. It passes (1/1, 77 seconds).

Pane lifecycle checkpoint: closing a displayed pane now removes its registry
entry regardless of whether it was the first-created pane; the prior special
case that detached pane 1 from layout but retained it in the registry is gone.
The surviving pane can switch to Outline and reopen the former pane's document,
while the underlying project text remains intact. The regression saves and
reopens the project and confirms no phantom pane 1 is reconstructed. The
production PTY workflow for closing the first pane and returning from a lone
Scene Cards pane passes. The terminal unit suite passes (434/434);
warnings-denied terminal Clippy, formatting and diff checks pass. The pane
migration remains incomplete: editor access still uses the
focused-buffer compatibility facade, and primary/additional call sites remain
for subsequent migration. Alpha 65's accepted shared-buffer, cross-pane undo,
clipboard and four-pane restoration behaviours remain protected by the
existing regression suite; no new human acceptance is claimed.

The no-recursive-layout focus-cycle fallback now advances through every
registered pane identity rather than toggling between pane 1 and an
"additional" pane. A targeted regression removes pane 1, cycles 2 → 3 → 2 and
checks both registered views remain unchanged. The full terminal unit suite
passes (435/435), with the focused regression, production PTY close/return
workflow, terminal Clippy, formatting and diff checks passing. The existing
approved Ctrl+Backslash prefix and Tab/number continuations are unchanged.

Maximize/restore now hides non-focused panes in the layout without removing
their registered views. The recursive-layout unit test asserts all three
view records survive maximize and exact restore; it passes alongside the
production pane-prefix PTY workflow. This protects panes beyond the historical
pane 1 during maximize. The full 435-test terminal run immediately before this
small change passed; focused maximize, PTY, Clippy, formatting and diff checks
pass after it.

Closing the final window now restores Outline as the default view rather than
rejecting the action or closing the project. The same behavior applies when a
single-pane recursive layout is active, and any pending maximize restore state
is cleared. Focused tests verify the project and source manuscript remain
available. The full terminal suite passes (436/436). The production PTY
workflow now closes the final Scene Cards pane and confirms Outline remains
available in the same project; it passes along with the existing
last-reference-pane test, warnings-denied Clippy, formatting and diff checks.

Application-temporary pane cleanup now scans the full pane registry rather
than the historical additional-pane slice. It saves dirty manuscript buffers,
leaves dirty scratch/non-manuscript buffers visible, removes clean temporary
views by their registered layout identity, and turns a sole temporary view
into the default Outline rather than leaving an invalid empty layout. Focus
returns only to a registered survivor. Added first-pane, final-pane and dirty
scratch lifecycle regressions; all focused tests pass, as does the existing
activity-switch lifecycle test. The complete terminal suite passes (438/438),
with terminal Clippy, formatting and diff checks clean.

After this lifecycle group, the production Alpha 65 three-pane journey
(outline restructure, independent documents, shared-document undo, clipboard,
exit and session restoration) passes again (1/1, 77.13s). The production
external-text pane/copy/paste workflow also passes (1/1, 30.81s). These are
automated Linux PTY results; author-side terminal acceptance remains open.

Undo snapshots keep the initiating pane identity with their cursor/selection
restoration checkpoint, explicitly separating that pane-local restoration from
the shared text history. A shared-document regression now verifies the recorded
owner and checks that undo/redo in one view leaves the other view's cursor,
selection, scroll, narrowing and extra cursors intact. Removing all pane
checkpoints was tried and rejected after the full suite caught a real regression
in semantic-format selection restoration; the owner-checked behavior is retained.
The semantic-formatting regression and both shared-document undo/redo tests pass,
as do formatting, warnings-denied Clippy and diff checks. The full terminal suite
passes (438/438). This remains an automated checkpoint, not a claim that #79 or
human acceptance is complete.

## 1 December 2026 — registered-pane routing checkpoint

Current work replaces the `focused_secondary_pane[_mut]` accessors with
`focused_registered_pane[_mut]`, keyed through the common pane registry's stable
focused ID. First-pane proofreading review actions are now covered directly;
reference open/focus availability is no longer gated on the historical
secondary-pane lookup. Focused temporary-pane lifecycle regressions and the
first-registered-pane review test pass. Warnings-denied terminal Clippy,
formatting, and `git diff --check` pass. Production PTYs pass for
`production_pty_independent_pane_buffers_external_reference_and_focus_workflow`
(1/1) and `production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard`
(1/1). The full terminal suite completed successfully: 439 passed, 0 failed (246.69s).

This is a narrow migration step, not completion of #79. Remaining architectural
work is to remove explicit pane-1 branches and `focus_primary_pane` routing;
replace positional `additional()` / `focused_additional_index()` access and
session fields with stable pane-ID records; remove the focused-buffer
`active_id` / dereference compatibility facade; move remaining live editor
state into document buffers while keeping cursor, selection, scroll, narrowing
and extra cursors pane-local; and make every rendered working view use the
same registry/layout geometry and contextual dispatch. Then verify dirty
multi-buffer Save All, bounded autosave, conflicts and recovery, plus the
complete open/restructure/edit/copy/paste/save/reopen workflow. Human UAT and
Windows Terminal-over-SSH prefix delivery remain open. Continue #79 before
returning to Scrivener profile fidelity and the rest of the v1.0 backlog.

The UAT packaging script is `tools/package_uat.sh`; it builds from a committed
revision, uses freshly generated synthetic samples and isolated preferences,
verifies package checksums and sample databases, smoke-launches before atomic
promotion, and never prunes existing bundles. Build the next numbered candidate
with `./tools/package_uat.sh`; launch the emitted `test-builds/alpha-uat-N-<sha>/run.sh`.

### Alpha UAT 70 — pane routing checkpoint — 1 December 2026

Frozen at `test-builds/alpha-uat-70-61205ef/` from pushed commit
`61205efe43ce263f5b691fc6bacb32263895e057`. Launch with:

```sh
./test-builds/alpha-uat-70-61205ef/run.sh
```

The isolated clean-archive release build passed. Both generated synthetic
sample databases passed SQLite integrity checks; the immutable bundle checksum
manifest passed before and after the package smoke; diagnostic argument
forwarding exited cleanly; the production PTY opened the sample project and
exited cleanly. Private manuscript fixtures are not included. This candidate
contains the generic focused-pane routing increment described above; human
acceptance remains pending. A GitHub REST API attempt to update #79 failed with
`error connecting to api.github.com`; retry when GitHub API connectivity returns.

## 1 December 2026 — pane buffer reuse by registered identity

Reference and temporary view reuse now searches every registered pane by stable
`PaneId`, rather than scanning only the legacy additional-pane slice. A matching
buffer already hosted in the first registered pane is focused/reused instead of
silently creating a duplicate. Added a regression proving this preserves the
single pane and its document identity. Focused reuse and multi-reference tests,
external-text/copy production PTY, three-pane restructure/edit/clipboard/save/
reopen production PTY, formatting, terminal Clippy with warnings denied, and
`git diff --check` pass. The production PTYs completed 1/1 each (30.61s and
76.51s). Alpha UAT 70 remains frozen at its documented source commit; this
follow-up is not included in that bundle. Human acceptance is still pending.

### Alpha UAT 71 — registered-buffer reuse checkpoint — 1 December 2026

Frozen at `test-builds/alpha-uat-71-8941ba9/` from commit
`8941ba937ab71d177181c54aab2b2a8a79874aa9`. Launch with:

```sh
./test-builds/alpha-uat-71-8941ba9/run.sh
```

This candidate includes the follow-up that resolves an already-open source
buffer across the complete pane registry, including the first registered pane.
The offline release build, two synthetic sample database integrity checks,
package checksum verification, diagnostic launcher smoke and production PTY
startup/open/clean-exit smoke all passed. It does not include private fixtures.
Human acceptance remains pending; Alpha UAT 70 is retained unchanged.

## 1 December 2026 — reference copy dispatch is pane-type based

Ctrl+C's dispatch guard no longer assumes that read-only reference panes are
always non-first panes. It now lets a read-only buffer reach its reference
selection handler regardless of registered pane number, while editable
manuscript buffers retain the shared selection-copy command. Added a regression
for read-only and manuscript buffer types in the first registered pane. The
focused dispatch test, existing read-only reference copy test, production
external-reference/copy/save PTY (1/1, 30.82s), terminal Clippy with warnings
denied, formatting and diff check pass. This small post-Alpha-71 correction is
not in the frozen bundle; it is not a claim of full #79 completion. GitHub
issue-comment updates are currently blocked by `gh api` failing to connect to
api.github.com.

## 1 December 2026 — pane-neutral editor/reference input routing

Removed pane-1 gates from editor mouse-position mapping, external-reference
keyboard/mouse routing, and editor PageUp/PageDown handling. A read-only external
buffer is now routed before the unattached-editor guard, so placing it in any
pane does not accidentally enable manuscript editing. The unattached-editor
safeguard now applies only to the unattached `manuscript-editor`/`empty-editor`
buffers; scratch and registered view buffers keep their intended interaction.

The first full run exposed four regressions: matching a reference against every
pane collapsed the intentional second view of the same manuscript buffer, and
a too-broad unattached guard swallowed Enter on Compile Results. The corrected
reuse rule creates one shared-buffer view from the current document, reuses an
existing non-current view, and keeps repeated opens from adding duplicates; the
unattached guard is scoped by source identity. All four failures now pass. Full
terminal suite: 443 passed, 0 failed (244.30s). Production external-reference /
clipboard workflow: 1/1 passed (30.63s). Three-pane author restructure/edit /
clipboard/save/reopen PTY: 1/1 passed (76.45s). Terminal Clippy with warnings
denied, formatting and diff checks pass. Human UAT remains pending; Alpha UAT 71
is frozen before this checkpoint.

### Alpha UAT 72 — pane-neutral input routing — 1 December 2026

Frozen at `test-builds/alpha-uat-72-85051bf/` from commit
`85051bf8a9811de2bd32abf93fa7c001e82e6136`. Launch with:

```sh
./test-builds/alpha-uat-72-85051bf/run.sh
```

The clean offline release build, synthetic sample database integrity checks,
launcher diagnostics, package checksums and PTY sample-open/clean-exit smoke
passed. This candidate contains the pane-neutral editor/reference input-routing
correction. Private manuscript fixtures are excluded; human UAT remains open.
Alpha UAT 71 remains unchanged.

## 1 December 2026 — first-pane external-text PTY coverage

Added a production PTY journey that opens an external Org/text file into focused
Pane 1 while Pane 2 remains registered. It selects and copies the external
text, attempts to type into the read-only view, confirms the source file is
unchanged, and verifies the original manuscript prose remains persisted. The
new PTY passes (1/1, 6.88s); Python syntax compilation, formatting, terminal
Clippy with warnings denied, and diff checks pass. This adds coverage for the
pane-neutral routing already included in Alpha UAT 72; no production behavior
changed in this checkpoint.

## 1 December 2026 — save dirty-state checks use explicit buffer identity

The save and Save All paths now query dirty state through the active or focused
buffer's stable ID instead of the `DocumentBuffers` active-buffer dereference
facade. Challenge checkpointing clears the dirty flag on the resolved buffer
explicitly and reports a missing buffer rather than mutating fallback state.
The unattached-buffer save guard, stale-save conflict, independent multi-buffer
save, and Save All conflict-preservation regressions pass (4/4); terminal
Clippy with warnings denied and formatting checks pass. The previously running
full terminal suite completed at the preceding assembly-draft checkpoint with
454 passed, 0 failed (249.14s). This increment does not remove the remaining
active-buffer facade usages; #79 and human acceptance remain open.

## 1 December 2026 — proofreading suggestions target scene buffers explicitly

Accepting a proofreading suggestion now reads the scene's saved hash and dirty
state, pushes undo history, and replaces the text through its stable
`scene:<id>` buffer key. A focused regression deliberately points the legacy
active-buffer facade at unrelated scratch text, then verifies that the
suggestion updates only the scene, leaves scratch text intact, and records
undo history on the scene. The new regression plus existing suggestion
acceptance and stale-source tests pass (3/3); formatting and terminal Clippy
with warnings denied pass. The active-buffer facade remains and #79 is still
open pending complete migration and human acceptance.

## 1 December 2026 — conflict recovery uses the focused document buffer

“Keep My Changes” now takes manuscript text, saved hash, and history from the
focused scene/content-unit buffer identity instead of whichever buffer the
legacy active facade references. It preserves the competing disk revision in
the recovery file, writes the selected in-memory version, and clears history
only on that document after a successful save. The conflict Save All recovery
regression now deliberately points the facade at unrelated scratch text and
verifies both manuscript recovery and scratch preservation; it and the stale
save conflict regression pass (2/2). Formatting and terminal Clippy with
warnings denied pass. The facade and remaining #79 work are still outstanding.

## 1 December 2026 — editorial review updates the scene buffer by identity

Review merge, conflict resolution, and DOCX tracked-change acceptance now
refresh the saved text and hash in the matching `scene:<id>` buffer rather
than replacing whichever buffer is active. The merge-conflict path checks
focused-buffer dirty state before switching scenes. Existing review-merge and
DOCX acceptance regressions now keep the active facade pointed at unrelated
scratch text and verify that the intended manuscript buffer changes without
altering scratch content. Both tests, formatting, and terminal Clippy with
warnings denied pass. The compatibility facade remains; #79 and human
acceptance are still open.

## 1 December 2026 — snapshot restores refresh scene buffers by identity

Whole-snapshot and selected-line restoration now reload saved prose, hash, and
clean state into the matching `scene:<id>` buffer rather than changing the
legacy active buffer's metadata while leaving its text untouched. Buffers not
currently loaded are not fabricated or replaced. A regression exercises both
restore commands while the active facade points at unrelated scratch text,
including a stale scene view, and verifies persisted and in-memory prose,
hashes, dirty state, and scratch content. It and the existing revision-hunk
workflow pass; formatting and terminal Clippy with warnings denied pass.

## 1 December 2026 — project history operations preserve all open buffers

Git snapshots, backups, retrievals, and restore/recovery actions now run
Save All across dirty manuscript documents and abort if any dirty editor buffer
remains unresolved. A project-history restore preserves its preview token
through Save All, refreshes the restored scene by stable ID, and routes a pane
whose scene was removed to a fresh pane-local scratch buffer instead of
clearing whichever buffer is active. Scene and archived-scene restores also
update only the matching scene buffer.
Regressions verify both open dirty scenes are saved before a Git snapshot,
unresolved hidden dirty text blocks a snapshot, and single-scene/full-project
restores preserve unrelated scratch content. These four tests, formatting and
warnings-denied Clippy pass. The full terminal suite at the preceding
checkpoint passed 456/456 (249.31s). A subsequent full run at fa1f92f
passed 458/458 (280.06s). The follow-up
scratch-detachment change also passes the full-project restore and scene-removal
regressions, formatting, and warnings-denied Clippy.

## 1 December 2026 — revision restore follows selected scene identity

Revision restore prompts and confirmations now check dirty state on the
selected snapshot's scene buffer, not the legacy active buffer. Successful
whole-document and hunk restores reload persisted text/hash into that scene's
buffer even when another buffer is active. The new regression proves unsaved
selected-scene text blocks restoration and that a confirmed restore updates
only the intended scene while preserving scratch text; it and existing full
snapshot/hunk restoration tests pass. Formatting and terminal Clippy with
warnings denied pass. The 458-test full suite noted above does not include this
revision restore follow-up.

## 1 December 2026 — project transitions account for every dirty buffer

Creating a project, taking a project backup, entering or leaving the tutorial,
and restarting it now guard or Save All across the complete buffer registry,
not only the legacy active buffer. The project-history Save All helper is
shared for these transitions and refuses to proceed when hidden dirty buffers
remain unresolved. Added a regression that keeps a dirty first-scene buffer
hidden behind a clean active second-scene buffer and verifies new-project
creation does not switch projects or discard the edit. The new test and
existing project creation/switching and tutorial workflow regressions pass;
formatting and warnings-denied Clippy pass. These changes are not covered by
the 458-test full run at fa1f92f.

## 1 December 2026 — Save All reports hidden temporary buffers

Save All no longer returns a success-shaped confirmation when dirty scratch or
unattached buffers remain outside the focused pane. It reports the remaining
buffer category and keeps its dirty state until the author resolves it. Added
coverage for hidden scratch buffers and confirmed that Git snapshot creation
continues to refuse unresolved text. Save All conflict continuation, hidden
scratch, Git snapshot refusal, and new-project preflight tests pass; formatting
and terminal Clippy with warnings denied pass. Pane closure also saves all dirty
documents before removing a pane; a regression verifies that a hidden dirty
scene is persisted when another pane is closed. Pane closure and tutorial
transition tests pass. The full run at 5e74e36 finished with 459 passed and
1 failed (246.89s): one test still expected the former “Save the manuscript
buffer” wording after the preflight message was deliberately broadened. That
assertion has been updated. The full terminal unit suite on 762aa1a passed
462/462 (246.97s). The subsequent 463-test result is recorded in the focused
buffer-ownership entry above.

## 6 December 2026 — spelling findings show ranked suggestions inline

The selected spelling finding now carries a cached list of Aspell suggestions and
shows those candidates in the review pane before opening the optional selection
overlay. Moving between findings or source documents refreshes the list; after a
correction, suggestions for the next remaining finding are loaded. Correction
commands reuse the cached list and fall back to Aspell if it is empty. The review
result scroll offset was adjusted for the added suggestions row. No manuscript
text is changed until the author selects a replacement.

Focused verification: spelling review rebasing/stale-text and Ignore Once unit
tests passed; the production PTY non-first-suggestion workflow passed and now
asserts that ranked suggestions are visible before the overlay. The broader-scope
Save Project and document-identity PTY workflow passed. `cargo check -p
writers-ide-terminal`, terminal all-target Clippy with warnings denied, workspace
format check, PTY Python syntax check and `git diff --check` passed. This is
focused verification, not a full terminal/workspace regression. The complete
Word-style review controls and human acceptance for #33 remain outstanding.

## 6 December 2026 — spelling review controls are labelled in the pane

The Spell Check pane now lists the ordinary review actions by name alongside
their keyboard routes: Replace, Ignore once, Ignore all, Add to dictionary,
Previous/Next finding, Follow text, Close and Scope. The footer no longer
presents the actions as a cryptic string of letters. Regression coverage checks
the rendered labels and the selected-finding correction flow. The result-list
scroll offset accounts for the added guidance. Focused review and production
PTY suggestion workflows pass, as do terminal check, strict Clippy, formatting,
Python PTY harness syntax and diff checks. This improves discoverability but
still does not provide the complete Word-style interactive controls requested
in #33; human acceptance remains open.

## 6 December 2026 — #79 three-pane outline and dirty-peer acceptance journey

At `75b668c`, the production PTY journey
`production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard`
passed in 139.90 seconds. It exercises the registered Outline plus two
independent editor panes, opens an Outline-selected manuscript scene while a
second pane holds unsaved scratch text, and verifies the third pane's view and
selection survive focus changes. This covers an Alpha 65 outline/focus
acceptance case without restoring legacy primary/secondary routing. No full
suite was run; the elapsed time is recorded to inform future tier selection.
Implementation, automated verification and human acceptance remain separate;
#79/#44 UAT gates are still open.

## 6 December 2026 — Spell Check footer and source-context regression

The Spell Check footer now describes Up/Down as selecting an error, Enter as
following it in the manuscript, and Esc as closing the checker. The production
PTY non-first-suggestion journey asserts that the displayed source title is
present and that “No manuscript open” is absent. An initial assertion expected
an `Active:` status marker that this layout intentionally suppresses; the
rendered screen showed the source title, so that invalid test assumption was
removed rather than changing unrelated status behavior. The corrected PTY
passed (1/1, 11.00 s); formatting, terminal check, strict Clippy, harness syntax
and diff checks passed. This verifies the UAT 89 context requirement in this
workflow but does not close #33 human acceptance.
# Current checkpoint — 13 December 2026

- **Source:** pushed `b6d4b6524aad4d81630009b4bc351a02569d8326`.
- **Exploratory UAT:** Alpha 116 at `test-builds/alpha-uat-116-b6d4b65`; launch
  with `./test-builds/current-test/run.sh`.
- **Verification:** isolated locked release build, package integrity and
  relocation, sample database, launch/open/clean-exit, pane regression, and
  diagnostic PTY passed. This is not full T4; human acceptance is pending.
- **Retention:** older author environments were inspected read-only. Unique
  preferences/tutorial/diagnostic data and checksum mismatches prevent safe
  cleanup; no package or author data was deleted.
- **Current work:** continue approved #102 analytical reports/drill-down and
  other Beta 1 author workflows. Alpha 110 and earlier human retests remain
  open; do not equate focused tests with acceptance.
- **GitHub:** API unavailable in this checkpoint; latest comments on #105,
  #106, #112 and #114 could not be independently retrieved.
# Current checkpoint — 13 December 2026

Plotline progression gaps now list navigable boundary scenes. The focused
identity test (1/1) and production Analysis PTY journey (1/1) pass, along with
formatting, warnings-denied terminal Clippy, PTY syntax and diff checks. The
implementation is partial #102 work; T4 and human acceptance remain open. The
latest package is exploratory Alpha 116 from `b6d4b6524aad4d81630009b4bc351a02569d8326`.
# Current checkpoint — 13 December 2026

Chronology ambiguity rows now expose both contributing scenes as navigable
results. The focused interval/identity test (1/1), production Analysis PTY
(1/1, 11.30 s), formatting, warnings-denied terminal Clippy, harness syntax
and diff checks pass. T4 and author acceptance remain open. Alpha 116 remains
the latest immutable exploratory package and does not contain this correction.
# Current checkpoint — 13 December 2026

Character interaction reports now expose their contributing shared scenes.
Focused identity and production Analysis PTY checks pass, as do formatting,
warnings-denied terminal Clippy, PTY syntax and diff checks. The Analysis pane
clips the full interaction count at its current width; the author-facing
summary remains visible and no display behavior was altered. #102, T4 and
human acceptance remain open.
# Current checkpoint — 13 December 2026

Custom metadata Analysis now lists Scene contributors under each scene-level
value distribution. The focused denominator/identity unit test and production
Analysis PTY pass. #102 remains partial; this is not T4 or human acceptance.

## 13 December 2026 — #102 required metadata completeness

Required custom metadata completeness is now reported per applicable Book,
Section, Chapter and Scene, with denominators, missing owner names and a
navigable Required fields subsection; optional fields are excluded. Focused
unit and production Analysis-menu PTY tests pass, along with terminal strict
Clippy, formatting, Python harness syntax and diff checks. No T4 or human
acceptance is claimed. Saved reports and remaining #102 requirements remain
open.

## 13 December 2026 — metadata completeness consistency

Custom metadata distribution now agrees with required-field completeness for
empty defaults by using one shared value-presence rule. The production PTY also
verifies Enter from a missing Scene result opens the corresponding scene.
Focused unit/PTY, strict terminal Clippy, formatting, harness syntax and diff
checks pass; no T4 or human acceptance is claimed.

## 13 December 2026 — #102 parallel event lanes

The Characters Analysis category now shows existing story events in separate
character lanes, sorted by known story-time start with interval and
participation role; scene links are listed in manuscript order, and event-only
records remain visible. Enter on a linked scene opens its manuscript document.
Focused unit and production PTY checks pass; strict terminal Clippy, formatting,
PTY syntax and diff checks pass. The view is text-based; graphical timelines,
explicit off-camera event roles, remaining #102 scope, T4 and human acceptance
remain open.

## 13 December 2026 — #102 Scene Purpose analysis

Structure & budgets now shows the distribution of standard Scene Purpose,
including scene/word denominators, associated words, unspecified scenes and
contributing-scene drill-down. Focused unit and production Analysis PTY pass.
Strict terminal Clippy, formatting, harness syntax and diff checks pass. This
is partial #102 work; T4 and human acceptance remain open.

## 13 December 2026 — #102 recorded character conflict profiles

Analysis > Conflict Analysis now reports explicit denominators for defined
characters with recorded internal/external conflict profile text, lists the
author-entered values, identifies characters with neither value, and exposes
associated-scene drill-down. This is profile coverage, not inferred or typed
conflict classification. Focused unit and production PTY tests pass, including
opening the correct contributing scene. Strict terminal Clippy, formatting,
Python harness syntax and diff checks pass. Saved reports, typed conflict
taxonomy, remaining #102 requirements, T4 and human acceptance remain open.

## 13 December 2026 — #102 manuscript heading hierarchy

Structural Analysis now inventories semantic Markdown headings across current
Scene and prose-document buffers, gives H1–H6 totals, notes potential level
skips, and identifies documents without heading markup when other headings
exist. These are descriptive observations, not automatic completeness
judgments. Result rows identify their source; Enter opens the uniquely titled
Scene or prose document and refuses ambiguous titles. Focused unit tests and a
production Analysis PTY passed, including navigation to a Preface prose buffer.
Strict terminal Clippy, formatting, PTY harness syntax and diff checks remain
the targeted verification for this increment; T4 and human acceptance remain
open.
## 13 December 2026 — #115 standard Book front-matter field workflow

Tools > Book Metadata now provisions the approved Subtitle, publication
date/year, publisher, ISBN, edition, copyright, rights and disclaimer fields
as optional typed Book metadata using the existing owner-field infrastructure.
Title, Author and Genre retain their existing canonical project fields. Field
names are compiler variable names. Provisioning is explicit and idempotent;
an active/archived collision stops provisioning before it creates any new
fields. Three focused story-app tests pass, including compile + unchanged
source + reopen and name-collision safety. The production Publish-menu PTY
edits Subtitle and publication year, and compiles both alongside Title,
Author, Genre and custom `cover-artist` (1/1, 39.54 s). Strict affected-crate
Clippy, formatting, harness syntax and diff checks pass. This is automated
verification only; human UAT and full T4 remain open.

## 13 December 2026 — #102 publication inclusion analysis

Analysis now shows current Scene inclusion flags, explicit Scene and word
denominators, included/excluded percentages and drill-down rows. The report is
clearly labelled as current project flags, not profile-specific effective
inclusion. Focused unit and production PTY passed; strict terminal Clippy,
formatting and diff checks passed. PTY duration was 111.63 seconds. Broader
#102 reporting, profile-aware inclusion, full T4 and human acceptance remain
open.

## 13 December 2026 — #102 Spanish readability

Added Spanish-specific Fernández-Huerta reading ease using estimated Spanish
vowel nuclei, with transparent methodology and short-sample qualification.
Focused formula/syllable unit and production per-document/chapter readability
PTY passed; prior English/Swedish and unsupported French behavior remains
covered. Human linguistic validation, additional languages, broader #102
coverage, T4 and acceptance remain open.
## 13 December 2026 — workflow corrections after T4 failures

The current authoring focus is coherent, dependable workflows: editor,
Outliner, persistence and compiler first, then remaining v1.0 requirements and
stability work, with analytics prioritized when it directly supports writing
decisions. The author's suggested 40/25/25/10 allocation is a priority guide,
not a measured completion ratio.

**Implemented in the current uncommitted increment:** preserve the selected
Scene when moving between Scene Cards and Outline; display multiline synopsis
paragraphs as paragraphs in the Selected Outline Item panel; align affected
regression journeys with the author-facing dispatcher and currently approved
keybindings. **Automated verification:** terminal binary tests pass (761
passed, 0 failed, 4 ignored); related production PTYs, strict terminal Clippy,
formatting and PTY harness syntax checks pass. **Not verified:** full T4 after
this increment and human acceptance. The earlier T4 attempt at `c438220`
failed eight terminal unit cases, now addressed by this increment; its full
workspace and production PTY stages were not reached. Human acceptance remains
open.

## 13 December 2026 — publication heading and TOC author workflow

Added a production PTY journey that changes publication-profile Section
heading visibility and TOC inclusion, sets independent overrides on a selected
Section, then reopens and compiles. It verifies rendered Markdown heading/TOC
behavior and unchanged manuscript prose. The focused PTY passed (1 passed,
20.31 seconds), along with `cargo fmt --check`, Python harness compilation and
`git diff --check`. No T4 run or human acceptance is claimed. Alpha UAT 121 is
the latest packaged snapshot and remains immutable. Continue authoring workflow
verification and the outstanding v1.0 backlog.

Implementation completeness, automated verification and human acceptance are
separate. Do not describe this increment as a release candidate or as complete
UAT acceptance. Immediate next step is to review and push the focused change,
then continue integrated editor/outline/compile workflows.
## 13 December 2026 — split-pane Outline workflow retest

Production PTY `a_split_pane_keeps_the_full_interactive_outline_and_independent_editor_view` passes (1/1, 71.34 s) after aligning its navigation and render waits with the selectable Book root and per-pane selection/detail behavior. It verifies two different pane contexts, Outline edits, second-scene editing, File-menu save, focus restoration, clean exit and persisted prose/hierarchy on reopen. A preceding isolated run had one transient File-menu wait failure after the secondary edit; the same Ctrl+/ route passed on rerun, so no implementation root cause is established. This is not a full T4 rerun; its exact baseline remains failed.
## 13 December 2026 — stale hierarchy and startup assumptions in PTY tests

The continuous-outline PTY and delayed/missing cursor-report PTY now pass on current source. Root cause was stale test setup: an extra selectable Book root changed the hierarchy navigation offset, and the cursor test expected obsolete Included/Excluded cards and dismissed the startup chooser only if it appeared within one second. The corrected complete workflow and both cursor-timeout cases pass. These corrections preserve rendered-content, resize-survival, no-cursor-query, editing, save and reopen checks. Full T4 has not been rerun after these updates.
## 13 December 2026 — tutorial, Unicode review, and structural undo retests

The tutorial, external Unicode-review and structural removal undo/redo production PTYs now pass focused reruns. Tutorial expectations now match unified Scene Cards; Unicode review selects the affected Scene before choosing Selected branch, and confirms read-only inspection without adoption; structural removal undo/redo passes unchanged. Full T4 remains outstanding after the `5db75b4` baseline and is not represented as passed.
## 13 December 2026 — independent reference-pane author workflow

The end-to-end production PTY for independent panes and external references now passes (1/1, 100.63 s). It verifies independent Outline/Editor state, changes a pane to an external read-only text buffer, and switches that same pane back to Outline without adding a third pane. The earlier failure was a test synchronization issue at the Buffer-menu close/redraw boundary. Human acceptance on Windows Terminal/SSH remains open; T4 has not been rerun.
## 13 December 2026 — current regression position

T4 on exact `6756d3a1378823664f3ceef148817b677fb8b6d6` completed the workspace and terminal suites but was **not clean**: production PTY finished 171 passed, 9 failed, 1 ignored. The exact log is `/tmp/wide-t4-6756d3a-unsandboxed.log`. All nine failures have since passed individually after correcting obsolete rendered-output expectations and input/menu synchronization in the PTY harness. One genuine Search → Cards → Outline selection defect was fixed in `switch_view_in_focused_window`: the selected item of the active pane view now outranks a stale contextual `scene_id`. The end-to-end production journey confirms the searched Scene 05 remains selected in Outline. Inline character creation/association/save/quit passed twice when isolated, so its suite failure appears load-sensitive; keep its exit evidence under observation.

Formatting, Python compilation, `git diff --check` and warnings-denied terminal Clippy pass. Full T4 has **not** been rerun after the corrections, so current T4 status remains unverified and no release gate is claimed. Human UAT remains open. Next: commit/push this coherent correction, then repeat T4 on the exact pushed revision and continue remaining Beta 1 requirements.
## 14 December 2026 — #114 arbitrary recursive hierarchy in progress

Latest pushed implementation: `b8ce72b` (`feat(outline): move branches into nested scenes`).

Latest #114 issue body/comments explicitly require arbitrary nesting of
Sections, Chapters and Scenes under the Book, superseding the older
leaf-Scene hierarchy table. The in-progress schema-65 increment adds Scene
parent identity, mixed ordering and cycle/lifecycle validation; app manuscript
ordering and production Outliner rendering now traverse nested mixed items.
Creating a Scene after a selected nested Scene retains its parent and sibling
position, verified through the production menu/PTy flow and save/reopen.

Evidence: storage T3 174/174 (no storage changes followed), app T3 91/91,
focused terminal unit + production PTY hierarchy workflows pass, workspace
check and warnings-denied Clippy for all three affected crates pass. The PTY
creates a nested Scene, moves another Scene under it, moves a Section/Chapter
branch beneath a Scene, saves and verifies persisted identities after reopen.
Bulk creation under Scene parents, remaining recursive consumers, full T4 and
human acceptance remain outstanding. Full T4 and UAT are not claimed.

## 14 December 2026 — focused recursive creation and schema 66 correction

Production Outline creation now supports Scene, Chapter and Section children
under a selected Scene. Commands resolve the focused pane's selected identity,
reveal the new branch and select the created item. Mixed sibling insertion
uses the next stored position after the highest existing sibling. Migration 66
scopes the legacy root structural-position index to the Book root; opening a
schema-65 project creates a verified pre-upgrade backup before migration.

Verification: nested hierarchy create/save/reopen PTY, mixed movement PTY and
Book-root workflow PTY pass. The affected storage suite passes 176/176 after
correcting the stale schema-version assertion and v65 upgrade backup
threshold. Strict storage/terminal Clippy passes. Workspace T4 and human
acceptance remain open.

## 14 December 2026 — recursive hierarchy recovery in progress

Current uncommitted storage correction extends recoverable structural subtree
archive/restore/redo across mixed Scene and structural parent edges. It fixes a
reproduced lifecycle-trigger failure, preserves active/pre-archived members,
owned prose and Scene status, and rejects recovery when the recorded subtree's
member identities have changed.

Evidence: storage T3 passed 182/182 before the final identity-set guard;
after the guard, focused mixed-subtree archive/restore/redo, changed-descendant
redo conflict, and existing populated-subtree recovery regressions pass.
Warnings-denied storage Clippy, formatting and diff checks pass. Latest
implementation commit remains `f182617`; the working change is not yet
committed. No full T4 or UAT package is claimed. Human UAT remains open.

The production chapter-removal PTY now includes a Scene-owned Section and
nested Scene. Its menu deletion, reopen, compile omission and full restoration
journey passes (1/1, 7.00 s), verifying the persisted nested parent identity and
text. After the membership guard, focused storage tests for mixed recursive
recovery, post-undo descendant-change conflict and existing populated-subtree
recovery all pass. No full T4 or human acceptance is claimed.

A focused #105/#114 storage regression now covers budget propagation where a
structural subtree is parented by a Scene: archive and restore redistribute a
100-word parent target 50 → 100 → 50/50. It passes, with warnings-denied
storage Clippy, formatting and diff checks. This test was added after the
182/182 storage suite run; no new full storage T3 or T4 is claimed.

## 14 December 2026 — Alpha UAT 124 verification checkpoint

Full T4 on exact pushed source `78c8e0b` ran 775 terminal binary tests and the
workspace suites successfully, then failed in production PTY: 175 passed, 18
failed, 1 ignored (3,790.58 seconds). Retained diagnostics:
`/tmp/wide-t4-78c8e0b.log`. Targeted reruns now pass for the reported hierarchy,
non-primary pane, three-pane clipboard, Search return, collapsed destination,
analysis drill-down and related authoring paths. The Chapter insertion PTY
found and fixed creation of a structural item below a Scene; new Chapter
placement now follows the Beta 1 leaf-Scene hierarchy and the exact production
shortcut/save/reopen journey passes. Analytics selection now tracks the visible
result identity rather than relying only on a potentially stale row index.

Status separation: implementation corrections are in progress; targeted
verification passes for the named journeys; the T4 gate is still failed on
`78c8e0b` and must be rerun against the next pushed exact revision; human
acceptance has not occurred. GitHub issue refresh temporarily failed because
`gh` could not connect to `api.github.com`. Next: finish targeted checks, push,
repeat T4 at the coherent integration checkpoint, and package Alpha 124 only
with exact verification evidence. The independent build and launch procedure
remains `tools/package_uat.sh` plus the generated bundle's `./run.sh`.

## 14 December 2026 — Book-level Quick Compile

Quick Compile is available in Publish and uses a per-project format chosen
through Book Metadata (EPUB default). It saves pending manuscript changes,
compiles with the existing pipeline and protects unrelated or externally
changed files from overwrite. The production PTY test sets DOCX through the
inspector, checks generated manuscript content and verifies the overwrite
guard; the project-setting reopen test also passes. `cargo check`, formatting,
Python syntax and diff checks pass. No full T4 was performed. Beta 1 human
acceptance and the historical failed T4 remain open; next mandatory scope item
is B33 subtree promotion/demotion with descendant type conversions.

The same PTY journey verifies Book metadata `<$cover-artist>` substitution in
the generated DOCX while preserving the manuscript source and metadata across
reopen. This is targeted retained-scope verification, not publication-fidelity
acceptance or full T4.
## 14 December 2026 — conversion hierarchy safety

Section-to-Chapter storage conversion now preflights direct child types and
rejects a Chapter child before mutating any data. Regression covers unchanged
node kinds, Scene placement, prose and reopen integrity. Conversion tests 2/2,
the legacy schema-upgrade conversion 1/1, focused rejection 1/1, strict
storage Clippy, formatting and diff checks pass. Full subtree type conversion
under #120 remains outstanding; no human acceptance is claimed.

Alpha 89 reappeared only as a LibreOffice preferences directory; its sole file
matches the separately preserved copy by SHA-256. Its origin is unverified,
and the packaging script does not allocate or build Alpha 89. The duplicate
was removed after verification. If it reappears, identify the creating process
before removal.
# 18 December 2026 — latest T4 / targeted regression status

T4 on exact revision `17aeea1c91f90c7fbe4ce94a0f9c44836aaaec66` is failed
and incomplete: 801 terminal unit tests passed (4 ignored), then production
PTY reported 213 passed, 25 failed and 1 ignored. Cargo stopped before later
workspace suites. Full diagnostics: `/tmp/wide-beta1-t4-17aeea1c.log`.
Do not claim a release gate pass.

Current uncommitted corrective work fixes three Analysis report groupings and
revises stale PTY navigation/assertions for the production report tree. Three
unit cases pass, the analysis production PTY group passes 13/13, and the
live-count/paste/undo-redo/autosave/save/reopen production PTY passes 1/1.
Two additional stale harness assumptions are corrected: the SIGHUP recovery
test now accepts WIDE's caught-signal clean exit while still verifying recovery
content, and the external Unicode review test chooses the explicit exit-anyway
path when external conflict makes a consistent backup impossible. Both PTYs
pass individually, preserving recovery and conflict checks. Strict terminal
Clippy, formatting, Python syntax and diff checks pass. Human acceptance remains
open; no full T4 rerun has been started. Current next task: isolate another
reproducible Beta 1 authoring failure from the retained T4 log.

The literal-tab projection regression is corrected: leading-tab documents now
use the source-preserving inline projection so the tab remains visible at the
configured width. Story-document 48/48 and focused indentation PTYs 2/2 pass;
strict Clippy, formatting and diff checks pass. Human acceptance and full T4
remain open.

The Scene Custom Metadata production PTY's prompt expectation is corrected as
well; the complete create/rename/associate/save/reopen/query workflow passes
1/1 in 291.20s. This is a harness correction, not human acceptance.

The remapped-pane identity production PTY now passes (1/1): diagnostics expose
the fixed Scratch singleton identity needed by the assertion but continue to
hash external paths, and recovery checks the shared Scratch contents across
successive split/close cycles. This confirmed the singleton behavior rather
than a new buffer per pane. Human acceptance remains open.

## 18 December 2026 — Section-under-Chapter movement correction

Pushed `510dfd2d`: corrected an over-restrictive author-facing hierarchy filter
that had rejected Sections as children of Chapters, despite the approved
matrix. Move To and Shift+Up/Down now offer the valid Chapter destination for
Sections while Scenes remain leaves in Beta 1. The hierarchy destination and
reordering unit tests pass 2/2. A production PTY moves a populated Section
under a Chapter, saves/reopens, then returns it under a Section and verifies
identity and prose persistence (1/1). Formatting, Python PTY syntax, strict
terminal Clippy and diff checks pass. Full T4 and human acceptance remain open.

The explicit Outline → Move To path is covered separately: the production PTY
visibly selects `Chapter: Chapter Bridge`, moves the populated Section, then
checks saved/reopened parent identity and prose. It and the existing
Section-to-Section Move To PTY pass 2/2. This is Linux automation, not human
acceptance.

The production pane-prefix PTY now has an isolation selector for individual
Screen/tmux runs; its default continues to exercise both. Host runs passed
through tmux (16.36s), Screen (16.62s), and combined (33.33s). One earlier
combined attempt failed at blank Screen startup before WIDE rendered; both
isolated reruns and the combined rerun passed. Classify the single failure as
intermittent PTY startup readiness, not a confirmed WIDE pane defect. The
sandboxed skips are not counted; Windows Terminal-over-SSH acceptance remains
open.

The normative HIER-01 clause was aligned to the author-approved Beta 1 matrix:
Book→Section/Chapter/Scene; Section→Section/Chapter/Scene; Chapter→Section/Scene;
Scene→none. “Part” is documented as a Section title. All consumers are directed
to apply the same matrix; recursive Scene support remains outside Beta 1
acceptance.

HIER-04 direct conversion was then completed for active Outline selections:
Change Outline Type now accepts Scenes, Sections and Chapters. Scene↔Section/
Chapter conversions preserve the stable identity and prose buffer, transfer
typed metadata between owner kinds, and keep Scene relationship rows on the
archived Scene identity for reverse conversion. Publication inclusion also
moves to/from the content-unit exclusion record. Unplaced Scenes convert to a
visible Book-root item. Structural items with children cannot become leaf
Scenes; invalid parent/type combinations fail transactionally. Terminal focused
tests pass 4/4, storage conversion tests pass 2/2, the production Scene↔Chapter
and Scene↔Section PTY round trips pass 1/1 (27.24s), and populated
Section↔Chapter subtree PTY
passes 1/1 (24.66s). Human acceptance and T4 remain open.
# 18 December 2026 — Alpha 167 UAT reconciliation / inactive Characters pane

Reviewed all three #105 author reports, findings 167-01 through 167-45, against
#120, #121, the completion register and current source. The complete item-level
triage and grouped implementation order are in
`docs/UAT_ALPHA_167_RECONCILIATION.md`; the Beta register and handover link it.
Reports contain 30 P1 and 15 P2 findings, several explicit narrow human passes,
and unaccepted/blocked workflows. These remain distinct from subsequent
automated evidence.

Confirmed the 167-03 inactive Characters pane bug in source: generic Switch
View used `workspace:Characters`; inactive renderer conditions required
`workspace:characters`, so both inactive render paths used the generic
placeholder. Added canonical workspace key generation plus legacy
case-insensitive recognition in both rendering paths. Extended the production
three-pane author journey to move focus away immediately after opening
Characters and assert that Cast and Character profile render before any
character command. The Character group/key unit passes 1/1 and the production
three-pane Character/Scene Metadata PTY passes 1/1 (43.30s) after canonical key
generation. `cargo fmt --all -- --check`, PTY Python compilation,
`git diff --check`, and terminal Clippy with warnings denied pass. Human
acceptance and T4 remain open. The same audit found separate activity-source
identity risks; do not claim all pane findings solved by this correction.
# 19 December 2026 — Alpha 180 UAT checkpoint

Alpha 180 (`707bcb0d27c138fc84a187496fdaa1b5bcb92039`) is packaged at
`test-builds/alpha-uat-180-707bcb0`; `test-builds/current-test` points to it.
Package checksums, isolated release build, synthetic samples, launch/sample-
open/clean-exit, pane-prefix and diagnostic PTY smokes passed. T4 was not run;
human acceptance is pending. The focused Grammar re-anchor unit and production
workflow pass; ambiguity and multi-finding Undo/Redo remain open. Continue the
pane/activity matrix from `docs/DEVELOPMENT_HANDOVER.md`.
# 22 December 2026 — basic chronology increment (worktree)

Gregorian fictional-calendar origin, per-book named deadlines, date-only
whole-day bounds, exact countdown/expiry, Timeline rendering, Scene Metadata
editing, and configurable Story time/Duration/Deadline Outliner columns are
implemented over existing StoryTime and pane infrastructure. Chronology is
still optional/default-off. Focused unit, persistence/backup, terminal and
production PTY verification passes; strict Clippy and format checks pass.
Human acceptance, the larger multi-pane chronology scenario and T4 remain open.
Chronology source is included in Alpha 199 (`dee3a007d2e7834c36e73989e58f95dc6138529b`), current-test points to `test-builds/alpha-uat-199-dee3a00`. Package build/integrity and startup, sample-open/clean-exit, panes and diagnostic smoke passed. Critical 33-workflow gate FAILED at the unsafe project-close backup PTY; the same test passed twice alone but the packaged run failed to show its failure choices. It remains P0/unclassified, documented in #124 and the package log. Exploratory only; no T4 or human acceptance claim.

# 22 December 2026 — failed-close PTY diagnostic follow-up

The exact failed-backup Close Project PTY passes in three isolated reruns after
its Alpha 199 critical-gate failure (most recent 1/1, 5.75s). No application
change was made. Failure output now includes backup transition/key trace in
addition to the rendered screen and menu dispatch. This is diagnostic coverage,
not a corrected P0 or a green gate; Alpha 199's clean-package gate remains
failed and #124 remains open.
