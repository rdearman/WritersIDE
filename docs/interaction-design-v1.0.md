# WIDE — User Experience and Interaction Design Specification v1.0

Status: Author-approved, 27 November 2026, with the Alpha 89 refinement in #81
(4 December 2026). Normative for interaction behaviour. Implementation and
human acceptance remain outstanding.

## 1. Authority and scope

WIDE is a hierarchical document editor with integrated novel-development tools, local-first, keyboard-first and terminal-first. Fiction and non-fiction share the same hierarchy and editor, with different templates and relevant planning metadata. The default workspace is outliner plus manuscript editor; Dashboard is optional. Refactor incrementally, not by rewriting the application. Preserve all previously approved functionality and visual information unless explicitly superseded here. No unrelated feature expansion; deferred #75 remains deferred.

This specification supersedes conflicting interaction proposals, including the rejected cascading-menu design. The SRS and engineering specifications continue to govern functional scope and technical invariants. Preserve stable IDs, one SQLite database per book, portable canonical UTF-8 Markdown, application-service mutation boundaries, transactional ordering, durable write journal, conflict recovery, provenance, separate optional chronology and renderer-neutral Compile IR. Do not infer permission to weaken these invariants.

For the approved single-book hierarchy, cross-parent outline movement, hierarchical word budgets, structural custom metadata/compiler variables, and publication heading/TOC semantics, apply the later [Approved UAT 108 Requirements Clarification](approved-uat-108-decisions-2026-12-08.md). It supersedes conflicting historical interaction/engineering wording and issue text for those topics; it does not authorize implementation.

The author-approved #81 refinement extends the editor, keyboard and publication
interaction requirements below. It does not replace the existing requirements,
resolve outstanding UAT defects, authorise a rewrite or relax release gates.
Illustrative font sizes and the proposed 80-column editing default are not
mandated defaults.

