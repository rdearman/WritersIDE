# Alpha 129 bounded UAT findings (14 December 2026)

## 28 December 2026 — P0 project-close preflight

The Alpha 208/209 close/backup freeze was reproduced in the production PTY.
The failure trace `/tmp/wide-backup-close-focused.log` shows a synchronously
dispatched `Close Project` entering Linux `D` state at
`jbd2_log_wait_commit` before the main event loop handled Enter. The source
path was the project-wide explicit-save and owned-file divergence scan.
Current source runs that read-only scan on a query-only background connection,
keeps the interface responsive, and supports Escape cancellation and explicit
Ctrl+Q no-save exit. Focused storage, close-flow and delayed-exit regressions
pass. The exact pushed source `7f527188f0899660f83506bd93f5019ac7830011`
now passes the 37-workflow critical production gate (37 passed, 0 failed, 0
ignored); full T4 and human retest are still pending.

Residual host risk remains: WIDE cannot interrupt a kernel operation already
stuck in uninterruptible I/O. The background inspection can remain outstanding
after the author cancels; a second close attempt is refused until it finishes.
The author can continue editing or explicitly exit without saving. Normal Save
and backup I/O are still subject to the host filesystem completing requests.

## P0 backup/exit reliability — 22 December 2026

Alpha 206's critical gate observed a terminal in Linux `D` state at
`jbd2_log_wait_commit` after an explicit Exit Anyway choice. This is evidence
of an uninterruptible filesystem/kernel I/O wait, but it is not proof that
the kernel alone caused the hang. Source inspection found an application
aggravation: explicit no-backup exit still performed an optional Git exit
snapshot. The corrected path skips optional project snapshot I/O after the
author explicitly chooses to exit without a verified backup.

Required backup work remains on a worker. After 30 seconds without completion,
the UI exposes Cancel and an explicit continue-without-backup action; it does
not offer Retry while a worker is active. Targeted PTYs pass for a delayed
worker (including cancel, re-prompt and exit), failed exit backup, failed
project-close backup, and successful verified backup. The delayed worker
fixture does not simulate kernel D-state. WIDE cannot cancel an operation
already blocked in uninterruptible kernel I/O, so the residual host/filesystem
risk remains. Human acceptance is open; no full T4 was run.

Alpha 207's 35-workflow package gate passed its first six cases, including all
three backup/exit P0 workflows, then failed at workflow 7 because the pane
buffer journey reported that “Close Buffer and Pane left its pane visible.”
The package carries the complete log and was published only as exploratory
UAT. This separate pane failure was not addressed in the bounded P0 work.

**20 December #124 clipboard follow-up:** Ctrl+C/X/V in a focused multiline
Synopsis/custom field now target that field's selection, while manuscript
clipboard commands retain their normal routing. The focused unit and a
production PTY that saves and reopens the copied synopsis pass. Host paste is
still terminal-mediated (Shift+Insert/bracketed paste), and author-terminal
acceptance remains open. This does not yet establish all shared field-dialogue
clipboard behavior.

**P0 discard/recovery follow-up:** explicit no-save exit and close remove
discarded manuscript/assembly recovery records from the session checkpoint
without removing separate Scratch recovery. Focused unit and both conflict/
backup-failure production PTYs pass. Human acceptance remains outstanding.
On 20 December, a further regression test showed that skipping storage restore
in every case could leave a WIDE-written working version on disk even when
there was no external conflict. The current source now tries the normal
conflict-checked restore first; if that is refused, it preserves the existing
disk version and continues the explicit exit without restoring discarded
project recovery where the session file can be safely updated. Baseline,
conflict-refusal and production conflict/quit PTYs pass; human acceptance
remains open.

## 20 December 2026 — Alpha 185 findings (#124)

The 14:41 clipboard finding is classified by event route: Ctrl+V inserts the
WIDE internal clipboard; desktop paste arrives through the terminal's paste
protocol (commonly Shift+Insert). Existing guidance distinguishes them and
retains Shift+Insert. Targeted Linux PTYs pass for bracketed multiline host
paste, internal copy/paste, and cross-pane clipboard. Exact behavior in the
author's terminal remains a human acceptance check; terminal key translation
has not been shown to be an application defect.

The shared Import Document dialogue now uses `inspect_manuscript` rather than
the narrower text-only inspector, and its case-insensitive filter advertises
only formats with an actual handler: TXT/text, Markdown, Org, DOCX, RTF, ODT,
HTML/HTM, and EPUB. HTML is imported as plain prose with explicit fidelity
warnings; existing DOCX/RTF/ODT/EPUB inspectors are reused. Legacy binary DOC
has no parser and is intentionally omitted from the picker. This closes the
reported filter mismatch and connects existing supported import service
formats to the dialogue; it does not establish complete format fidelity or
support for DOC. Focused terminal preview/import and importer tests pass.

The P0 conflict-safe explicit Save/Discard/Quit correction remains the
highest-priority release concern: synthetic unit/PTY checks show that explicit
no-save close and quit leave conflicting project files untouched and exit
without invoking a failing backup, while normal conflict checks remain. Human
acceptance is pending. Ctrl+Space container selection is visible and pane-local
but is not consumed by every bulk command; structural multi-selection is
partial. The production Outliner shortcut PTY exercises Alt+Shift+Insert with
the terminal's modified-Insert sequence and confirms Section creation. Its
previous failure was a stale test assertion expecting the Section to be a
child of the selected Chapter, which the approved hierarchy forbids. The
assertion now verifies the Section is inserted after the Chapter at the same
parent level. That PTY and the cross-parent Shift+Arrow movement PTY pass.
Both findings remain open for author retest because Alpha 185 human testing
reported failures.

Alpha 186 packages the P0 Save/Discard/Close and Spell Check follow/cleanup
corrections. Explicit Quit Without Saving no longer attempts
storage restore, session persistence or an exit backup; this leaves existing
project files untouched and exits even when external edits conflict. Close
Without Saving also closes without restoring when restoration is unsafe, and
does not start a required backup for that explicit choice. Normal conflict
protection and ordinary Save/backup behavior are retained. Synthetic project
unit and PTY regressions pass for quit and close with an external file change
and rejected backup destination. Human UAT is pending; full T4 was not run.

Spell Check Up/Down follows the selected finding to the manuscript while
retaining review focus. Dismissing the activity clears the transient source
highlight across views of that document. A focused unit and production PTY
cover second-finding yellow rendering and Escape cleanup. Human UAT is pending.

Still open from #124: human retest of Alt+Shift+Insert and cross-parent
Shift+Arrow; Ctrl+Space selection is not yet consumed by every bulk command;
and the author's Outliner ownership-indentation retest remains pending. Do not
claim human acceptance from the automated checks.

The exact Alpha 128 findings and implementation disposition are tracked in `tools/ALPHA_129_UAT_CHECKLIST.md`. Alpha 129 does not close human acceptance. Outstanding blockers for this corrective set: 128-004/#120 B33 bidirectional subtree transformation; 128-009/#89 selection-based document split/merge. Partial retest remains for 128-001 recursive duplicate failure (not reproduced in targeted storage regression), 128-007 visible active-match highlight/skip behavior, and 128-012 analytics keyboard drill-down/layout. Full T4 is not part of this exploratory Alpha package.

# 14 December 2026 — #111/#114 recursive Scene movement

The working tree extends `311de7c` to allow Shift+Up/Down across an outline
container boundary when the selected Scene has no sibling in that direction.
It walks the mixed recursive container order, rejects the moved Scene's own
subtree, and uses the existing validated placement services. The destination
is expanded and the moved Scene remains selected. Targeted PTYs pass for
Scene-parent boundary round trips, Chapter/Section Scene parents, mixed
structural ordering, Section/Chapter movement and the populated-Part Chapter
journey. Strict terminal Clippy, formatting, Python syntax and diff checks
pass. This is working-tree evidence pending commit; no T3/T4 or human
acceptance is claimed. Alpha UAT 123 predates this correction.

# 14 December 2026 — #112/#114 recursive custom-metadata filter correction

Pushed `2123332` fixes owner-scoped custom-metadata queries for Scenes beneath
mixed Scene/structural ancestry. The CTE previously stopped at
`structural_node.parent_scene_id`, omitting enclosing Section/Chapter values
for descendants. It now traverses structural-parent and Scene-parent edges.
The production saved-query workflow displays the complete nested filtered
hierarchy and returns the nested Scene after reopening; storage T3 passes
187/187 and the targeted PTY passes 1/1. Human UAT and full T4 remain open.
This does not complete custom-metadata filtering/analytics scope or the other
recursive hierarchy consumers.

# 14 December 2026 — #111 populated cross-parent acceptance regression

Added `uat108_chapter_moves_between_populated_parts_and_reveals_destination`,
a production terminal PTY for the reported Chapter Thirteen move between a
populated Part One and Part Two containing Chapters Fourteen through Twenty.
The author-facing Shift+Down operation reveals the destination with the moved
subtree before Chapter Fourteen; Shift+Up returns it. Explicit Save/Quit and
reopen verify identity, parent, order and child prose. The targeted PTY passes
1/1 on current source. This is automated Linux evidence only: #111 remains
open for human retest in the author's terminal, and no full T4 is claimed.

# Current #114 / #53 recursive import checkpoint — 14 December 2026

Pushed as `0436dc8`, Scrivener import now retains explicitly mapped Book,
Section, Chapter and Scene parent identities through the shared mixed outline
ordering. The mapping validator accepts direct Book Scenes and mixed
recursive parentage. Automated evidence covers Scene → Section → Chapter →
Scene plus a Scene sibling, compilation order and identity/prose after reopen;
the existing production import PTY remains passing. `story-app` 92/92,
`story-import` 47/47 and warnings-denied Clippy pass. Human import acceptance,
full format fidelity and T4 remain open.

# Current #114 recursive removal checkpoint — 14 December 2026

Pushed as `3321286`, migration 67 adds recoverable
archive/restore for selected Scene roots with mixed Scene/Section/Chapter
descendants. A Scene-root delete previously failed when child outline items
existed. The new lifecycle records subtree membership and prior states,
archives bottom-up, restores top-down, includes owned prose documents, checks
for changed descendants, and recalculates parent budgets. The production
terminal delete/restore/reopen PTY passed 1/1 (50.99 s). Storage T3 passes
186/186 (146.39 s); an initial run exposed a stale schema-66 test expectation,
corrected to 67 before the clean run. Do not claim T4, UAT, or human
acceptance. Remaining #114 work includes downstream import,
compiler, analytics and budget parity plus author retest.

# 14 December 2026 — #114 selected-Scene recursive duplication

Duplicate on a selected Scene now copies a mixed recursive subtree, including
Scene and structural descendants, manuscript files, owned structural prose,
typed metadata, Scene associations, inclusion and mixed order. A storage
regression also found and corrected loss of structural manual/calculated word
budget mode in both Scene-root and structural-root duplicate paths. The
commit `f182617` passes storage 181/181 and focused production duplicate
PTYs; strict affected-crate Clippy and formatting pass. Human acceptance
remains open. Recursive archive/
restore and recursive import, compile, analytics, budgeting and recovery
parity remain open under #114/#105; full T4 remains open.

# 14 December 2026 — #102 recursive plot progression classification

After recursive Scene parenting was added, the production Analysis grouping
still classified only rows beginning `Plotline in Chapter` as outline
progression. Matching Scene/Section rows were routed to Plotline coverage and
their contributing Scene rows were separated. The classifier now recognizes
all `Plotline in …` parents. A focused report test verifies a Scene parent;
production PTY covers a nested Scene and Section, and the existing complete
plot Analysis PTY passes (111.75 s). The Scene-parent extension is pushed as
`dcd22a8`. Remaining analytics requirements, T4, and human acceptance stay
open.

# 14 December 2026 — #114 recursive bulk insertion

Bulk insertion previously represented destinations only as optional
structural-node IDs, so it could not create a batch beneath a Scene or
distinguish Book-level placement from unplaced Scenes. The current change
routes bulk insertion through `OutlineParent`, preserving unplaced Scene
creation separately. Focused storage and production PTY coverage exercises
mixed children and Chapter-with-Scenes creation beneath a Scene. This is
pushed as `884ac55`; full T4 and human acceptance remain open.

# 14 December 2026 — #114 duplicate placement under Scene and Book

`duplicate_scene` previously treated any Scene without `chapter_id` as
unplaced, losing Scene-parent and Book-level placement. The reproduced
storage failure is fixed in `8b8d101`: duplicates retain their real parent and
are inserted after the source in mixed sibling order. Storage and production
PTY tests verify nested and Book-level placement after reopen. The operation
still duplicates only the selected Scene; copying its descendants and
structural branch descendants under Scenes remain outstanding.

# 14 December 2026 — #114 structural duplicate placement under Scene

The structural-branch duplicate path had a parallel primary-parent
assumption: it selected siblings only from `parent_id`, inserted clones with
`parent_scene_id=NULL`, and compacted structural rows without Scene siblings.
A storage regression reproduced loss of the Scene parent. The working fix
retains the root parent identity and uses shared mixed-sibling staging and
ordering. Storage T3 passes 179/179, including the new case; production PTY
duplicates a selected Section under a Scene, saves, exits and reopens to verify
parent identity and mixed order. The existing structural-branch PTY also
passes. This corrects root placement only: recursively copying all Scene and
structural descendants under Scene parents remains incomplete. No T4 or human
acceptance is claimed.

# 14 December 2026 — #114 recursive structural branch duplication

Commit `fd07f81` extends structural Duplicate to traverse mixed descendants
through structural and Scene parents. It remaps the cloned hierarchy, copies
Scene files and existing Scene associations, and preserves structural synopsis,
word targets and typed custom metadata. New storage coverage duplicates a
Section → Scene → Scene → Section → Scene branch and verifies IDs, parent
links, metadata, prose and reopen integrity. A production PTY drives Outline >
Duplicate for the same kind of mixed branch and confirms persisted content
after reopening. `story-storage` T3 passes 180/180; strict Clippy, formatting,
PTY syntax and diff checks pass. This closes the structural-root recursive
copy gap; duplicating a selected Scene with all descendants and recursive
archive/restore and other consumer parity remain open. No T4 or human
acceptance is claimed.

# 14 December 2026 — #114 compiler propagation for recursive Scene parents

After pushed `0f99af0` added nested Scene and structural insertion, source
inspection found the compiler input still carried only structural parent IDs.
This made a valid nested outline compile as though its children were
Book-level content. The working correction passes Scene-parent identity into
the compile snapshot, recursively orders Scenes/groups, emits container-owned
prose before descendants, and calculates TOC depth through Scene ancestors.
Affected crate T3 passes (story-app 91/91, story-document 45/45,
story-pipeline 20/20), focused recursive compile/app/TOC tests pass, and strict
Clippy, formatting and diff checks pass. The fix is not yet pushed. Broader
import, analytics, budgeting, recovery and human acceptance for #114 remain
open; no full T4 is claimed.

## 13 December 2026 — external reference close discoverability

File > Close External Reference now exposes the existing safe close-buffer
workflow when a read-only external reference is focused. Production PTY
confirms the external view closes while its pane and the sibling manuscript
remain intact. Human acceptance remains open.

