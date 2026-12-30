# Author-approved menu design — v1.0

## Authority and implementation status

The thirteen decisions in [#31](https://github.com/rdearman/WritersIDE/issues/31),
their subsequent amendments and [#83](https://github.com/rdearman/WritersIDE/issues/83)
are normative and supersede conflicting earlier menu designs and shortcut
proposals. They supplement the
[interaction design](interaction-design-v1.0.md), semantic document contracts
and other approved v1.0 requirements; they do not narrow those requirements.
This is the **target design**, not a claim that current menus, dialogues or
commands implement it. Current production rows are inventoried separately in
[visible-menu-options.md](visible-menu-options.md).

The [proposed TOML](default-keybindings-v1.0.proposed.toml) and its
[generated reference](default-keybindings-v1.0.md) are an incomplete,
review-only revision. They replace the older fabricated two-letter routes with
approved single-letter mnemonics only where candidate registry IDs have been
identified; those candidates may implement only part of the approved action.
The native proposal requires author review before activation; menu approval is
not keymap approval. Implementation, automated verification and human
acceptance are separate states. The item-by-item status and test mapping
remains incomplete; a row here does not imply a functional dialogue.

The [#83 amendment](https://github.com/rdearman/WritersIDE/issues/83#issuecomment-7418096173)
adds mandatory v1.0 requirements from [#84](https://github.com/rdearman/WritersIDE/issues/84)
and [#85](https://github.com/rdearman/WritersIDE/issues/85). The
[final menu additions](https://github.com/rdearman/WritersIDE/issues/83#issuecomment-7419377978)
approve their mnemonics; their positions within each menu remain to be
integrated. #86 (v1.1) and #87 (v2.0) are deferred.

The subsequent [#83 amendment](https://github.com/rdearman/WritersIDE/issues/83)
also incorporates mandatory [#88](https://github.com/rdearman/WritersIDE/issues/88)
through [#93](https://github.com/rdearman/WritersIDE/issues/93), as amended
below:

- Outline/Scene Cards and manuscript views must open a continuous chapter,
  section, book or multiple selected items, backed by the original shared document
  buffers, not a replacement concatenated source. Its editing, selection,
  search, proofing, undo, save and recovery must respect document boundaries.
- Outline must support split, merge, group/ungroup, repeat move, synopsis/title
  from prose, branch expansion and revealing the current document. Preserve
  or explicitly remap identity and relationships and resolve metadata conflicts.
- Provide document-specific reference associations; retain project/methodology
  and character/location templates. Collections (#90), individual document
  templates and entity/title autocomplete (#98) are deferred to v1.1.
- Extend Find and Replace and Paste Special for semantic formatting; provide
  non-breaking space in Special Character and soft line breaks distinct from
  paragraphs. Typewriter scrolling is deferred to #99.
- Integrate publication fields, profile-conditional content and named
  replacement rules with Insert and Publish. Provide current-document or
  selection printing/printable output without full-book compilation.

Advanced field expressions are deferred to #100; multiple independent subject
indexes are deferred to #101. [#94](https://github.com/rdearman/WritersIDE/issues/94),
[#95](https://github.com/rdearman/WritersIDE/issues/95) and
[#96](https://github.com/rdearman/WritersIDE/issues/96) are deferred to v1.1;
[#97](https://github.com/rdearman/WritersIDE/issues/97) to a future graphical
frontend. [#82](https://github.com/rdearman/WritersIDE/issues/82) plugin
deferral is superseded by the 28 December B67 Version 1.0 decision; see the
[v2.48 engineering addendum](engineering-design-v2.48-addendum.md).

## Common behaviour

Menus are flat, not cascading. Alt plus the indicated letter opens each menu;
the following mnemonic immediately invokes its row, including when input
arrives before rendering. `/` opens Search All Commands, also available via
Ctrl+P. Ctrl+/ and F10 continue to access the main menu. Outline is contextual
to Outline/Scene Cards; Research is contextual to Research/Reference.
Analysis is permanent; the contextual Table menu was added by the later
[#83 decision](https://github.com/rdearman/WritersIDE/issues/83#issuecomment-7418631764).
Contextual variants must remain keyboard accessible, and disabled actions
explain why. Preserve underlying registered actions for search and custom
binding rather than removing them when visible rows consolidate operations.

All visible rows and contextual variants require working keyboard routes;
all author-facing registry actions require custom binding. At least 80% of
distinct author-facing actions require usable direct shortcuts or explicit
meaningful mnemonic sequences, counted once per action. Command search alone,
arbitrary invented mnemonic allocations and inaccessible routes do not count.
Report the actual denominator, exclusions and uncovered actions, separately
from proposed, implemented, automated-tested and human-accepted coverage.

Enter activates or confirms except in multiline entry, Esc cancels or returns
without destructive side effects, Tab/Shift+Tab traverse controls, arrows and
Space operate relevant choices, Home/End and PgUp/PgDn navigate contextually,
and typing searches lists outside text fields. Fields provide contextual
Ctrl+A/C/X/V/Z/Y; Alt plus underlined mnemonic activates a control. F1 help
has a non-function-key alternative. Invalid input is retained with focus on
the field; destructive defaults are safe. No essential operation may require
an F-key. Menus and dialogues
preserve the originating pane, document, focus and unsaved content except for
the explicit action. Respect terminal aliases, host interception and fallback
routes; verify traditional and enhanced protocols and SSH/tmux/screen.

The accepted Ctrl+Backslash prefix remains: 1–4 focus numbered panes,
Tab/Shift+Tab cycle, H/V split, X closes, M maximises/restores, P selects
layouts, `?` shows help and Esc cancels. No F6 or arrow-based pane focus.
The later approval adds S swap via a selection dialogue, G grow, R reduce,
and L linked/pinned/independent context dialogue.
Document buffers share content and undo; pane cursors, selections and scroll
remain independent. See #77 and #79 for lifecycle and acceptance invariants.

The [later scope amendment](https://github.com/rdearman/WritersIDE/issues/83#issuecomment-7418867752)
removes mandatory bundled WordStar compatibility and emulation; user-defined,
loadable and shareable profiles with contextual multi-stroke bindings,
inheritance/reset and conflict checking remain mandatory. Further multi-cursor
development is deferred to v1.1; existing working commands remain
custom-bindable, without new defaults or visible menu entries.

## File — Alt+F

Source: [File approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7415004510).

| Key | Visible action | Direct shortcut |
|---|---|---|
| N | New Project… | Ctrl+N |
| O | Open Project… | Ctrl+O |
| R | Recent Projects… | |
| T | Open Text File… | |
| I | Import… | |
| S | Series… | |
| P | Project Properties… | |
| V | Save Project | Ctrl+S |
| A | Save Project As… | Ctrl+Shift+S |
| B | Back Up Project… | |
| C | Close Project | Ctrl+Shift+W |
| L | Print… | |
| Q | Quit | Ctrl+Q |
| / | Search All Commands… | Ctrl+P |

Import offers supported document, Scrivener, Ranperen, EPUB, DOCX and Story
Bible profile/template choices as applicable; ask destination and current/new
project or series only when relevant, retaining temporary-project behaviour.
Series manages creation/opening, book browsing/creation/import, adding the
current project, references and membership including removed items. Properties
includes Book Type. Ctrl+W is Close Buffer, subject to terminal compatibility.

## Edit — Alt+E

Sources: [Edit approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7415401087)
and [Convert Case amendment](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7415983023).

| Key | Visible action | Direct shortcut |
|---|---|---|
| U | Undo | Ctrl+Z |
| R | Redo | Ctrl+Y |
| T | Cut | Ctrl+X |
| C | Copy | Ctrl+C |
| P | Paste | Ctrl+V |
| S | Paste Special… | |
| M | Copy Formatting | |
| A | Append Selection To… | |
| D | Duplicate Selection or Paragraph | Ctrl+D |
| J | Join Adjacent Paragraphs | |
| L | Select All | Ctrl+A |
| F | Find and Replace… | Ctrl+F / Ctrl+H |
| N | Find Next | F3 |
| B | Find Previous | Shift+F3 |
| V | Convert Case… | |
| / | Search All Commands… | Ctrl+P |

Paste Special offers plain/formatted text and formatting only. Find and Replace
supports semantic formatting criteria and replacement as well as text. Append is non-destructive to the
source, targets an existing manuscript document/scene, research note, buffer,
new document/scene or external file, preserves formatting where supported and
provides undo for project-owned destinations. One Find/Replace dialogue offers
search and replacement fields, scope, case, whole word, regex, wrap, next,
previous, replace and replace all. Ctrl+F focuses search, Ctrl+H replacement,
subject to terminal compatibility; search needs no replacement text. Convert
Case offers uppercase, lowercase, title, sentence and invert case. The approved
Alt+C prefix followed by U/L/T/S/I invokes the corresponding operation.
Selection is transformed; otherwise transform the word at the caret and
advance. Title/capitalise lowercases the other letters; use Unicode and document
language, and make the operation a single undo step. Current uppercase,
lowercase and title-case handlers support selection or word-at-caret and
advance; document-language handling and semantic editing remain incomplete.
Dedicated
Delete and granular Select rows are not visible; retain their commands and
standard selection/deletion/navigation. Keep Together belongs in Format and
comments in Review.

## Insert — Alt+I

Source: [Insert approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7415428143).

| Key | Visible action | Direct shortcut |
|---|---|---|
| D | Date and Time… | |
| F | File… | |
| C | Special Character… | |
| S | Snippet… | |
| P | Figure… | |
| T | Table… | |
| X | Text Box… | |
| E | Equation… | |
| R | Rule… | |
| M | Mark Index Entry… | |
| O | Cross-Reference… | |
| G | Generated Content… | |
| U | Publication Field… | |
| A | Conditional Content… | |
| N | Note… | |
| L | Link… | |
| B | Break… | |
| / | Search All Commands… | Ctrl+P |

Date/time chooses date, time, both and format; File inserts external contents;
Special Character supports Unicode selection/code point; Snippet selects saved
text. Figure supports image, caption, alt text and sizing; Table rows,
columns and header; Note supports footnotes and endnotes. Link supports external URL,
manuscript document, story entity and research reference. Break offers page,
section or scene separator. Structural creation is in Outline. Insert toggles
insert/overtype in the editor and creates a scene in Outline.

### Mandatory object and generated-content amendments

The approved amendments expand Picture into **Figure**, retaining images,
illustrations and photographs, and retain Table. Add **Text Box**, **Custom
Box**, **Equation** and **Rule** (horizontal/vertical as applicable). Add
**Mark Index Entry…**, **Cross-Reference…** and **Generated Content…** for
table of contents, index and lists of figures/tables; note insertion supports
footnotes and endnotes. Bibliography and authorities options are future scope.
The final #83 decision supplies the mnemonics above; custom boxes use the
Text Box workflow and named styles.

Figures, tables, boxes, equations and rules require editable semantic content,
stable object IDs, create/edit/duplicate/delete with undo and properties as
applicable. Support image replacement; table cells/headers/alignment/borders;
optional captions and alt text; independent optional numbering and visibility
with profile defaults and per-object overrides; stable cross-references; named styles; dimensions,
alignment, borders, padding, backgrounds, positioning and wrapping; and
inclusion in generated lists. Custom boxes provide named reusable container
styles, not v1.1 extensible custom object types. Terminal editing uses image
placeholders/captions, editable tables, bordered text containers, LaTeX source
and properties dialogues. No visual equation editor or arbitrary graphical
page positioning is required in v1.0.

Numbering mode (inherit/auto/manual/none), number visibility, caption text
and visibility, list inclusion and caption position are independent. Hidden
numbered objects may participate in sequences; unnumbered objects do not.
Terminal identifying labels are nonprinting. Preserve imported numbering and
caption visibility where available; diagnose unsupported publication layout.

Index entries support multiple occurrences, hierarchical subentries, sort-as,
page ranges and See/See Also, with language-aware sorting. A single
alphabetical subject index is v1.0; multiple independent indexes are #101.
Cross-references cover chapters, sections, figures, tables, equations and
bookmarks and notes, with configurable labels and diagnostics for excluded or
unresolved targets. Generated content remains semantic and regenerable, never
merely stale static prose. Preserve supported imported structures and convert
recognised Scrivener fields in place; preserve and report unsupported
placeholders rather than flattening or silently removing them.

## Format — Alt+O

Source: [Format approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7415983023).

| Key | Visible action | Direct shortcut |
|---|---|---|
| B | Bold | Ctrl+B |
| I | Italic | Ctrl+I |
| U | Underline | Ctrl+U |
| S | Strikethrough | |
| C | Character Style… | |
| F | Clear Formatting | |
| T | Block Style… | |
| P | Paragraph… | |
| A | Alignment… | |
| L | List… | |
| K | Keep Together… | |
| R | Unwrap Paragraph | |
| M | Remove Link | |
| O | Object Properties… | |
| / | Search All Commands… | Ctrl+P |

Character styles include bold, italic, underline/double underline, strike,
small capitals, superscript, subscript, highlight, inline code and maths.
Block styles include normal, headings 1–6, quote, code with optional language,
display maths, preformatted and verse. Preserve whitespace in code,
preformatted and verse; no automatic reflow or typographic substitution in code;
maths supports LaTeX. Paragraph controls indentation, before/after and line
spacing, tabs and inherited/enabled/disabled hyphenation. Alignment offers
left/centre/right/justified; lists offer bullets, numbering, definition,
checklist and removal. Keep Together offers lines together, keep with next,
widow/orphan protection and removal. Preserve semantics in supported output and
report unsupported features. Page layout defaults belong to Publish profiles.
Do not assign Ctrl+M or Shift+F3 to formatting.

[#84](https://github.com/rdearman/WritersIDE/issues/84) adds **Object
Properties…** for a selected object, including independent number/caption
visibility, list inclusion and stable cross-reference labels.

## Navigate — Alt+N

Source: [Navigate approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7416297437).

| Key | Visible action | Direct shortcut |
|---|---|---|
| M | Manuscript | |
| O | Outline | |
| R | Reference | |
| L | Go to Line… | Ctrl+G |
| G | Go To… | |
| S | Open Scene… | |
| P | Previous Document | |
| N | Next Document | |
| B | Return to Previous Position | Alt+Left |
| F | Return to Next Position | Alt+Right |
| H | Return to Last Search | |
| K | Bookmarks… | |
| / | Search All Commands… | Ctrl+P |

Go to Line focuses numeric input, jumps to the start of the logical unwrapped
line, scrolls into view and records history; Esc cancels. Go To offers line,
paragraph, word, percentage, heading, outline item, bookmark, applicable table
cell, selection start/end and screen top/bottom. Page navigation is in
publication preview. Named and numbered 0–9 bookmarks persist per project
across documents/sessions and track edits; set/replace/rename/clear/jump are
manageable, and Alt+N then digit jumps. Register individually bindable
set/jump/clear markers and screen/selection/paragraph boundaries.
Alt+N,K opens the Bookmarks dialogue; a digit sets/replaces its numbered
bookmark at the originating manuscript caret, with confirmation as needed.
Enter jumps, A adds named, R renames, D deletes and Esc closes. Orphaned
targets are identifiable and jumps update navigation history; Alt+Left returns.
Consolidate passage bookmarks and temporary marks into one author-facing system.
Previous/next document follows outline order within the focused pane, not
buffer order. Preserve standard cursor navigation and configurable user profiles.

Current production additions place Story Bible, Planning Boards, Timeline and
Analytics directly in the flat Navigate menu. Story Bible and Planning Boards
are also mnemonic-accessible; Timeline and Analytics retain F8/F9 and have
T/A menu mnemonics. A production PTY verifies navigation through both newer
workspace rows and the Outline presentation switches.

## View — Alt+V

Source: [View approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7416368873).

| Key | Visible action | Direct shortcut |
|---|---|---|
| W | Switch Workspace… | |
| C | Show Scene Cards / Outline Tree | |
| F | Show/Hide Formatting Marks | |
| S | Show/Hide Source | |
| N | Show/Hide Line Numbers | |
| D | Display Settings… | |
| R | Open Reference Pane… | |
| P | Pane Management… | |
| L | Layouts… | |
| M | Maximise/Restore Pane | Ctrl+Backslash, M |
| / | Search All Commands… | Ctrl+P |

Workspace choices: Dashboard, Manuscript, Outline, Scene Cards, Plot Grid,
Story Bible, Timeline, Research, Reference, Analytics, Issues and Revisions.
Display settings include wrapping, absolute/relative/off line numbers per
document, marks, source, status bar, current-line highlight, editor width,
focus mode and theme. Marks and source are pane-local and do not dirty text.
Reference pane choices include Outline, Timeline, Cards, Compile Diagnostics,
Story Bible, Research and manuscript document, linked/pinned/independent as
applicable. Pane Management consolidates grow/shrink/reorder/swap/pin,
hide/show reference panes, single view and existing actions. Layouts provide
Writing, Planning, Research, Review and Focus plus save/load/rename/delete
custom and restore default. There is no separate Window menu.

## Buffer — Alt+B

Source: [Buffer approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7416525971).

| Key | Visible action | Direct shortcut |
|---|---|---|
| L | List Buffers… | |
| B | Switch Buffer… | |
| P | Previous Buffer | Ctrl+PgUp |
| N | Next Buffer | Ctrl+PgDn |
| T | New Scratch Buffer | |
| S | Save Buffer | |
| A | Save Buffer As… | |
| C | Close Buffer | Ctrl+W |
| X | Close Buffer and Pane | |
| O | Close Other Buffers… | |
| / | Search All Commands… | Ctrl+P |

The actionable list displays modified/read-only status, name, type and
associated panes; Enter switches, S saves, D closes, Esc returns. Switch and
scratch replace the focused pane's content without implicitly saving, closing
or duplicating the previous buffer. Scratch is independent of project save.
Save affects only the current buffer; Save As chooses a new destination.
Close Other Buffers protects dirty content. Closing a pane retains buffers;
closing a buffer retains its pane; combined closure is explicit. Dirty closure
uses Save/Discard/Cancel and preserves project explicit-save semantics.

## Review — Alt+R

Source: [Review approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7417075401).

| Key | Visible action | Direct shortcut |
|---|---|---|
| S | Spell Check… | |
| G | Grammar Check… | |
| T | Thesaurus… | |
| L | Language Settings… | |
| C | Comments… | |
| I | Writing Issues… | |
| D | Track Changes | |
| A | Review Changes… | |
| H | Revision History… | |
| N | Snapshots… | |
| F | Resolve Save Conflict… | |
| / | Search All Commands… | Ctrl+P |

Proofreading follows the error in the manuscript while checker retains focus;
thesaurus uses selection/current word. Language settings cover document
language, dictionaries and grammar rules/preferences. Comments support create,
edit, reply, resolve/reopen, delete, previous/next, document/project lists and
conversion to text; non-printing by default. Track Changes persists per
project/document and visibly indicates status. Review Changes supports
previous/next and accept/reject individual/all with bulk confirmation, and
DOCX revision import/export. History browse/compare/inspect/restore; snapshots
create named/compare/rename/restore/delete; restore preserves the current
version. Conflict resolution compares local/external safely. Linguistic
analysis moves to Analysis; corrective review workflows remain here.
Proposed Ctrl+Alt+M comment and Ctrl+Shift+E tracking require terminal review.

## Analysis — Alt+Y

Source: [#102](https://github.com/rdearman/WritersIDE/issues/102) and its
author-approved non-fiction amendment. These are target rows, not claims that
the production menu or reports exist.

| Key | Visible action | Direct shortcut |
|---|---|---|
| O | Manuscript Overview… | |
| P | Plots and Subplots… / Topics and Themes… | |
| C | Characters… / Content Composition… | |
| V | Point of View… | |
| S | Structure and Pacing… / Structural Analysis… | |
| T | Chronology… | |
| L | Locations… | |
| F | Conflict Analysis… / Figures and Objects… | |
| W | Word Budgets… | |
| G | Writing Progress… | |
| I | Continuity and Issues… / Consistency and Issues… | |
| A | Linguistic Analysis… | |
| B | Report Builder… | |
| R | Saved Reports… | |
| E | Export Report… | |
| N | Terminology and Index… | |
| U | Research Coverage… | |
| / | Search All Commands… | Ctrl+P |

The current production Analysis menu implements Writing Progress and
**Export Report…**. Export Report opens a format selector for CSV, TSV,
Markdown, plain text, HTML and an accessible SVG scene-status chart. These
implemented routes are partial evidence only; report-family selectors,
configurable saved reports, broader SVG chart coverage, other approved report
formats and author acceptance remain incomplete.

Use selection dialogues for report families, metadata-driven applicability
rather than rigid book-type restrictions, explicit denominators and unknowns,
and revision-aware shared-buffer data. Reports are read-only pane-compatible
buffers with keyboard navigation and drill-down. Provide configurable reusable
reports and exports, parallel character timelines, fiction and non-fiction
coverage and offline language-appropriate readability with explicit unsupported
and insufficient-sample states. The existing Analytics workspace and command IDs
remain; the dashboard is not the complete reporting engine. The proposed
Alt+Y allocation remains inactive pending keymap approval and compatibility
verification.

## Publish — Alt+P

Sources: [Publish approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7417129116)
and [compatibility correction](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7417160973).

| Key | Visible action | Direct shortcut |
|---|---|---|
| C | Compile… | |
| E | Export… | |
| P | Publication Profiles… | |
| I | Document Inclusions… | |
| A | Page Layout… | |
| S | Publication Styles… | |
| M | Publication Metadata… | |
| V | Preview… | |
| R | Compile Results… | |
| G | Generated Content Settings… | |
| N | Numbering Schemes… | |
| T | Replacement Rules… | |
| U | Regenerate References | |
| / | Search All Commands… | Ctrl+P |

Compile assembles a named profile with format, destination, validation and
open-output choices. Export handles current document, selected branch or
whole manuscript. Profiles support create/edit/duplicate/rename/import/export/
delete and built-in defaults; imported Scrivener layouts become profiles.
Inclusions are hierarchical and profile-specific, including front/back matter.
Page layout covers paper, orientation, dimensions, margins/gutter, numbering,
odd/even starts, headers/footers, columns, paragraph defaults, widow/orphan/
keep and hyphenation; disable inapplicable settings. Styles map semantic body,
headings, numbering, separators, quotes, code, footnotes, tables, links and
verse. Metadata includes project defaults and profile overrides for title,
subtitle, author, contributors, language, ISBN, publisher, copyright, edition,
description, keywords, cover and series. Preview assembled/latest output;
Results shows actionable paths, counts, validation, warnings/errors,
unsupported features and source navigation, not raw UUIDs/offsets.

Verify the complete Scrivener Windows/macOS compile/export baseline against
the [Windows](https://www.literatureandlatte.com/docs/Scrivener_Manual-Win.pdf)
and [Mac](https://www.literatureandlatte.com/docs/Scrivener_Manual-Mac.pdf)
manuals; known examples are not an exhaustive list. Record platform,
dependencies and fidelity. PDF output is required; PDF manuscript import is
not mandatory. MOBI/KF8 output is no longer required, while legacy import is
required. Separate manuscript import, structured metadata/outline import and
reference attachment from publication output. Native Scrivener project
export remains deferred under #75.

[#84](https://github.com/rdearman/WritersIDE/issues/84) extends Publication
Styles to object styles and numbering. [#85](https://github.com/rdearman/WritersIDE/issues/85)
adds generated-content, numbering and reference controls. Configure hierarchy/
heading-based TOC, alphabetical index, figure/table lists, numbering and
reference styles; regenerate on compile and explicit request. Resolve
numbers/page references during paginated compilation and hyperlinks in EPUB/
HTML. Diagnose missing or excluded targets and unsupported format properties.

Supported import/export must preserve semantic objects and presentation
properties where possible, report actionable fidelity gaps and provide
reasonable fallbacks without silently dropping content. Validate actual
illustrated non-fiction manuscripts privately alongside synthetic fixtures:
round-trip, editing, undo, stable references, captions, numbering, layout,
inclusion and rendered publication. EPUBCheck alone is insufficient; human
acceptance remains required. Citation/bibliography, authorities and external
subdocument assembly are deferred to #86; visual equation editing and optional
graphical page positioning are deferred to #87. Other #85 candidates require
separate scope allocation rather than automatic promotion or deferral.

## Tools — Alt+T

Source: [Tools approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7417309153).

| Key | Visible action | Direct shortcut |
|---|---|---|
| P | Preferences… | |
| K | Keybinding Manager… | |
| U | Unicode Tools… | |
| E | Text Expansion… | |
| S | Manage Snippets… | |
| M | Manuscript Statuses… | |
| Q | Quick Capture… | |
| N | Name Generator… | |
| F | Metadata Fields… | |
| H | Metadata Schemas… | |
| G | Writing Goals and Targets… | |
| C | Writing Challenges… | |
| D | Write or Die… | |
| V | Version Control… | |
| A | Automation… | |
| L | Local AI… | |
| I | Plugin Manager… | |
| / | Search All Commands… | Ctrl+P |

**Current implementation note (30 December 2026):** the flat production Tools
menu exposes the existing editor-macro and command-sequence actions as
individual rows rather than the design's consolidated **Automation…**
dialogue. They share the command registry and are searchable by ordinary
automation terms. The production PTY currently verifies opening the menu and
invoking **List Command Sequences**; the consolidated management dialogue and
complete workflow acceptance remain outstanding.

Preferences covers general/editor/autosave/recovery/project defaults/external
applications; Keybinding Manager profiles, effective contextual bindings,
conflicts, import/export/reset. Unicode tools inspect code points,
normalisation and input policy. Text expansion consolidates personal/project
entries; snippets create/edit/categorise/import/export; statuses create,
rename, reorder and configure. Quick Capture handles ideas/notes/tasks/research
without leaving the manuscript. Name generation includes language/cultural
origin/gender/preferences. Metadata fields and schemas use compact usable
defaults with optional fields and progressively disclosed advanced settings;
see [#68](https://github.com/rdearman/WritersIDE/issues/68). Writing Progress
moves to Analysis; goals budgets/daily targets/deadlines/progress remain here;
challenges NaNo/custom;
Write or Die time/targets/difficulty/kamikaze. Version Control covers Git
status/diff/commit/history/branches/remotes; Automation manages and executes
workflows; optional local AI includes configuration/connection/privacy and is
not a core dependency. The author's 28 December B67 decision supersedes the
earlier #82/#123 release deferral for foundational plugin support. Plugin
management stays in Tools; executable plugin commands appear in one flat,
contextual Plugins menu only while a compatible plugin is enabled. AI
integration must use the same B67 host and grant mechanism.

Challenges and Write or Die open the applicable active session controls when
running. Dialogues offer start/pause/resume/finish, permitted breaks and
settings, progress/time and confirmed abandonment; respect difficulty and
break allowances. Menus must not silently suspend timers. No additional global
challenge shortcuts were approved.

## Help — Alt+H

Source: [Help approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7417362591).

| Key | Visible action | Direct shortcut |
|---|---|---|
| H | Context Help | F1 |
| T | Start/Resume Tutorial… | |
| U | User Guide… | |
| K | Keyboard Shortcut Reference… | |
| D | Diagnostics… | |
| A | About WIDE… | |
| / | Search All Commands… | Ctrl+P |

Tutorial includes restart and lesson selection; User Guide is searchable
offline; shortcut reference is generated from the effective contextual
keymap. Diagnostics covers logging controls, performance/system details and
bundle export; bundles exclude manuscript and private project data by default.
About includes version, commit, licence, dependencies and website. F1 becomes
context help; Dashboard remains accessible through View.

## Outline — Alt+U, contextual

Source: [Outline approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7417700356).

| Key | Visible action | Direct shortcut |
|---|---|---|
| S | New Section | Alt+Shift+Insert |
| C | New Chapter | Alt+Insert |
| N | New Scene | Insert |
| I | Insert Other Item… | |
| B | Insert Multiple Items… | |
| O | Open Item | Enter |
| R | Rename | Ctrl+R |
| E | Edit Metadata… | |
| T | Change Item Type… | |
| D | Duplicate Item | |
| X | Delete Item | Delete |
| M | Move To… | |
| U | Move Earlier | Shift+Up |
| L | Move Later | Shift+Down |
| P | Promote Item | Shift+Left |
| G | Demote Item | Shift+Right |
| A | Include/Exclude | Space |
| V | Set Status… | |
| H | Hoist Selected Item | |
| W | Widen Outline | |
| F | Filter Outline… | |
| K | Outline Columns… | |
| Y | Recover Deleted Items… | |
| J | Split or Merge… | |
| Q | Group or Ungroup… | Ctrl+G / Ctrl+Shift+G |
| Z | Outline Utilities… | |
| / | Search All Commands… | Ctrl+P |

Other items are Part, Document, Folder or Direct Prose Unit. Insert before,
after or as child subject to hierarchy; bulk insert accepts titles/type and
optional indentation. Open consolidates Write Selected Chapter. Conversion
and movement preserve stable IDs, content, metadata and relationships;
duplication optionally includes descendants; deletion is recoverable. Filters
include status, type, inclusion, text, tags and custom metadata. Columns have
configurable order/width/presets for title/type/status/inclusion, actual/
planned/publication counts, variance, synopsis and custom metadata.
Presentation never reorders the manuscript. Unified recovery displays type,
title, original location, deletion date and descendant count, with restoration
to the original or valid alternative location.

In both Outline and Scene Cards use Up/Down previous/next, Left collapse or
parent, Right expand or first child, Home/End first/last visible, PgUp/PgDn
screen navigation; Shift+Up/Down reorder, Shift+Left/Right promote/demote;
Enter open; Insert/Alt+Insert/Alt+Shift+Insert create scene/chapter/section;
Delete recoverable deletion, Ctrl+R rename, Space inclusion, Ctrl+Space toggle
selection membership, Ctrl+A select all visible and Esc clear selection or
return. Ctrl+Left/Right recursively collapse/expand; Ctrl+Shift+Left/Right
collapse/expand all; Ctrl+G group, Ctrl+Shift+G ungroup and Ctrl+D duplicate.
Ctrl+G remains Go to Line in the manuscript editor. Selected/current/included
states are visibly distinct, and batch actions operate on the selected set.
Split and merge/group are transactional, with the constraints and metadata
rules approved in [#89](https://github.com/rdearman/WritersIDE/issues/89#issuecomment-7419026742).
Outline Utilities contains repeat last move, title/synopsis from selection or
opening, reveal in Outline and expand to level.

## Research — Alt+S, contextual

Source: [Research approval](https://github.com/rdearman/WritersIDE/issues/31#issuecomment-7417741051).

| Key | Visible action | Direct shortcut |
|---|---|---|
| N | New Research Note… | |
| I | Import Reference… | |
| O | Open Reference… | |
| E | Edit Reference Properties… | |
| D | Remove Reference | |
| R | Recover Deleted References… | |
| H | Add Highlight | |
| A | Add Annotation… | |
| B | Add Bookmark | |
| T | Add Term… | |
| L | Link to Story Entity… | |
| F | Follow Link | |
| V | View Annotations… | |
| K | View Bookmarks… | |
| G | View Glossary… | |
| S | Search Research… | |
| / | Search All Commands… | Ctrl+P |

Support project-managed copies and external links without deleting external
originals on removal; PDF reference attachment is distinct from manuscript
import. Properties include title, author, source, URL, publication date, tags
and custom metadata. Removal is recoverable with unified restoration.
Highlights, annotations and bookmarks are stored separately from original
content, including read-only references. Links target characters, locations,
objects, scenes and other supported entities. Annotation management browses,
edits, deletes and jumps; bookmarks browse, rename, delete and jump; glossary
browses, searches, edits and cross-references. Research search covers content,
notes, annotations, metadata and glossary. No additional global shortcuts
were approved for Research.

Reference navigation uses arrows, Enter open, Ctrl+F search, F3/Shift+F3
next/previous, Ctrl+G line/page, Ctrl+C copy, Ctrl+Home/End boundaries,
PgUp/PgDn scroll, Alt+Left/Right history and Esc contextual return.
Ctrl+Alt+H highlights, Ctrl+Alt+M annotates (or comments on manuscript text),
and Ctrl+Enter follows the link at the caret. These are contextual; terminal
aliases and host interception need alternatives. Reference sources remain
unchanged.

## Table — Alt+A, contextual

Source: [#83 Table approval](https://github.com/rdearman/WritersIDE/issues/83#issuecomment-7418631764).
This flat menu appears only in table context. Its opener, commands and table
context are not yet registered in the current native keymap schema.

| Key | Visible action | Direct shortcut |
|---|---|---|
| I | Insert Row… | |
| C | Insert Column… | |
| R | Delete Row | |
| D | Delete Column | |
| M | Merge Cells | |
| S | Split Cell… | |
| H | Header Settings… | |
| P | Table Properties… | |
| L | Cell Alignment… | |
| W | Select Row | |
| O | Select Column | |
| T | Select Table | |
| X | Delete Table | |
| / | Search All Commands… | Ctrl+P |

Insertion offers before/after. Properties cover caption, numbering, style,
borders and dimensions. Tab/Shift+Tab moves cells; Tab at the last cell
appends a row. Arrows navigate cells outside edit, Enter edits/confirms, optional
F2 edits, Esc cancels edit or clears selection, Shift+Enter inserts a soft
break, Ctrl+Home/End selects first/last cell in grid navigation, and
Shift+arrows extends cell selection. Ctrl+A selects cell text in edit or the
whole table in grid navigation. Delete clears selected cells without altering
structure; deleting a selected whole table is one undoable operation with safe
confirmation as appropriate. Maintain editable semantic data and terminal
fallbacks; do not make an F-key mandatory.
