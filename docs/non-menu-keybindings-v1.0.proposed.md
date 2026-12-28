# Non-menu keybindings — v1.0 review inventory

**Review only; not an approved or active keymap.** This is an initial inventory,
not evidence that #83's keyboard coverage requirements are met. The approved
[menu design](menu-design-v1.0.md), the editable
[native proposal](default-keybindings-v1.0.proposed.toml) and the
[generated registry reference](default-keybindings-v1.0.md) remain separate.
No new shortcut below is authorised for activation by this document.
The [complete registry disposition table](#complete-registry-disposition-inventory)
follows the contextual tables; it includes menu and internal IDs so aliases and
coverage exclusions can be reconciled in one place.

The registry inventory below is exported from `command_registry()` and grouped
by `CommandAction` identity, with legacy palette targets distinguished.
Candidate mappings are *not* proof that the current command satisfies an
approved operation. Registered commands, including dialogue operations and
commands with arguments, are conservatively retained. The implicit-handler tables record
important operations absent from that registry extraction; they are not yet a
complete enumeration of every dialogue and handler. A registry entry or
declared shortcut does not establish that its dispatch succeeds or that the
requested action is complete.

Status notation: **approved** means the author approved the intended binding,
not that every terminal delivered it; **existing** is source-observed, not
necessarily approved or independently verified; **proposed** is review-only;
**none** means no proposed binding. "Register" means a distinct command ID and
context-sensitive dispatch are needed for custom binding; ordinary text-entry
controls must not be stolen from the focused editor or dialogue.

## Coverage accounting

| Measure | Current evidence |
|---|---|
| Registry | See generated disposition inventory and generated reference for current IDs and distinct dispatch identities; infrastructure and argument-taking actions are included, aliases grouped once. |
| Author-facing operations, total | **Not yet determined:** internal classification, implicit operations and equivalence to consolidated dialogues require further audit. 414 is not an author-facing denominator. |
| Directly represented by approved menus | See generated reference for candidate mapped visible rows; incomplete command registration and semantics prevent a verified count. |
| Outside approved menus | **Not yet determined:** dialogue operations, implicit handlers and aliases require full deduplication. The generated registry inventory conservatively includes all identities. |
| Existing working default shortcuts | **Not measured.** Declared defaults do not prove working dispatch; implicit handlers need a separate deduplicated audit. |
| Proposed additional shortcuts | See TOML and generated reference for explicit candidates and approved-but-unrepresentable targets; do not treat these as working routes. |
| Unassigned operations | See `None explicit` dispositions below; an exact author-facing total is not established. |
| Current and projected overall usable coverage | **Unknown; 80% remains an open requirement.** Generic command-palette access does not count. Proposed assignments do not count as working routes. |
| Working visible menu accessibility / author-facing custom bindability | **Unknown; both 100% objectives remain open.** See generated reference for specified rows and candidate TOML mappings, not working coverage. |
| Dialogue accessibility | **Not measured.** Modal controls and field precedence need systematic testing. |

This report deliberately does not convert registry identities into an
invented author-facing denominator or claim that a candidate binding works.
Coverage must eventually deduplicate individual dialogue and implicit actions,
separate direct menu entries from their constituent operations, classify
non-author commands, and verify actual dispatch and effects.

## Cross-context conflicts and precedence

- Approved Ctrl+Backslash pane prefix is unchanged; conventional terminals
  encode it as Ctrl+4/0x1C. Ctrl+/ can arrive as Ctrl+7/0x1F.
- Ctrl+I/Tab, Ctrl+H/Backspace, Ctrl+M/Enter and Ctrl+J/LF can be
  indistinguishable; Ctrl+Enter may equal Enter. Host terminals can intercept
  Ctrl+C/V, Ctrl+Shift+C/V, Ctrl+W, Alt arrows and Ctrl+PgUp/PgDn. Alpha 89
  recorded no Ctrl+V key event; this does not establish why.
- Current editor Ctrl+G toggles focus mode, conflicting with approved Go to
  Line. Current editor Ctrl+arrows adjust split ratios before normal editor
  handling, conflicting with approved word/paragraph navigation. Ctrl+W is
  proposed for Close Buffer but currently also has historical Close Project
  and editor delete-word paths. These require explicit context/precedence
  corrections, not silent reassignment.
- Current F1 opens Dashboard while approved F1 is Context Help; F3 can mean
  Cards or Find Next. F-keys must not be the only route. Shift+Insert remains
  available for terminal paste behavior and is no longer bound to chapter
  creation; Outline/Cards create chapters with Alt+Insert and sections with
  Alt+Shift+Insert. WordStar Ctrl+K sequences conflict with a proposed Standard
  cut-line or hyperlink chord; profile and context must decide.
- Native contexts are currently editor, navigation, dialog and menu, not
  distinct Outline/Cards/reference/table capabilities. Bare first-stroke keys
  and explicit unbinding are not expressible in the current schema. A
  proposed Alt-menu sequence requires a dispatcher bridge and must not bypass
  modal input. Inherited bindings, custom overrides and terminal aliases must
  be tested before activation.

## Manuscript navigation and selection

Source: `apps/terminal/src/main.rs`, `handle`, `move_external_reference_cursor`
and `handle_wordstar_editor_key`; see also the interaction design KEY-02/03/10.
These entries describe observed handlers, not a full production acceptance.

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register; `handle` | Move caret one grapheme/visual row | Manuscript editor | Left/Right/Up/Down | Preserve; approved conventional | Rendering/source mapping and pane-local cursor require regression | Handler exists; actual behaviour not universally verified |
| Register; `handle` | Move to line start/end | Manuscript editor | Home/End | Preserve; approved | Ctrl+Home/End must not collapse to ordinary Home/End | Handler exists |
| Register; `handle` | Scroll viewport | Manuscript editor | PgUp/PgDn | Preserve; approved | Current handler scrolls; cursor behaviour requires separate verification | Handler exists |
| Register | Move word left/right | Manuscript editor | Ctrl+arrows currently reach split-ratio handler | Ctrl+Left/Right; approved | Conflicts with editor split-ratio handler | Required navigation not yet established |
| Register | Move paragraph up/down | Manuscript editor | Ctrl+arrows currently reach split-ratio handler | Ctrl+Up/Down; approved | Conflicts with editor split-ratio handler | Required navigation not yet established |
| Register | Move to document start/end | Manuscript editor | Ctrl+Home/End not separately handled in cited editor branch | Ctrl+Home/End; approved | Modifier delivery varies; don't treat line Home/End as document movement | Requires verified dispatcher/handler |
| Register; `handle` | Extend selection while moving | Manuscript editor | Shift+arrows/Home/End | Preserve; approved | Shift modifiers vary by terminal; shared-pane selection stays local | Handler exists; broader combinations remain unverified |
| Register | Extend word, paragraph or document-boundary selection | Manuscript editor | No verified common binding | Shift+Ctrl+Left/Right, Shift+Ctrl+Up/Down, Shift+Ctrl+Home/End; approved extension of navigation | Modifier delivery and pane resizing conflicts; preserve grapheme/semantic boundaries | Requires registration and verified dispatcher/selection |
| `edit.select-word` | Select word at caret | Manuscript editor | No registered default | None | Needs a usable contextual route; distinct from Select All | Registered; effect/route needs verification |
| `edit.select-sentence` | Select sentence at caret | Manuscript editor | No registered default | None | Avoid collisions with Find Previous Shift+F3 | Registered; effect/route needs verification |
| `edit.select-paragraph` | Select paragraph at caret | Manuscript editor | No registered default | None | Preserve selection and paragraph boundaries | Registered; effect/route needs verification |
| Register; `move_external_reference_cursor` | Move and extend selection in read-only external text | External text pane | Arrows/Home/End/PgUp/PgDn, Ctrl+Left/Right/Home/End, Shift to select | Preserve; approved conventional interaction | Must not mutate source or route keys to another pane | Handler exists; transport and edge cases remain open |

## Text editing, deletion and clipboard

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register; `handle` | Insert text, line break, tab | Writable editor | Printable text, Enter, Tab | Preserve; approved | Ctrl+Enter may encode Enter; Tab belongs to editing here | Handler exists |
| Register; `handle` | Delete previous/next grapheme | Writable editor | Backspace/Delete | Preserve; approved | Ctrl+H/Backspace alias; Unicode and semantic boundaries | Handler exists |
| `edit.delete-word` | Delete word | Writable editor | Ctrl+Backspace declared | Ctrl+Backspace; proposed | Backspace encoding varies; direction and selection behaviour need verification | Registered; native proposal and end-to-end behaviour need verification |
| Register | Delete next word | Writable editor | No verified distinct default | Ctrl+Delete; proposed | Ctrl+Delete encoding varies; must not invoke backward deletion | Distinct registry action required |
| Register; `handle` | Delete previous word legacy path | Editor | Ctrl+W handler exists but may be intercepted | None | Conflicts with approved Close Buffer | Precedence and actual reachability need correction |
| Register | Cut current line without selection | Editor | No verified distinct default | None | Ctrl+K conflicts with #81 hyperlink intention | Distinct action and conflict resolution required |
| Register | Copy current line without selection | Editor | No verified distinct default | None | Ctrl+Shift+C is frequently intercepted or aliases Ctrl+C | Distinct action and fallback required |
| `edit.delete-sentence` | Delete sentence | Editor | No registered default | None | No arbitrary assignment | Registered; actual result and custom dispatch unverified |
| `edit.delete-paragraph` | Delete paragraph | Editor | No registered default | None | Preserve undo and paragraph boundaries | Registered; effect/route needs verification |
| `edit.uppercase`, `edit.lowercase`, `edit.title-case`; register sentence/invert | Case conversion | Editor | No registered defaults | Alt+C then U/L/T/S/I; approved | Requires prefix dispatch; document-language and semantic editing support remain incomplete | First three IDs support selection or word-at-caret and advance; sentence/invert and complete language-aware behavior remain open |
| `edit.copy-selection`, `edit.cut-selection`, `edit.paste-clipboard` | Copy/cut/paste selected content | Editor and applicable read-only views | Ctrl+C/X/V where delivered | Preserve; approved | Terminal interception, Ctrl+V absent in Alpha 89 log; preserve internal clipboard | Registered/handlers exist; semantic clipboard and full UAT remain open |
| Register | Underline, alignment, hyperlink and page break | Manuscript editor | No equivalent registered IDs verified | Ctrl+U, Ctrl+L/E/R/J, Ctrl+K, Ctrl+Enter; approved #81 targets | Ctrl+I=Tab, Ctrl+J=LF, Ctrl+Enter may equal Enter; require usable menu alternatives | Commands, insertion formatting state and contextual dispatch incomplete |

## Table editing and navigation

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register | Navigate next/previous cell | Editable semantic table | No verified handler | Tab/Shift+Tab; approved by #81 | Must not escape the table or steal dialogue focus | Native table grid and binding support remain open |
| Register | Edit cell / multiline content | Editable semantic table | No verified handler | Enter; F2 optional; Shift+Enter soft break; Esc cancels | Shift+Enter and Ctrl+Enter may alias; distinguish grid and edit modes | Required workflow not established |
| Register | Select/clear cells and navigate grid | Editable semantic table | No verified handler | Shift+arrows extend; Ctrl+Home/End first/last; Ctrl+A cell text or whole table; Delete clears cells or deletes selected table | Context determines Delete and Ctrl+A; confirmation and undo required | Required workflow not established |
| Register | Insert/delete row or column | Editable semantic table | No verified handler | Alt+A then I/C/R/D | Contextual menu and commands not registered; insertion offers before/after | Required workflow not established |
| Register | Resize/align/header/border, merge/split and select table structures | Editable semantic table | No verified handler | Alt+A then M/S/H/P/L/W/O/T/X | Portable alternatives, dialogue access, cell selection and undo required | Required workflow not established |

## Non-fiction objects, cross-references and generated content

[#84](https://github.com/rdearman/WritersIDE/issues/84) and
[#85](https://github.com/rdearman/WritersIDE/issues/85) are mandatory v1.0.
The new top-level Insert/Format/Publish rows are documented in the menu
specification; their internal actions below also need keyboard access and
custom binding. No shortcut or mnemonic is assigned here without review.

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register as needed | Create/edit/duplicate/delete figure, box, equation or rule | Semantic editor/object dialogue | No verified default | None | Contextual selection, undo and semantic source mapping | Existing semantic support is partial; interactive workflow open |
| Register as needed | Replace figure image | Selected figure | No verified default | None | Preserve object identity, references and alt text | Not verified |
| Register as needed | Edit caption, alt text and list inclusion | Object properties | No verified default | None | Accessible fields and safe cancellation | Not verified |
| Register as needed | Set dimensions, alignment, border, padding, background, placement and wrapping | Object properties | No verified default | None | Property applicability and format limitations need explicit feedback | Not verified |
| Register as needed | Create/edit/reuse named box and object styles | Object/style dialogue | No verified default | None | v1.0 named styles are distinct from deferred extensible object types | Not verified |
| Register as needed | Configure numbering, override and renumber objects | Object/numbering dialogue | No verified default | None | Stable cross-references must survive renumbering | Not verified |
| Register as needed | Mark index entry, subentry and alternate term | Editor/index dialogue | No verified default | None | Selection must be preserved; no arbitrary chord | Not verified |
| Register as needed | Insert/edit cross-reference to supported target | Editor/reference dialogue | No verified default | None | Detect missing or excluded targets; stable identity | Not verified |
| Register as needed | Configure/regenerate TOC, index and figure/table lists | Generated-content dialogue/Publish | No verified default | None | Resolve pages and links per output/profile; no stale static text | Not verified |
| Register as needed | Insert/edit footnote or endnote | Editor/note dialogue | No verified default | None | Preserve semantics, numbering and output links | Existing footnote parsing does not establish full workflow |

### Required object and publication operations: registry reconciliation

These are separate author operations, not invented registry IDs. **Required
new command** means the reviewed registry export does not identify a
corresponding complete operation; an existing lower-level service may still
be reusable. Named operations may share a dialogue, but that does not make
them individually custom-bindable today.

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Required new command | Create figure | Insert / semantic editor | None identified | Alt+I, P; approved | Image placeholder and menu bridge required | Missing registered figure workflow |
| Required new command | Edit figure | Selected figure | None identified | None | Object selection and dialogue focus required | Missing registered figure workflow |
| Required new command | Duplicate figure | Selected figure | None identified | None | New identity; one undoable operation | Missing registered figure workflow |
| Required new command | Delete figure | Selected figure | None identified | None | Preserve references, undo and recovery | Missing registered figure workflow |
| Required new command | Replace figure image | Selected figure | None identified | None | Preserve stable figure identity and metadata | Missing registered figure workflow |
| Required new command | Create/edit/duplicate/delete text box | Selected container | None identified | None | Reusable keyboard-accessible properties and undo | No matching registered semantic box action identified |
| Required new command | Create/edit/duplicate/delete custom box | Selected container | None identified | None | Reusable named container style; not a plugin object | No matching registered semantic box action identified |
| Required new command | Create/edit/duplicate/delete equation | Selected equation | None identified | None | Inline/display LaTeX; no visual editor required | No matching registered equation action identified |
| Required new command | Create/edit/duplicate/delete horizontal or vertical rule | Selected rule | None identified | None | Preserve distinction between horizontal rule and vertical decoration | Markdown horizontal-rule parsing exists; no complete registered object workflow identified |
| Required new command | Insert/edit table | Semantic editor | None identified | None | Tab/Shift+Tab context; no mandatory mouse | Markdown table parsing and simple RTF extraction exist; editable grid workflow open |
| Required new command | Insert/delete table row | Table grid | None identified | None | Undo and row selection must remain local | No matching registered action identified |
| Required new command | Insert/delete table column | Table grid | None identified | None | Undo and cell content preservation required | No matching registered action identified |
| Required new command | Configure table headers, alignment and borders | Table grid/properties | None identified | None | Terminal width and format support must be diagnosed | No matching registered action identified |
| Required new command | Configure object caption and visibility | Object properties | None identified | None | Caption text/visibility, numbering/visibility and list inclusion are independent; profile defaults and per-object overrides | No matching registered action identified |
| Required new command | Configure object alt text | Object properties | None identified | None | Accessible keyboard field; distinguish decorative objects as applicable | No matching registered action identified |
| Required new command | Configure object dimensions and alignment | Object properties | None identified | None | Preserve source dimensions; support format-specific limitations | No matching registered action identified |
| Required new command | Configure object borders, padding and background | Object properties | None identified | None | Explicit diagnostics where output cannot represent properties | No matching registered action identified |
| Required new command | Configure object positioning and text wrapping | Object properties | None identified | None | No arbitrary graphical page positioning required in v1.0 | No matching registered action identified |
| Required new command | Set object list inclusion | Object properties / publication | None identified | None | Profile-specific generated lists | No matching registered action identified |
| Required new command | Create/edit/rename reusable box or object style | Style dialogue | None identified | None | Preserve named styles without implementing extensible object plugins | No matching registered action identified |
| Required new command | Set object numbering scheme and scope | Numbering dialogue | None identified | None | Document/chapter/section scopes and stable references | No matching registered action identified |
| Required new command | Override object number | Object properties | None identified | None | Confirm conflicts and preserve cross-references | No matching registered action identified |
| Required new command | Renumber objects and update references | Publication / editor | None identified | None | Must remain undoable where editing stored state; explicit diagnostics | No matching registered action identified |
| Required new command | Mark index entry with subentry/alternate term | Manuscript selection | None identified | None | Do not conflate research terms with publication index entries | No matching registered publication-index action identified |
| Required new command | Edit/remove index entry | Manuscript/index dialogue | None identified | None | Stable marks and undo required | No matching registered publication-index action identified |
| Required new command | Insert/edit/remove semantic cross-reference | Manuscript/reference dialogue | None identified | None | Distinguish story links from publication references; diagnose excluded targets | `link.create` exists for story entities, not the complete publication cross-reference operation |
| Required new command | Configure hierarchy/heading TOC | Publication settings | None identified | None | Honour profile inclusion and pagination | No matching registered generated-TOC action identified |
| Required new command | Configure alphabetical index | Publication settings | None identified | None | Preserve subentries and alternate terms | No matching registered publication-index action identified |
| Required new command | Configure figure/table lists | Publication settings | None identified | None | Use semantic captions and profile inclusion | No matching registered generated-list action identified |
| Required new command | Regenerate references and generated content | Publication/editor | None identified | None | Resolve page numbers for paginated output and links for EPUB/HTML | No matching registered regeneration action identified |
| Required new command | Insert/edit/remove footnote | Editor/note dialogue | None identified | None | Preserve note identity, numbering and links | Markdown footnote parsing exists; complete registered editing workflow not identified |
| Required new command | Insert/edit/remove endnote | Editor/note dialogue | None identified | None | Output-specific numbering and reference diagnostics | Complete registered editing workflow not identified |

Existing registry actions relevant but **not substitutes** for the missing
features include `link.create` (story-entity link), `research.term` and
`reading.list-terms` (reference terminology), `edit.bookmark-save`,
`edit.bookmark-list` and `edit.bookmark-jump` (passage bookmarks), and
`object.create` (story object for mention detection). Their actual registry
rows are listed below where they are not candidate direct menu entries.
They do not establish publication indexing, cross-references or semantic
graphical objects.

## Outline navigation, expansion and Scene Cards

Source: `handle`, `move_outline_horizontal` and outline command dispatch in
`apps/terminal/src/main.rs`. Structural shortcuts are also visible in the
approved Outline menu and are not counted twice.

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register; `handle` | Select previous/next outline item | Outline | Up/Down; also k/j | Up/Down approved | Plain j/k must not affect prose or dialogues | Handler exists |
| Register; `move_outline_horizontal` | Collapse/expand or navigate hierarchy | Outline | Left/Right | Preserve; approved | Distinguish Shift+Left/Right promote/demote | Handler exists |
| Register; `handle` | Toggle multiple selection membership | Outline/Cards | Ctrl+Space in Outline | Ctrl+Space; approved | Ctrl+Space may encode NUL or be intercepted; Cards parity needed | Handler exists in Outline; complete parity unverified |
| Register; `handle` | Switch Included/Excluded collection | Scene Cards | Tab | None | Contextual Tab must not interfere with dialogue/editor navigation | Handler exists |
| Register; `handle` | Move selected scene card | Scene Cards | Left/Right and Ctrl+Up/Down paths | None | Existing card semantics and interaction with approved structural shortcuts need review | Handler exists; no new approval |
| Register; `handle` | Select previous/next card | Scene Cards | Up/Down | Preserve conventional navigation | Card/chapter selection and viewport behaviour need testing | Handler exists |
| Register; `handle` | Select multiple cards | Scene Cards | Shift+Space | None | Shift+Space often indistinguishable from Space | Handler exists; delivery unverified |
| Register; `handle` | Open move-scene dialogue | Scene Cards | M | None | Context-only; approved Outline Move To is separate | Handler exists; consistency unverified |
| Register | Select all, clear selection, group/ungroup, duplicate | Outline/Cards | No verified common binding | Ctrl+A, Esc, Ctrl+G, Ctrl+Shift+G, Ctrl+D; approved | Ctrl+G reserved; Ctrl+Shift may collapse to Ctrl; editor Ctrl+G is Go to Line | Requires shared contextual dispatcher and safe structural actions |
| Register | Recursively expand/collapse branch or entire outline | Outline/Cards | Local Left/Right handler | Ctrl+Right/Left branch; Ctrl+Shift+Right/Left all; approved | Ctrl+arrows currently resize panes in editor; modifiers may be lost | Requires registration and verified parity |

## Multi-cursor, bookmarks and markers

Further multi-cursor development is deferred to v1.1. Existing working commands
remain custom-bindable without default shortcuts or visible menu entries; they
are not a v1.0 completeness gate.

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `edit.cursor-add`, `edit.cursor-clear` | Add/clear extra editing cursors | Editor | No registered default | None | Pane-local cursors; require discoverable keyboard controls and safe rebasing | Registered; argument-taking workflow and UAT open |
| `edit.multi-insert`, `edit.multi-replace`, `edit.multi-replace-matches` | Multi-cursor insert/replace | Editor | No registered default | None | Some commands require arguments; not necessarily an interactive author dialogue | Registered; accessible workflow unverified |
| `edit.bookmark-save`, `edit.bookmark-list`, `edit.bookmark-jump` | Save/list/jump named passage bookmark | Manuscript | No registered default | None | Named marker semantics and persistence need verification | Registered; approved numbered management remains incomplete |
| Register | Jump numbered bookmark 0–9 | Navigate menu / project | No verified default | Alt+N, digit; approved | Menu dispatcher must distinguish digit from row mnemonic | Requires individually bindable commands and dispatcher work |
| Register | Set/replace numbered bookmarks | Bookmarks dialogue | No verified default | Digit 0–9; approved | Uses originating manuscript caret; confirm replacement and preserve identity | Requires dialogue and command registration |
| Register | Add/rename/delete/jump named or numbered bookmarks | Bookmarks dialogue | No verified default | A/R/D/Enter; Esc closes; approved | Track edits/moves and orphaned targets; update history | Requires unified author-facing system |
| `edit.mark-set`, `edit.mark-clear`, `edit.mark-list`, `edit.mark-jump` | Set/clear/list/jump temporary marks | Manuscript | No registered default | None | Separate from persistent bookmarks | Registered; route/effects unverified |

## Pane and buffer operations

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register; `handle_window_prefix_key` | Focus numbered pane 1–4 | Any non-modal workspace | Ctrl+Backslash, 1–4 | Preserve; approved | Ctrl+Backslash aliases Ctrl+4 on legacy terminals | Handler exists; custom-binding schema for individual suffixes incomplete |
| `window.next`, `window.previous` | Cycle pane focus | Window prefix | Ctrl+Backslash, Tab/Shift+Tab | Preserve; approved | Shift+Tab transport varies | Registered/prefix handler exists |
| `window.split-top-bottom`, `window.split-side-by-side` | Split pane | Window prefix | Ctrl+Backslash, H/V | Preserve; approved | Ensure author pane/buffer ownership unchanged | Registered/prefix handler exists |
| `window.close`, `window.maximize` | Close pane / maximise or restore | Window prefix | Ctrl+Backslash, X/M | Preserve; approved | Close pane must not implicitly close a buffer | Registered/prefix handler exists; full pane acceptance open |
| Register; `handle_window_prefix_key` | Layout picker, help, cancel | Window prefix | Ctrl+Backslash, P/?/Esc | Preserve; approved | Bare suffixes need dedicated schema support for individual custom bindings | Handler exists |
| `window.grow`, `window.shrink`; register swap/link dialogue | Swap, grow/reduce, choose linked/pinned/independent | Window prefix | Ctrl+Backslash then G/R resize | Ctrl+Backslash then S/G/R/L; approved | Built-in prefix consumes first chord; swap requires selection | G/R implemented and unit-tested; S/L dialogues remain open; terminal delivery needs UAT |
| Register; `handle` | Adjust split ratios | Editor | Ctrl+arrows | None | Conflicts with approved word/paragraph navigation; code updates legacy ratio fields | Handler exists; effective pane geometry and safe replacement need verification |

## Dialogue-specific controls

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register; individual modal handlers | Activate/confirm | Dialogues, pickers, lists | Enter in many handlers | Preserve; approved | Ctrl+M/Enter alias; never make F-key mandatory | Cross-dialogue consistency audit incomplete |
| Register; individual modal handlers | Cancel/return | Dialogues, pickers, lists | Esc in many handlers | Preserve; approved | Esc/Alt sequence ambiguity; cancellation must preserve data and focus | Cross-dialogue consistency audit incomplete |
| Register; individual modal handlers | Next/previous control | Dialogues | Tab/Shift+Tab in many handlers | Preserve; approved | Ctrl+I aliases Tab; Shift+Tab varies | Cross-dialogue consistency audit incomplete |
| Register; individual modal handlers | Navigate choices / toggle | Dialogues | Arrows/Space in many handlers | Preserve; approved | Do not capture text-field input | Cross-dialogue consistency audit incomplete |
| Register; individual modal handlers | Select/copy/cut/paste and undo/redo within field | Dialogue text fields | Handler-dependent | Ctrl+A/C/X/V/Z/Y; approved contextual | Ctrl+V host interception; global shortcuts and Ctrl+H alias must not preempt field editing | Cross-dialogue binding and dispatch audit incomplete |
| Register; individual modal handlers | Activate underlined control / contextual help / incremental list search | Dialogue | Handler-dependent | Alt+mnemonic, F1 with non-F-key alternative, typing outside fields; approved | Alt may be encoded as Esc prefix; don't consume text entry | Cross-dialogue keyboard access and validation remain open |
| Register; `handle` | Select proofreading finding / apply / ignore | Proofreading pane | Up/Down; A apply; I ignore | None | Must remain focused and keep original document identity | Existing partial workflow; approved full checker remains open |

## Writing challenges and Write or Die

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `challenge.start`, `challenge.finish`, `challenge.idle` | Start, finish and set inactivity threshold | Challenge | No registered defaults | None | Argument-taking controls require a real keyboard-accessible dialogue | Registered; full author workflow and side effects unverified |
| Register | Start/pause/resume/finish, breaks, settings, progress/time and confirmed abandonment | Challenge / Write or Die | No verified direct binding | Alt+T,C / Alt+T,D open active or new session controls; no additional global shortcut | Menus must not suspend timers; respect break/difficulty rules | Full dialogue and session behavior remain open |

## Research and reference navigation

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register; `handle` | Focus library list / reading text | Reference library | H / L | None | Unmodified letters are contextual, not safe global shortcuts | Handler exists |
| Register; `handle` | Navigate list / scroll reference | Reference library | Up/Down or K/J; PgUp/PgDn in reading | None | Focus changes meaning; do not edit external originals | Handler exists |
| Register; `handle` | Open selected reference / save checkpoint | Reference library | Enter, depending on focus | None | Context determines action | Handler exists |
| Register; `handle` | Mark reading selection start | Reference text | V | None | Context-only; selection and annotations must preserve source | Handler exists |
| Register; `handle` | Mark line selection in read-only pane | Non-editable reference pane | V then navigation; Ctrl+C copies | None | Ctrl+C interception and pane-local focus | Handler exists; broad clipboard UAT remains open |
| `research.highlight`, `research.annotation`, `research.follow-link` (related) | Highlight, annotate, follow link at caret | Reference selection | No verified default | Ctrl+Alt+H / Ctrl+Alt+M / Ctrl+Enter; approved contextual | Ctrl+Enter may equal Enter; Ctrl+Alt may be intercepted; registry targets currently require arguments | Requires focused selection/link dispatch, fallback and non-destructive source handling |
| Register | Search, navigate and return in references | Reference | Current routes vary | Ctrl+F, F3/Shift+F3, Ctrl+G, Ctrl+Home/End, PgUp/PgDn, Alt+Left/Right, Esc; approved contextual | F3 and Ctrl+G reserved; history currently manuscript-specific; host handling varies | Full reference parity and custom binding unverified |

## Scrivener comparison follow-up: additional operations (#88–#93)

These are requirement-level gaps, not additional counted registry identities.
Where a related ID exists it is named explicitly, but its existence does not
establish equivalence. **None** is an unassigned review proposal, not a
statement that a shortcut has been approved. The final #83 amendment approves
the menu mnemonics in the consolidated design; current and projected coverage
remain unknown.

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `assembly.edit` (different workflow); register continuous view | Open/edit chapter, section, book or selected items continuously | Outline/editor | No verified continuous-view binding | Enter on applicable outline item; approved | Shared-buffer identity, boundary-aware selections and contextual dispatch needed | Assembly draft is a separate scene snapshot, not #88; continuous view missing |
| Register | Search, proofread, select and undo across document boundaries | Continuous editor | None verified | None | Preserve pane state and per-document identity/revisions; avoid partial or destructive edits | Requires composite editor and transaction/recovery design |
| Register | Split document at caret or selected title; merge selected documents | Editor/Outline | None verified | None | Metadata/reference remapping, semantic formatting, undo and recovery | Full author workflow not established |
| Register | Group/ungroup selected documents | Outline | None verified | None | Do not reorder or lose children, links or metadata | Full workflow not established |
| `outline.move-up`, `outline.move-down` (related); register repeat | Repeat last structural move | Outline | Move: Shift+Up/Down; repeat: none verified | None for repeat | Respect selected type, scope and hierarchy | Individual move exists; repeat unverified |
| Register | Generate synopsis from selection/opening; set title from selection | Editor/Outline | None verified | None | Preserve Unicode, target identity and explicit replacement consent | Full workflow not established |
| `move_outline_horizontal` (partial handler); register branch actions | Expand/collapse branch, all or to level; reveal current document | Outline/editor | Left/Right for local collapse/expand; other actions none verified | Preserve existing approved local navigation; none for additions | Do not confuse navigation with Shift+Left/Right structural moves | Local collapse exists; full actions and keyboard access not established |
| `search.saved-query`, `search.save-query` (partial); register collection actions | Create/manage manual and dynamic collections | Outline/Search | No verified default | None | Collection order must not alter manuscript order | Deferred to v1.1 (#90); saved searches and filters remain v1.0 |
| `project.template-save`, `story-template-list`, `story-template-import` (related); register individual templates | Create/manage/apply individual document templates | New document | No verified default | None | Distinguish project and existing character/location templates | Individual document templates deferred to v1.1 (#98) |
| `link.create`, `link.delete`, `link.outgoing` (related) | Manage document-specific manuscript, research and external-reference associations | Editor/Research | No verified default | None | Removing associations must not delete sources | Typed story links exist; full association workflow not established |
| Register | Complete document titles and character names | Editor/dialogues | None verified | None | Tab conflicts with indentation and dialogue focus | Deferred to v1.1 (#98) |
| `search.find-panel`, `search.replace-panel` (related); register formatting actions | Find/preview/replace semantic formatting; copy/paste formatting only | Editor | Ctrl+F/Ctrl+H for related text search, subject to terminal aliases | None for formatting actions | Ctrl+H may arrive as Backspace; preserve undo and scope | Text search exists; semantic property search and formatting clipboard not established |
| Register | Typewriter scrolling and active-line position | Editor pane/display settings | None verified | None | Pane-local settings, wrapping and resize | Deferred to v1.1 (#99) |
| Register / Special Character dialogue | Insert non-breaking space or soft line break | Editor | No verified dedicated binding | Ctrl+Shift+Space / Shift+Enter; approved | Terminal key combinations may alias ordinary whitespace; Special Character fallback | Required explicit insertion workflows not established |
| Register | Insert publication fields and profile-conditional content | Editor/Insert | None verified | Alt+I, U / Alt+I, A; approved | Semantic identity and target diagnostics; no source mutation during compile | Limited compile-time Scrivener placeholder resolution exists; advanced expressions deferred to #100 |
| Register | Manage named profile-specific compile replacement rules | Publish | None verified | Alt+P, T; approved | Deterministic ordering and profile isolation; no source mutation | Full workflow not established |
| Register | Print or generate printable current document/selection | Editor/Publish | None verified | Alt+F, L; approved | External print availability and selection scope require explicit handling | Full workflow not established |

## Optional legacy WordStar mappings

The [author's later decision](https://github.com/rdearman/WritersIDE/issues/83#issuecomment-7418867752)
removes mandatory bundled WordStar compatibility/emulation and dedicated parity
testing. Existing mappings may remain optional if maintenance-free; none below
is a Standard-profile proposal. Configurable loadable user profiles remain
mandatory. Source: `handle_wordstar_editor_key`; global bindings take
precedence. A comma denotes sequential chords.

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register; WordStar handler | Move up/right | WordStar editor | Ctrl+E / Ctrl+D | None | Ctrl+D is Standard Duplicate; profile precedence differs | Optional existing handler |
| Register; WordStar handler | Scroll page up/down | WordStar editor | Ctrl+R / Ctrl+C | None | Ctrl+C is global Copy | Optional existing handler; reachability uncertain |
| Register; WordStar handler | Move to line start/end | WordStar editor | Ctrl+Q, Ctrl+S / Ctrl+D | None | Ctrl+Q Quit and Ctrl+S Save can intercept | Optional existing handler; reachability uncertain |
| Register; WordStar handler | Move to document start/end | WordStar editor | Ctrl+Q, Ctrl+R / Ctrl+C | None | Ctrl+Q Quit and Ctrl+C Copy precedence | Optional existing handler; reachability uncertain |
| Register; WordStar handler | Mark block start/end | WordStar editor | Ctrl+K, Ctrl+B / Ctrl+K | None | Ctrl+K conflicts with Standard hyperlink intention | Optional existing handler |
| Register; WordStar handler | Copy/delete marked block | WordStar editor | Ctrl+K, Ctrl+C / Ctrl+Y | None | Ctrl+C/Y global operations and interception | Optional existing handler; reachability uncertain |
| Register; WordStar handler | Cancel pending sequence | WordStar editor | Esc | None | Modal precedence varies | Optional existing handler |

## Analysis and metadata amendments

The approved permanent Analysis menu uses Alt+Y and includes fiction and
non-fiction report variants plus terminology and research coverage (#102).
Reports need pane-local arrow navigation, Enter drill-down, Tab/Shift+Tab,
Ctrl+F, Esc, Home/End and PgUp/PgDn. Tools F/H opens Metadata Fields/Schemas
(#68). These routes and report actions are not yet registered or verified;
do not count them as working default coverage. The proposed map remains
inactive pending author approval.

## Complete registry disposition inventory

Generated from `command_registry()` and the review-only TOML. Each row represents one distinct dispatch identity; IDs sharing an identity are shown together. The category is a registry label, not a proven runtime context. A declared or proposed binding does not prove accessibility or functional equivalence. “Custom-bindable” below means the native validator accepts the registered ID; actual dispatch, scope, argument forms and side effects still need verification. Missing required operations are listed in the contextual tables above and the generated reference; they cannot be bound until registered. Multi-cursor development is deferred, not ordinary selection or find/replace. Generic command search is infrastructure, not a shortcut for other commands.

Regenerate this section with `cargo test --offline -p writers-ide-terminal --bin writers-ide-terminal keymap_proposal::regenerate_disposition_inventory -- --ignored --exact`. Validate both generated documents with `keymap_proposal::proposal_and_reference_are_valid`.

### Analysis

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `chronology.deadline` | Add or Edit Story Deadline | Analysis | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `view.analytics`, `writing.stats` | Analytics | Analysis | F9 (declared/inherited; reachability unverified) | Alt+Y, g (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `chronology.settings` | Chronology Settings | Analysis | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `scene.edit-time` | Edit Scene Chronology | Analysis | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.export` | Export Report… | Analysis | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `menu.analysis` | Open Analysis Menu | Analysis | None declared; implicit handlers unreviewed | Alt+Y (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `chronology.active-deadline` | Set Active Story Deadline | Analysis | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `chronology.story-start` | Set Story Start Date and Time | Analysis | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |

### Buffer

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `window.close-buffer` | Close Buffer | Buffer | None declared; implicit handlers unreviewed | Ctrl+W (global); Alt+B, c (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `window.close-buffer-and-pane` | Close Buffer and Pane | Buffer | None declared; implicit handlers unreviewed | Alt+B, x (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `buffer.new-scratch` | New Scratch Buffer | Buffer | None declared; implicit handlers unreviewed | Alt+B, t (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `window.next-buffer` | Next Buffer | Buffer | None declared; implicit handlers unreviewed | Ctrl+PageDown (global); Alt+B, n (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `menu.buffer` | Open Buffer Menu | Buffer | None declared; implicit handlers unreviewed | Alt+B (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `window.previous-buffer` | Previous Buffer | Buffer | None declared; implicit handlers unreviewed | Ctrl+PageUp (global); Alt+B, p (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `buffer.save` | Save Buffer | Buffer | None declared; implicit handlers unreviewed | Alt+B, s (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `buffer.save-as` | Save Buffer As… | Buffer | None declared; implicit handlers unreviewed | Alt+B, a (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `window.switch-buffer`, `window.list-buffers` | Switch Buffer… | Buffer | None declared; implicit handlers unreviewed | Alt+B, b (menu); Alt+B, l (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |

### Edit

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `review.docx` | Accept or Reject DOCX Revisions | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.cursor-add` | Add Multi-cursor | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable; further multi-cursor work deferred | Existing behavior only; no default or visible entry |
| `document.convert-heading` | Change Outline Type… | Edit | None declared; implicit handlers unreviewed | Alt+U, t (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `edit.cursor-clear` | Clear Multi-cursors | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable; further multi-cursor work deferred | Existing behavior only; no default or visible entry |
| `edit.copy-selection` | Copy Selection | Edit | None declared; implicit handlers unreviewed | Ctrl+C (global); Alt+E, c (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `edit.cut-selection` | Cut Selection | Edit | None declared; implicit handlers unreviewed | Ctrl+X (global); Alt+E, t (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `edit.yank-pop` | Cycle Previous Yank | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.macro-define` | Define Edit Macro | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.delete-paragraph` | Delete Paragraph | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.delete-selection` | Delete Selection | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.delete-sentence` | Delete Sentence | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.delete-word` | Delete Word | Edit | Ctrl+Backspace (declared/inherited; reachability unverified) | Ctrl+Backspace (editor) | Direct default candidate | Precedence, terminal delivery and actual effects require verification |
| `edit.duplicate-selection` | Duplicate Selection or Paragraph | Edit | None declared; implicit handlers unreviewed | Ctrl+D (editor); Alt+E, d (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `assembly.edit` | Edit Assembly Scenes | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `search.find-next` | Find Next | Edit | F3 (declared/inherited; reachability unverified) | Alt+E, n (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `search.find-previous` | Find Previous | Edit | Shift+F3 (declared/inherited; reachability unverified) | Alt+E, b (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `search.replace-panel` | Find and Replace | Edit | None declared; implicit handlers unreviewed | Ctrl+H (global); Alt+E, f (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `search.find-panel` | Find in Manuscript | Edit | None declared; implicit handlers unreviewed | Ctrl+F (global) | Direct default candidate | Precedence, terminal delivery and actual effects require verification |
| `edit.document-start` | Go to Document Beginning | Edit | Ctrl+Home (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.document-end` | Go to Document End | Edit | Ctrl+End (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.register-insert` | Insert Editor Register | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.kill-ring-insert` | Insert Kill Ring Entry | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `review.inspect` | Inspect DOCX Review Markup | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.join-paragraphs` | Join Adjacent Paragraphs | Edit | None declared; implicit handlers unreviewed | Alt+E, j (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `assembly.drafts` | List Assembly Drafts | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `command-macro.list` | List Command Sequences | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.kill-ring-list` | List Kill Ring | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `anchor.list` | List Passage Anchors | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `review.merge` | Merge Editorial Revision | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.multi-insert` | Multi-cursor Insert | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable; further multi-cursor work deferred | Existing behavior only; no default or visible entry |
| `menu.edit` | Open Edit Menu | Edit | None declared; implicit handlers unreviewed | Alt+E (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `edit.paste-clipboard` | Paste | Edit | None declared; implicit handlers unreviewed | Ctrl+V (global); Alt+E, p (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `edit.macro-preview` | Preview Named Edit Macro | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `language.typography-preview` | Preview Typography Suggestions | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `anchor.move` | Reattach Passage Anchor | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `command-macro.record` | Record Command Sequence | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.macro-record` | Record Edit Macro | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.redo` | Redo | Edit | Ctrl+Shift+Z; Ctrl+Y (declared/inherited; reachability unverified) | Alt+E, r (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `edit.multi-replace-matches` | Replace All Active-Buffer Matches | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.multi-replace` | Replace Multiple Selections | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable; further multi-cursor work deferred | Existing behavior only; no default or visible entry |
| `review.resolve` | Resolve Editorial Conflicts | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `comment.state` | Resolve or Reopen Comment | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `assembly.resume` | Resume Assembly Draft | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.register-rotate` | Rotate Editor Registers | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `command-macro.run` | Run Command Sequence | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.macro` | Run Edit Macro | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.macro-run` | Run Named Edit Macro | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.register-save` | Save Editor Register | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.select-all` | Select All | Edit | None declared; implicit handlers unreviewed | Ctrl+A (global); Alt+E, l (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `edit.select-paragraph` | Select Paragraph | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.select-sentence` | Select Sentence | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.select-word` | Select Word | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `document.split-at-caret` | Split Document at Caret or Selection… | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `command-macro.stop` | Stop Command Recording | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.macro-stop` | Stop Macro Recording | Edit | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.undo` | Undo | Edit | Ctrl+Z (declared/inherited; reachability unverified) | Alt+E, u (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |

### File

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `series.add-current` | Add Current Book to Series | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `file.backup-preferences` | Automatic Backup Preferences… | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.backup-archive` | Back Up Project… | File | None declared; implicit handlers unreviewed | Alt+F, b (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `file.backup-status` | Backup Status… | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.book-type` | Book Type… | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.close-reference` | Close External Reference | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.close-project` | Close Project | File | None declared; implicit handlers unreviewed | Ctrl+Shift+W (global); Alt+F, c (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `series.create` | Create Series | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `file.export-current-scene` | Export Current Scene… | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.export-manuscript-markdown` | Export Manuscript as Markdown… | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.import-document` | Import Document… | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `series.import-scrivener` | Import Scrivener Book into Series | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `file.import-scrivener` | Import Scrivener as New Project… | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.import-scrivener-current` | Import Scrivener into Current Project… | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `story-profile-import` | Import Story Bible Profile | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `story-template-import` | Import Story Bible Template | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `series.new-book` | New Book in Series | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `file.new-external-text` | New External Text File… | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.new-project` | New Project | File | None declared; implicit handlers unreviewed | Ctrl+N (global); Alt+F, n (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `menu.file` | Open File Menu | File | None declared; implicit handlers unreviewed | Alt+F (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `file.open-project` | Open Project | File | None declared; implicit handlers unreviewed | Ctrl+O (global); Alt+F, o (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `series.open` | Open Series Books | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.open-text` | Open Text File… | File | None declared; implicit handlers unreviewed | Alt+F, t (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `file.quit` | Quit | File | None declared; implicit handlers unreviewed | Ctrl+Q (global); Alt+F, q (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `series.references` | Read Series References | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.recent-projects` | Recent Projects | File | None declared; implicit handlers unreviewed | Alt+F, r (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `series.remove-selected-book` | Remove Selected Book from Series… | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.restore-backup` | Restore Project Backup… | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `series.restore-selected-book` | Restore Selected Book to Series | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `file.save` | Save Project | File | Ctrl+S (declared/inherited; reachability unverified) | Alt+F, v (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `file.save-as` | Save Project As… | File | None declared; implicit handlers unreviewed | Ctrl+Shift+S (global); Alt+F, a (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `series.select` | Select Series | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `series.removed-books` | Show Removed Books | File | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |

### Format

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `edit.block-quote-selection` | Block Quote Selection | Format | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.bold-selection` | Bold Selection | Format | None declared; implicit handlers unreviewed | Ctrl+B (editor); Alt+O, b (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `edit.indent` | Indent Paragraph | Format | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.italic-selection` | Italic Selection | Format | None declared; implicit handlers unreviewed | Ctrl+I (editor); Alt+O, i (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `menu.format` | Open Format Menu | Format | None declared; implicit handlers unreviewed | Alt+O (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `edit.strikethrough-selection` | Strikethrough Selection | Format | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.title-case` | Title Case | Format | None declared; implicit handlers unreviewed | Alt+C, t (editor) | Direct default candidate | Document-language and semantic editing support remain incomplete |
| `edit.uppercase` | UPPERCASE | Format | None declared; implicit handlers unreviewed | Alt+C, u (editor) | Direct default candidate | Document-language and semantic editing support remain incomplete |
| `edit.underline-selection` | Underline Selection | Format | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.unindent` | Unindent Paragraph | Format | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.reflow-paragraph` | Unwrap Paragraph | Format | None declared; implicit handlers unreviewed | Alt+O, r (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `edit.lowercase` | lowercase | Format | None declared; implicit handlers unreviewed | Alt+C, l (editor) | Direct default candidate | Document-language and semantic editing support remain incomplete |

### Help

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `help.context` | Context Help | Help | None declared; implicit handlers unreviewed | Alt+H, h (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `menu.help` | Open Help Menu | Help | None declared; implicit handlers unreviewed | Alt+H (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `help.restart-tutorial` | Restart Tutorial | Help | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `help.resume-tutorial` | Resume Tutorial | Help | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `help.show-welcome` | Show Welcome | Help | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |

### Insert

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `link.create` | Create Story Link | Insert | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.text-expand` | Expand Abbreviation | Insert | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `link.broken` | Find Broken Links | Insert | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.insert-date` | Insert Date | Insert | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.insert-date-time` | Insert Date and Time | Insert | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.insert-file` | Insert File… | Insert | None declared; implicit handlers unreviewed | Alt+I, f (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `edit.snippet-insert` | Insert Snippet… | Insert | None declared; implicit handlers unreviewed | Alt+I, s (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `edit.insert-time` | Insert Time | Insert | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `document.open-content-unit` | Open Direct Prose Unit | Insert | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `menu.insert` | Open Insert Menu | Insert | None declared; implicit handlers unreviewed | Alt+I (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `edit.insert-picture` | Picture… | Insert | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `link.delete` | Remove Story Link | Insert | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `link.backlinks` | Show Backlinks | Insert | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `link.outgoing` | Show Outgoing Links | Insert | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.insert-special-character` | Special Character… | Insert | None declared; implicit handlers unreviewed | Alt+I, c (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |

### Navigate

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `search.replace-apply` | Apply Replacement Preview | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `outline.apply-view` | Apply Saved Outliner View… | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.open-scenes` | Browse Selected Character’s Scenes | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.replace-cancel` | Cancel Replacement Preview | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.relationship-matrix` | Character Relationship Matrix | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.characters` | Characters | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.query-assert-check` | Check Query Assertions | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `search.clear-query` | Clear Query View | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.mark-clear` | Clear Temporary Mark | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `outline.columns` | Configure Outliner Columns… | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.dashboard` | Dashboard | Navigate | F1 (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.delete-selected` | Delete Selected Character… | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.relationship-delete` | Delete Selected Directional Relationship | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `outline.demote` | Demote Selected Item | Navigate | Shift+Right (Outline/Cards) (declared/inherited; reachability unverified) | Alt+U, g (menu); Shift+Right (navigation) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `search.tags-export` | Export Emacs TAGS Index | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `outline.filter` | Filter Outline by Saved Query… | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.refs` | Find References | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `search.find-open` | Find in All Open Files | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.find-project` | Find in Project | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.tags` | Go to Definition | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `search.query-evidence` | Inspect Query Match Evidence | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `view.issues` | Issues | Navigate | F11 (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.bookmark-jump` | Jump to Passage Bookmark | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.mark-jump` | Jump to Temporary Mark | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `search.occur` | List Current Scene Occurrences | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.bookmark-list` | List Passage Bookmarks | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.list-queries` | List Saved Queries | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.mark-list` | List Temporary Marks | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.editor` | Manuscript | Navigate | F4 (declared/inherited; reachability unverified) | Alt+N, m (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `view.assemblies` | Manuscript Assemblies | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `editor.narrow-passage` | Narrow to Selection | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.create` | New Character… | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `search.history-newer` | Next Search Query | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `menu.navigate` | Open Navigate Menu | Navigate | None declared; implicit handlers unreviewed | Alt+N (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `scene.open` | Open Scene in Focused Pane… | Navigate | None declared; implicit handlers unreviewed | Alt+N, s (menu); Alt+U, o (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `workspace.open` | Open Workspace | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `view.outline` | Outline | Navigate | F2 (declared/inherited; reachability unverified) | Alt+N, o (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `view.planning-boards` | Planning Boards | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.plot-grid` | Plot Grid | Navigate | F5 (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.replace-preview` | Preview Find and Replace | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `search.history-older` | Previous Search Query | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `outline.promote` | Promote Selected Item | Navigate | Shift+Left (Outline/Cards) (declared/inherited; reachability unverified) | Alt+U, p (menu); Shift+Left (navigation) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `view.reading` | Reference | Navigate | F13 (declared/inherited; reachability unverified) | Alt+N, r (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `search.replace-next` | Replace Next in Current Scene | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.research` | Research | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.next-position` | Return to Next Position | Navigate | None declared; implicit handlers unreviewed | Alt+Right (global); Alt+N, f (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `search.return-position` | Return to Previous Position | Navigate | None declared; implicit handlers unreviewed | Alt+Left (global); Alt+N, b (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `view.revisions` | Revisions | Navigate | F14 (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.saved-query` | Run Saved Query | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `outline.save-view` | Save Outliner View… | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.bookmark-save` | Save Passage Bookmark | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `search.query-assert-save` | Save Query Assertions | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `view.search` | Search | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.grep` | Search Manuscript Text | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `search.project` | Search Project | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `view.series` | Series Books | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.query-expression` | Set Nested Query Expression | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.mark-set` | Set Temporary Mark | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `outline.sort-scenes` | Sort Scene Rows… | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.story-bible` | Story Bible | Navigate | F7 (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.timeline` | Timeline | Navigate | F8 (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.replace-undo` | Undo Last Scoped Replacement | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `editor.widen` | Widen Editing View | Navigate | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |

### Outline

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `document.new-content-unit` | Create Direct Prose Unit | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `document.delete-selected` | Delete | Outline | None declared; implicit handlers unreviewed | Alt+U, x (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `scene.field` | Edit Metadata… | Outline | None declared; implicit handlers unreviewed | Alt+U, e (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `outline.move-down` | Move Outline Item Down | Outline | Shift+Down (Outline/Cards) (declared/inherited; reachability unverified) | Alt+U, l (menu); Shift+Down (navigation) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `outline.move-up` | Move Outline Item Up | Outline | Shift+Up (Outline/Cards) (declared/inherited; reachability unverified) | Alt+U, u (menu); Shift+Up (navigation) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `document.remove-content-unit` | Move Prose Document to Removed | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.toggle-inclusion` | Move Scene Between Included and Excluded | Outline | None declared; implicit handlers unreviewed | Alt+U, a (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `scene.move-earlier` | Move Scene Earlier | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.move-later` | Move Scene Later | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.remove` | Move Scene to Removed | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.move` | Move To… | Outline | None declared; implicit handlers unreviewed | Alt+U, m (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `outline.hoist` | Narrow Outline to Selection | Outline | None declared; implicit handlers unreviewed | Alt+U, h (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `structure.chapter` | New Chapter | Outline | Shift+Insert (Outline/Cards) (declared/inherited; reachability unverified) | Alt+U, c (menu); Alt+Insert (navigation) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `scene.subchapter` | New Chapter at Selected Location | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `scene.create` | New Scene | Outline | Insert (Outline/Cards) (declared/inherited; reachability unverified) | Alt+U, n (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `structure.section` | New Section | Outline | Ctrl+Shift+Insert (Outline/Cards) (declared/inherited; reachability unverified) | Alt+U, s (menu); Alt+Shift+Insert (navigation) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `menu.scene` | Open Outline Menu | Outline | None declared; implicit handlers unreviewed | Alt+U (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `document.remove-empty-node` | Remove Selected Section or Chapter… | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `document.rename-heading` | Rename | Outline | Ctrl+R (Outline/Cards) (declared/inherited; reachability unverified) | Alt+U, r (menu); Ctrl+R (navigation) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `scene.rename` | Rename Scene | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `document.restore-content-unit` | Restore Selected Prose Document | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.restore` | Restore Selected Scene | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `document.restore-node` | Restore Selected Section or Chapter | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.characters` | Set Character Participation… | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.end-location` | Set End Location… | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.pov` | Set POV Character… | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.planned-words` | Set Planned Words… | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.edit-time-boundaries` | Set Scene Interval Boundaries | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `scene.language` | Set Scene Language | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `scene.word-count-policy` | Set Scene Word-count Policy | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `scene.start-location` | Set Start Location… | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.status` | Set Status… | Outline | None declared; implicit handlers unreviewed | Alt+U, v (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `document.removed-content-units` | Show Removed Prose Documents | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.removed-list` | Show Removed Scenes | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `document.removed-nodes` | Show Removed Sections and Chapters | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scene.passage-language` | Tag Passage Language | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `outline.widen` | Widen Outline | Outline | None declared; implicit handlers unreviewed | Alt+U, w (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `document.write-selected-chapter` | Write Selected Chapter | Outline | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |

### Publish

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `assembly.add-content` | Add Content Unit to Assembly | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `assembly.add` | Add Scene to Assembly | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `compile.run` | Compile | Publish | None declared; implicit handlers unreviewed | Alt+P, c (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `compile.format` | Compile / Export… | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `assembly.compile` | Compile Assembly | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `compile.configuration` | Compile Configuration | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `compile.results` | Compile Results | Publish | None declared; implicit handlers unreviewed | Alt+P, r (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `compile.selected` | Compile Selected Stages | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `compile.selected-expand-transclusions` | Compile Selected Stages with Transclusions | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `compile.scrivener-layout` | Compile with Imported Layout… | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `compile.expand-transclusions` | Compile with Transclusions | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `assembly.create` | Create Manuscript Assembly | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `compile.suppressions` | Diagnostic Suppressions | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `compile.selected-item-presentation` | Heading and Contents for Selected Item… | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `assembly.include` | Include or Exclude Assembly Item | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `compile.jump-diagnostic` | Jump to Compile Diagnostic | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `assembly.list` | List Manuscript Assemblies | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `compile.next-diagnostic` | Next Compile Diagnostic | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `compile.open-output-directory` | Open Compile Output Directory | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `menu.publish` | Open Publish Menu | Publish | None declared; implicit handlers unreviewed | Alt+P (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `compile.preview-inclusions` | Preview Document Inclusions | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `compile.preview-output` | Preview Latest Compile Output | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `compile.previous-diagnostic` | Previous Compile Diagnostic | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `compile.publication-presentation` | Publication Headings and Contents… | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `compile.quick` | Quick Compile | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `assembly.move` | Reorder Assembly Item | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `compile.unsuppress` | Revoke Diagnostic Suppression | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `compile.suppress` | Suppress Compile Finding | Publish | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |

### Research

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `research.bookmark` | Add Reading Bookmark | Research | None declared; implicit handlers unreviewed | Alt+S, b (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `research.highlight` | Add Reading Highlight | Research | None declared; implicit handlers unreviewed | Alt+S, h (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `research.annotation` | Add Reading Note | Research | None declared; implicit handlers unreviewed | Alt+S, a (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `research.term` | Add Reading Term | Research | None declared; implicit handlers unreviewed | Alt+S, t (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `research.follow-link` | Follow Reading Link | Research | None declared; implicit handlers unreviewed | Alt+S, f (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `research.import` | Import Reading Document | Research | None declared; implicit handlers unreviewed | Alt+S, i (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `reading.annotation-jump` | Jump to Annotation | Research | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `reading.bookmark-jump` | Jump to Bookmark | Research | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `reading.jump` | Jump to Reading Offset | Research | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `research.entity-link` | Link Reference to Story Entity | Research | None declared; implicit handlers unreviewed | Alt+S, l (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `reading.list-annotations` | List Reading Annotations | Research | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `reading.list-bookmarks` | List Reading Bookmarks | Research | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `reading.links` | List Reading Links | Research | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `reading.list-terms` | List Reading Terms | Research | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `research.create` | New Research Note | Research | None declared; implicit handlers unreviewed | Alt+S, n (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `research.open` | Open Reading Document | Research | None declared; implicit handlers unreviewed | Alt+S, o (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `menu.research` | Open Research Menu | Research | None declared; implicit handlers unreviewed | Alt+S (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `research.remove-reference` | Remove Reference from Library | Research | None declared; implicit handlers unreviewed | Alt+S, d (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `research.restore-reference` | Restore Selected Reference | Research | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `research.removed-references` | Show Removed References | Research | None declared; implicit handlers unreviewed | Alt+S, r (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |

### Review

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `character.alias` | Add Character Alias | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.coverage-add` | Add Coverage Rule | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.event-dependency-add` | Add Event Dependency | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.location-rule-add` | Add Location Conflict Rule | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `issue.status` | Change Issue Status | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.coverage-check` | Check Coverage Rules | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `analysis.event-dependency-check` | Check Event Dependencies | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `analysis.location-rule-check` | Check Location Conflict Rules | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `comment.create` | Comment on Selection | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `revision.diff` | Compare Snapshot | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `revision.snapshot` | Create Snapshot | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `character.set` | Edit Character Field | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `event.edit-time` | Edit Event Chronology | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `mention.appearances` | Find Confirmed References | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `proofread.grammar-check` | Grammar Check | Review | None declared; implicit handlers unreviewed | Alt+R, g (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `proofread.grammar-settings` | Grammar Settings | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.link` | Link Character to Scene | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `event.link` | Link Event to Scene | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `issue.link` | Link Issue to Scene | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `plotline.link` | Link Plotline to Scene | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.coverage-list` | List Coverage Rules | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `analysis.event-dependency-list` | List Event Dependencies | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `analysis.location-rule-list` | List Location Conflict Rules | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `location.create` | New Location | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `plotline.create` | New Plotline | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `event.create` | New Story Event | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `object.create` | New Story Object | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `event.create-timed` | New Timed Story Event | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `issue.create` | New Writing Issue | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `menu.review` | Open Review Menu | Review | None declared; implicit handlers unreviewed | Alt+R (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `character.un-alias` | Remove Character Alias | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.coverage-remove` | Remove Coverage Rule | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.event-dependency-remove` | Remove Event Dependency | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.location-rule-remove` | Remove Location Conflict Rule | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.resolve-save-conflict` | Resolve Save Conflict | Review | None declared; implicit handlers unreviewed | Alt+R, f (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `revision.restore-document` | Restore Entire Document from Snapshot | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `revision.restore-hunk` | Restore Selected Revision Hunk | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `revision.restore-lines` | Restore Selected Snapshot Lines | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `revision.restore` | Restore Snapshot Range | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `comment.list` | Scene Comments | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `event.edit-time-boundaries` | Set Event Interval Boundaries | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.event-locations-set` | Set Event Locations | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.event-characters-set` | Set Event Participants | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `plotline.shares` | Set Plotline Word Shares | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `character.profile` | Show Character Profile | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.event-relationships` | Show Event Relationships | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `revision.history` | Show Revision History | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `analysis.spellcheck` | Spell Check | Review | None declared; implicit handlers unreviewed | Alt+R, s (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `analysis.thesaurus` | Thesaurus | Review | None declared; implicit handlers unreviewed | Alt+R, t (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `analysis.event-dependency-update` | Update Event Dependency | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.location-rule-update` | Update Location Conflict Rule | Review | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |

### Tools

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `git.remote-add` | Add Git Backup Remote | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `board.add` | Add Planning Card | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `extract.approve` | Approve Candidate | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `git.snapshot-on-exit` | Automatic Snapshot on Exit | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `git.back-up` | Back Up Branch to Remote | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `settings.keybinding-set` | Bind Command Shortcut | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `settings.keybinding-context-set` | Bind Context Key Sequence | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `settings.keybinding-user-set` | Bind User Command Shortcut | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `settings.keybinding-user-context-set` | Bind User Context Key Sequence | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `board.back` | Board List | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `project.book-metadata` | Book Metadata… | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.show-profiles` | Character Profiles | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.clear-search` | Clear Character Search | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `command.palette-open`, `help.search` | Command Palette | Tools | None declared; implicit handlers unreviewed | Ctrl+P (global); Alt+A, / (menu); Alt+B, / (menu); Alt+E, / (menu); Alt+F, / (menu); Alt+H, / (menu); Alt+I, / (menu); Alt+N, / (menu); Alt+O, / (menu); Alt+P, / (menu); Alt+R, / (menu); Alt+S, / (menu); Alt+T, / (menu); Alt+U, / (menu); Alt+V, / (menu) | Direct default candidate | Production menu availability and equivalent dialogue/effects require verification |
| `git.diff` | Compare Project Snapshots | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `mention.confirm` | Confirm Entity Mention | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `board.connect` | Connect Planning Cards | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `board.create` | Create Planning Board | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `git.snapshot` | Create Project Snapshot | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.snippet-user-set` | Define Personal Snippet | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.snippet-save` | Define Session Snippet | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `extract.dismiss` | Dismiss Candidate | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `mention.dismiss` | Dismiss Entity Mention | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `document.duplicate-selected` | Duplicate | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.edit-selected` | Edit Selected Character | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.relationship-edit` | Edit Selected Relationship | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.preferences` | Editor Preferences… | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `board.export` | Export Planning Board | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `board.export-svg` | Export Planning Board SVG | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `extract.propose` | Extract Story Candidates | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `character.search` | Find Characters… | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `challenge.finish` | Finish Writing Challenge | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.group-flat` | Flat Alphabetical Cast | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.group-custom` | Group by Character Category… | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.group-plotline` | Group by Primary Plotline | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `character.group-role` | Group by Role | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `document.insert-multiple` | Insert Multiple Items… | Tools | None declared; implicit handlers unreviewed | Alt+U, b (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `edit.snippet-user-insert` | Insert Personal Snippet | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.inspect-unicode` | Inspect Unicode | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `mention.jump` | Jump to Story Mention | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `settings.keybinding-manager` | Keybinding Manager | Tools | None declared; implicit handlers unreviewed | Alt+T, k (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `extract.knowledge` | List Approved Knowledge | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `board.list` | List Board Items | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `settings.keybinding-list` | List Command Shortcuts | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `git.remotes` | List Git Backup Remotes | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `story-template-list` | List Story Bible Templates | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `menu.main` | Main Menu | Tools | None declared; implicit handlers unreviewed | Alt+M (global); Ctrl+/ (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `edit.snippet-list` | Manage Snippets… | Tools | None declared; implicit handlers unreviewed | Alt+T, s (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `project.manuscript-statuses` | Manuscript Statuses… | Tools | None declared; implicit handlers unreviewed | Alt+T, m (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `document.merge-selected-scenes` | Merge Selected Scenes… | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `board.move` | Move Planning Card | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `board.open` | Open Planning Board | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `menu.tools` | Open Tools Menu | Tools | None declared; implicit handlers unreviewed | Alt+T (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `edit.text-expansion-user` | Personal Text Expansion Settings | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `scratchpad.pin` | Pin Scratchpad Note | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `board.add-scene` | Place Scene on Board | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.snippet-preview` | Preview Effective Snippet | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `git.restore-preview` | Preview Full Project Restore | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `mention.preview-at-cursor` | Preview Mention at Cursor | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `edit.snippet-user-preview` | Preview Personal Snippet | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.text-expansion` | Project Text Expansion Settings | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `scratchpad.promote` | Promote Scratchpad Note | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `scratchpad.create` | Quick Capture | Tools | None declared; implicit handlers unreviewed | Alt+T, q (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `git.restore-deleted-scene` | Recover Deleted Scene as New | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `settings.keybinding-remove` | Remove Command Shortcut | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `settings.keybinding-context-remove` | Remove Context Key Sequence | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.snippet-user-remove` | Remove Personal Snippet | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.text-expansion-user-remove` | Remove Personal Text Expansion | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.text-expansion-remove` | Remove Text Expansion | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `settings.keybinding-user-remove` | Remove User Command Shortcut | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `settings.keybinding-user-context-remove` | Remove User Context Key Sequence | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `settings.keybinding-reset` | Reset Project Command Shortcuts | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `settings.keybinding-user-reset` | Reset User Command Shortcuts | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `board.resize` | Resize Planning Card | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `git.restore-archived-scene` | Restore Archived Scene with Original ID | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `git.restore-project` | Restore Full Project from Snapshot | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `git.restore-scene` | Restore Scene from Snapshot | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `git.restore-new` | Restore Snapshot as New Project | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `git.retrieve` | Retrieve Remote Branch | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `extract.review` | Review Candidate Proposals | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `challenge.recoveries` | Review Challenge Drafts… | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `project.template-save` | Save Project as Template | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `mention.list` | Scene Mentions | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `scratchpad.list` | Scratchpad Notes | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `challenge.idle` | Set Kamikaze Idle Threshold | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.text-expansion-user-set` | Set Personal Text Expansion | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `content.language` | Set Prose Document Language | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `edit.text-expansion-set` | Set Text Expansion | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `project.word-count-policy` | Set Word-count Policy | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `git.history` | Show Project History | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `story-profile-show` | Show Story Bible Profile | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `analysis.unicode-policy` | Unicode Input Policy… | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `challenge.start` | Write or Die… | Tools | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |

### View

| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |
|---|---|---|---|---|---|---|
| `view.character-reference` | Character Reference | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.close` | Close Pane | View | Ctrl+\, X (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.follow-scene-card` | Follow Scene Card | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.grow` | Grow Focused Pane | View | Ctrl+\, G (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.load-layout` | Load Layout… | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.maximize` | Maximize Current Window | View | Ctrl+\, M; F12 (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.move-reference-earlier` | Move Pane Earlier | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.move-reference-later` | Move Pane Later | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.next` | Next Pane | View | Ctrl+\, Tab (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.reference-diagnostics` | Open Compile Diagnostics Reference | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.reference-outline` | Open Outline Reference | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.reference-scene-metadata` | Open Scene Metadata Pane | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.reference-search` | Open Search Results Reference | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Argument dialogue, contextual availability and effects require verification |
| `view.reference-timeline` | Open Timeline Reference | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `menu.view` | Open View Menu | View | None declared; implicit handlers unreviewed | Alt+V (global) | Internal menu/search infrastructure or alias | Infrastructure; not counted as coverage for other actions |
| `view.cards` | Outline — Scene Cards | View | F3 (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.prefix` | Pane Commands… | View | Ctrl+\ (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.pin-reference` | Pin Reference Pane | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.previous` | Previous Pane | View | Ctrl+\, Shift+Tab (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.restore-layout` | Restore Window Layout | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.return-to-writing` | Return to Writing | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.save-layout` | Save Layout… | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `search.save-query` | Save Scene Query… | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `view.formatting-marks` | Show Formatting Marks | View | None declared; implicit handlers unreviewed | Alt+V, f (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `view.rendered-markdown` | Show Source | View | None declared; implicit handlers unreviewed | Alt+V, s (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
| `window.shrink` | Shrink Focused Pane | View | Ctrl+\, R (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.only` | Single View | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.split-side-by-side` | Split side-by-side | View | Ctrl+\, V (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.split-top-bottom` | Split top-to-bottom | View | Ctrl+\, H (declared/inherited; reachability unverified) | None explicit | Declared/inherited default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.swap-sides` | Swap Editor and Reference Sides | View | None declared; implicit handlers unreviewed | None explicit | Custom-bindable without explicit default; unverified | Precedence, terminal delivery and actual effects require verification |
| `window.switch-view` | Switch View… | View | None declared; implicit handlers unreviewed | Alt+V, w (menu) | Menu mnemonic candidate | Production menu availability and equivalent dialogue/effects require verification |