## 13 December 2026 — external reference directory

Open Text File remembers the last successfully opened source directory for
the current application session and falls back safely if it no longer exists.
Focused unit checks and the two-reference PTY pass. The PTY attempt to assert
a nested-folder path through simulated F3 entry was inconclusive and is not
counted as passing; complete a visible nested-folder check if revisiting this
workflow. Human Windows Terminal/SSH acceptance remains open.

## 13 December 2026 — Alpha 121 container-owned prose presentation

Corrected in the current working increment: active SectionBody and
ChapterBody content no longer appears as a separate Outline row beneath its
owning structural item. The single owner row marks `own prose` and opens the
existing body/continuous view. Own-prose archive remains recoverable through
the Outline menu and Removed Prose Documents; structural identities, body
buffers and independent child scenes are preserved. Targeted PTY verifies
rendering, access, return, archive cancellation, persistence and compilation.
Automated evidence is Linux PTY only; human UAT acceptance remains open. The
current source has not been packaged as a new UAT build.

## 13 December 2026 — Alpha 121 external-pane routing and save/quit UAT

Latest #105 UAT reports opening a selected external file from Pane 2 can
replace Pane 1, and that Quit may request another save after explicit Save
Project. The browser now captures the invoking pane identity and will not
redirect if it is removed. Unit coverage changes focus while the browser is
active and verifies the selected external buffer returns to its captured
pane. The production pane-buffer PTY now exercises explicit File > Save
Project followed by immediate Quit in a clean multi-pane session; it passes
without a redundant prompt (1/1, 100.47 s). Existing scratch-close coverage
still requires confirmation before discarding dirty scratch. These Linux
automated checks do not establish Windows Terminal/SSH human acceptance or
reproduce the exact second-source selection report. Retest that exact
two-reference workflow and inspect the result when the current immutable
build is available. Do not suppress genuine dirty-scratch warnings. No T4
rerun or UAT build is claimed for this increment.

Follow-up: the production pane-buffer PTY now reproduces opening a second
synthetic external file from Pane 2 while Pane 1 contains the manuscript. It
verifies only Pane 2 changes, the manuscript stays visible and unchanged, no
third pane appears, and cross-pane copy/save/reopen succeeds. This Linux PTY
journey passed 1/1 (137.76 s). The Windows Terminal/SSH human retest remains
open.

## 13 December 2026 — #105 imported EPUB heading controls extended; human retest open

Alpha 121 human UAT found internal headings in an imported Scrivener EPUB and
could not find effective controls. Commit `cfbf99c` exposes the already
existing legacy Group and Front/Back Matter title switches in the named
publication profile dialogue. The production PTY configures and persists all
settings through Publish/Outline menus, then compiles actual EPUB and checks
XHTML: hidden Section heading absent from body, independent TOC link retained,
source prose preserved, and per-item Show override emitted. CompileIR verifies
legacy “Manuscript” Group and “Title Page” matter headings can be hidden while
their body prose remains. Targeted PTY (1/1) and unit (1/1), strict terminal
Clippy, formatting, Python syntax and diff checks pass. T4 and author acceptance
remain outstanding. The reported monospaced first paragraph in the imported
manuscript remains unexplained and requires a separate source-versus-compile
comparison. Do not use or alter the author's private project for this test.

## 13 December 2026 — Alpha UAT 120 acceptance remains pending

Alpha 120 (`be33864`) passed isolated package build, sample database,
checksum/relocation, launch/open/clean-exit, diagnostics and pane-prefix
smoke. This is not a full T4 run or human acceptance. The focused Book metadata
retest supplements its immutable checklist in
[`ALPHA_UAT_120_BOOK_METADATA_ADDENDUM.md`](ALPHA_UAT_120_BOOK_METADATA_ADDENDUM.md).
Retest the Book Title/Author/Genre and compiler aliases in the author's
Windows Terminal/SSH session; other checklist workflows also remain subject
to human acceptance.

## 13 December 2026 — #115 Book front-matter metadata needs human retest

Opening Tools > Book Metadata now ensures typed Book-scoped fields for
`sub-title`, `publication-date`, `publication-year`, `publisher-imprint`,
`publisher-details`, `isbn`, `edition`, `copyright-holder`, `rights-statement`
and `disclaimer` in the existing metadata store. Existing Title, Author and
Genre project fields remain canonical. Their same-name variables are resolved
from the same owner metadata at compile time. Provisioning is explicit, not a
side effect of ordinary project opening. Conflicting or archived field names
are reported and do not create a partial standard-field set. Unit tests cover
idempotence, collision safety, persistence and substitution; the production
Publish PTY edits subtitle/year and tests them alongside Title/Author/Genre
and arbitrary `cover-artist`. Human Windows Terminal/SSH acceptance remains
open; no T4 is claimed.

## 13 December 2026 — Book title, author and genre are editable

Tools > Book Metadata… focuses the Book-root inspector, which now exposes
editable Title, Author and Genre fields in addition to planned words and
custom metadata. The production Publish PTY edits all three through the
standard line editor, creates a Book custom field, compiles it, and verifies
all values and source after reopening. Storage persistence test passes (1/1)
and the end-to-end PTY passes (1/1, 35.40 s); strict Clippy and format checks
pass. This is automated evidence only. Author acceptance on the target
terminal remains open; no full T4 is claimed.

## 13 December 2026 — #115 Book metadata is reachable from Tools

Tools > Book Metadata… opens the existing Book-root inspector in the focused
pane and focuses its custom metadata row. The production Publish-menu PTY now
uses this entry to create/edit `cover-artist` and verify compilation and
reopen. Focused PTY passes (1/1, 32.65 s). Author-side terminal acceptance and
Windows Terminal/SSH remain open.

## 13 December 2026 — #105 hierarchical budget 13-Chapter journey

The production Outliner PTY now exercises the approved 13-Chapter/manual
override scenario and verifies persisted equal distribution with deterministic
integer remainders: eight × 3,667, four × 3,666, plus the 8,000 manual target
reconcile to 52,000. Targeted PTY passes (1/1, 27.72 s). This is automation
evidence, not author acceptance or T4.

## 13 December 2026 — #105/#115 Book metadata compile journey verified in PTY

The Publish-menu author workflow now has a production PTY regression that
creates `cover-artist` at the Book root, enters its value through the Outline
inspector, configures named publication heading/TOC behavior, compiles, and
verifies resolved output and source/metadata after reopen. The focused journey
passes (1/1, 34.20 s). Human acceptance on the author's terminal remains open;
this is not T4 or Beta acceptance.

## 13 December 2026 — #102 outline-level plotline progression

Plots and subplots now include an Outline progression subsection. It groups
by the actual placement parent and distinguishes Sections, Chapters,
Book-level Scenes and unplaced Scenes. Each group reports scene/word
denominators, plotline presence/absence and contributing scenes. It does not
infer Acts from titles. Focused calculation and production Analysis PTY pass
(1/1, 111.13 seconds) with both Chapter and Section placement. Full T4 and
human acceptance remain open. Formatting, strict terminal Clippy, PTY Python
syntax and diff checks also pass.

## 13 December 2026 — #102 chapter readability remains partial

Chapter-level readability is now grouped by effective language, includes
descendant documents through nested Sections, and provides exact source
drill-down. Selection-level comparison, additional language algorithms,
saved report definitions, T4 and human acceptance remain outstanding.

## 13 December 2026 — selected-passage readability needs UAT

Linguistic Analysis now includes a captured selected-manuscript-passage
scope when opened from an editor selection. The source and effective language
are stated; scratch/external selections are excluded and mixed-language
selections do not combine formulae. Targeted unit and production PTY checks
pass. Human acceptance, session restoration of selection snapshots, language
coverage beyond English/Swedish, selection-to-document/chapter/book comparison
and saved configurable report definitions remain unverified or incomplete.

## 13 December 2026 — UAT retention safeguard corrected

Alpha UAT 119 packaged successfully from `6000061b1e5c96cf4a4b785362145a7309ac48b5`; its manifest accurately says full T4/human acceptance were not performed. Preservation verification previously hashed cache/shared-memory files omitted by the copy. The corrected helper and packaging-state tests pass; the real-bundle run leaves only Alphas 117–119. Alpha 89's sole LibreOffice registry file matched its verified preserved copy before removal. Retention still defers unsafe, active, missing or incomplete targets.

## 13 December 2026 — #102 Scene Purpose SVG remains a partial export

Analysis can export one-purpose-per-scene coverage, including unspecified
scenes and the active-scene denominator. Remaining analytics, configurable
report definitions, full T4 and human acceptance remain open.

## 13 December 2026 — #102 per-document readability remains partial

Linguistic Analysis now displays per-document measures and exact source
drill-down, in addition to manuscript-level language groups. English formulas
and Swedish LIX are available; other languages remain explicitly unsupported.
No chapter-content regression has been reported; chapter-level comparison is
now covered by focused tests. Selection-scoped comparison, saved reports,
full T4 and human acceptance remain unverified.

## 13 December 2026 — #102 research analysis remains partial

Research Coverage now reports explicit Cites links, uncited scenes, linked
and unused research sources, and scene drill-down. It does not yet report
evidence quality, claims, terminology coverage or configured coverage rules.
Focused unit and production PTY evidence passes; broader #102 scope, T4 and
human acceptance remain open.

## 13 December 2026 — #102 analytics remains partial

The Analysis browser now contains a tracked-issues report with status
denominators, linked-scene counts, unlinked issues and scene-result drill-down.
It reuses the existing issue-to-scene relation. Remaining #102 scope includes
metadata completeness, configurable saved report definitions and broader
approved non-fiction/fiction reports and exports. T4 and human acceptance
remain open.

## 13 December 2026 — Alpha UAT retention could not clean to three

Alpha 118 packaged successfully. The retention helper identified older
verified bundles whose preserved author-data copies failed checksum
comparison, so it deliberately left those bundles untouched; Alpha 89 is
also incomplete/unmanaged and untouched. The requested three-package
retention target is therefore not met. Reconcile preserved copies against
their source bundles before any deletion; never bypass the safety checks.

## 13 December 2026 — #102 Figure/table analysis is partial

The Analysis browser counts semantic Markdown image references and table
blocks from current scene/prose buffers and identifies contributing
documents. Equations are explicitly not classified because the semantic
Markdown model has no equation nodes. Captions, managed asset metadata,
cross-references, and the remainder of the approved figures/objects analysis
are still incomplete. Focused unit and author-menu production PTY tests pass;
T4 and human acceptance remain open.
The report now also counts non-empty semantic image alt text and lists image
references with missing descriptions by source document. Caption and managed
asset metadata analysis remain unimplemented.

## 13 December 2026 — #102 Topics and Themes

Topic/theme-named Scene Enum metadata is now summarized in its own navigable
Analysis category, independent of fiction/non-fiction Book type. It reuses
the existing metadata store and includes unused/unclassified values and scene
results. This does not implement broader topic modeling, saved reports, full
T4 or human acceptance.

## 13 December 2026 — #102 content composition coverage

Analytics has an initial Content Composition branch, shown when Scene-applicable
Enum metadata exists regardless of Book type; it includes unclassified and unused category values. It reports
scene/word denominators and contributing scenes, using loaded unsaved counts.
This does not implement full non-fiction topic, evidence, object, terminology
or educational analysis; saved configurable reports, full T4 and human
acceptance remain open.

## 13 December 2026 — #102 hierarchical word-budget SVG

The export menu now visualizes Book, structural container and Scene actual
words against positive manual or calculated targets; overruns are labeled.
It uses loaded unsaved prose buffers without saving them. Focused unit and
production-menu PTY checks pass. The hierarchical analytics
browser, remaining reports, configurable definitions, full T4 and human
acceptance remain outstanding.

## 13 December 2026 — #102 POV distribution SVG

Analysis export now includes per-character POV assignment and no-recorded-POV
coverage with an all-scene denominator and overlap disclosure. Focused unit
and production-menu PTY checks pass. The hierarchical analytical browser,
drill-down, configurable reports, remaining non-fiction analyses, full T4 and
human acceptance remain outstanding.

## 13 December 2026 — #102 location coverage SVG

Analysis export now includes per-location scene coverage and an explicit bar
for scenes without a location. It warns about overlapping location
assignments. Focused unit and production-menu PTY checks pass. Broader
hierarchical analytics, drill-down, configurable reports, non-fiction
coverage, full T4 and human acceptance remain outstanding.

## 13 December 2026 — #102 character coverage SVG

The Analysis export menu now offers character scene coverage as a standalone
SVG. It shows the all-scene denominator, overlapping-association caveat and
characters with zero appearances. A focused unit test and author-menu
production PTY verify the chart. The hierarchical analytical browser,
drill-down, configurable reports, broader non-fiction coverage, full T4 and
human acceptance remain outstanding.

## 13 December 2026 — #102 SVG plotline coverage

The current source can export plotline scene coverage as an accessible SVG
with explicit all-scene denominator and overlap disclosure. The production
Analysis PTY verifies the generated file and values with overlapping plotline
coverage exceeding 100% in aggregate. This does not complete
the configurable report builder, other suitable charts, non-fiction analyses,
full T4 or human acceptance.

## 13 December 2026 — #102 Swedish readability coverage

The current source supports Swedish LIX in the Linguistic Analysis report and
explicitly avoids English readability formulas for Swedish text. A production
PTY verifies visible English, Swedish and unsupported-language reports. This
focused automated coverage does not establish human acceptance or complete
the approved #102 analytics scope; other non-English languages remain
unsupported unless a language-appropriate method is added and verified.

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

## Alpha UAT 117 — exploratory only (13 December 2026)

Package `test-builds/alpha-uat-117-bb19013` is built from exact pushed revision
`bb19013be4d19c531bfa6d6104558af616800f42`. Packaging and its listed build,
sample, relocation, launch, pane and diagnostic PTY checks passed. Full T4 and
author acceptance were not performed. The new English readability report is
heuristic and partial: non-English formulas, configurable reading targets,
chapter/selection comparisons, saved report definitions and SVG export remain
incomplete under #102. Do not treat Alpha 117 as a release candidate.

# Outstanding v1.0 requirements and known defects

## 13 December 2026 — #102 exports remain partial

The approved Analysis **Export Report…** menu action offers CSV, TSV,
Markdown, plain text and HTML; the production PTY reads all five outputs back
and verifies report content. SVG chart export and configurable reusable report
definitions remain outstanding. No full T4 or human acceptance is claimed.

## 13 December 2026 — #102 character gap findings identify boundary scenes

Longest-gap rows now list each boundary scene and keep it in the Timeline
branch; the rows use guarded scene navigation. Focused unit, resolver and
production PTY evidence passes. Remaining configurable/report coverage, T4
and human acceptance remain outstanding.

## 13 December 2026 — #102 character timeline endpoints are navigable

First/Last appearance rows now resolve to unique manuscript scenes; ambiguous
duplicate titles are rejected. Focused identity tests and production Analysis
timeline coverage are recorded. Wider analytics, T4 and human acceptance
remain open.

## 13 December 2026 — #102 location coverage identifies contributing scenes

Location summaries now list associated scenes, and the no-location summary
lists unassigned scenes. The production report uses the common result-opening
path. Focused calculation and production PTY evidence passes; broader
analytics, configurable reports, T4 and human acceptance remain outstanding.