The later [#83 keyboard scope amendment](https://github.com/rdearman/WritersIDE/issues/83#issuecomment-7418867752)
supersedes references below and in #81 requiring a bundled WordStar profile or
WordStar-specific emulation. Standard and configurable, loadable user profiles
remain mandatory. [Further multi-cursor development](https://github.com/rdearman/WritersIDE/issues/83#issuecomment-7418729328)
is deferred to v1.1; existing working operations remain custom-bindable, while
ordinary selection and find/replace remain v1.0 requirements. Other approved
#83 keyboard and contextual Table amendments take precedence over conflicting
earlier assignments; see [menu-design-v1.0.md](menu-design-v1.0.md).

## 2. Manuscript hierarchy (HIER)

HIER-01: Flexible typed tree with one selectable Book root, Section, Chapter, Scene, Document and Folder. “Part” is an author-selected Section title, not a distinct structural entity type. Sections and Chapters can contain prose and children; Documents can contain prose and children; Folders organise children without compulsory headings. Scenes are leaves with narrative metadata. Arbitrary applicable Section depth is supported; cycles are prohibited. Front matter, back matter, research and unplaced scenes are logical collections with distinct publication policies.

**Beta 1 outline parent/child matrix** (approved hierarchy clarification and
controlling scope issue [#120](https://github.com/rdearman/WritersIDE/issues/120)):

| Parent | Permitted direct children |
|---|---|
| Book | Section, Chapter, Scene |
| Section | Section, Chapter, Scene |
| Chapter | Section, Scene |
| Scene | None |

Use this same matrix for creation, insertion, Move To, adjacent movement,
promotion/demotion, duplication, type conversion, import, word budgeting,
analytics and compilation. Reject invalid parent/child combinations before
persisting changes; preserve stable identities and all descendant data during
valid operations. Existing recursive Scene data and compatibility support do
not expand Beta 1 acceptance beyond the Scene-leaf rule.

HIER-02: A container's own prose precedes its children. Independently ordered prose documents can be interleaved with scenes and structural children. No fabricated scenes for non-fiction. Preserve stable identity, metadata, links and content when moving or renaming. Type conversion must preserve data; reject incompatible conversions safely or request explicit resolution. Scene placement is singular; unplaced scenes remain accessible. Heading visibility and generated numbering are independent of title and structural identity.

HIER-03: Common structural operations: insert before/after/as child, rename, move, duplicate, promote/demote, include/exclude, recoverable delete. Validate destinations, preserve descendants, provide explicit handling of subtree removal and undo/recovery. Newly created items must be visible and selected; reveal their location even when filters would hide them. Use author terms, not internal content-unit or UUID terminology.

HIER-04 (Alpha 89 reaffirmation, #77): expose Change Outline Type in the Outline
context menu for applicable scenes as well as chapters/sections. Conversion is
distinct from promote/demote. Valid scene/chapter/section conversions preserve
stable identity, prose, metadata, inclusion, relationships and order, with
undo/recovery. Validate parent/child constraints; never drop children or
fabricate a prose child merely to make conversion possible.

## 3. Outliner (OUT)

OUT-01: One unified hierarchical outliner, with compact/detailed/progress presentations as configurations, not separate implementations. Configurable, reorderable, resizable columns and named presets. Title/hierarchy and inclusion always visible; status, word count and target default visible where space permits. Optional progress, synopsis, POV, characters, location, story time, plotline, labels, custom metadata, diagnostics and modification date. Preserve essential identity and inclusion at narrow widths.

OUT-02: Maintain total written and effective publication counts separately, including aggregate counts on collapsed containers. Derive counts consistently from canonical content and active profile; do not double-count. Excluded items visible by default, visually distinguished.

OUT-03: Independent indicators for expansion (▾/▸), inclusion (✓/×), mixed descendant inclusion (◐), not applicable (—), unplaced (?), unsaved (*) and diagnostic (!); selection, focus and writing status remain distinct. Provide monochrome and ASCII equivalents. Container inclusion and expansion must not share a single indicator.

OUT-04: Hoisting temporarily isolates a branch. Filters include status, inclusion, characters, plotline, location, labels and custom metadata. Metadata sorting is presentation only, never manuscript reordering. Explicit structural commands alone change canonical order.

OUT-05: Scene Cards are an alternative presentation of the same manuscript identities, hierarchy, order and inclusion, with synopsis, metadata and progress. Preserve existing rich cards and optional Included/Excluded grouping and filters. No separate conflicting state.

OUT-06 (Alpha 75 requirement reaffirmed by Alpha 89, #79): the Selected Outline
Item is an editable composite detail form, not merely a read-only inspector or
a link to a menu dialogue. Tab/Shift+Tab traverse the tree/form and applicable
typed fields; mouse selects controls. Calculated counts remain read-only.
Validate and persist edits without silent loss on selection change. Preserve
Ctrl+Backslash then Tab/Shift+Tab for independent pane focus.

OUT-07 (Alpha 89, #79): scene counts and ancestor aggregates update after
editing, paste, undo and redo, including inactive Outline/Cards panes and
effective publication counts. No explicit Save or later structural mutation
may be required to refresh them. Use document-revision-based targeted
invalidation; do not reintroduce per-keystroke whole-manuscript scans.

OUT-08 (Alpha 110 acceptance clarification): the Book root, Sections and
Chapters are all expandable outline containers. Left/Right collapse or expand
the selected container consistently; expansion state belongs to each Outline
pane and is restored with its workspace. Inserting at the selected Book root
creates a direct Book child. Structural operations and their named Outline menu
actions remain available when the root is selected.

## 4. Workspace (WS)

WS-01: Project owns content; workspace is an arrangement of panes; pane is independently focused; view is a presentation. No task-specific application modes. Every registered author-facing view must provide the same functional capabilities whether displayed full-screen or within a split pane. Pane size may affect presentation, but not functionality. Four visible panes maximum for v1. Flexible recursive horizontal/vertical splits, resize, swap, balance, close, change view, cycle focus, maximise any pane and restore exact previous layout. Maximising hides other panes without unregistering or discarding their view state; restore reinstates the exact layout. Closing any pane, including the first pane created, removes that view from the registry with the same lifecycle semantics; its buffers remain available for reopening. No detached or hidden pane may remain solely because it was historically the primary pane. Closing last pane restores a default view, not project closure. A static or read-only projection is supplementary and never substitutes for the selected view's functional implementation.

WS-02: Built-in Writing (outline/editor), Planning, Research, Review and Focus presets, plus user-defined named presets. Views include all existing approved destinations (outline, editor, cards, inspector, timeline, research, characters, diagnostics, search, plotlines, story bible, statistics, etc.). Presets do not restrict commands.

WS-03: Panes can follow selection, be pinned to a stable document/entity, or maintain independent navigation. Inspector normally follows; reference editor may pin; research browser may be independent. Multiple editors of one document share a single editable buffer, revision, undo and dirty state; each has independent cursor, selection and scroll. Rebase positions safely after edits. One persistence/conflict mechanism per document.

**Author-approved #79 UAT 55 lifecycle amendment (30 November 2026):** pane ownership is lifecycle metadata on otherwise equal pane entities. Author-created panes persist until explicitly closed by the author. Application-created temporary panes are retired or reused through the common pane lifecycle when their associated activity changes or ends; opening another application activity retires obsolete application panes, and returning to Outline retires temporary panes from the ended activity. Ordinary focus changes never trigger cleanup. Cleanup must not close author-created panes or discard unsaved content; save first or defer cleanup safely. External text files opened by the author are author-owned panes. This narrowly supersedes any universal interpretation of “never automatically close a pane” for application-owned temporary panes only. It does not restore a primary/reference pane hierarchy or alter other WS requirements.

WS-04: On resize, temporarily collapse panes that cannot fit, retaining their state and making them accessible; restore arrangement automatically when space permits. Define per-view minimum dimensions in engineering design.

WS-05: Persist application preferences/presets, project workspace/outline expansion/profile, and session document/cursor/focus/scroll/pinned references. Restore last useful context when reopening. Persist each pane's buffer association and view state by stable pane identity, never by primary/secondary array position; older session formats may be read during migration, but new session writes must use the equal-pane representation. New/imported projects open Writing. Multiple open projects have isolated workspaces, buffers, history and save state. Only active project editable; cross-project references read-only for v1. Switching never discards dirty work.

WS-06 (author-approved #79 buffer/window clarification, 1 December 2026): a pane's displayed buffer and view association is authoritative and changes only as the intended result of an explicit command. Focus, rendering, autosave, cursor movement and idle cancellation never change any pane's association. Focus changes only the focused pane identity. Global window-prefix chords, including rejected continuations, must not move the caret, scroll a pane, change its selection or alter its buffer association. Ordinary Open/Switch replaces the displayed buffer in the focused pane, retains the previous buffer and dirty state, and does not create a pane; Open in New Pane is explicit. Splitting, closing and swapping are explicit view operations and preserve stable pane identities/layout semantics. Buffers outlive views; shared document edits, undo/redo, dirty and persistence state belong to the document buffer, while cursor, selection, scroll, narrowing, extra cursors, formatting-mark visibility and source/formatted display mode belong to each view. Undo/redo may restore the initiating pane's own edit checkpoint, but must never restore or overwrite another pane's cursor or selection; scroll, narrowing and extra cursors remain view-local and are only safely clamped/rebased when text shape changes. Reopening an already loaded document reuses its buffer. The outline and Selected Outline Item may remain a single functional composite view in one numbered pane.

WS-07: Provide discoverable buffer/window operations through View: Switch Buffer, List Buffers, Previous Buffer, Next Buffer, Close Buffer, Close Pane, Close Buffer and Pane, and Swap Pane Contents. Closing a pane leaves its buffers available. Closing a buffer keeps its pane with an appropriate replacement and must safely handle other panes displaying it. The combined close-buffer-and-pane action is distinct from either operation alone; clean/read-only buffers close without a save prompt, while dirty writable buffers require Save/Discard/Cancel. Never discard shared dirty content or another pane's view implicitly. Alpha 65 human UAT specifically passed session restoration of a four-pane layout with numbered panes, two shared manuscript views, external read-only text, scratch view and focus on pane 4; it also passed live shared-text synchronization, independent cursor/scroll and shared undo. Preserve these as regression cases, while peer-view caret placement/deletion, cross-pane redo and broader acceptance remain open.

WS-08 (Alpha 65 follow-up): ordinary Open File, Open External File and buffer switching replace the view in the focused pane without changing pane identity/count/layout. The replaced buffer remains available, including unsaved scratch/manuscript text; an already loaded document reuses its buffer. Only explicit Open in New Pane or Split creates a pane. Enter in a focused Outline opens the selected item's manuscript in that pane even when another pane has a dirty buffer; it must not require saving unrelated pane content. Focusing another pane never restores an obsolete workspace or changes any other pane's view. The pane heading uses a double-line frame for focus and a single-line frame otherwise; title delimiters and internal spacing distinguish the heading from the border, without a redundant “focused” title label. Colour is supplementary; focus must remain clear in monochrome and narrow panes must truncate safely.

## 5. Keyboard and dispatch (KEY)

KEY-01: WIDE Standard, dedicated WordStar profile and user-defined profiles over one command system. Full contextual rebinding, multiple bindings, conflict detection, reset, import/export. Display effective bindings in menus/help/status. The WordStar profile provides its non-conflicting classic navigation, block marking/copy/delete and multi-key commands, including Ctrl+K and Ctrl+Q sequences. Where a legacy WordStar chord conflicts with an author-approved application command (including Ctrl+S Save or Ctrl+X Cut), the application command takes precedence and the equivalent standard arrow/menu action remains available. Pending prefixes visibly show available continuations; Escape cancels.

KEY-02 (author-approved keyboard standard, comment #7227291073): No essential author workflow may require a function key. Standard global operations use Ctrl+N/O/S/W/Q for new/open/save/close/quit; Save As remains available through File. Editing uses Ctrl+Z/Y for undo/redo, Ctrl+X/C/V/A for cut/copy/paste/select all, Ctrl+F/H for find/replace, Ctrl+B/I/U for formatting, Ctrl+G for go to, and Ctrl+/ for the menu. The File/View/Help menus and ordinary dialogues provide direct Enter/Esc/Tab/arrow/Space routes wherever terminal encoding or a conflicting editor context makes a Ctrl shortcut unsuitable. F-keys may remain optional accelerators and must never be the only way to confirm, create, import, publish, retry, skip, select a view, or complete another ordinary operation. Resolve Ctrl+H versus Backspace according to the terminal event and active context; never consume ordinary editing keys as menu syntax. Function-key alternatives remain discoverable but secondary. Global commands take precedence over Standard, WordStar and Custom editor-profile defaults.

KEY-03 (U37 refinement, amended by Alpha 115 #105): In Outline and Scene Cards, Insert creates a scene, Alt+Insert creates a chapter, and Alt+Shift+Insert creates a section at the selected structural context. Shift+Insert is not a structural binding and remains available to terminal paste behavior. The Linux production PTY verifies xterm modified-Insert sequences dispatch these commands; Windows Terminal/SSH human delivery remains unverified. Up/Down select and Left/Right collapse/expand or move through hierarchy; Enter opens the selected item; Space toggles inclusion where applicable. Shift+Up/Down moves the selected item earlier/later; Shift+Left/Right promotes/demotes structural items. Delete performs recoverable removal. Ctrl+R renames the selected applicable document or structural item. Tab retains ordinary editor indentation and dialogue-field navigation except while the window-management prefix is active. Default pane focus uses Ctrl+Backslash followed by Tab/Shift+Tab, Ctrl+Backslash followed by pane number 1–4, or a mouse click. F6/Shift+F6 are not default pane-navigation bindings; their other contextual meanings are preserved. The editor retains ordinary text entry and its independent cursor/scroll. Effective inherited bindings must appear in menus and contextual help; user overrides remain authoritative.

KEY-06 (author-approved UAT 40 prefix, amended by UAT 57 and #79): The default window-management prefix is Ctrl+Backslash, followed by a separate keypress. In conventional terminal input this is ASCII 0x1C; Crossterm decodes it as Ctrl+4, so the two physical chords are indistinguishable on the baseline protocol. WIDE displays the canonical form `Ctrl+\`; `Ctrl+4` is accepted as an alias when configuring it. A user-defined binding for the same decoded event takes precedence and is never silently replaced. The prefix is configurable. After activation, Tab/Shift+Tab cycles pane focus, 1–4 focuses a stable numbered pane, H/V splits, X closes the focused pane, M maximises/restores, P selects a saved workspace layout, ? shows help, and Esc cancels. Clicking a pane also transfers focus while preserving its content and layout. Arrows are not pane-navigation commands and must be consumed without changing focus or manuscript content. F6/Shift+F6 are not default pane-navigation bindings; contextual F6 behaviour (including Find and Replace controls) remains intact. Available actions are shown while the prefix is pending. The View menu retains named pane actions. Direct Alt+Arrow navigation is not the default because host terminal emulators may intercept it. Shortcut notation remains simultaneous modifiers separated by `+`, with sequential prefix commands shown after a comma.

KEY-07 (shortcut notation invariant): In labels and configuration, plus signs separate keys pressed simultaneously; `Ctrl+Shift+O` means the three physical keys Control, Shift and O. A comma separates sequential chords: `Ctrl+\, 1` means press Control+Backslash, release both, then press 1. A literal plus key is named `Plus` (for example, `Shift+Plus`). Shortcut parsers, dispatch, formatting, menus, help and prefix handling must use this same interpretation. The prefix workflow must work from the single input byte 0x1C followed by an independent key event; it must never wait for or consume a literal plus as syntax.

KEY-08 (author-approved universal control behaviour; #79 Escape amendment supersedes the earlier view-return convention): Enter confirms or activates the focused choice; Esc cancels or dismisses the current transient operation, menu, dialogue, prefix or selection as appropriate; Tab/Shift+Tab advances or reverses control focus; arrows navigate choices and lists; Space toggles or activates an appropriate control; Home/End move to the contextual start/end. A transient dialogue may return to its invoking view when cancelled. Opening a document from the Outline does not make Escape a view-switch command: when no transient operation is pending, Escape must not change a pane's buffer or workspace, focus, layout, dirty content, cursor or selection. Use an explicit View or named Outline command to switch views. Apply control navigation to pages, panes, pop-ups, dialogues, file browsers, selection lists and confirmations. Editor focus keeps normal manuscript Enter, Tab and Space behaviour. No ordinary author operation may be available only through an F-key.

KEY-04: One typed command registry and dispatch path for menu, palette, shortcut and contextual action. Precedence: modal dialogue/menu; pending prefix; reserved global commands; focused view; remaining application keymap; printable input. Exactly one handler. Resolve project, pane, selected object and active document explicitly, validate availability before mutation. No dispatch by display label. Opening menus preserves originating context and cursor.

KEY-05: Traditional terminal baseline, optional enhanced keyboard protocols. Audit Ctrl+I/Tab, Ctrl+M/Enter, Ctrl+H/Backspace, Alt/Escape sequences, modifier/function-key limitations, Ctrl+S flow control, SSH/tmux interception. Every essential action has a reliable fallback. Mouse optional with full keyboard parity.

KEY-09 (issue #62 navigation-history contract): Navigate exposes Return to Previous Position and Return to Next Position as paired history actions. They restore the manuscript document and cursor position left by the opposite action. An empty history boundary reports a concise, non-fatal message and preserves focus, cursor and unsaved text. History movement requires a clean editor buffer; the author must save before switching documents, and a missing or ambiguous passage leaves the current document unchanged.

KEY-10 (author-approved #81): the Standard editor profile intends Ctrl+B/I/U
for bold/italic/underline, Ctrl+L/E/R/J for left/centre/right/justified
alignment, Ctrl+Enter for a hard page break and Ctrl+K for a hyperlink.
Preserve Ctrl+Z/Y/A/C/X/V, WordStar/custom profiles, Outline contextual Rename
and accepted pane navigation. Audit actual terminal encoding and conflicts
before adopting defaults: Ctrl+I may equal Tab, Ctrl+J may equal LF and
Ctrl+Enter may equal Enter. Use enhanced protocols where supported and
configurable portable alternatives with menu parity elsewhere. Never globally
remap Ctrl to Alt or reinterpret an indistinguishable ordinary editing key
destructively.

The Alpha 115 amendment replaces the repeatedly failing Shift+Insert and
Ctrl+Shift+Insert defaults after actual modified-Insert input sequences were
verified through the Linux production terminal. The original menu creation
routes remain. Windows Terminal/SSH delivery and human acceptance remain
open; no Linux PTY result is represented as host-terminal acceptance. A
missing Ctrl+V event must be investigated as transport/interception or
instrumentation, not assumed clipboard loss.

## 6. Menus (MENU) — supersedes rejected cascading proposal

MENU-01: Persistent conventional root menus File, Edit, Insert, Format, Navigate, View, Tools, Help. Add dynamic context-specific root menus based on focused pane: Outline, Scenes, Timeline, Characters, Research, Diagnostics and equivalent relevant views. Focus, not mere pane visibility, determines context. Preserve originating context while menu is open.

MENU-02: All drop-downs flat, readable, no cascading submenus. Complex choices use dedicated compact/searchable dialogues. No 44-entry catch-all Edit menu. Persistent menus retain general responsibilities and may adapt relevant entries to context. File project lifecycle/persistence/publication; Edit existing content; Insert prose material only; Format semantic formatting; Navigate movement; View panes/workspaces/views; Tools general utilities; Help assistance.

MENU-03: Outline menu owns structural and manuscript-document creation, rename, move, promote/demote, inclusion, hoist and recoverable deletion. A single context-aware New Chapter action replaces duplicate chapter-in-section commands. These actions must not be in prose Insert. Insert contains date/time, picture, table, footnote, special character, scene/page break, snippet and other approved prose insertion. A chapter's direct prose opens through the chapter itself; it is not displayed as a duplicate child row. Excluded documents remain in place and display an `[excluded]` suffix; the optional Excluded view remains available. Other context menus own their object-specific operations. Example labels are illustrative; reconcile actual registry before restructuring.

MENU-04: Advanced author commands remain discoverable through command palette. No capability removed merely because absent from a menu. Reconcile every existing registry entry to a visible contextual route, palette, alias, internal-only classification or explicit consolidation; record rationale and tests. Do not expose implementation internals. Use unified dispatch, meaningful availability and recovery explanations. Keyboard shortcuts supplement menu commands; they do not replace them. Ordinary authoring operations must remain accessible through named menu actions. Demonstrate flat dynamic menu rendering and focus transitions in production terminal before broad menu migration. Rejected submenu hierarchy, menu density quotas and earlier fixed menu-content proposal are not normative.

## 7. Manuscript editor (ED)

ED-01: Semantic word-processor presentation by default; canonical Markdown is implementation detail. Optional Reveal Codes/source inspection and formatting marks. Support approved inline styles, paragraphs, headings, lists, tables, images and annotations; formatting commands affect selection or subsequent typing. Preserve exact canonical source where no edit is made; unsupported constructs diagnosed, not silently lost.

ED-02: Edit individual document, chapter, section or entire manuscript. Continuous editing displays ordered units with visible boundaries, preserving stable identities and independent persistence; no accidental merges. Document-level shared undo/redo. Structural undo remains available in appropriate context; no regression of existing recovery.

ED-03: Autosave in temporary and permanent projects. Restore cursor, selection and scroll on return. Title, breadcrumb, buffer, save target and status refer to same identity. Esc cancels/dismisses a pending operation; when nothing is pending it leaves the current view and every pane/buffer association unchanged. It never implicitly switches to Outline. Use an explicit View or Outline command to change views. Date/time and other insertion target active editor cursor or are unavailable; never stale buffer. Find/replace document, branch or manuscript with optional regex and safe scoped operations.

ED-04: Inline proofreading indicators plus navigable diagnostics, including common capitalisation/typing errors. Document-specific proofreading language independent of UI language. Configurable focus-mode text width. Internal clipboard and system clipboard where supported. Preserve Unicode and semantic formatting across edit/save/reopen/compile.

ED-05 (author-approved #79 Alpha 65 editor-display clarification): retain Show/Hide Formatting Marks and add View > Show Source / Hide Source for literal underlying Markdown. Formatting-mark and source/formatted modes are independent pane-local presentation state and persist across focus changes and session restoration. Formatted editing is the default. Two panes may show the same buffer in different modes; toggling either mode or changing focus must not rewrite canonical text. Copying from an external read-only source uses the internal clipboard. Provide Paste Special for literal plain text (preserving characters and line breaks and escaping semantic markup as needed) and supported semantic/formatted paste, with a configurable default and an optional prompt only when interpretation is ambiguous. Do not require a prompt for every paste. Verify stored source and rendered output separately.

ED-06 (#81): selection formatting and insertion-formatting state support
semantic styles, bold, italic, underline, strike, configurable colour/attribute
presentation, indentation and alignment. Show Formatting Marks and Show Source
remain independent, non-mutating views of the same canonical buffer. Preserve
shared editing, independent view state and undo/redo.

ED-07 (#81): provide an optional WordStar-style ruler with L/R margins and
tab-stop markers, optional margin guides, configurable editing width
(60/72/80/100/full pane), optional centred manuscript and persistent relevant
view preferences. Width is independent of publication page geometry. Resize
and narrow panes must not clip content or alter source; soft wrapping never
inserts hard breaks. Support monochrome and theme-aware presentation.

ED-08 (#81): support first-line/hanging indents and configurable tab stops,
with cursor line/column, editing width, style and word-count status.

ED-09 (#81/#64): Insert Table asks for rows/columns and opens an editable
Unicode box-drawing grid with active cell/caret, multiline cells, row/column
insertion/deletion, column resizing, cell alignment, header rows, border
styles, Tab/Shift+Tab navigation and undo/redo. Editing gridlines remain
visible even for borderless publication tables. Authors need not manipulate
Markdown pipes. Reuse the canonical semantic model/shared buffers and preserve
import/export fidelity.

ED-10 (#81): title, chapter/section headings, normal paragraphs, quotations,
footnotes and code have distinguishable configurable attributes, indentation
and colours, never colour alone. Store actual font family/size and publication
layout in semantic/publication styles; illustrative point sizes are
not mandatory terminal settings. The portable fixed-cell baseline must not
depend on DEC double-height/width, inline graphics protocols or physical font
size changes. Optional enhancements degrade safely; a future GUI uses the same
semantic model.

ED-11 (#81): show page-break indicators and image/equation placeholders using
existing asset/semantic facilities. Preserve canonical content and publication
meaning rather than introducing a separate presentation document.

ED-12 (Alpha 89 clipboard reaffirmation, #79): the application-wide clipboard
survives document, workspace and pane changes independently of the OS
clipboard. Copy/cut/paste preserve selected semantic content and line breaks;
verify source remainder, destination, repeated paste, independent undo and
save/reopen. Failure must not lose the cut content. Retain menu paste and
usable configurable keyboard alternatives when a host intercepts Ctrl+V.

ED-13 (existing #33 workflow reaffirmed by Alpha 89, #79): spell review provides
explicit scope (current document by default), selected error and suggestions,
editable replacement and labelled Ignore Once/All, Change/Change All, Add to
Dictionary and Close. Advance after actions and retain checker focus while
the originating manuscript follows/highlights the finding. Contextual Esc
closes the activity and restores originating focus/layout without disturbing
other author panes. Source status must identify the actual manuscript even
when the checker has focus; preserve shared-buffer editing and detection.

SHELL-04 import acceptance clarification (#53, Alpha 65): Import Scrivener as New Project must work from temporary and saved WIDE projects with safe handling of unsaved work. Automatic mapping preserves ordinary nested hierarchy through valid generic structural containers without requiring manual mapping. If a source structure is genuinely ambiguous, show a dedicated actionable report with full binder paths, the mapping rule, proposed resolution and Cancel/Retry; do not leave the author with only a truncated file-browser footer. Preserve source immutability. This remains an import acceptance item and does not change the current pane-migration priority.

## 8. Publication (PUB)

PUB-01: File > Publish or F9 opens named reusable profiles for existing approved formats. Default manuscript inclusion plus per-profile overrides; container inclusion inherited unless explicitly overridden. Shared effective inclusion resolver for outline, cards, counts, preview and compiler. Explicit descendant override must not bypass private/research or Trash safety boundaries.

PUB-02: Select front/back matter independently per profile. Configurable
Section, Chapter and Scene heading visibility and scene separators. Each
applicable item may inherit, show or hide its heading, with contents-page
inclusion controlled independently of heading visibility and manuscript
content inclusion. Preview effective order, headings and inclusion before
publishing. Resolve project/manuscript variables; unresolved values diagnosed.
Compiler-style errors/warnings/information; truthful completion and output
location. The top-level menu bar shows compact menu names and highlights the
active Alt mnemonic within its menu name; submenu commands may show shortcuts.

PUB-03: Research and private metadata excluded unless explicitly selected through an appropriate publication mechanism; never silently publish private notes, character sheets or Trash. Publishing is non-mutating, including profile-specific suppression of bodies/headings. Preserve supported Scrivener settings and report unsupported settings. Use common Compile IR, semantic structural comparisons and independent format validation; EPUBCheck alone is insufficient. Retain existing approved formats and publication compatibility requirements.

PUB-04 (#81): Preview Publication generates temporary PDF or HTML from the
selected named profile using the existing compilation pipeline, not a second
layout engine. Open an appropriate external viewer; represent actual fonts,
margins, tables, images, headers/footers and supported pagination (PDF for
paginated fidelity). Handle headless/SSH environments, missing viewers,
failures and private temporary output explicitly, with a path/export
alternative. Preview does not modify manuscript or explicit-save baseline.

## 9. Application shell and lifecycle (SHELL)

SHELL-01: Startup restores previous session, optional recent-project selector. New project compact title/type choice (or separate fiction/non-fiction actions), no filesystem selection. Import selects source, analyses/maps/validates automatically and opens manuscript directly in WIDE-managed temporary working storage. No mandatory review, destination or Open Book confirmation. Advanced mapping/report optional; genuine blocking ambiguity requires clear author decision. Source read-only, Trash ancestry excluded, private notes nonpublishing. Imported book type visible/editable without structural rewrite.

SHELL-02: Temporary project is a real working project with normal SQLite/files/assets/journal, autosave and recovery, not a second in-memory model. Use durable application-managed staging, not volatile OS temp. First explicit Save requests permanent location; Save As copies complete project safely. Publish from temporary projects. Close unsaved project or exit offers Save/Discard/Cancel. Crash/SSH disconnect recovery preserves work. Open Project recognises project root and opens it without exposing internal files as normal navigation. Never overwrite source or existing project silently.

SHELL-03: Status bar shows active document, focus, word count, save state, relevant effective shortcuts and latest outcome; narrow width prioritises critical outcome/identity/save state. Compact consistent keyboard-accessible dialogues. Routine notifications non-blocking; errors explain failure, cause and recovery actions. No raw UUID dumps as ordinary author feedback.

SHELL-04: Long operations show progress/stage and elapsed time, remain responsive and cancellable where safe; no false success or frozen appearance. Themes configurable, monochrome and ASCII fallback, responsive terminal layouts, SSH and optional mouse. Context-sensitive help and effective bindings.

SHELL-05 (Alpha 89, #77): permanently show current project identity and save
state independently of the focused pane. Distinguish explicit saved baseline,
working-state recovery and individual buffer cleanliness. Untouched temporary
and clean permanent projects switch without an unnecessary save prompt;
modified/recovered unsaved projects require appropriate confirmation naming
the current project, temporary/permanent/recovered state and applicable
location, separately from the destination. Preserve the current project if
destination opening fails. Never bypass genuine dirty/recovery/conflict checks.

SHELL-06 (Alpha 89 Recent Projects, #79): activating a recent target retires the
picker before any Save/Discard/Cancel confirmation. Exactly the active
confirmation receives keyboard/mouse input, without an extra Escape. Retain
the chosen target while confirming and preserve the current project on
cancellation or failed opening. An unavailable target remains actionable in
the picker rather than silently dropping the selection.

## 10. Mandatory cross-feature acceptance (ACC)

- Preserve existing capabilities and visual information; explicitly identify approved supersessions.
- New items visible and selected; correct stable target for every operation; truthful success only after actual success.
- An explicit View/Outline switch from editor restores the prior outline selection and scroll. Idle Escape never switches views or changes pane-buffer associations. No stale buffer writes or cross-project mutation.
- In the Reference Library, idle or repeated Escape does not close the selected reference or navigate through workspace history. Leaving the library or replacing its displayed buffer requires an explicit View command; Escape remains available to cancel a pending interaction.
- Removed Scenes is a persistent view until the named Outline > Return to Outline action is chosen; idle Escape does not change views.
- Verify the pane-to-buffer/workspace mapping before and after focus, idle Esc (including repeated Esc), autosave, cursor movement, explicit view switching, split, close and swap. Idle Esc must not switch a view. Focus changes do not checkpoint or restore cursor, selection, scroll, narrowing or extra cursors; session restore applies each pane's own saved view state and never reapplies a legacy active-editor scalar to a different pane. In particular, save and reopen two panes sharing a document with different narrowed passages and verify both ranges plus focused pane identity. Open in the focused pane must retain pane ID/count/layout, with the old buffer still available and dirty state preserved. Test explicit Open in New Pane separately.
- Reproduce Alpha 65's former regression path: three panes ordered Manuscript, Grammar, Spell Check; close the first two in sequence so the former Spell Check pane is the sole survivor; verify its displayed buffer, workspace, status, handlers, scrolling and text-edit target all agree. Switching to Manuscript explicitly must not be needed to restore editor operation. Separately test switching a pane from external text to Outline, then focusing another pane and back.
- Exercise opening an external file from a focused Scratch pane and Enter from Outline while a different pane is dirty. Assert the intended pane is replaced/opened, no accidental pane is added, the correct document opens, and unrelated dirty content survives.
- Preserve Alpha 65 verified four-pane restoration, shared-buffer live synchronization, independent cursor/scroll and shared undo. The production acceptance path for peer editing opens the same scene in two panes, edits it through pane 2, focuses pane 1, repositions its caret and deletes text; both views must update and the result must survive Save and reopen. Then undo and redo that edit from pane 2 after positioning its caret at the document start; both views must update and pane 2 must retain its independent caret. Also verify selection/narrowing/additional-cursor isolation, multiple dirty buffers through Save All/autosave/conflict/recovery, read-only external copy/paste, and safe close-buffer/close-pane distinctions.
- Exercise source/formatted and formatting-mark modes independently in panes sharing one buffer; focus changes and display toggles must not modify content. Check paste literal storage and formatted rendering.
- Verify the focused-pane double border/title delimiter with keyboard and mouse focus on the actual Scenes/Outline plus editor layout, including monochrome and narrow terminal rendering.
- Scrivener import acceptance includes the Alpha 65 temporary-project reproduction, ordinary nested generic-container mapping, full actionable diagnostics for genuine ambiguities, and untouched sources.
- Temporary and saved projects have equivalent authoring capabilities. Dirty work and external edits preserved; recovery is explicit.
- Pane lifecycle is controlled by explicit ownership metadata, never by pane position or focus. Temporary-pane cleanup preserves author panes, independent buffers and unsaved edits.
- Long-running operations visibly progress; no silent data loss, publication leakage or source modification.
- Every author-facing command tested through production terminal interface in applicable contexts; registry inventory alone is not workflow acceptance.
- Test complete author journeys: new fiction/non-fiction, create/restructure/edit/include/save/reopen, import protected source/edit/publish, continuous editing and shared buffers, pane focus/resize/pin/restore, project switching, research/story links, diagnostics and proofreading, revision/backup/recovery, publication profiles and privacy. Verify rendered state, actual persisted data and output; include narrow/wide terminals, empty/populated and temporary/saved projects.
- Maintain synthetic public tests and protected local real-manuscript regressions. Never commit private source, generated publications or content-bearing reports. Preserve source checksums.
- Run fmt, warnings-denied Clippy, workspace tests and production PTY journeys; package isolated frozen UAT builds with checksums and checklists. Automated evidence and human acceptance are distinct; #44/#76 remain open until genuinely accepted.
- #81 acceptance exercises actual Standard/menu formatting parity, selection
  and subsequent typing, semantic undo/redo, ruler/width/resize with unchanged
  source, native table editing/export, shared-pane caret/rendering, monochrome,
  publication preview and failure paths. Inspect persisted semantic content,
  not just status text; preserve performance, privacy, save/discard/recovery
  and accepted pane navigation. No private manuscripts or screenshots in Git.

## 11. Reconciliation and implementation

Reviewed repository sources: engineering-design-v0.1.md, engineering-design-v0.2.md, software-requirements-v0.2-addendum.md, engineering-design-v2.43-addendum.md, wysiwym-contract-v0.3.md and DEVELOPMENT.md. Original SRS v0.1 is explicitly reported absent from repository by its addendum; direct full reconciliation against that original and the entire engineering addendum series remains required. This document does not claim that audit has been completed.

| Existing contract / issue | Resolution |
|---|---|
| Engineering v0.1/v0.2 strict section/chapter/scene placement and chapter-only triggers | HIER defines author-facing flexible typed hierarchy. Audit current schema/services and propose safe migrations/adapters where required; preserve stable identity, acyclicity, transactional order, singular placement and recovery. Do not disable constraints blindly. |
| SRS addendum first-run destination, immutable BookType, fiction Cards/non-fiction Outline | SHELL supersedes these interaction rules: temporary storage, editable type, common Writing default. |
| Engineering v0.1 §8 global scene selection and separate workspaces | WS replaces with explicit per-pane contexts and shared buffers. Read-only projections may supplement a view but cannot replace its full functionality in a pane. |
| SRS TUI-002/003, #8/#49 hierarchical menus | MENU supersedes cascading/hierarchical menu presentation only; preserve typed registry, Ctrl+/ and F10. |
| #25 one to three panes, #13/#47 split views | WS authorises up to four visible panes and flexible splits. |
| #31 no fixed editor profiles, #22/#32 | KEY provides optional predefined profiles, never fixed or mandatory; custom bindings remain authoritative. |
| WYSIWYM v0.3, #21/#29/#61 | ED aligns with canonical Markdown and semantic projection; normal editor is semantic, source optional. Preserve source mapping and journal. |
| Engineering v2.43 structural undo, #55/#63 | Retain recoverable structural undo/redo and visible feedback; ED context determines text versus structural undo. |
| #7/#16/#53/#67/#68/#73 | PUB and SHELL govern publication UI, import lifecycle, inclusion and fidelity; preserve backend scope. |
| #44/#76 | Existing release gates remain; this specification supplies normative interaction requirements and author journeys. |
| #81 and Alpha 89 comments on #77/#79 | Later author-approved editor refinement is additive (KEY-10, ED-06–12, PUB-04). HIER-04, OUT-06/07 and SHELL-05 reaffirm authoring requirements exposed by UAT. Proposed shortcut/default choices remain proposals pending audit; no outstanding defect or release gate is superseded. |

Implementation order: (1) reconcile all specifications and registry; record gap matrix and migration risks; (2) stabilise shared state/dispatch and project lifecycle; (3) prove dynamic flat menus and unified outline; (4) workspace/pane/buffer management and keyboard profiles; (5) semantic editor and continuous editing; (6) publication and shell integration; (7) full regression and human UAT. Dependencies and already implemented work may justify smaller reordered milestones; document rationale. Fix data-integrity blockers immediately. Do not rewrite or duplicate working services. Exact key conflicts, pane minima, menu-entry classification and schema migration mechanics are engineering deliverables, not permission to invent new UX. If a material design ambiguity remains, record it and continue independent work. Commit verified milestones, update issues and DEVELOPMENT_STATUS.md, continue persistent v1 goal until actionable work exhausted or hard blocker/limit. No voluntary stop at a routine milestone.
