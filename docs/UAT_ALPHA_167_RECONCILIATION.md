# Alpha 167 UAT reconciliation

**Source:** the three author reports on issue [#105](https://github.com/rdearman/WritersIDE/issues/105), comments [7845269093](https://github.com/rdearman/WritersIDE/issues/105#issuecomment-7845269093), [7848824350](https://github.com/rdearman/WritersIDE/issues/105#issuecomment-7848824350), and [7849663023](https://github.com/rdearman/WritersIDE/issues/105#issuecomment-7849663023).  
**Scope:** retained Beta 1 requirements in #120 and linked work; no requirement is downgraded by this triage.  
**Status vocabulary:** *UAT failed* is the author's observation on Alpha 167; *automated only* means later source/tests do not yet amount to author acceptance; *partial* records a usable part alongside a failure; *accepted* is limited to the explicit human pass noted below.

**21 December follow-up:** the 167-27 batch-generation Undo/Redo gap is
corrected in current worktree source. One Ctrl+Z removes a whole 25×3
generation and one Ctrl+Y restores the same identities/order, including across
project reopen. Undo refuses if generated prose or additional child content
has been added. See the updated row and completion register for test evidence;
human acceptance is still pending.

## Alpha 185 follow-up — current source correction, human retest pending

Alpha 185's #124 report confirms a common activity-lifecycle issue: Spell
Check navigation had a second selected result while the manuscript retained
its first transient marker, and generic Escape dismissal retired the activity
without clearing that marker. The source activity now follows Up/Down to the
selected finding and clears its shared-buffer highlight when the temporary
activity is dismissed. A unit checks the exact second byte range, yellow
render style and cleanup; a production PTY checks terminal yellow output,
second-finding navigation and Escape. Automated evidence is focused, not T4;
human acceptance is pending.

The P0 exit finding is addressed in the same lifecycle/data-safety checkpoint:
Quit Without Saving and Close Without Saving no longer call the storage
baseline restore when the author's explicit choice is to leave without saving.
When conflict prevents restoration, the application exits/closes without
writing project files, session state or a required backup; the external file
remains unchanged. Tests use disposable projects with an external file
conflict and rejected backup destinations. This is not permission to weaken
ordinary conflict or backup checks. The correction is not yet human accepted.

## Findings register

| ID | Priority | UAT observation and requirement | Current disposition / workstream |
|---|---:|---|---|
| 167-01 | P2 | Shared file chooser must show active region using double-line border, inactive region single-line, without colour dependence. | **Automated only:** current source has TestBackend and picture-import PTY coverage; human retest open. Shared dialogue focus and persistence workstream. |
| 167-02 | P1 | Scene Metadata was not discoverable; View → Open Scene Metadata Pane was eventually found. | **Discoverability failed; command exists.** Do not report as missing functionality. Improve flat View/menu/help discoverability with linked inspector workstream. |
| 167-03 | P1 | Unfocused Characters/Reference panes showed placeholders instead of their contents. | **Confirmed source defects, automated corrections packaged in Alpha 172/173; human retest open.** Character source-key mismatch and omitted Matrix/associated-scenes renderers were corrected by semantic pane identity and shared inactive dispatch. A follow-up audit found Reference Library still used generic placeholder text when inactive; Alpha 173 adds pane-owned reference selection/content/annotation rendering. Matrix TestBackend and Character plus Reference Library production PTYs pass. Other workspace/activity types and layouts remain unverified. |
| 167-04 | P1 | No practical author workflow manual was found by the tester. | **Partial:** `docs/AUTHOR_GUIDE.md` exists and documents core workflows; not a command-by-command manual or demonstrated discoverable from every activity. Accuracy and usability acceptance open. |
| 167-05 | P1 | F4 from linked Scene Metadata did not return to manuscript; metadata could remain instead of editor. | **Automated only:** current source clears linked follow mode when opening prose; state and four-pane PTY coverage recorded in handover. Author retest open. |
| 167-06 | P1 | Linked metadata navigated independently and could describe another scene than the designated manuscript pane. | **Automated only:** focus changes refresh the linked inspector from the focused Editor pane; current PTY checks unique synopsis per scene and focus return. Human retest open. Explicit pinning remains supported. |
| 167-07 | P1 | Apparent text bleed from an Outliner into Scene Metadata. | **Not reproduced in later current-source four-pane PTY** with unique scene values and region assertions. No root cause confirmed; exact Alpha 167 binary not available. Keep acceptance open; do not confuse the intentionally separate Pane 4 Outliner with bleed. |
| 167-08 | P1 | Editing Preferred Name overwrote the canonical Character Name. | **Automated correction verified; human retest pending.** `production_pty_character_authoring_workflow_is_discoverable_and_persistent` edits Mara Vale's Preferred Name to “Mara”, then save/reopens and independently asserts canonical `full_name == "Mara Vale"` and `preferred_name == "Mara"`. This test passed in the 23-workflow gate at `bd44d3c1`. The original Alpha 167 binary is unavailable, so the reported historical failure was not reproduced against that binary; UAT on the current UI remains open. |
| 167-09 | P1 | Custom dossier values were hidden behind a separate dialogue; custom fields should appear in the dossier. | **Alpha 185 correction; human retest pending.** The dossier now displays typed custom field names and values inline near the profile instructions, including unset values. The summary is omitted in narrow panes to preserve the existing compact inspector; field 9 remains the shared edit/manage entry. The profile unit and three-pane production Character + Scene Metadata + manuscript PTY assert `Gender=Unspecified` and persisted `company=House Orin` are visible. Four-pane regression remains covered by the same journey. |
| 167-10 | P2 | Multiline text editor lacks a visible block caret. | **UAT failure; unresolved.** Shared editor rendering/caret. |
| 167-11 | P1 | Shift+Arrow did not select within multiline character fields. | **Alpha 184 correction; human retest pending.** Shared multiline fields now extend selection vertically as well as horizontally, visibly highlight selected graphemes, and support the existing copy/cut/paste/delete operations. Unit rendering/selection regression and production Character dossier PTY pass. |
| 167-12 | P1 | Ctrl+Z did not undo multiline field edits. | **Alpha 184 correction; human retest pending.** Common multiline field mode now has a field-scoped 100-step text Undo/Redo history for key edits and bracketed paste. Ctrl+Z/Ctrl+Y do not invoke manuscript history; histories reset when a field is saved or cancelled. Production Character dossier PTY verifies multiline cut, Undo, Redo, replacement and persisted final value. |
| 167-13 | P2 | Character groups could not be collapsed/expanded. | **UAT failure; unresolved.** Group-header selection and expansion state for each grouping mode. |
| 167-14 | P2 | Grouping choices fragmented; “Flat Alphabetical” label unclear; author rejects submenus. | **Partial:** alphabetical grouping exists. Rename to “Alphabetical” and provide one flat Group Characters By selection dialogue; no nested menus. |
| 167-15 | P1 | Custom categorical field could be assigned but not used for grouping. | **UAT failure; eligibility details unverified.** Audit enum/category field eligibility; include unassigned and regroup after edits. |
| 167-16 | P2 | Search worked, but clearing the active character filter was undiscoverable. | **Discoverability failure; unresolved.** Visible active filter and explicit clear action; preserve grouping. |
| 167-17 | P1 | Gender choice offered only Unspecified/Clear, preventing assignment. | **UAT failure; unresolved.** Set/change/clear supported values, including author categories. |
| 167-18 | P2 | Gender should be a standard optional first-class character attribute. | **Requirement not met at author interface.** Existing typed field mechanism is not sufficient if it is not directly editable/displayed as standard dossier information. Migrate without losing data. |
| 167-19 | P2 | Delete key did not invoke guarded deletion in character list, though menu deletion worked. | **UAT failure; unresolved.** Contextual Delete dispatch only in character-list focus. |
| 167-20 | P2 | No status feedback for active typing formats. | **UAT failure; unresolved.** Show effective [B], [B I], [B I U S] only while active, updating with pane/caret/toggles. Preserve valid combinations. |
| 167-21 | P1 | Write or Die draft exposed raw HTML formatting markers. | **UAT failure; root cause unverified.** Challenge typing attributes/buffer isolation and rendered text must not leak markup or count it as words. |
| 167-22 | P1 | No inactivity warning or repeated Kamikaze deletion was observed. | **UAT failure; runtime setup/timers not independently confirmed.** Reproduce running mode, idle intervals, grace and multiple whole-word penalty ticks; stop on genuine typing. |
| 167-23 | P1 | A subsequent challenge would not start. | **UAT failure; unresolved.** Reset independent per-challenge state; test consecutive runs in one process. |
| 167-24 | P2 | Tutorial status displaced challenge controls/status. | **Usability failure; unresolved.** Activity-specific mode, target, timer, grace, penalty and exit instructions take precedence. |
| 167-25 | P1 | Escape/End Challenge did not return to workspace; File → Quit did work. | **UAT failure, corrected classification:** workspace return lifecycle, not application quit. Provide safe Save/Discard/Continue and preserve prior workspace. |
| 167-26 | P2 | Destination setup was confusing and showed no destination despite an open manuscript. | **Requirement clarification:** exactly Current Manuscript or Scratch; no scene picker. Protect pre-existing prose and keep recovery actions. Human acceptance open. |
| 167-27 | P1 | Bulk 25×3 creation worked but structural Undo was absent. | **Batch Undo/Redo implemented and automated; human acceptance pending.** Storage journals one generated Chapter/Scene batch as a logical structural history entry. A production PTY creates 25 Chapters × 3 Scenes from the Outline dialogue, presses Ctrl+Z once, then Ctrl+Y once, checks visible completion, and saves/quits. Storage tests verify IDs/order survive undo, close/reopen and redo; separate safety tests refuse undo after generated prose changes or an author adds a Scene, leaving all content intact. The full affected storage crate passed 202 tests before the final defensive extra-child guard; that guard and both batch-history paths pass focused tests. The production PTY passes 1/1. Human acceptance remains open. |
| 167-28 | P1 | Ctrl+Space selected Scenes but not Chapters/Sections. | **Automated correction verified; human retest pending.** `selected_outline_containers_toggle_all_descendant_content_through_the_production_pty` selects mixed Section and Chapter containers with Ctrl+Space, toggles their inclusion, saves/reopens and verifies each container's own prose plus all descendant Scenes remain persisted but excluded. It passed the 25-workflow gate on exact application/test source `50eaa5d9`. Extend only if author UAT identifies remaining selection/collective-command gaps. |
| 167-29 | P2 | Outline menu had too many entries. | **Usability failure; unresolved.** Rationalise as a flat menu with unified selection dialogues where appropriate; explicit rejection of nested menus; retain commands/shortcuts. |
| 167-30 | P1 | Outline Ctrl+C/Ctrl+V did not copy/paste selected or cursor Chapter subtree. | **Single and collective subtree clipboard paths automated; human retest pending.** The production `outline_ctrl_c_ctrl_v_copies_a_structural_subtree_through_the_production_pty` now selects two Sections with Ctrl+Space, copies/pastes both through Ctrl+C/Ctrl+V, then reopens and verifies fresh branch identities, descendant hierarchy and exact prose. `outline_ctrl_c_ctrl_v_copies_multiple_selected_scenes_through_the_production_pty` verifies two selected Scene documents are copied and their distinct text persists after reopen. A focused unit verifies cursor-item fallback when there is no selection. Both PTYs and the unit pass on current source. Collective paste currently invokes the existing per-subtree duplicate transaction sequentially; if a later duplicate fails, the UI reports how many completed and does not pretend the whole multi-paste was atomic. Clipboard remains Outline-context-only. Human retest remains open. |
| 167-31 | P1 | B33 cascading subtree conversion failed for Section↔Chapter with descendants. | **Core retained B33 transformation automated; human retest pending.** `populated_subtree_conversion_round_trips_through_the_production_pty` exercises nested Section/Chapter conversion both ways with save/reopen and validates hierarchy, stable identity, prose, metadata, associations and budgets; it passed the 25-workflow gate on exact application/test source `50eaa5d9`. The transformation is not shown to be Undo/Redo-atomic by this case. Scenes remain leaves under #120. |
| 167-32 | P1 | Split at caret worked, but selected passage as editable new title was not discoverable. | **Partial:** caret split with editable default title passed. Add/clarify selected-text title workflow, safe choice whether title text is removed from prose, cancel and one-step undo. |
| 167-33 | P1 | Duplicate acted on one cursor item despite a multi-selection. | **UAT failure; unresolved.** Duplicate all explicitly selected nodes once, preserve order/subtrees and associations; cursor item fallback otherwise; atomic undo. |
| 167-34 | P2 | Repeated Insert Picture did not reopen at the last chosen directory. | **Alpha 183 correction; human retest pending.** All file-browser purposes now share one last-used directory. The location is recorded on dialog open, retained after navigation/cancel, and falls back to the workflow default if it no longer exists. Unit workflow and production Insert Picture PTY cover cross-command reuse and cancel/re-entry. The preference is currently in-memory only; persistence across application restart remains unverified and is not claimed. |
| 167-35 | P1 | Inserted image placeholder could not be removed with normal editing. | **Current source corrected; human retest pending.** Rendered Delete/Backspace now expand zero-width placeholder-marker mappings to the full semantic image range. Production PTY selects/deletes and undoes the image; source attachment and EPUB/DOCX compilation remain intact. |
| 167-36 | P1 | Heading visibility was not discoverable/usable separately from content inclusion. | **UAT failure; unresolved.** Defaults Section hidden, Chapter visible, Scene hidden; per-item override and TOC inclusion independent; hidden headings retain prose/descendants. Verify generated EPUB/DOCX. |
| 167-37 | P2 | Enter found first search match but did not advance; Alt+N did. | **Current source corrected; human retest pending.** Enter advances from the current incremental-search match, wraps, and restarts when the query/options/scope signature changes. Focused unit and production PTY verify multiple matches, wrap, query reset, and unchanged prose. |
| 167-38 | P1 | Spell Check behavior depended on pane allocation; focus/actions/source pane routing failed when manuscript was Pane 2. | **UAT failure; root cause not yet confirmed.** Stable origin pane + buffer/document identity; test every pane index/orientation, reuse and restored session. Do not privilege Pane 1. |
| 167-39 | P1 | Exact spelling occurrence was not automatically yellow-highlighted in manuscript while review retained focus. | **UAT failure.** Map source range through rendering; scroll and update each finding/replace/ignore; visible unfocused. |
| 167-40 | P2 | Tutorial status obscured Spell Check controls. | **Usability failure; unresolved.** Apply activity-specific status/hints to challenges and review panes. |
| 167-41 | P1 | Could not exit Spell Check to workspace without dismantling panes; error was truncated. | **UAT failure.** Escape/close only temporary review activity, restore originating editor/focus/layout and unsaved state; preserve author panes. |
| 167-42 | P2 | Spell Check action shortcuts were not visibly identified. | **Discoverability failure.** Display only verified mappings with established mnemonic colour; retain Tab/Shift+Tab/Enter action selection. |
| 167-43 | P1 | Thesaurus Escape returned to Outline instead of originating editor. | **UAT failure; lookup itself passed.** Close only temporary activity and restore origin/workspace/selection without altering unrelated panes. |
| 167-44 | P1 | Grammar findings became unsynchronised after a correction and deletion above later findings. | **Partial automated correction in current source:** findings retain same-line source context. After a saved edit, a target is re-anchored only when expected text plus context uniquely resolve; ambiguous/missing targets stay blocked. Undo/Redo uses the same resolver. Unit rebase/ambiguity and correction tests pass; existing production Grammar correction and Escape PTYs pass. The exact production edit-above journey and multi-finding Undo/Redo remain unverified; human retest required. |
| 167-45 | P1 | Grammar Escape returned to Outline rather than originating manuscript. | **UAT failure; unresolved.** Same activity-origin lifecycle as 167-41/43; preserve accepted edits and author panes. |

## Cross-finding cause assessment and corrective work packages

### A. Pane identity, rendering and activity lifecycle — 167-02/03/05/06/07/38/39/41/43/45; #79, #120, #121

The independent-pane tests for Alpha 167 did not protect the generic `Switch View` path before focus was moved. Source inspection found a concrete discriminator defect in current code: the generic workspace transition serializes `Workspace::Characters` using its Rust debug name (`workspace:Characters`), while both inactive-pane renderers expected only lowercase `workspace:characters`. The generic renderer therefore substituted the workspace placeholder when that view became inactive. A case-insensitive semantic recognizer and a PTY assertion immediately after view switch/focus transfer now cover that route. The focused production PTY passes. This confirms one root cause for the character symptom, not the cause of all reported pane failures.

**Follow-up shared-buffer origin defect (167-38/41/45):** `follow_proofreading_source` previously searched for the first author Editor displaying the scene buffer before considering the temporary activity's `origin_pane_id`. With two author panes showing the same scene, an activity opened from the second pane could route source-follow/highlight state to the first pane. Candidate selection now prefers the registered author origin pane when it still displays the target buffer, then falls back by stable buffer identity. A production PTY creates two editor panes for the same scene, opens Grammar from Pane 2, verifies Escape returns focus to Pane 2, reopens Grammar, applies the correction, verifies both panes show the shared-buffer edit, and verifies persisted text after reopening (1/1, 23.85s). This establishes the exact shared-buffer origin case only. Pane-index/orientation matrix coverage, exact yellow-highlight rendering, stale-finding rebasing after edits, and author UAT remain open; it does not close 167-38/39/41/44/45.

The focused workspace renderer remains separate because it owns interaction and input state, but both pane-layout paths now use one shared renderer for registered inactive panes. Alpha 172 packages that correction. Continue auditing the active/inactive projections for consistent content, geometry, scene-follow state, diagnostics, and buffer identity. Temporary activities carry `origin_pane_id`; Escape retires only app-owned activity panes and restores the origin when it still exists. Current Character matrix, three-pane Character/Scene Metadata, shared-buffer Grammar and Spell Check routes have focused production PTY coverage, but other orientations, activity transitions, and human acceptance remain open. Do not add pane-number branches.

**18 December follow-up (167-39; shared-proofreading rendering):** The production
Spell Check route now follows and yellow-highlights the first finding in the
originating manuscript pane while keeping review focus in the activity pane.
The target is the origin pane ID if it still displays the finding's stable
buffer identity; the shared buffer remains visible and editable in its peer
pane. The actual PTY workflow starts from Pane 2, opens Spell Check in Pane 3,
checks the yellow terminal style, follows a finding without leaving Pane 3,
verifies shared text and Escape return to Pane 2, then checks unchanged text
after reopening. The matching source ranges are rendered in both inactive
editor and continuous-manuscript projections, and stale buffer revisions are
not highlighted. Targeted unit, production PTY and existing Grammar/Spell
Check PTY regressions pass. The first run's apparent missing color was traced
to the PTY inheriting `NO_COLOR=1` and its assertion recognizing only legacy
SGR 43; the PTY now removes that inherited setting for this color assertion and
accepts xterm's indexed yellow background sequence. This corrects test
environment assumptions, not the terminal's color policy. Human retesting of
Alpha 167-39 and source-pane positions beyond the tested shared Pane 2 remains
open; no broad activity-lifecycle or all-layout matrix is claimed.

**Follow-up inactive Character subviews:** Source review found the inactive
renderers recognized the Cast list but not the distinct
`workspace:character-matrix` and `workspace:character-scenes:<id>` pane
identities. Those panes fell through to generic Character workspace text, and
the matrix renderer read global selection rather than its pane's selection.
Source `2324bb69` added pane-aware rendering; `dcae64e4` then consolidated both
inactive layout routes through one renderer. TestBackend verifies matrix
identity/style and associated scenes while Outline owns focus. The production
Character authoring PTY verifies the inactive matrix following focus transfer
and relationship persistence (1/1, 45.72s). Human UAT, wider layouts and the
remaining activity cases are open; this does not close 167-03/38 or related
pane acceptance.

**Reference Library rendering follow-up (Alpha 173):** The shared inactive
dispatcher still sent `Workspace::Reading` to a generic `workspace_reference_text`
fallback (`"Reference view"`), so the library's actual selected source was
not visible after focus moved. `draw_reading_pane` now resolves the reference
through that registered pane's `reading_document`, pane-specific buffer key,
selection and annotations. TestBackend verifies two panes displaying different
references do not cross-render; the production PTY opens a reference, splits,
transfers focus, confirms the inactive pane retains its selected title/text,
returns focus, closes only its clean test Scratch pane, and explicitly switches
to Manuscript. It passes 1/1 (12.53s). Alpha 173 packages this correction;
full activity/layout coverage, T4 and human acceptance remain open.

**18 December follow-up (167-44; current source):** Grammar findings retain a
same-line context around the exact source text. A valid original range is
retained only when both text and context still match; if the range shifts, the
text/context pair must resolve uniquely. On saved source, the selected pending
action records the new range and content hash. Missing or ambiguous anchors are
refused. Undo/Redo uses the same resolver. Unit tests cover original and shifted
ranges, duplicate contexts, missing text, saved-edit correction, and existing
stale-hash rejection. Production Grammar correction/reopen and Escape PTYs pass.
A new production journey deletes and saves a line before a pending finding,
applies the correction, then reopens the project and verifies exact target
text and an unchanged second scene (1/1). Shared-buffer and nested
top-to-bottom Grammar journeys additionally verify the unfocused review pane
retains its actual finding while input focus moves to the source (2/2). Four
Grammar source/origin production journeys pass 4/4. Ambiguous live edits,
multi-finding Undo/Redo and human acceptance remain open; this does not close
167-44.

### B. Shared field editing and character dossier — 167-08–19; #121, #68

Group canonical/preferred names, inline typed metadata, standard Gender, custom grouping, list expansion/search and key routing. Existing relationship editing, Insert creation, role grouping, paste-into-field, large cast navigation and matrix navigation are explicit human passes and must remain intact. Use shared multiline editor coverage for selection/caret/undo before adapting dossier controls. Acceptance checks canonical identity separately from preferred display, direct multiline field operations, grouping over large lists, and persisted associations.

### C. Write or Die lifecycle — 167-21–26; #3

Challenge setup, destination, editor style state, timers and cleanup must be tested as one lifecycle. No reliable acceptance evidence exists downstream of the failed section. Run a production PTY for fresh start, existing-draft isolation, continuous inactivity penalties, resumed typing, finish/cancel, recovery, second challenge and clean workspace return. Keep the two author-approved destinations and preserve Hall of Shame/recovery.

### D. Structural editing and history — 167-27–33; #109, #110, #120 B31/B33

Unify explicit mixed selection with cursor-item fallback; route copy/cut/paste/duplicate/move/delete/promote/demote through selected identities; make each bulk transaction undoable. Validate complete transformed subtrees before mutation. Use persisted source comparisons for identities, topology, order, prose, formatting, metadata, associations and budgets after undo/redo/reopen. Scene remains a leaf for Beta 1.

### E. Publication, search, image and file chooser — 167-34–37; #43, #52, #93, #105

The core image insertion/EPUB path and search matching/highlight have human passes and must be retained. Retest the corrected semantic image deletion in UAT; remaining work includes shared-dialog directory persistence, repeated Enter search navigation and independent heading/content/TOC visibility with actual EPUB/DOCX inspection. Do not infer broad publication acceptance from the existing imported-project pass.

**167-34 implementation evidence:** `AppState::last_file_browser_directory` is shared by every file-browser purpose rather than special-casing Open Text File or Insert Picture. `start_file_browser` uses the remembered existing directory for the next workflow, and the common browser-retention path updates it after navigation, including before a subsequent Cancel. A focused test opens Open Text File, then Insert Picture and Save Buffer As in the same directory, and confirms fallback from a removed directory. The production image-insertion PTY navigates to a nested Pictures folder, cancels, reopens Insert Picture, and imports from the retained location. Human acceptance remains open; cross-application-restart persistence is not implemented.

## Acceptance evidence and limits

Explicit Alpha 167 human passes: Analysis menu entries opened (numerical accuracy not accepted); character Insert creation, dossier field navigation, role grouping, alphabetical option, search/blank-query workaround, large-cast navigation and menu deletion; ordinary directional relationship editing/matrix movement; bulk 25 chapters × 3 scenes; individual scene duplicate; Ctrl+Space selection of multiple Scenes; adjacent Scene merge; split at caret with editable default title; praised configurable Outliner columns; selected image insertion and EPUB compilation. Earlier human UAT also accepted initial Scrivener import→EPUB. These passes do not imply persistence, edge-case or full release acceptance beyond what each report says.

Automated coverage described in `docs/BETA1_COMPLETION_REGISTER.md` is Linux synthetic evidence. Several pane and inspector checks pass on later source but were not tested by the author against those exact commits. Keep all related human acceptance gates open until author retest. The Alpha 167 source package and original private screenshots are not available for independent reproduction; preserve no manuscript screenshot/content in repository.

## Execution order

1. Pane identity/render/focus/activity lifecycle and proofreading source identity/revision safety (protect correct-document editing first).
2. Shared multiline editing, character dossier identity/metadata and character navigation.
3. Structural selection, atomic operations, subtree conversion/copy and undo/redo.
4. Write or Die complete lifecycle.
5. Publication heading/TOC, search Enter, semantic image removal and shared file chooser state.
6. Flat menu rationalisation, manual completion, focused regression matrix, then integrated T4 and human Beta acceptance.

Use T0/T1 for each bounded change, T2 actual production PTY for terminal interactions, T3 at coherent workstream checkpoints and reserve T4 for Beta preparation. Tests must observe visible terminal output and persisted data; command registration alone is insufficient.