## 13 December 2026 — #102 budget rows expose scene identity

Hierarchical planned/actual budget entries for scenes now identify themselves
as scene result rows, enabling the shared result-navigation action. Focused
budget and production Analysis PTY evidence passes. Comprehensive drill-down,
configurable reports, export/filter coverage, T4 and human acceptance remain
open.

## 13 December 2026 — #102 POV rows identify contributing scenes

POV distribution now lists scenes for each character and scenes without a
recorded POV; Enter uses the shared result-to-scene path. Focused calculation
and production PTY evidence passes. Broader configurable analytics, complete
report drill-down/export/filter coverage, T4 and human acceptance remain open.

## 13 December 2026 — #102 status results identify contributing scenes

Status counts now list contributing scene items and use the shared scene-result
resolver. Focused unit and production PTY evidence passes. Other report
drill-down, configurable reports, complete export/filter coverage, full T4 and
human acceptance remain outstanding.

## 13 December 2026 — #102 location route drill-down implemented

Location transition rows now identify their contributing scenes and remain
within the Transitions report branch; scene targets use the common unique-title
resolution path. Focused unit and production PTY evidence passes. Broader
report drill-down, configurable report definitions, complete export/filter
coverage and human acceptance remain outstanding. No T4 was performed.

## 13 December 2026 — #102 plotline contributor drill-down implemented

Plotline coverage now identifies contributing and unassigned scenes, and
individual scene results can open a uniquely titled manuscript scene.
Duplicate titles are rejected as ambiguous rather than guessed. Focused unit
and production PTY evidence passes. Remaining #102 drill-down across other
reports, configurable reports, full export/filter coverage and human
acceptance remain open; no T4 was performed.

## 13 December 2026 — #102 scene-length report implemented, requirement remains partial

Structure & budgets now reports actual scene count, mean, median, shortest and
longest scene, and empty-scene count, with targeted unit and production PTY
verification. The broader #102 scope remains incomplete: remaining approved
narrative/non-fiction analyses, configurable saved reports, comprehensive
drill-down/export coverage and independent human acceptance are still open.
No complete T4 run was performed for this increment.

## 13 December 2026 — #102 location transitions partially implemented

The Locations > Transitions report now distinguishes within-scene and
between-scene changes, with explicit denominators and separately reported
unassigned endpoints. A focused calculation test and production Analysis PTY
pass. Broader location analysis, configurable report definitions, linguistic
statistics and author acceptance remain outstanding under #102.

## 13 December 2026 — #102 remains partial after character timeline report

Current source now reports first/last character appearance and longest
internal absence in manuscript order, with explicit treatment of
Mentioned-only versus on-page/off-camera presence. Calculation and production
PTY verification pass. Still outstanding under #102: remaining fiction and
non-fiction analyses beyond the English readability report, saved configurable
report definitions and cross-tabulation, report filtering/drill-down breadth,
character event timelines, SVG where suitable, and human acceptance. This
increment does not close the issue or Beta 1 gate.

## 13 December 2026 — pane maximise human retest pending

The Alpha 110 maximize/restore concern is corrected in current source: a
production PTY verified that the approved Ctrl+Backslash then M operation
restores two independently scrolled panes at their prior visible rows. This is
automated evidence, not author acceptance. Retest with distinct documents,
unsaved content and a non-empty selection as part of the next human pane
acceptance; do not close #79/#44 based only on this focused run.

## 12 December 2026 — import resource limits

Pushed commit `046c40a` adds file-count, total-byte, total-entry and nesting
depth limits to loose Scrivener project fingerprinting, supplementing the
archive limits in `3c6515f`. Focused importer tests pass. This does not close
#117: downstream
resource behavior, import fidelity and author UAT remain outstanding.

## 12 December 2026 — latest review and active Keybinding Manager correction

Issue #117's import-security finding is partially addressed in pushed commit
`3c6515f`: unbounded source-file and ZIP member reads now have explicit
limits; archive entry counts, cumulative expanded sizes and compression ratios
are preflighted. `story-import` passes its complete 45-test crate suite, strict
Clippy, formatting and diff checks. Hostile archive PTY/author workflows and
end-to-end import cancellation remain
unverified. This is not a claim that all archive-import helpers or downstream
parsers are fully resource-bounded.

Open issues and recent comments on #105, #108, #111, #113, #114, #117, #31
and #77 were reconciled. The approved 8 December hierarchy, word-budget,
custom-metadata/compiler-variable and heading/TOC decisions remain in force.
Issue #113's reported missing scenes were later found beneath a collapsed
Chapter Two; no data loss was confirmed. The wrong-parent/selection problem
remains open. New Folder UAT104-001/108-008 remains a human retest gate despite
the production correction pushed as `62d9660`.

Mixed Section/Chapter sibling movement is implemented and pushed as `5f16d40`;
targeted production PTYs and adjacent cross-parent movements pass. The broader
cross-parent hierarchy and human retest remain open. Commit `b4d4288` improves
Keybinding Manager discoverability and title-case filtering. Its
production PTY now passes search → assign Alt+K → invoke → create Chapter →
save/reopen; five focused manager unit tests and two manager-related production
PTYs pass, as do strict Clippy, formatting and diff checks. It does not change
the default profile; Windows Terminal/SSH
delivery and author acceptance are unverified.

Pushed follow-on `0b47ddf` for #108 adds task-group headings to the Keybinding Manager and
fixes Outline command taxonomy to “Manuscript Structure”. A production PTY
searches a title-case command, confirms its visible group, assigns a custom
shortcut and successfully dispatches it through save/reopen. Five focused
manager unit tests and two manager-related PTYs pass, as do strict Clippy,
formatting and diff checks. This does not change default bindings or resolve
the author's Windows Terminal/SSH shortcut failure. Human retest remains open.

Issue #107 was reproduced at the application event-routing boundary: the
New Project title is stored in `FileBrowserState`, while bracketed terminal
paste was previously handled only for the command prompt and manuscript
editor. Commit `c705cad` dispatches paste to the focused file-browser field.
The production PTY sends bracketed paste over the real terminal stream and
verifies the created, reopened project title and manuscript; the existing
typed-title author journey also passes. Targeted Clippy, format and diff checks
pass. Windows host clipboard delivery is unverified; author acceptance remains
open.

## 11 December 2026 — Save As folder creation retest pending

UAT104-001/108-008 (issue #105) reported that Alt+N created a directory
immediately from the project-copy name, rather than asking for an independent
folder name. The production PTY now verifies a separate New Folder dialogue,
cancel-without-mutation, explicit named creation, Save As into that folder,
and reopened manuscript integrity. Automated targeted checks pass; author
human retest remains required. Invalid names and existing-folder collisions
are handled in the dialogue; additional platform-specific file-system UAT is
still pending.

## 11 December 2026 — mixed structural sibling reordering

The Outliner Move Earlier/Later command now supports a Chapter and Section
that share the same parent. Cross-parent movement still selects the next
same-type structural target, preserving the established Chapter-between-Parts
workflow. Production PTY checks mixed sibling order both ways and persistence
after reopening; existing Chapter and Section cross-parent journeys pass. No
human retest has occurred. Broader mixed Scene/structural sibling ordering is
still outstanding under #111/#113/#114; the current change only concerns
Section and Chapter structural items.

## 11 December 2026 — checkpoint pushed

The Section-under-Chapter increment is now pushed as `6405960`; the previous
“local pending commit” note is historical. No UAT candidate was generated.
Automated verification and human acceptance are still separate: the targeted
production PTY and storage/rendering checks pass, but the exact author UAT
retest remains pending and full T4 has not been run. Next hierarchy gaps are
Book-root and Section-parented Scenes, mixed-type sibling order, and propagation
through import, analysis, budgets and compilation. Avoid changing an existing
unplaced Scene's compile behavior until its distinction from a direct Book
child is represented explicitly.

## 11 December 2026 — Section movement retest coverage

The new production PTY for cross-Chapter Section movement first failed because
it required a later sibling to appear inside the limited visible tree area. A
read-only reopen showed both destination siblings and their positions were
intact. The PTY now verifies visible moved subtree/selection and independently
checks complete sibling order and all child prose after reopening; it passes.
This is an acceptance-coverage correction, not a newly confirmed production
defect. Do not report data loss or an application movement defect from the
first run. The coverage increment is local after `d610385`.

## 11 December 2026 — nested Section hierarchy progress

Schema 58 and Outline command handling now allow a Section beneath a Chapter;
Chapter-under-Chapter and non-Section children remain invalid. Creation via the
selected Outline item and a production shortcut PTY survive Save/Quit/reopen;
structural storage regressions and recursive Outline display checks pass. The
full affected storage suite was not clean on its first run: 157/159 passed and
the two failures were assertions encoding the superseded rule that Chapters
cannot contain any structural child. The assertions were revised and the
12-test structural group passes. Do not claim a complete crate regression or
close #114/#89. Still outstanding: direct Book-root Scenes, Scenes under
Sections, interleaving all sibling types in one manuscript order, consistent
import/compile/analytics/budget support, and exact author retest. Work is a
local increment after `3d01a42` pending final checks and commit.

## 11 December 2026 — latest corrective evidence

- **#111 cross-parent chapter reordering:** local production PTY coverage now
  drives Shift+Down/Shift+Up to move a populated Chapter Thirteen from Part One
  into Part Two before Chapter Fourteen and back. Rendered order, persisted
  parent, child Scene identity and prose after reopening pass. Recursive outline
  order and deterministic insertion around the adjacent same-type item are
  implemented for this path. Sections/Scenes across parents, other hierarchy
  combinations and human retest remain open. The increment is uncommitted.
- **#117 stale pane focus:** pushed fixes `b2d339c` and `66e569a` validate
  focus IDs and replace restored pane registries atomically. Targeted registry,
  close/reorder and warnings-denied Clippy checks pass. Human/host acceptance
  and the wider #79 equal-pane migration remain open.
- **#111/#113 nested movement:** local PTY coverage initially reproduced a
  related failure: sibling-relative positions were interpreted as a global
  chapter order, so a later nested chapter could be missed. Recursive outline
  traversal plus focused-pane ancestor expansion now passes a production PTY
  that moves a scene into a collapsed destination and verifies the persisted
  parent and prose. The author's original wrong-parent trigger is not yet
  reproduced. The documented Alpha 108 diagnostics path contained no
  `debug-*.jsonl` logs or British Brinkmanship project. The fix is local and
  uncommitted. Do not mark #111/#113 resolved.
- The approved 8 December hierarchy/custom metadata/word-budget/heading
  decisions are recorded in `approved-uat-108-decisions-2026-12-08.md`; they
  remain in scope. Scene placement still has chapter-only storage, so the
  approved direct Book/Section placement and full recursive parent matrix are
  not implemented.

## Alpha 108 preparation checkpoint — 7 December 2026

Pushed source commit `caeb0b4` adds plotline and character coverage summaries
for #102 and a focused interactive spell-review panel. Targeted production PTYs
exercise the active finding/suggestion correction and preserve manuscript
prose when ignoring an occurrence with no suggestions. Human retest remains
open for the accumulated Alpha 104 findings, especially host-terminal shortcut
delivery, formatting marks/indentation, the exact Editor + Grammar + Outline
trigger, and activity-pane Escape lifecycle. Full T4 has not been run for this
checkpoint. The package's UAT checklist and limitation record distinguish
automated evidence from acceptance.

UAT retention now aims to keep the latest three verified successful packages.
Only clean generated samples are omitted from preservation; changed projects,
preferences and diagnostic evidence are preserved. The old `current-test`
directory was inspected and contains an empty sample plus tutorial state. A
managed migration was rejected by the environment safety review, so it remains
untouched; the package script fails early until safely migrated. Historical
preserved sample projects were verified fixture-identical and removed; unique
diagnostic logs and preference/state files remain. Alpha 89 is an incomplete
cache-only directory, not a verified package, and awaits post-package cleanup.

## Current verification checkpoint — Alpha 107, 7 December 2026

Current source is `95a1395`. Targeted production PTY coverage for the Editor +
Grammar + unfocused Outline combination passed 1/1, preserving the Outline
selection and verifying both persisted documents after reopen. UAT104-018's
exact trigger remains unknown and human acceptance remains open. The current
uncommitted UAT104-008 change replaces the ambiguous `P` participation label
with `POV`; its visible chooser/save/reopen PTY passed 1/1. This is automated
evidence only; human retesting is outstanding. The current uncommitted #102
increment adds compact character scene/word and role coverage to Writing
Progress, including characters with no appearances and scenes with no
characters. Calculation and production PTY checks pass; broader Analysis
acceptance remains open.

Alpha 107 is an exploratory package from exact pushed source
`3b6cd8367c703ee4044f0b7de5508247db67c5ce`, at
`test-builds/alpha-uat-107-3b6cd83/`. Its locked clean release build, fresh
synthetic sample integrity, checksums, launch/sample-open/clean-exit and pane/
diagnostic production smokes passed. Full T4 was not run; human acceptance is
pending. Alpha 106's malformed checklist instruction is corrected in Alpha
107 without mutating Alpha 106.

Alt+E now opens Edit through its registered default mnemonic and passed focused
Linux PTY verification. A targeted production PTY now covers the Editor +
Grammar + unfocused Outline pane combination: applying a grammar correction
preserves the Outline selection, and both documents persist after save/reopen.
This is representative regression coverage, not reproduction of the author's
precise trigger or human acceptance. Inactive Outline selection/viewport remapping passed
a focused production PTY with structural row changes and save/reopen. The
exact 104-018 Editor + Grammar + Outline case remains unverified. The earlier
three-pane PTY failure at Edit > Copy Selection was traced to a harness race:
it checked pre-existing pane text after Select All rather than waiting for
dispatch completion, then sent the next menu interaction too early. The test
now waits for the unique visible completion message, and the complete
three-pane author journey passed 1/1 in 120.63 seconds. The harness failure is
resolved; this is not human acceptance. Windows Terminal/SSH delivery and
author acceptance remain open. See `DEVELOPMENT_HANDOVER.md` for details.

Status snapshot: 7 December 2026. The current handover is
[`DEVELOPMENT_HANDOVER.md`](DEVELOPMENT_HANDOVER.md); this is a requirements
register, not a change to scope. “Automated evidence” is not author
acceptance; #44 and other acceptance gates remain open until the author records
acceptance. GitHub issues remain the source for full acceptance text and later
amendments.

## Author workflow extension — requirements reconciliation, 7 December 2026

The author-supplied extension on backup/recovery, editorial exchange,
analytics, publication and usability was reconciled against existing v1.0
requirements and issue owners. It supplements the current SRS; it does not
change the current implementation priority. No duplicate issues or parallel
subsystems are needed. Requirement ranges below are grouped only where they
share the same release classification and existing owner. A range marked
partial still requires requirement-by-requirement acceptance evidence.

| Extension requirements | Release | Existing owner / relationship | Current reconciliation |
|---|---|---|---|
| BAK-001–009 | B1 | #69, #70, #38, #42, #11 | Partial. Recovery journals, conflict checks and project protection exist, but complete automatic timestamped backups, configurable destination/frequency/retention, consistency/integrity verification, and pre-destructive checkpoints are not all established as author workflows. |
| BAK-010, BAK-012 | V1 | #69, #70 | Outstanding/partial: non-disruptive backup execution and verifiable backup history remain requirements. |
| BAK-011 | FUT | No v1.0 dependency | Multiple managed destinations remain future scope. |
| REC-001–007 | B1 | #38, #70, #69, #11 | Partial. Journal recovery and project recovery protections exist; complete-project restore, alternate-location restore, corruption rejection and failure-safe restoration need explicit workflow evidence. |
| REC-008–009 | V1 | #69, #18 | Outstanding: individual historical scene/metadata recovery and preview are not implied by project-level recovery. |
| SYN-001–002, SYN-005 | B1 | #38, #42, #79 | Partial. Managed-text conflict detection and a Unix project writer lock exist; asset coverage and platform portability are not complete, and lock support is not universal. |
| SYN-003–004, SYN-006 | V1 | #38, #53, #73 | Outstanding/partial: author conflict resolution and portable project transfer need end-to-end verification. |
| SYN-007–009 | FUT | No v1.0 dependency | Multi-copy synchronization and its identity/conflict protocol remain future scope. |
| REV-001–008 | V1 | #69, #11, #18, #19 | Partial. Git snapshots and recovery mechanisms are not equivalent to an author-facing scene revision history with named checkpoints, comparisons and nondestructive restore. |
| REV-009–010 | FUT | No v1.0 dependency | Selective structural/metadata revision restoration remains future scope. |
| EDT-001–020, EDT-023–038, EDT-042–043 | V1 | #19, #71, #7, #93, #18 | Incomplete. Existing DOCX import/export, revision and comment features do not by themselves provide immutable export baselines, deterministic comparison, persistent accept/reject/defer review, conflict handling, checkpoints and structural reconciliation. #19 remains the principal owner. |
| EDT-021–022, EDT-039–041, EDT-044–047 | FUT | #19 | Formatting-change detection, additional editorial formats, automatic three-way merge, multi-review reconciliation and advanced relocation recognition remain future scope; manual V1 reconciliation remains required where specified above. |
| ANA-001–005, ANA-011–018 | B1 | #102, with #68/#89 for metadata and structure | Partial/incomplete. Word counts, planning metadata and some progress/scene analysis exist; a coherent navigable report set, explicit counting denominators, multi-association handling, structural analysis and planned-versus-written reporting are not all verified. |
| ANA-006–010, ANA-015, ANA-019–024, ANA-028–032 | V1 | #102, #9, #15, #68 | Outstanding/partial: configurable reports/thresholds, CSV and suitable visualizations, location/progress/absence/chronology/continuity analyses, drill-down and dashboard selection remain in scope. Observations must distinguish measured facts from heuristics. |
| ANA-025–027, DEP-001–005 | FUT | #102, #9 | Future scope: impact analysis, cross-revision/series analysis and explicit dependency graphs are not v1.0 acceptance dependencies. |
| PUB-001–008, PUB-011–012, PUB-015 | B1 | #7, #73, #53, #84, #93, #44 | Partial. The compiler, profiles, inclusion controls and output validation provide a base; defaults, saved-profile author journeys, non-mutating compilation, output fidelity, and inspectable effective inclusion remain subject to workflow verification and human acceptance. |
| PUB-009–010, PUB-013–014, PUB-016–017 | V1 | #7, #73, #93 | Outstanding/partial: reproducibility, preview, preflight diagnostics and output comparison are not established by successful compilation alone. |
| UX-001–012, UX-016–017 | B1 | #77, #79, #83, #76, #46, #52, #53, #61 | Partial. Temporary projects, lifecycle, menus and workflows exist, but recent UAT defects show that low-friction authoring, progressive disclosure, contextual discoverability and responsive/cancellable long operations still need acceptance evidence. |
| UX-013–015 | V1 | #77, #79, #83, #20 | Outstanding/partial: retaining author position across navigation and reuse of project/methodology/profile configurations remain requirements. |
| UX-018 | FUT | No v1.0 dependency | Configurable workflow sequences/macros remain future scope. |

This is a crosswalk into existing owners, not a claim that those issue scopes
are complete. Current implementation evidence, automated verification and
human acceptance remain separate. The immediate development sequence is still
the Post-UAT 104 corrective priorities recorded above; the extension is
retained for subsequent workstream execution and Beta/v1.0 traceability.

## Post-UAT 104 source correction — inline association state

The source review confirmed the reported 104-007 character defect: selecting
Create new character cleared the pending character editor before opening the
name prompt. The analogous plotline picker did the same. Current source keeps
the pending edit and its selection, immediately associates the newly created
entity, then restores pending choices when there are unsaved edits. Saving
commits the retained changes; cancelling discards only those pending edits,
while the explicitly created entity remains associated. The no-pending-edit
path retains the existing one-step inline-create behavior.

Production PTYs pass for pending character additions/removals/roles through
nested creation, both outer Save and Cancel, and save/reopen persistence; the
parallel plotline membership journey passes. Existing bulk character and
plotline creation PTYs also pass. This is automated verification only; human
acceptance remains open. Run the affected tests with:

```sh
cargo test --offline --locked -p writers-ide-terminal --test pty_smoke inline_ -- --nocapture --test-threads=1
cargo test --offline --locked -p writers-ide-terminal --test pty_smoke can_be_created -- --nocapture --test-threads=1
```

## Analysis increment — plotline coverage (#102)

Current source adds plotline coverage to Analysis > Writing Progress. It reports
each defined plotline, including those with no appearances, its scene-count
coverage, associated words and explicit manuscript-scene/scene-word
denominators; it also reports unassigned scenes and explains overlapping
associations. A focused calculation test covers empty denominators and
overlap; a production PTY opens the author-facing menu and verifies the
rendered report. The hierarchical analysis browser, plot/subplot drill-down,
configurable report definitions, exports, and broader analytics acceptance
remain outstanding. Automated verification is not human acceptance.

## Keybinding Manager menu routes — UAT 104-014

Current uncommitted source distinguishes a direct shortcut from a keyboard
menu route instead of showing `[]` for a command that remains available
through a named menu. Routes are derived from the live menu registry; unique
mnemonics are shown as sequential keys and ambiguous entries direct authors to
arrow/Enter navigation. Compile / Export now has a unique Publish mnemonic;
Show Source has a View mnemonic. Focused unit tests verify both routes and
dispatch, and a production PTY opens Keybinding Manager, reads the route, and
uses it to open the compile destination browser. This does not activate the
proposed Standard keymap profile or establish Windows Terminal/SSH delivery.
The rest of 104-014's effective-binding presentation and human UAT remain
open.

## Alpha 104 findings — current corrective status

Latest issue #105 comments were reconciled. 104-003 confirms human UAT pass
for outline collapse and same-parent chapter movement with scenes; initial
Scrivener import-to-EPUB also passed, without edits, but broader fidelity is
open. Multi-book outlining is explicitly deferred from v1.0; retain the
single selectable Book root and book-level target/metadata requirement.

Current-source activity-lifecycle correction: Grammar Settings and Unicode
Inspection had been created via the author-owned reference-pane path, so
Escape did not retire them. They now share the language-tool temporary-pane
lifecycle, and the common Escape dispatcher preserves nested preview/chooser
Escape behavior and dirty unbacked buffers. Focused unit and production Unicode
PTY tests pass; human acceptance remains open. Command Palette fuzzy matching
was narrowed after the `snippet` query returned unrelated actions; its
focused regression passes.

Still open: 104-018's exact Editor + Grammar + Outline trigger has not been
reproduced. A common mechanism was found: refresh previously remapped row
identity only for the focused Outliner, leaving an unfocused Outliner on a
stale index when rows shifted. Current source remaps selection and viewport
anchors for unfocused Outline panes. Unit and focused production PTY tests
pass, including immediate visible selection retention before refocusing and
Save/reopen content/order checks. This is partial implementation; exact
trigger and human acceptance remain open. Alpha115's repeated New Chapter and
New Section shortcut failure is corrected in the Linux production PTY by
defaulting Outline/Cards to Alt+Insert and Alt+Shift+Insert; Shift+Insert is
unbound for structural creation so it remains available for terminal paste.
The Windows Terminal/SSH delivery path and human acceptance remain open.
104-014's Alt+E was
missing from the typed command defaults; current source now registers it and
the Linux production PTY visibly opens Edit using ESC-then-`e`. Windows
Terminal/SSH delivery remains unverified, as does effective-binding visibility
across the Keybinding Manager. 104-007 pending character assignments are not
yet verified after nested creation. #102's hierarchical analytics browser/report
remains in scope but deferred behind these corrections. An existing full
three-pane PTY failed after 105.61s at Edit > Copy Selection because the menu
did not open; it stopped before the new Outline regression. Cause is
unestablished. No T4 or human acceptance is claimed.

After Alpha 98, commit `82c4dc8` adds a named Outliner-view workflow: save/apply
a pane's columns, widths, presentation sort and saved-query filter. The
production menu-driven close/reopen PTY passes (1/1, 124.12 s including saved
filter restoration). Human acceptance remains pending; this does not close #68.
Commit `2e519c2` also corrects a
stale PTY success-message expectation for character participation. Four
historical flaky PTY targets passed in a current serial neighbor group; this
does not establish a root cause for the historical full-suite failures.

The latest immutable exploratory package is Alpha 105 from exact pushed
revision `595fc4fbb1d4aeb47b34f9beb1bb1e80b973a4f1` at
`test-builds/alpha-uat-105-595fc4f/`; launch with
`./test-builds/alpha-uat-105-595fc4f/run.sh`. Clean locked release build,
sample database integrity, package checksums, startup/sample-open/clean-exit,
pane-prefix and diagnostic-sidebar smokes passed. Full T4 was not run and
human acceptance is open. It includes the post-UAT 104 shared temporary
activity Escape correction and narrowed Command Palette fuzzy matching. The
unfocused Outline state-change finding (104-018) remains unresolved and not
reproduced; host delivery of Shift+Insert and Alt+E remains unverified. The
package manifest, verification and limitation files identify the evidence.
Alpha 104 remains unchanged and historical.

Since Alpha 98, Outline scene presentation sorting adds Planned words, Synopsis
and POV character; it is verified by a focused production PTY and is committed
in `53818a1`. `508fce7` adds configurable pane-local widths for Outliner
metadata columns, with production verification of actual truncation and
restoration after reopen. A follow-up lightweight Storage projection (no prose reads and no
per-scene query loop) is committed in `5bde91b`, with strict affected-crate
Clippy and the targeted PTY passing. The Linux PTY insertion shortcut journeys
also pass; Windows Terminal over SSH remains unverified and human acceptance
is not implied. These commits are not in Alpha 98.

The last complete T4 evidence remains the two `e1d4606` runs recorded below;
run 2 had 4 intermittent PTY failures and each passed when rerun individually
on that revision. They were not shown to be application defects. Under the
current policy, do not start another full T4 during routine Alpha development;
retain the failures and reproduction commands for Beta/integration follow-up.

Current #79 implementation increment: new split panes and the restored
Outline pane now use matching registered-pane and layout-leaf IDs; allocation
also avoids collisions with retained legacy layout IDs. Working follow-up
normalizes saved active/maximised layout leaves to registered IDs only when
all mappings validate; invalid snapshots retain the established recovery
path. Current uncommitted follow-up makes fallback and named layouts use
registered IDs as well. The complete terminal unit run on `46a681a` had 660
passes, 4 outdated ID/focus assertions failing, and 4 ignored. After the
intermediate fixes, the full run reached 663 passes and found one more stale
legacy-ID assertion. The final `ca09a32` terminal unit rerun passed 664, with
4 ignored and no failures; the numbered Outline PTY passes. Full workspace/PTy
verification and human acceptance remain open; runtime optional `layout_id`
storage still needs removal. See the newest entries in
`DEVELOPMENT_HANDOVER.md` and `DEVELOPMENT_STATUS.md`.

## Alpha 86 corrective status

The latest corrective implementation and evidence are in
[`DEVELOPMENT_STATUS.md`](DEVELOPMENT_STATUS.md#alpha-86-corrective-cycle).
The historical checkpoints below do not supersede it. Ctrl+Backslash pane
navigation is human-accepted; the wider pane architecture and Beta 1 gates
remain open.

| Finding | Corrective state / remaining acceptance |
|---|---|
| Project autosave/Save failed because unrelated scratch buffers were counted as failures | Project-owned persistence and scratch file saving are separated; project-wide Save includes hidden manuscript buffers and metadata. Human Save/Close/switch UAT pending. |
| Recovery destroyed the ability to discard since explicit Save | Immutable explicit-save baseline is separate from working state/recovery; journaled Discard restores it. Migration cannot recreate a pre-upgrade baseline that was never captured. |
| Severe imported-Outline degradation and mouse redraw load | Bulk placement metadata, bounded revision-keyed presentation cache, and bounded adjacent motion/resize coalescing replace repeated per-render file loads. Final representative local PTY navigation p95 is 10.1 ms normally / 10.2 ms with debug, versus 1283.6 ms in Alpha 86; editing p95 is 22.6/20.8 ms. Durable whole-project Save measured 213/218 ms; sustained human SSH UAT pending. |
| Consecutive/trailing newlines made the caret jump | Editable semantic source mapping preserves empty rows; wrapped scroll/caret coordinates are consistent. Exact-byte, shared-view and reopen regression coverage; human UAT pending. |
| Scratch Save did not ask for a filename or create a file | First Buffer Save selects a destination, rejects existing files, preserves identity/history/views; recovery is not explicit Save. Human lifecycle UAT pending. |
| Advertised Outline insertion shortcuts failed in non-primary panes | Standard Insert decoding and contextual registry dispatch corrected without rewriting structural insertion. Production event-loop tree/reopen coverage; human UAT pending. |
| Spelling findings were not a usable interactive review | Current/branch/manuscript scope, selectable findings and suggestions, linked navigation, replace/ignore/dictionary actions, review-focus preservation and project Save. Human #33 acceptance pending. |
| Buffer management buried in View/Navigate; contextual help returned | Permanent Buffer menu; common contextual-help preference respected. Human discoverability/verbosity UAT pending. |
| Diagnostics repeated stale durations and obscured project failures | Fresh operation/render samples, typed error metadata, affected opaque identities, periodic memory/cache/queue statistics and shutdown entry/completion. Session logs remain private; human UAT pending. |

External file conflicts and unavailable/unsafe recovery storage deliberately
block destructive Discard. Resolve them before retrying; an error is not
reported as a successful save or discard. Scratch recovery is not a named
file save and does not advance the explicit project baseline. The optional
protected import-to-publication corpus gate and wider v1.0 requirements remain
open; this corrective cycle does not constitute Beta 1 acceptance.

### Post-Alpha 87 development

The frozen Alpha 87 package still has a newly reproduced #79 defect: requesting
Show Editor again in a scratch or scratch-derived named buffer can change its
association to a pane-number-based scratch buffer, hiding the original text
and history. This is corrected on the subsequent development branch with
production text/history/file-persistence coverage and independent scratch
allocation. It is not a correction applied to the immutable Alpha 87 package.
Alpha 87 also has a reproduced restored-pane focus crash when an inactive
manuscript's external file changes after startup: its buffer is not initialized
until focus, and a failed load leaves the renderer on an unloaded buffer.
The first restored pane can also show the previously active document's title.
Subsequent development corrects these through common pane reconstruction,
canonical buffer initialization and rejection without focus mutation. Production
coverage checks cached text, headings, cursor/revision and external-file
preservation. This correction is likewise not in the frozen package.
The remaining equal-pane migration and all nine overnight workstream gates
remain open.

Broader development verification also reproduced lock retention by a duplicated,
non-writing file description after the final project-store owner was dropped.
Subsequent source explicitly releases the shared OS lock at that ownership
boundary and preserves the existing cross-process exclusion checks. The exact
origin of the intermittent application-test busy-lock failures was not captured.
Alpha 87 retains its original lock implementation; non-Unix locking remains
unsupported.

Source `4ba399bfad2c07a2b40f8e0f8af21e54801eab2d` completes broader
verification: 1,105 passing workspace tests, including 545 terminal units
and 111 active production PTYs; strict workspace Clippy and formatting pass.
It also corrects dropped cached transient associations/titles, synchronous
focus checkpoints, and a maximized-peer plain-text rendering branch.
Production evidence preserves cached/external text, independent cursor state,
pane associations and semantic display across maximize/restore. Live review
actions across restart, independent source/formatting-mark modes and remaining
stable/layout identity assumptions still require work. Alpha 87 remains
unchanged, with all 28 retained file checksums matching; these corrections
require a later separately packaged source, not mutation of that baseline.

Independent identity regressions subsequently reproduced two further #79
defects: geometry allocation could collide with a restored stable pane ID,
and temporary-view replacement resolved the geometry ID as a stable ID.
Source `e2d73965ec55c442d135ce9d96895685774eb920` introduces an independent monotonic registry
allocator, persists its high-water mark, repairs duplicate saved view IDs
without changing buffer identities, and preserves remapped identity during
view reuse. Focused red/green tests and a remapped production split/close
journey pass, including hidden dirty scratch recovery. All 548 terminal units,
three author workflows, diagnostic integration and 112 active production PTYs
pass; one protected corpus gate remains ignored. Strict workspace all-target
Clippy and formatting pass.
The Save/Discard journey failed intermittently. Permanent diagnostics then
captured its scratch input arriving behind a still-dispatching palette command:
the harness assumed 200 ms was enough for command completion. It now waits
for the palette to close and the complete scratch input before Save, with the
same save/discard/file-rejection assertions. The diagnostic isolated journey
and complete final production integration run pass. Independent pane-local
display modes were completed in the subsequent source below; remaining
primary/secondary presentation routes and human acceptance still leave #79 open.

Source `e377e85e38c4acad5df3cbbaba0386cd7d4ce4ca` makes source/formatted
mode and formatting marks independent, persisted pane state. Production
coverage verifies simultaneous shared-buffer presentations, local marks,
focus isolation, shared edits and exact Save/reopen bytes. Legacy sessions
inherit existing preferences; changing display defaults does not alter peers.
The final serial full-workspace gate passes 1,112 tests, including all 550
terminal units and 113 active production PTYs; strict workspace Clippy and
formatting pass. One protected corpus gate remains ignored.
Subsequent inspection reproduced the actual View menu filtering Source out
of Editor despite command-search access. The subsequent correction exposes
Show Source / Hide Source, retains old search aliases and verifies actual
menu activation in unit and production shared-view regressions. A separate
Alpha 88 package remains pending; these changes do not modify Alpha 87.
Production source-view exercise also observed Ctrl+End behaving as line End,
not document End. Ordinary Down/End navigation was used for the display-state
journey's exact-byte insertion; document-boundary keyboard behavior still needs
a focused correction rather than treating that journey as its acceptance.

Alpha 88 has subsequently been built and verified separately at
`6c39bbdd224aaa9f2ef7e9d7886891c0a954442b`; see the
[immutable checkpoint evidence](DEVELOPMENT_STATUS.md#immutable-alpha-88-overnight-checkpoint).
Both Alpha 87 and Alpha 88 inventories remain unchanged after disposable-copy
performance runs. Alpha 87 remains the author's next UAT baseline. Neither
package constitutes complete equal-pane migration or Beta 1 acceptance.

Subsequent source fixes geometric pane reordering: the first pane is no
longer excluded and Move Pane Earlier/Later changes the recursive geometry,
not registry order. Unit and actual-menu production evidence preserve stable
numbers/focus, buffer state and restored geometry. The legacy Swap Editor
and Reference Sides action still only controls the compatibility layout and
requires migration; no claim is made that all pane commands are equivalent.

Later source also removes first-pane restrictions from review-footer controls
and lets pending pane-prefix help take precedence over review instructions.
It removes the misleading arrow-focus hint without changing accepted bindings.
Actual review/prefix production coverage and first/non-first render checks
pass; these corrections are not in Alpha 87 or Alpha 88.

Further development removes the duplicate primary/reference editor renderer
and temporarily collapses undersized recursive layouts without unregistering
hidden panes or rewriting their tree. Narrow bootstrap, focus-mode exit and
80x24 metadata visibility have focused production evidence. Common headings
preserve source/rendered mode and Reference Library identity. Source
`b19779e79bf3d54d449cd297147df5376c7fb8d2` passes the final serial workspace
gate: 1,115 tests, including 553 terminal units and all 113 active production
PTYs; one protected corpus gate remains ignored. Strict workspace all-target
Clippy and formatting pass.
Its first complete sweep passed 109 PTYs and exposed four failures, all now
passing focused reruns. These included clipped manual thesaurus results and
redraw-stream assertions that did not reflect the visible confirmations or
tmux screen; the clean full rerun passes all four and the remaining workspace.
Neither frozen package is changed. Equal-pane migration still includes global
Outline expansion/navigation state, inactive non-editor projections and legacy
reference layout/visibility/swap controls. Long metadata details still need
author-accessible scrolling; restoring baseline visibility is not that feature.

Subsequent source makes chapter/section expansion pane-owned and persists it
by stable pane identity. Inactive Outline rows and details use the correct
pane projection, with four bounded cached contexts. Legacy global expansion
migrates, including sections and pre-registry sessions; explicit per-pane empty
state remains authoritative. Forty Outline-filtered units, 90 pane-filtered
units, the extended production split-workspace journey, strict workspace Clippy
and formatting pass. The full 1,115-test gate above predates this increment.
Optimized `6aca1fe` retained-import measurements verify exact manuscript bytes:
navigation p95 9.9/15.1 ms and editing p95 20.5/26.5 ms normally/debug. These are
local PTY samples, not SSH or sustained human acceptance. Bulk selection,
Scene Cards navigation,
inactive projection parity, legacy reference controls, focused-frame styling
and human acceptance remain outstanding. Alpha 87 and Alpha 88 are unchanged.

The following increment corrects common bootstrap for full-screen non-editor
views and implements WS-08's double focused/single inactive frames with padded
headings and no redundant focus label. A new red/green renderer regression,
91 pane-filtered units, nine focused production journeys and strict workspace
Clippy/formatting pass. Production focus assertions inspect actual pane-local
frame glyphs, not colour or a replacement status string. Its source-pinned
`fbd9269` broad run completed with 1,115 passes, three PTY harness failures and
one protected gate ignored. The three repaired journeys passed against the
unchanged executable: current-screen checks replace redraw-stream checks and
the remaining Outline-shortcut path inspects the actual double focus frame.
Cargo did not reach doctests after that failed target; the subsequent Cards
increment records the clean complete rerun. This is automated evidence, not human focus-frame acceptance or
completion of the remaining equal-pane migration; both frozen packages remain
unchanged.

The next Cards increment makes chapter/collection selection pane-owned and
uses the full Included/Excluded renderer for inactive peers. A restoration
regression found that persisted `workspace:Cards` did not match its display
title and the pane was skipped; variant and historical-title identities now
restore. Card construction uses bulk placement/synopsis metadata rather than
reading/counting manuscripts. Missing-manuscript storage/rendering tests, 103
Cards/pane units, four production PTYs and strict workspace Clippy/formatting
pass. The production journey verifies different selected chapters in two
Cards panes and the retained manuscript buffer. Optimized `2e3d22e` retained-
import runs verify exact bytes: navigation p95 9.8/10.0 ms and editing p95
24.4/21.6 ms normally/debug; with an inactive Cards peer, 11.5/15.4 ms and
28.2/23.3 ms respectively. These are local samples, not human SSH acceptance.
The complete serial `d627096` workspace gate passes 1,119 tests, including
557 terminal units, all 113 active production PTYs and completed doctest
targets; one protected corpus gate is ignored. Human acceptance remains
pending. Global bulk selection,
removed-scene/filter projections and other inactive-view parity are not fixed
by this increment. Neither frozen package is changed.

Alpha 89 was separately frozen at `test-builds/alpha-uat-89-d627096`
(exact source `d6270968d9c3aa0a204328625fae622e1f2742f2`). This historical
package was retired on 14 December 2026; the launch path below is no longer
available. Do not recreate it. Preserve its separate archived diagnostic
evidence and LibreOffice profile.
Isolated clean-source release packaging, fresh sample databases, pre/post
relocation launcher/pane checks, production diagnostics and published checksums
pass. All 28 files have a retained frozen inventory. Alpha 87 remains the next
author baseline; Alpha 87/88 are unchanged. Alpha 89 is not Beta 1 and retains
the global bulk-selection limitation described above.

The post-freeze bulk-selection increment makes selection sets pane-owned,
renders/caches each Outline's own marks and uses the focused set for Selected
scope. Session recovery validates/preserves per-pane sets; missing historical
fields restore empty, invalid/unknown references are skipped with notification.
All 128 focused units, the extended production split/selection journey,
search-to-Outline production regression and strict workspace Clippy/formatting
pass. The Alpha 89 full gate does not cover this newer increment. Broader
integration and human acceptance remain pending, together with removed-scene/
filter projection ownership, other inactive workspaces and legacy controls.

The next post-freeze increment corrects a reproduced Removed Scenes ownership
defect: its global archive list emptied another pane's ordinary Outline.
Filters/return contexts are now pane-owned, active/archived metadata catalogs
remain disjoint, and the common Cards renderer resolves the actual pane.
Removed cards show their own scene titles; navigation includes publication-
excluded archives. Session restoration retains an inactive removed view and
its selected scene, with normal defaults for historical sessions. All 94
pane-filtered units, the existing removed-view unit, nine production PTYs and
strict workspace Clippy/formatting pass, including a two-process production
reopen journey and unchanged stored archival/inclusion/order checks. The
Alpha 89 full gate and frozen package do not cover this newer work. Broader
integration, other global Outline filters/narrowing and Search projections,
inactive-view parity, legacy controls and human acceptance remain outstanding.

The `de69ad6` serial workspace run completed with 1,121 passes, one Cards PTY
failure and one protected gate ignored, stopping before doctests. Its failed
journey accepted view text from an open menu before the pane switched.
Stronger pane-content/menu-dismissal checks pass normally and diagnostically
against the unchanged post-build executable; this is not a clean broad gate.

The following increment also makes removed-prose/structure filters pane-owned,
including session state and cache keys. Archived prose titles are now resolved
instead of displaying missing internal identifiers. All 560 terminal units,
strict workspace Clippy/formatting and three removed-view production journeys
(twice normally, once diagnostically) pass. A new three-pane, two-process
journey verifies independent normal/prose-archive/structure-archive views and
named contextual restore/cancel without changing canonical prose or archival
state. These focused journeys now wait for actual startup/welcome readiness
rather than sending menu commands before the first frame. Broader integration,
global narrowing/Search projections, legacy layout controls and human
acceptance remain open. The subsequent complete serial `d206180` workspace
gate passed **1,124 tests**, including 560 terminal units and all 115 active
production PTYs, with one protected gate ignored and doctests completed.
Production image SHA-256:
`2ab89ce14eaf6811259f18871f36bdb74c5390953c6a02c19911a73abc40c7de`.
This source-specific evidence does not cover later working-tree changes.
No frozen Alpha 87/88/89 package contains this increment.

The next increment separates pane-local Outline roots
and ordered scene-search identities from the complete active scene catalogue,
with named Outline narrow/widen commands, metadata-only Outline construction,
session migration, common focused/inactive scene-search rendering and
peer/restart/empty-scope regressions. All 561 terminal units, strict workspace
Clippy/formatting, the new normal/diagnostic two-process production journey and
eight preserved split/search/archive/Cards journeys pass. The completed
`d206180` full-workspace gate is preceding-source evidence, not a full rerun
of this increment.
Project-wide search hits, saved queries and Find navigation still share global
state; their pane ownership, legacy layout controls and human acceptance remain
open. Development has not written the frozen packages. Alpha 87/88 each still
match all 28 original files. Alpha 89's binaries/release assets remain
unchanged; its current author-UAT runtime preference/data changes are
preserved without resetting the original inventory.
### Alpha 89 author findings and #81 reconciliation (4 December 2026)

The later author correction supersedes the earlier clipboard-lifetime
diagnosis: **cross-document Copy retention and menu Paste passed human UAT**.
Ctrl+V was not received/dispatched in the captured diagnostics. Transport,
host interception or instrumentation remains unresolved; do not rewrite the
clipboard based on the superseded report. No permanent data loss was confirmed.
These findings concern frozen Alpha 89, not an acceptance of `96ce4f6`.

| Priority / classification | Authoritative evidence | Outstanding work and acceptance |
|---|---|---|
| P0 UAT defect; current-source production regression passes, human retest pending | [#79 stale counts](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7410374992), [follow-up](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7410406736) | Current-source PTY verifies menu paste, live scene/chapter/section counts in Outline and Cards, undo/redo, autosave, explicit Save, reopen and exact persisted text (1/1, 33.38 s). An initial rerun failure was harness readiness ordering: it requested a visible row before resizing; no application failure was observed in its captured screen. The readiness resize is corrected without weakening assertions. Retest in author terminal; do not treat automation as human acceptance. |
| P0, Defective or regressed | [#77 misleading saved status](https://github.com/rdearman/WritersIDE/issues/77#issuecomment-7410104137) | Footer says saved while project diagnostics remain dirty after autosave. Distinguish explicit-save baseline, recoverable working state and clean individual buffers; keep current project identity/save state visible independently of focused pane. |
| P0 transport investigation; menu workaround human-pass | [#79 absent Ctrl+V event](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7410317775), [author correction/menu Paste pass](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7410339967) | Preserve working shared clipboard. Diagnose actual target-terminal delivery; provide documented/configurable alternative and menu parity. Cut-to-menu-paste, exact formatting/newlines, repeated paste, separate source/destination undo and save/reopen still require acceptance. #80 extraction remains outstanding; manual copy/menu-paste is a workaround, not completion. |
| P1, Defective or regressed | [#77 clean temporary-project switch](https://github.com/rdearman/WritersIDE/issues/77#issuecomment-7409910855) | Untouched empty temporary project prompts despite dirty=false/revision=0. Skip only genuinely unnecessary confirmation; identify the current project/state/location separately from destination. Retain confirmation for modified/recovered work and preserve current project if opening destination fails. Root cause not established; no loss confirmed. |
| P1 authoring blocker, Partially implemented | [#77 scene type conversion](https://github.com/rdearman/WritersIDE/issues/77#issuecomment-7410584315) | Change Outline Type is disabled for scenes and absent from the shown Outline menu. Inspect availability and backend together; implement valid scene/chapter/section transitions preserving identity, prose, metadata, inclusion, relationships and order with constraints and undo. Do not merely enable an unsupported backend or fabricate a prose child. Verify menu, save/reopen and undo. |
| P1, Implemented internally but inaccessible through the author interface for the approved composite form | [#79 editable Selected Outline Item](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7410465307) | Edit Metadata dialogue is a workaround, not the approved editable master/detail form. Provide typed controls, tree/form Tab/Shift+Tab, mouse focus, read-only calculated counts, validation/persistence across selection, while retaining the pane prefix. Existing metadata services must be reused. |
| P1, host acceptance pending | [#105 Alpha115](https://github.com/rdearman/WritersIDE/issues/105#issuecomment-7662245968) | Shift+Insert and Ctrl+Shift+Insert repeatedly failed in Windows Terminal/SSH. Defaults now use Alt+Insert for chapters and Alt+Shift+Insert for sections in Outline/Cards, with Insert retained for scenes and Shift+Insert unbound for paste. Production Linux PTYs send the xterm modifier-3/4 sequences and verify visible creation/persistence in both workspaces. Windows Terminal/SSH delivery and human retest are still required; menu creation remains available. |
| P0, Defective or regressed | [#79 Recent Projects modal overlap](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7411081655), [author clarification](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7412231178) | Selecting a recent project leaves its picker active above Save/Discard/Cancel. Extra Esc dismisses the picker and permits confirmation: recoverable sequencing defect, not a hard lock. Close the picker on selection before confirmation, retain target/current project appropriately, and exercise Save/Discard/Cancel, Esc, mouse/keyboard and temporary/saved projects. |
| P1 authoring blocker, Partially implemented | [#79 spell-check interaction/status](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7412460403), #33/#15 | Detection and initial highlighting human-pass; cryptic scope/document/suggestion footer and undiscoverable exit fail the approved Word-style workflow. Provide explicit current-document default scope, selected error/suggestions, editable replacement, labelled Ignore Once/All, Change/Change All, Add to Dictionary and Close. Advance after actions, retain checker focus while the source follows, and let contextual Esc close the activity/restore origin without disturbing author panes. Correct false "No manuscript open" status. Exact exit/action failure causes remain unverified. |
| Bounded human pass only | [#79 shared editing](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7412460403) | Shared manuscript editing in two panes human-pass in Alpha 89. Preserve this alongside spell detection/highlighting passes; it does not accept the failed checker workflow or complete equal-pane/undo/caret acceptance. |
| P1, Partially implemented requirement group | [#81 approved editor refinement](https://github.com/rdearman/WritersIDE/issues/81) | KEY-10, ED-06–12 and PUB-04 in the normative interaction specification retain conventional contextual formatting, insertion state, ruler/width/indents/tabs/status, native table editing, semantic styles/assets and profile-based external publication preview. Reuse shared canonical buffers/Compile IR. Core editing reliability first; proposed default width and illustrative point sizes are not mandates. Detailed traceability below remains partial, not acceptance. |
| Bounded human pass only | [#53 import observation](https://github.com/rdearman/WritersIDE/issues/53#issuecomment-7411032634) | Author observed successful Scrivener import/open and qualitative responsiveness. Record that pass without extending it to full fidelity, publication correctness, quantitative performance or all source projects. Preserve private sources and full import/publication gates. |

The Recent Projects overlap is corrected in subsequent development, not frozen
Alpha 89: activation retires the picker before confirmation, whose first
Escape/Save/Discard now receives input. Independent regressions also found and
corrected premature current-project closure when a destination becomes
unavailable during confirmation. Explicit Discard still restores the baseline
as requested, but failed opening leaves that project active; staged cleanup
occurs only after successful replacement. Unit and production-menu journeys
cover permanent Save/Discard, immediate Cancel and temporary Save As/cancel/
Discard with exact-byte checks. Human/mouse acceptance remains outstanding.

Implementation order within continuing work: reproduce/correct stale content
counts and truthful project/save identity first; follow with lifecycle and
conversion/form blockers. Investigate keyboard delivery without disturbing
working menu routes. Continue #81 core editing and the existing nine workstreams
incrementally; optional presentation enhancements do not displace reliability.
Human target-terminal questions remain recorded rather than blocking independent
work. #44/#76/#77/#79 remain open; #75 remains explicitly vNext.

The [author's subsequent diagnostic review](https://github.com/rdearman/WritersIDE/issues/79#issuecomment-7412888524)
retains human performance acceptance: zero recorded persistence failures/
dropped events is bounded operational evidence, not manuscript-integrity
acceptance. Prioritise functional input routing, generic hierarchy,
publication and spell review; do not reopen broad performance remediation.
Missing decoded Ctrl+V and sparse raw relay records do not establish where
input is lost. Remaining diagnostic accuracy work covers safe input/action
correlation, handler-versus-functional outcomes, count-cache revisions and the
compressed shutdown filename. Source uses Linux VmHWM for process peak RSS,
not a per-project reset; the reported decreasing samples remain unexplained.
Six rare latency spikes, including an 870 ms checkpoint, are lower-priority
investigation items.

Subsequent project-state development corrects the false saved inference using
one explicit-baseline indicator across footer branches. Project title,
temporary state, location and status occupy the existing footer's bottom row,
independently of focused pane; separate dirty buffers remain identified.
Unsaved assembly drafts participate in project state, unlike scratch text.
Untouched owned startup scratch skips redundant confirmation; modified work
and named/imported temporary projects retain it. Automated/human acceptance
must remain source-specific; these changes are not in frozen Alpha 89.
The full serial PTY gate exposed two help-overlay/footer collisions: startup
pane-prefix state and a metadata requirement rejection were hidden, although
the prefix diagnostic showed the command armed. Both journeys pass after
the help overlay leaves the status row visible. The debug no-project PTY
also now omits its harness sentinel from the application command line.
The full gate itself was not rerun as one clean invocation after these fixes;
targeted normal/debug journeys and the terminal unit suite passed. A prior
intermittent Recent initial-input readiness failure remains unexplained.

The stale-count correction is implemented and independently automated-tested,
with human acceptance outstanding. A failing regression established the live-count defect; source
tracing identified stale saved catalogue counts and missing live-revision
invalidation. Per-line buffer counts, ancestor roll-up, changed-row persistence
updates and metadata-only rendering reads now pass focused units and a
two-process production menu-paste/autosave/Save/undo/restart journey.
Strict workspace Clippy/formatting, all 446 non-terminal tests, all 564 terminal
units, three author-workflow integrations, the diagnostic/privacy integration,
nine preserved production journeys and the new normal/debug count journey
pass. This is targeted production coverage, not a full PTY-suite rerun.
Correction source is `e2698d5`. Optimised retained-project measurements now
cover all four normal/debug/inactive-Cards combinations with exact-byte
assertions: editing p95 21.9–26.7 ms and navigation p95 10.3–15.8 ms, with
details in the development handover. These local shared-host samples do not
replace human/SSH acceptance. Human acceptance and separate
effective-publication-count completeness remain outstanding.
Frozen Alpha 89 does not contain this correction.

## Priority blockers and acceptance dependencies

All thirteen [#31 menu designs](https://github.com/rdearman/WritersIDE/issues/31)
are approved; [#83](https://github.com/rdearman/WritersIDE/issues/83)
consolidates their implementation. They supersede conflicting earlier
menu/keymap proposals. The revised, incomplete review-only TOML replaces the
old artificial sequences and remains subject to author review before default
activation; its candidate routes are not evidence of working dispatch.
See [menu-design-v1.0.md](menu-design-v1.0.md) for the approved target and
the development handover for registry/dispatcher/schema gaps and the
MOBI/KF8 output reversal. Automated and human acceptance remain outstanding.

Mandatory non-fiction object and generated-content scope is recorded in
[#84](https://github.com/rdearman/WritersIDE/issues/84) and
[#85](https://github.com/rdearman/WritersIDE/issues/85). Semantic identities,
object properties and editing, captions/numbering/cross-references, index and
generated publication content, import fidelity and format-specific
diagnostics are not yet independently accepted. The menu amendments need
registry entries, placement/mnemonic review and real dispatch; the proposed
TOML deliberately invents neither IDs nor approved shortcuts. #86/#87 remain
deferred; don't conflate named box styles with extensible object types.

| Priority | Issue | Outstanding requirement / known gap | Current evidence and next acceptance step |
|---|---|---|---|
| P0 | [#79](https://github.com/rdearman/WritersIDE/issues/79) | Complete equal-pane architecture. Remove primary/secondary compatibility routing and duplicated editor ownership; every displayed working view must be registered, numbered, independently focusable, and share one geometry for rendering and mouse focus. Focus changes must not save, reload, copy, or swap document state. | Switch/List/Next/Previous Buffer plus Close Buffer and Close Buffer and Pane are exposed and covered by production PTYs. Closing a pane alone keeps its buffer open; explicit buffer close safely replaces all views. Editor cursor movement, semantic-render offsets, register/cursor commands, Spell Check, viewport checks, pane rendering and mouse hit testing, session restoration, undo/recovery, dirty-buffer quit checks, challenge penalties, selected-text byte offsets and challenge footer now use registered buffer identity, with stale-facade regressions. A production three-pane PTY now opens the selected scene from focused Pane 1 Outline while Pane 2 has unsaved scratch text and Pane 3 displays a distinct manuscript, then verifies all three views survive. Production buffer setup uses `ensure_buffer`; the binary does not compile `active_id` or the active-buffer `Deref` facade, while tests retain the old activation behavior to simulate stale state. The full terminal suite passed (510 unit, 3 author-workflow, 101 production PTYs; 1 protected PTY ignored). Release PTY baseline on a 100,013-byte synthetic scene: editing p95 27.1 ms, navigation p95 31.9 ms, max 51.9 ms. Since that evidence, commits 45f9862 and 879626c moved Reading Library navigation state into equal pane records and shared reference content into stable document buffers; 513b008 deduplicates session loading. Commit 5e8f47f removed live hidden-reference state and migrates legacy visibility to common maximise/restore. The current follow-on removes duplicate live `reference_swapped`; the recursive pane tree is verified as the source of swapped order across maximise, reopen and restore. Two focused pane/session tests, formatting and strict terminal Clippy passed; full workspace/PTy regression and human acceptance remain open. New projects now begin with a registered single-pane recursive layout; saved sessions replace the provisional tree, and invalid/missing legacy trees are rebuilt from retained pane views. Terminal unit suite passed 660/660 runnable tests (4 ignored). PTYs produced 119 passes, one ignored protected-corpus case, and two initial failures; both passed individually (the split-Outline save status was timing-sensitive; GNU Screen needed unsandboxed temporary socket access). Still outstanding: `pane_id`/`layout_id` reconciliation, optional legacy layout construction, complete shared-buffer transposition acceptance, structured metadata form, and author verification of Ctrl+\ then Tab on target terminals. |
| P0 | [#44](https://github.com/rdearman/WritersIDE/issues/44) | Human release gate: coherent author workflows, regression evidence, known limitations and author acceptance. | Automated checks do not close this issue. Keep open pending author-led acceptance. |
| P0 | [#53](https://github.com/rdearman/WritersIDE/issues/53) | Reliable Scrivener import through the normal UI; preserve hierarchy, identities, prose, metadata, assets and source inclusion semantics; open an immediately editable project. | Backend and selected production PTY import paths exist. Retest representative nested/private source projects and complete import→edit→save→reopen→compile. Historical EPUB differences remain unresolved and are not authoritative for current source text. |
| P1 | [#55](https://github.com/rdearman/WritersIDE/issues/55), [#20](https://github.com/rdearman/WritersIDE/issues/20), [#68](https://github.com/rdearman/WritersIDE/issues/68) | One usable hierarchical manuscript outliner for chapters, sections, scenes and direct prose. Preserve inclusion, metadata, ordering, identity, branch operations and recovery. | Core hierarchy and authoring operations are implemented with partial PTY coverage. The Outline metadata action edits scene synopsis, purpose, goal, outcome, target words, POV character, start/end location, multiple plotline associations, named character participation/roles, and existing typed custom values; authors can create optional scene fields of supported types and rename existing fields through the same metadata workflow. Value editing distinguishes unset/empty/zero/false, validates types, and supports cancellation and clearing; production PTYs verify custom field definitions, plotline associations, character roles, and field renames persist after reopen. Enum choices are editable through the same actions menu; used/default choices cannot be removed, and a production PTY verifies rejection, addition, stable value preservation and reopen persistence. Requiredness and defaults can be edited through the same workflow; enabling requiredness rejects incomplete existing scenes, and changing defaults preserves existing scene values. Recoverable custom-field deletion/restoration preserve IDs and values. Custom saved scene queries support contains filters on text/long-text/date-time, exact enum/Boolean matches and integer/decimal numeric comparisons. Production PTY verifies exact query selection and persisted results for status, character, plotline, location, prose text, custom text, exact enum, Boolean, integer and a `>40` integer comparison against stored value 42 (266.56 s). Strict terminal Clippy, test-target compile, focused unit/PTY checks pass; full T4 was intentionally not run under the Alpha policy. Human acceptance remains open. Column configuration, presentation sorting, compound predicates, typed custom metadata on chapters/documents, multi-entity applicability, character arc, chronology, dedicated private notes, subtree acceptance, broader transitions and included-content verification remain incomplete. |
| P0 | [#7](https://github.com/rdearman/WritersIDE/issues/7), [#73](https://github.com/rdearman/WritersIDE/issues/73) | Faithful import-to-publication, inspectable profiles, manuscript order/inclusion, valid output formats and useful diagnostics. | Real corpus harness and EPUBCheck are available. Historical output comparisons still contain material differences; classify source revision, compile settings and WIDE defects; obtain human visual acceptance. |
| P0 | [#70](https://github.com/rdearman/WritersIDE/issues/70), [#63](https://github.com/rdearman/WritersIDE/issues/63), [#46](https://github.com/rdearman/WritersIDE/issues/46) | Durable save/autosave, bounded loss window, temporary project promotion, recovery, atomic recoverable structural removal and safe project lifecycle. | Two-second bounded editor autosave, temporary project promotion and Unix exclusive writer lock are implemented with focused tests. Whole-project archives preserve author configuration/recovery data and omit locks, generated processing cache/output, and temporary lifecycle markers. Archives are read back before publication; entry sets and file hashes are checked with bounded-memory streaming. Asset inventories and hashes are compared against the source, but this is not an atomic filesystem snapshot. Archives can contain secrets and Git history; the manual backup UI warns authors, while safe exclusions remain outstanding. Storage and File-menu PTY restore regressions pass. Scheduled backups, preferences, retention, close/exit behavior, retry handling and full continuous-typing/crash/reopen/recovery drills remain required; migration rollback needs restore verification. |
| P1 | [#33](https://github.com/rdearman/WritersIDE/issues/33), [#15](https://github.com/rdearman/WritersIDE/issues/15) | Offline multilingual spelling/grammar and compiler-style manuscript diagnostics. Spell review must retain focus while the manuscript follows/highlights the finding; correction, ignore, dictionary and next/previous actions belong in the interactive workflow. | PTY covers selected spelling navigation/correction and focus retention, but the approved Word-style review pane, suggestions/count/language workflow remains incomplete. |

Spell Check lifecycle increment: an attempted review in a full author-pane
layout now reports failure without attaching state to an author pane. Escape
closes the application-owned review and restores origin/layout, including a
maximised review; the breadcrumb identifies its source, and the footer exposes
Escape. Shared-document peer identity, cursor and selection are covered by a
unit; production PTY covers a single author pane plus review. Word-style
controls, automatic source-following on selection, a shared-author-pane
production journey and human acceptance remain open.

## Independent audit findings to carry into implementation

The eight reports in [`audit/`](audit/) review committed revision
`33cd407c97c74f1b9c494fefcc5a6c2c9009191f`. Confirmed source defects are not
all confirmed runtime failures; retain the distinction below.

| Classification | Finding | Existing scope / next action |
|---|---|---|
| Confirmed architectural defect | Live editor text/undo state is in `AppState` as well as pane state; pane 1 and primary/secondary compatibility paths persist; focus checkpoints and reloads editor state. | #79: migrate to document-identity keyed shared buffers and per-pane view state; remove compatibility routes incrementally with exact workflow regressions. |
| Confirmed architectural defect | Legacy view/layout state coexists with recursive layout; some views have promotion/synchronisation paths. | #79/#25: move all working views into one registry/lifecycle/geometry path and reuse it for rendering and hit testing. |
| Confirmed portability defect | Non-Unix project locking rejects project open. | #23 / existing portability scope: implement and test OS-level exclusive locking for supported platforms; Linux-only check is not portability acceptance. |
| Confirmed release-process defect | No repository-controlled CI workflow existed at the audited revision. | #44/#59/#76: add repeatable formatting, warnings-denied Clippy, full workspace tests and isolated package smoke. |
| Confirmed package safety defects | Prior implementation pruned writable bundles, copied mutable samples from previous builds, built at final destination without staging/atomic promotion, and did not run a packaged launch smoke. | Fixed in pushed commits `7e2e57e` and `667c896`; empty-root package at `/tmp/wide-uat-empty-retry.Sy9ObM/alpha-uat-900-667c896` passed generation, DB integrity, manifest checks, PTY open/exit and atomic promotion. Retain this synthetic package; never delete or overwrite existing author bundles. |
| Confirmed requirement-management defect | The exact SRS v0.1 source is not in the current checkout; its v0.2 addendum and phase report identify it as supplied in the original project brief. | The author confirms it was supplied. Recover the exact source text from the original project material and check it in verbatim; do not reconstruct it from the addendum. |
| Measured performance evidence | The 120-paragraph/7,450-character key-handler stress test now completes in 20.65s in isolation; key-handling batches are about 4.9–5.1s/30 paragraphs and save/reopen about 0.04–0.05s. | Keep the test in full regression. This measures unit key dispatch and storage, not terminal event-loop/render latency; establish a production PTY measurement separately. |
| Suspected, not reproduced | ZIP member reads may have no aggregate decompression/parser resource budget; path validation has a check/use interval for hostile local filesystem actors. | #53/import safety: add bounded resource tests. Path-race work needs reproduction/risk assessment; do not report either as an exploited vulnerability. |
| Unverified | Cross-process write interleaving and sustained real-terminal responsiveness were not reproduced by the audit. | Preserve hash conflicts and journals; add deterministic concurrency tests. Do not claim either data-loss defect or multi-writer safety without evidence. |
| Environment-blocked | `cargo audit --no-fetch` could not access a cached RustSec database. | Run a current advisory review in a network-enabled environment; unavailable is not pass. |

## Remaining approved v1.0 work register

The issue identifiers below link requirements to their existing GitHub records;
they do not imply that a feature is absent in every part. Audit the linked
acceptance criteria before changing code. A workflow is not complete until its
production interface, visible result, persisted result and restart behaviour
have been exercised.

| Workstream | Existing issues | Outstanding completion evidence |
|---|---|---|
| Project creation, temporary workspaces, open/recent/save/save-as/close/recovery | [#37](https://github.com/rdearman/WritersIDE/issues/37), [#38](https://github.com/rdearman/WritersIDE/issues/38), [#46](https://github.com/rdearman/WritersIDE/issues/46), [#52](https://github.com/rdearman/WritersIDE/issues/52), [#53](https://github.com/rdearman/WritersIDE/issues/53) | New fiction and non-fiction; immediate editing; first Save/Save As; close Save/Discard/Cancel; crash recovery; atomic WIDE-project opening; no destructive import or source mutation. |
| Pane/workspace architecture, layout and navigation | [#25](https://github.com/rdearman/WritersIDE/issues/25), [#37](https://github.com/rdearman/WritersIDE/issues/37), [#54](https://github.com/rdearman/WritersIDE/issues/54), [#77](https://github.com/rdearman/WritersIDE/issues/77), [#79](https://github.com/rdearman/WritersIDE/issues/79) | Every displayed working pane uses one registry/layout/focus identity; Ctrl+Backslash+Tab and pane number, mouse focus, shared-buffer behavior, pane ownership lifecycle, preserved layout and no focus-triggered content migration. |
| Keyboard, menus, contextual controls and commands | [#31](https://github.com/rdearman/WritersIDE/issues/31), [#40](https://github.com/rdearman/WritersIDE/issues/40), [#54](https://github.com/rdearman/WritersIDE/issues/54), [#76](https://github.com/rdearman/WritersIDE/issues/76), [#77](https://github.com/rdearman/WritersIDE/issues/77) | One documented key notation/dispatch model; ordinary actions available as named menus; no internal command syntax in routine UI; preserve contextual F6 and remove superseded pane bindings; verify real terminal input and visible effect. |
| Editor, selection, clipboard, rendering, undo and navigation | [#31](https://github.com/rdearman/WritersIDE/issues/31), [#48](https://github.com/rdearman/WritersIDE/issues/48), [#61](https://github.com/rdearman/WritersIDE/issues/61), [#78](https://github.com/rdearman/WritersIDE/issues/78) | Long-document cursor/viewport; Unicode display columns, tabs and formatting marks; shared internal clipboard across panes and external read-only text; undo scope; search/replace; preservation of selections and edits through focus/save/reopen. |
| Hierarchy and planning model | [#20](https://github.com/rdearman/WritersIDE/issues/20), [#55](https://github.com/rdearman/WritersIDE/issues/55), [#68](https://github.com/rdearman/WritersIDE/issues/68), [#80](https://github.com/rdearman/WritersIDE/issues/80) | Generic rename/move/type conversion/inclusion/status/delete/duplicate, safe descendant handling, bulk insertion, prose-bearing nodes, direct metadata inspection, single-selection extract/import; any bulk splitting beyond #80’s approved immediate scope awaits author review. |
| Proofreading, research and diagnostics | [#15](https://github.com/rdearman/WritersIDE/issues/15), [#26](https://github.com/rdearman/WritersIDE/issues/26), [#33](https://github.com/rdearman/WritersIDE/issues/33), [#57](https://github.com/rdearman/WritersIDE/issues/57) | Interactive navigable results with source ranges, focus-retaining spell review, offline dictionaries/language inheritance, custom dictionary, read-only external files in independent panes, references and actionable diagnostics. |
| Scrivener fidelity and publication profiles | [#6](https://github.com/rdearman/WritersIDE/issues/6), [#7](https://github.com/rdearman/WritersIDE/issues/7), [#35](https://github.com/rdearman/WritersIDE/issues/35), [#53](https://github.com/rdearman/WritersIDE/issues/53), [#60](https://github.com/rdearman/WritersIDE/issues/60), [#64](https://github.com/rdearman/WritersIDE/issues/64), [#66](https://github.com/rdearman/WritersIDE/issues/66), [#67](https://github.com/rdearman/WritersIDE/issues/67), [#73](https://github.com/rdearman/WritersIDE/issues/73) | Per-format compile inclusion/layout/numbering/separators; front/back matter selection; private planning exclusion; tables/assets/links/notes; valid and faithful EPUB/DOCX/PDF; regenerate all three controlled books after relevant repairs; no private assets or manuscript leakage. |
| Preferences, status configuration, metrics and command profiles | [#5](https://github.com/rdearman/WritersIDE/issues/5), [#32](https://github.com/rdearman/WritersIDE/issues/32), [#61](https://github.com/rdearman/WritersIDE/issues/61), [#74](https://github.com/rdearman/WritersIDE/issues/74) | Persistent discoverable settings; configurable ordered manuscript statuses; keyboard profiles without hidden conflicts; accurate statistics/targets/forecasting policy and correct project reopen behavior. |
| Backups, revisions, migrations and project integrity | [#38](https://github.com/rdearman/WritersIDE/issues/38), [#55](https://github.com/rdearman/WritersIDE/issues/55), [#63](https://github.com/rdearman/WritersIDE/issues/63), [#70](https://github.com/rdearman/WritersIDE/issues/70) | Verified backup/restore drills, pre-migration rollback copy, cross-process lock, bounded autosave under continuous input, crash injection and content/identity recovery for scenes and direct prose alike. |
| Regression, documentation and release acceptance | [#44](https://github.com/rdearman/WritersIDE/issues/44), [#59](https://github.com/rdearman/WritersIDE/issues/59), [#76](https://github.com/rdearman/WritersIDE/issues/76), [#77](https://github.com/rdearman/WritersIDE/issues/77) | Complete production PTY author journeys; synthetic public tests; protected local manuscript corpus; full suite with no unexplained exclusions; reproducible isolated UAT package; known issues and human acceptance status current. |

## Current verified checkpoint and next actions

- The complete terminal suite passed on the current working tree: 507 unit
  tests, 3 author-workflow tests, 101 production PTYs, and 1 protected ignored
  PTY. A measured PTY binary run completed in 385.87 seconds with a four-test
  concurrency cap, versus 1,455.97 seconds when serialized. Warnings-denied
  Clippy, formatting, and diff checks passed. Screen/tmux success and injected
  assertion, timeout, and interruption cleanup probes passed; no WIDE
  terminal debug processes remained. The
  `story-core` suite passed (38 tests); 25 manuscript-regression Python tests
  passed at the preceding checkpoint.
- Release PTY measurement on a synthetic 100,013-byte scene recorded editing
  median/p95/max 22.9/27.1/29.3 ms and navigation event-to-render
  25.7/31.9/51.9 ms (60 samples each). This meets the measurement targets but
  does not replace sustained real-terminal UAT.
- Alpha UAT 81 is available at `test-builds/alpha-uat-81-f81be6c/run.sh`,
  built from `f81be6c91c804820742f572eb4802fd1e1fbb497`. Automated package
  and relocation smokes passed; human acceptance is pending. It includes the
  later editor, Scrivener import, backup-safety and thesaurus improvements.
  Existing packages and private manuscript data remain untouched.
- Continue #79 with shared-buffer multi-view semantics and removal of the
  active-buffer, positional, and primary/secondary compatibility paths. The
  structured Outline form and human verification of pane-prefix input remain
  acceptance blockers.
- GitHub CLI authentication is currently available. Keep #79 and human
  acceptance gates open until their full criteria are independently verified.
# Current checkpoint — 11 December 2026, local schema-60 conversion

## Local follow-up — schema-60 compatible container conversion

The Chapter→Section conversion guard still rejected Scenes attached to a
Chapter despite both types being approved Scene containers. The local schema
60 migration and storage validation now allow Section↔Chapter conversion while
preserving scene parent identity, and reject conversion to Group where that
would strand Scenes. The affected storage crate passes 161/161 tests and the
schema upgrade path is covered. This is not yet committed or human accepted.

The same local increment fixes structural subtree duplication, which had
skipped Scenes directly beneath Sections. Its focused regression confirms a
new Scene identity and preserved prose in the duplicated Section. The storage
crate was not rerun after this final change; a production PTY now verifies
duplicate, quit/reopen, and compiled prose for a Section-owned Scene. No human
acceptance has occurred.

Project-template validation/export also had a Chapter-only Scene-parent
assumption and rejected Sections beneath Chapters. The local correction updates
the existing save/restore path and adds a Section-owned Scene template round
trip while keeping source prose private. Focused tests pass; no full app suite
or human acceptance has occurred.

Scrivener import-plan validation and execution also rejected the approved
Section→Chapter and Scene→Section hierarchy edges. The local correction passes
a nested import/reopen/compile test and all 43 `story-import` tests. Direct
Book-root Scenes remain unsupported; no human acceptance has occurred.

Latest pushed source is `8550484`; schema 59 adds Section → Scene
placement and fixes ordinary Insert so a selected Section is the actual scene
parent. The migration retains the existing `scene_placement.chapter_id`
column name while allowing Section or Chapter IDs; this is a compatibility
representation, not a completed canonical parent abstraction. Targeted
storage persistence, recursive Outline rendering, and production keyboard
create/save/reopen tests pass. Formatting, terminal check, and warnings-denied
Clippy and affected-crate checks are recorded in `DEVELOPMENT_HANDOVER.md`.
Automated verification is focused only; human acceptance is open.

Still incomplete under #114/#113: direct Book children and selectable Book
root, mixed Scene/Section/Chapter sibling ordering, and full
importer/compiler/analytics/word-budget coverage. The pushed `8550484` increment now
supports scene cross-parent movement between populated Section/Chapter
containers; its exact tests and limits are in `DEVELOPMENT_HANDOVER.md`. Do
not treat legacy unplaced scenes as Book-root scenes without migrating
compile/inclusion/order semantics. Keep the author UAT data directories intact.

## 11 December 2026 — scene movement across parent types

Commit `8550484` makes scene Move Earlier/Later cross scene-bearing
Section/Chapter boundaries, while explicit Move Scene To lists both types.
Targeted production PTYs cover collapsed Chapter destinations and a populated
Chapter↔Section move in both directions; storage, compile-IR, Clippy and check
evidence are recorded in the handover. This is automated evidence only; author
retest and all remaining #114 hierarchy cases remain open.
# 13 December 2026 — Alpha 116 and continued acceptance gates

Alpha 116 (`b6d4b6524aad4d81630009b4bc351a02569d8326`) is an exploratory
snapshot. Its isolated build, package integrity/relocation, sample-open and
clean-exit, pane regression, and diagnostic PTY checks passed. No complete T4
regression or human acceptance is claimed. The focused #102 reports and
drill-downs do not complete the approved analytics scope.

UAT 110 remains a human failure until the author retests its Book-level
insertion/movement, structural metadata and budgets, top-level menu mnemonics,
actual paragraph indentation, and pane maximise/restore workflows. Current
source now exposes Left/Right collapse instructions for Book, Section and
Chapter, and a production PTY verifies Book and Section collapse/expand; human
acceptance of this correction is still pending.
Related hierarchy, pane, compiler, analytics, persistence, and Beta 1 gates
remain open as recorded by their owning issues.

UAT retention cleanup is deferred: preserved environments contain potentially
unique author preferences, tutorial state, and diagnostics, and some
preservation checksums mismatch. No deletion was made. GitHub API access was
unavailable for the latest #105/#106/#112/#114 comments during this update.
# 13 December 2026 — subplot progression drill-down

The current source adds separate navigable scene results for both boundaries
of each reported subplot gap. Focused stable-identity and production Analysis
PTY checks pass. This does not complete plot progression analytics, full #102,
T4, or human acceptance. Alpha 116 predates this source correction and remains
an exploratory package; build another package at the next packaging
checkpoint.
# 13 December 2026 — chronology result drill-down

Current source adds navigable boundary-scene rows under each uncertain
chronology result. Focused identity and production Analysis checks pass. This
does not complete chronology analytics, issue #102, T4 or human acceptance.
The latest Alpha package is 116 and predates this correction.
# 13 December 2026 — character interaction drill-down

Current source lists the scenes contributing to each shared-character-scene
count, with guarded scene navigation. Focused identity and production Analysis
PTY checks pass. Narrow panes may visually clip the long interaction count
label; scene evidence remains displayed. This is partial #102 work only; Beta
1 analytics, full T4 and human acceptance remain outstanding.
# 13 December 2026 — custom metadata scene drill-down

Scene-owned custom metadata distributions list their contributing Scenes and
use guarded Analysis navigation. Focused unit and production PTY tests pass.
Structural-owner values remain grouped by their applicable Book/Section/
Chapter owners. Complete analytics, T4 and human acceptance remain open.

## 13 December 2026 — #102 remaining scope

Required custom-field completeness is now visible in Analysis for applicable
Book, Section, Chapter and Scene owners. Missing values are listed with an
owner denominator; optional fields are omitted. Focused unit/production PTY
and strict terminal Clippy pass. This is partial #102 work only: saved report
definitions, the remaining approved analytics scope, T4 and human acceptance
remain outstanding.

Metadata distribution and required completeness now share the same rule for
empty defaults; a focused regression covers that agreement and PTY verifies
missing-scene navigation. Saved report definitions and remaining #102 analytics
work remain open.

#102 parallel story-event lanes are currently a text Analysis report, not a
graphical timeline. Event-only records and scene drill-down work, but explicit
off-camera event roles, saved configurable reports, the remaining approved
analysis scope, T4 and human acceptance remain outstanding.

Scene-purpose distribution is now available with explicit active-scene and
word denominators plus drill-down. Conflict-type analysis and saved configurable
reports remain outstanding in #102; no T4 or human acceptance is claimed.

Analysis also reports coverage of author-entered internal/external character
conflict profile text and lists associated scenes for drill-down. It does not
classify conflict types or infer narrative conflict from manuscript prose.
Typed conflict taxonomy, saved configurable reports, remaining #102 scope, T4
and human acceptance remain outstanding.
Structural Analysis now inventories heading levels and potential skipped
levels, with source-document rows and uniquely resolved drill-down. It does
not judge headings as editorially complete; captions, managed asset metadata,
equations, cross-references, saved report definitions and broader #102 scope
remain outstanding.

Analysis now also reports current Scene inclusion flags with explicit active-
Scene and word denominators, included/excluded percentages and contributing
Scene navigation. It is not a profile-specific effective-inclusion preview.
Focused unit and production PTY verification pass; profile-aware inclusion,
saved report definitions, full T4 and human acceptance remain outstanding.

Spanish readability now uses Fernández-Huerta (1959) with estimated
orthographic syllable nuclei; the result states its method and short-sample
warning. Automated unit and production language-group PTY checks pass. The
syllable estimator has not received independent linguistic corpus validation;
other unsupported languages still have no approved formula. Human acceptance,
remaining #102 analytics and T4 remain open.
## 13 December 2026 — author-workflow checkpoint before T4

Focused production journeys now cover new-fiction creation/write/reopen;
empty-project hierarchy and inline plot/character/location association;
outline insertion shortcuts; three-pane Outline/editor/clipboard and
save/reopen; revision snapshot compare/restore; spell suggestion correction;
Research note creation; long-document scrolling/resizing; Find/Replace;
rendered tab indentation; Book metadata/variable substitution and heading/TOC
publication controls; DOCX compile; and scene/prose inclusion drill-down.
All targeted checks passed after correcting stale PTY assumptions about
rendered menu/status wording. The prose-inclusion route also had an actual
classification defect, fixed in `cd16d99`.

These separate journeys do not yet prove one whole-novel author journey or
human acceptance. Remaining: complete spell-review usability acceptance,
multilingual proofing breadth, revision/comment/tracked-change scope, external
editing round-trip, broad import/publication fidelity, actionable navigation
for the remaining analytical reports, final data-safety and portability gates,
and unverified or partial v1.0 items in the register below. Full serial T4
passed on exact revision `cc41f114fb3415d7f536cf291dade0c8397a09c2` (1,445
passed, 0 failed, 5 ignored; all 180 production PTYs passed). That gate
predates the current Unwrap Paragraph increment; run another T4 at a later
integrated checkpoint rather than claiming it verifies subsequent changes.
## 13 December 2026 — T4 findings before release-gate rerun

The first T4 run on `e4a8236` did not complete. Formatting and strict workspace
Clippy passed. The Ollama localhost test was blocked by sandbox socket
permissions but passed when run with local socket access. The subsequent
authorized workspace rerun reached `story-pipeline` and failed because a test
called a positioned, chapterless Book-level scene "unplaced". The approved
hierarchy makes that scene publishable; the test now uses `position = None`
until it is assigned to a Chapter. Focused rerun and strict affected-crate
Clippy pass. Full T4 must be repeated against the committed correction; no
production regression has been established from this failure.
## Current verification notes — 13 December 2026

- The previous serial T4 attempt at `c438220` stopped in terminal unit tests
  with eight failures. The current working increment addresses the Cards to
  Outline selection defect, synopsis paragraph display, and stale test/fixture
  assumptions. Terminal T3 now passes (761 passed, 0 failed, 4 ignored), along
  with relevant production PTYs, formatting and strict terminal Clippy.
- Full T4 has not been rerun after these corrections, so integrated workspace
  regression remains unverified at this checkpoint. Human acceptance also
  remains open.
- On pushed revision `7ade63c`, the three-pane author journey (outline,
  distinct editor buffers, shared clipboard, structural movement, save and
  reopen) passed in production PTY testing (120.57 seconds); the DOCX
  publication journey also passed (3.97 seconds). These are separate journeys,
  not whole-novel acceptance.
- The production Scrivener import → edit → reopen → compile PTY passed on the
  same revision (30.01 seconds). This is a workflow regression result, not
  full source-format fidelity or Beta acceptance.
- Continue prioritizing an integrated editor, Outliner, persistence and
  compiler workflow over isolated analytics expansion. The complete approved
  analytics scope remains in Beta 1/v1.0 requirements.
## 14 December 2026 — #114 recursive hierarchy remains incomplete

Schema migration 64 now permits any structural type beneath any active
structural container and permits a placed Scene under any structural container.
Storage/application regression suites and focused Chapter insertion tests pass
on this source. This is a verified partial correction, not resolution of
[#114](https://github.com/rdearman/WritersIDE/issues/114): Scene is still a
leaf because placement and parent identity only refer to structural nodes.
Nested Scene, structural children of Scene, recursive Scene rendering and the
full import/compile/analytics/recovery matrix remain unimplemented and require
architectural work. Full T4 and human acceptance remain open.

Book-root Scene creation now takes its parent from the focused view; a stale
Scene Cards selection cannot override the selected Book row in Outline. The
focused regression and production Book-root hierarchy PTY pass.

## T4 regression status — 13 December 2026

Exact revision `5db75b43d5890e7aadeaabe97755276e979af0d5`: formatting and strict workspace Clippy passed; production PTY suite had 151 passed, 29 failed, 1 ignored. Do not represent this as a passing full regression. The exact failure list, targeted rerun evidence, and current fixes are in `DEVELOPMENT_HANDOVER.md` under “T4 failure triage and focused-pane correction”; full log: `/tmp/wide-t4-5db75b4-unsandboxed.log`. Some failures were verified stale expectations/fixtures and now pass targeted reruns; the remaining failures still require investigation.
Follow-up: the selected-scenes plotline workflow failure has been reproduced and corrected on the current source by preserving unchanged explicit Overlap attribution during bulk membership edits. Focused storage and production PTY tests pass; the T4 baseline above remains failed and has not been rerun.
Follow-up: dirty Find navigation and Unicode temporary-pane Escape now pass targeted production PTY after correcting stale display-text matching and waiting for the author pane to finish rendering; no application defect was found in those two cases.

## 13 December 2026 — paragraph unwrapping correction

The approved UAT 104-015 decision replaces hard Reflow Paragraph with Unwrap
Paragraph for cleaning imported fixed-width prose. The Format menu and help
now name the operation accordingly; its stable command ID remains unchanged
for existing custom bindings. It joins soft-wrapped lines with safe spacing,
preserves blank paragraphs, Markdown hard breaks, headings, lists, tables and
code blocks, and never removes discretionary hyphens. Unit checks cover those
boundaries. A production PTY exercises the Format menu action, verifies the
unwrapped text and rendered indentation, saves, and checks persisted text after
reopen. Targeted tests, strict terminal Clippy and formatting pass. Human
acceptance remains open; no full T4 was run for this increment.
## 13 December 2026 — dirty scratch and Save→Quit verification

The latest production pane-buffer PTY now verifies both cases from Alpha 121:
after File > Save Project, immediate Quit from an otherwise clean multi-pane
project exits without a redundant save prompt; dirty scratch is identified as
separate from manuscript data, survives Cancel, and requires explicit discard
to close. Focused unit and production PTY pass. Human Windows Terminal/SSH
retest remains open, especially the report that opening a second external file
from Pane 2 replaced Pane 1. No full T4 or UAT package is claimed.

## 13 December 2026 — character participation role labels

The production character-assignment PTY now verifies that cycling the
selected participation displays the complete labels Major, Minor, Off-camera,
Mentioned and POV, then returns the assignment to its original Major value
before saving. This confirms the renderer's existing `POV` label and guards
against the confusing `[P]` abbreviation reported in UAT 104-008. Focused
production PTY passes 1/1. Human retest remains open; no product change was
needed for this verification increment.
## 14 December 2026 — hierarchical word-budget workflow verification

Current-source production terminal PTY passes the author-facing Book target,
manual Chapter override, calculated residual allocation, save and reopen
journey (1/1); storage crate T3 passes 172/172. This does not establish human
acceptance or complete all #105 budgeting interactions (for example,
reallocation after every hierarchy mutation remains subject to broader
acceptance).

## 14 December 2026 — subtree budget redo

The #105 recoverable structural-removal redo path now recalculates the
previous parent's hierarchical word budget in the same transaction. Focused
archive/restore/redo regression passes and verifies the sibling target follows
100 → 50 → 100 while preserving subtree prose. Full hierarchical-budget UAT
and human acceptance remain outstanding; no full T4 was run for this change.

## 14 December 2026 — hierarchical budget recovery follow-up

Current pushed corrections `2dfba07`/`715ef97`/`b6a5d58` recalculate parent
word allocations after recoverable Scene, empty Section/Chapter, and populated
subtree archive/restore. Scene planned-word edits now preserve Manual versus
Calculated allocation semantics. The 171-test storage T3 passed on `715ef97`;
the subsequent populated-subtree correction has focused storage regressions
and strict Clippy/format checks. The author's hierarchical budget acceptance
workflow remains open, and a full workspace T4 has not been run on these
revisions.

## #114 — recursive recovery and remaining parity (14 December 2026)

Mixed recursive structural subtree archive/restore/redo is implemented in the
current working tree but has not yet been committed. Storage tests verify nested
Scene/Section/Chapter recovery, prose and text retention, close/reopen, and a
safe conflict when descendant membership changes before redo. This targeted
correction has not received a production PTY or human UAT. Recursive import,
compile, analytics, complete budgeting parity, full T4 and human acceptance
remain outstanding.

The existing production terminal chapter-deletion workflow has now been
extended to include a nested Scene-owned Section and Scene. Delete, reopen,
compile omission and restoration all pass in a focused PTY (1/1). Full T4 and
human acceptance remain outstanding.

A focused regression confirms Scene-parented structural removal restores
hierarchical budget allocation (50/50 → 100 → 50/50). It passes on current
source; this is not a complete rerun of the storage suite or full T4.
## 14 December 2026 — recursive budget report and allocation fix

Pushed as `68492ba`, the #105/#102 recursive-hierarchy correction makes
calculated allocation descend through Scene parents and keeps recursive
descendant rows in the Analysis Word budgets subsection. Storage T3 187/187,
focused tests and the production recursive-analysis PTY pass. Human UAT and T4
remain outstanding.

Follow-up to pushed `68492ba`: the production author budget-editing PTY now
sets a manual target on a Scene through the Outline interface, verifies the
nested Scene receives the target and a sibling receives the remaining
allocation, then saves, quits and reopens to verify targets and modes. The
focused PTY passes 1/1 (44.47 s); strict terminal Clippy, formatting, Python
syntax and diff checks pass. This follow-up test/docs increment is not yet
committed. Human budget acceptance remains open.
# 14 December 2026 — Alpha 125/126 rendered-formatting regression (#105)

Two causes were established. First, legacy preference files omitting
`rendered_markdown` loaded as Source view because the boolean field's bare
Serde default overrode the struct default; Alpha 126 fixes that while
preserving an explicitly selected Source view. Second, pasted/imported content
with unsupported constructs (for example an HTML entity or table) forced a
whole-document raw-source fallback, exposing otherwise supported Bold/Italic
Markdown delimiters. The correction preserves those unsupported source
constructs while projecting supported inline formatting and source ranges.
The document crate passes 46/46; production PTYs verify Bold and Italic commands
on separate pasted-source fixtures, actual SGR 1/3, hidden delimiters and saved
Markdown. The bracketed desktop-paste PTY also inserts formatted text alongside
unsupported entity/table source and verifies actual SGR, hidden delimiters and
saved bytes. Strict Clippy, formatting and diff checks pass. The correction is
pushed as `bdf9378` and packaged in Alpha UAT 127 at
`test-builds/alpha-uat-127-bdf9378`. Package checksums, isolated release build,
sample integrity and launch/pane/diagnostic smokes pass; human retest and full
T4 remain open. Underline/Strikethrough menu availability and Org block-quote
import/rendering remain separate outstanding items.
# Alpha UAT 128 — formatting controls to retest (14 December 2026)

The Format menu now provides Underline, Strikethrough and Block Quote for
selected manuscript text. Targeted tests verify semantic display attributes,
toggle-off behavior, unsupported-source fallback, and save/reopen. Human UAT is
still required for actual terminal appearance, selection/caret behavior,
multiline quoting, compilation output and use in existing Org-imported content.
This candidate is not T4-verified; the complete workspace regression remains
outstanding. Alpha 128 is built from `bb1c3c4927ae3302b790c179e8849dd85c496f78`
at `test-builds/alpha-uat-128-bb1c3c4`; `current-test` points there. The
package launch, sample open/clean exit, checksum, pane, diagnostic and prefix
smokes passed.
