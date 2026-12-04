# Non-menu keybindings — v1.0 review inventory

**Review only; not an approved or active keymap.** This is an initial inventory,
not evidence that #83's keyboard coverage requirements are met. The approved
[menu design](menu-design-v1.0.md), the editable
[native proposal](default-keybindings-v1.0.proposed.toml) and the
[generated registry reference](default-keybindings-v1.0.md) remain separate.
No new shortcut below is authorised for activation by this document.
The [complete 320-row registered-command table](#registered-non-menu-operation-inventory)
follows the contextual tables; it is part of this committed file.

The registry inventory below is exported from `command_registry()` and grouped
by `CommandAction` identity, with legacy palette targets distinguished.
Operations on a visible approved menu are excluded only when the current native
proposal maps an existing ID to that row. Such mappings are *candidates*, not
proof that the current command satisfies the approved operation. Other
registered commands, including dialogue operations and commands with
arguments, are conservatively retained. The implicit-handler tables record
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
| Registry | 417 IDs; 414 distinct dispatch identities, including infrastructure and argument-taking actions. Three alias pairs share an identity. |
| Author-facing operations, total | **Not yet determined:** internal classification, implicit operations and equivalence to consolidated dialogues require further audit. 414 is not an author-facing denominator. |
| Directly represented by approved menus | 80 distinct registry identities have candidate TOML menu mappings, including the command palette. This is not a completeness or usability count; unregistered approved actions are omitted. |
| Outside approved menus | 320 registry identities after excluding the 80 candidate mapped identities and 14 menu-opening/main-menu identities. This conservative registry inventory still includes operations that may be dialogue controls or non-author infrastructure. Implicit operations below are additional and are not deduplicated against it. |
| Existing working default shortcuts | **Not measured.** Within the 320 registry identities, 11 have a declared default; declaration is not evidence of working dispatch. Source-observed implicit handlers need a separate deduplicated audit. |
| Proposed additional shortcuts | Six of the 320 registry identities have an explicit non-menu assignment in the reviewed native proposal; this is not a count of approved, working or genuinely new shortcuts. Implicit proposals below are not included. |
| Unassigned operations | 314 of the 320 registry identities have no explicit non-menu assignment in the reviewed native proposal. Some inherit defaults or implicit handling. An exact author-facing total is not established. |
| Current and projected overall usable coverage | **Unknown; 80% remains an open requirement.** Generic command-palette access does not count. Proposed assignments do not count as working routes. |

This report deliberately does not convert 414 registry identities into an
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
  Cards or Find Next. F-keys must not be the only route. Contextual
  Shift+Insert creates a chapter in Outline/Cards, so it cannot globally be
  treated as paste. WordStar Ctrl+K sequences conflict with a proposed
  Standard cut-line or hyperlink chord; profile and context must decide.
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
| Register | Cut current line without selection | Editor | No verified distinct default | Ctrl+K; earlier proposal, unapproved | Conflicts with WordStar prefix and #81 hyperlink intention | Distinct action and conflict resolution required |
| Register | Copy current line without selection | Editor | No verified distinct default | Ctrl+Shift+C; earlier proposal, unapproved | Frequently intercepted by terminal; may collapse to Ctrl+C | Distinct action and fallback required |
| `edit.delete-sentence` | Delete sentence | Editor | No registered default | Ctrl+Shift+Delete in native proposal | Terminal modifier delivery varies | Registered; actual result and proposal unverified |
| `edit.delete-paragraph` | Delete paragraph | Editor | No registered default | None | Preserve undo and paragraph boundaries | Registered; effect/route needs verification |
| `edit.uppercase`, `edit.lowercase`, `edit.title-case` | Case conversion operations inside Edit dialogue | Editor | No registered defaults | Ctrl+Shift+A/L/T in native proposal | Shift+Ctrl aliases vary; do not shadow select all or contextual rename | Registered; full case dialogue remains incomplete |
| `edit.copy-selection`, `edit.cut-selection`, `edit.paste-clipboard` | Copy/cut/paste selected content | Editor and applicable read-only views | Ctrl+C/X/V where delivered | Preserve; approved | Terminal interception, Ctrl+V absent in Alpha 89 log; preserve internal clipboard | Registered/handlers exist; semantic clipboard and full UAT remain open |

## Table editing and navigation

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register | Navigate next/previous cell | Editable semantic table | No verified handler | Tab/Shift+Tab; approved by #81 | Must not escape the table or steal dialogue focus | Native table grid and binding support remain open |
| Register | Edit cell / multiline content | Editable semantic table | No verified handler | None | Enter semantics need table-local resolution | Required workflow not established |
| Register | Insert/delete row or column | Editable semantic table | No verified handler | None | No shortcut invented; require safe undo | Required workflow not established |
| Register | Resize column / align cell / header / border | Editable semantic table | No verified handler | None | Portable alternatives and dialogue accessibility required | Required workflow not established |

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
| Required new command | Create figure | Insert / semantic editor | None identified | None | Mnemonic pending; image placeholder required | Missing registered figure workflow |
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
| Required new command | Configure object caption | Object properties | None identified | None | Figure/table lists must update on regeneration | No matching registered action identified |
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
| Register; `handle` | Select multiple scenes | Outline | Ctrl+Space | None | Ctrl+Space may encode NUL; may be intercepted | Handler exists; not author-approved here |
| Register; `handle` | Switch Included/Excluded collection | Scene Cards | Tab | None | Contextual Tab must not interfere with dialogue/editor navigation | Handler exists |
| Register; `handle` | Move selected scene card | Scene Cards | Left/Right and Ctrl+Up/Down paths | None | Existing card semantics and interaction with approved structural shortcuts need review | Handler exists; no new approval |
| Register; `handle` | Select previous/next card | Scene Cards | Up/Down | Preserve conventional navigation | Card/chapter selection and viewport behaviour need testing | Handler exists |
| Register; `handle` | Select multiple cards | Scene Cards | Shift+Space | None | Shift+Space often indistinguishable from Space | Handler exists; delivery unverified |
| Register; `handle` | Open move-scene dialogue | Scene Cards | M | None | Context-only; approved Outline Move To is separate | Handler exists; consistency unverified |

## Multi-cursor, bookmarks and markers

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `edit.cursor-add`, `edit.cursor-clear` | Add/clear extra editing cursors | Editor | No registered default | None | Pane-local cursors; require discoverable keyboard controls and safe rebasing | Registered; argument-taking workflow and UAT open |
| `edit.multi-insert`, `edit.multi-replace`, `edit.multi-replace-matches` | Multi-cursor insert/replace | Editor | No registered default | None | Some commands require arguments; not necessarily an interactive author dialogue | Registered; accessible workflow unverified |
| `edit.bookmark-save`, `edit.bookmark-list`, `edit.bookmark-jump` | Save/list/jump named passage bookmark | Manuscript | No registered default | None | Named marker semantics and persistence need verification | Registered; approved numbered management remains incomplete |
| Register | Jump numbered bookmark 0–9 | Navigate menu / project | No verified default | Alt+N, digit; approved | Menu dispatcher must distinguish digit from row mnemonic | Requires individually bindable commands and dispatcher work |
| Register | Set/replace/rename/clear numbered bookmarks | Manuscript | No verified default | None | Preserve identity across edits and sessions | Requires command registration and implementation |
| `edit.mark-set`, `edit.mark-clear`, `edit.mark-list`, `edit.mark-jump` | Set/clear/list/jump temporary marks | Manuscript | No registered default | None | Separate from persistent bookmarks | Registered; route/effects unverified |

## Pane and buffer operations

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register; `handle_window_prefix_key` | Focus numbered pane 1–4 | Any non-modal workspace | Ctrl+Backslash, 1–4 | Preserve; approved | Ctrl+Backslash aliases Ctrl+4 on legacy terminals | Handler exists; custom-binding schema for individual suffixes incomplete |
| `window.next`, `window.previous` | Cycle pane focus | Window prefix | Ctrl+Backslash, Tab/Shift+Tab | Preserve; approved | Shift+Tab transport varies | Registered/prefix handler exists |
| `window.split-top-bottom`, `window.split-side-by-side` | Split pane | Window prefix | Ctrl+Backslash, H/V | Preserve; approved | Ensure author pane/buffer ownership unchanged | Registered/prefix handler exists |
| `window.close`, `window.maximize` | Close pane / maximise or restore | Window prefix | Ctrl+Backslash, X/M | Preserve; approved | Close pane must not implicitly close a buffer | Registered/prefix handler exists; full pane acceptance open |
| Register; `handle_window_prefix_key` | Layout picker, help, cancel | Window prefix | Ctrl+Backslash, P/?/Esc | Preserve; approved | Bare suffixes need dedicated schema support for individual custom bindings | Handler exists |
| Register; `handle` | Adjust split ratios | Editor | Ctrl+arrows | None | Conflicts with approved word/paragraph navigation; code updates legacy ratio fields | Handler exists; effective pane geometry and safe replacement need verification |

## Dialogue-specific controls

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register; individual modal handlers | Activate/confirm | Dialogues, pickers, lists | Enter in many handlers | Preserve; approved | Ctrl+M/Enter alias; never make F-key mandatory | Cross-dialogue consistency audit incomplete |
| Register; individual modal handlers | Cancel/return | Dialogues, pickers, lists | Esc in many handlers | Preserve; approved | Esc/Alt sequence ambiguity; cancellation must preserve data and focus | Cross-dialogue consistency audit incomplete |
| Register; individual modal handlers | Next/previous control | Dialogues | Tab/Shift+Tab in many handlers | Preserve; approved | Ctrl+I aliases Tab; Shift+Tab varies | Cross-dialogue consistency audit incomplete |
| Register; individual modal handlers | Navigate choices / toggle | Dialogues | Arrows/Space in many handlers | Preserve; approved | Do not capture text-field input | Cross-dialogue consistency audit incomplete |
| Register; `handle` | Select proofreading finding / apply / ignore | Proofreading pane | Up/Down; A apply; I ignore | None | Must remain focused and keep original document identity | Existing partial workflow; approved full checker remains open |

## Writing challenges and Write or Die

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `challenge.start`, `challenge.finish`, `challenge.idle` | Start, finish and set inactivity threshold | Challenge | No registered defaults | None | Argument-taking controls require a real keyboard-accessible dialogue | Registered; full author workflow and side effects unverified |
| Register | Pause/resume, configure target/difficulty and safely exit | Challenge / Write or Die | No verified direct binding | None | No arbitrary assignment; preserve draft/recovery and explicit consent | Full control inventory and implementation remain open |

## Research and reference navigation

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register; `handle` | Focus library list / reading text | Reference library | H / L | None | Unmodified letters are contextual, not safe global shortcuts | Handler exists |
| Register; `handle` | Navigate list / scroll reference | Reference library | Up/Down or K/J; PgUp/PgDn in reading | None | Focus changes meaning; do not edit external originals | Handler exists |
| Register; `handle` | Open selected reference / save checkpoint | Reference library | Enter, depending on focus | None | Context determines action | Handler exists |
| Register; `handle` | Mark reading selection start | Reference text | V | None | Context-only; selection and annotations must preserve source | Handler exists |
| Register; `handle` | Mark line selection in read-only pane | Non-editable reference pane | V then navigation; Ctrl+C copies | None | Ctrl+C interception and pane-local focus | Handler exists; broad clipboard UAT remains open |

## Scrivener comparison follow-up: additional operations (#88–#93)

These are requirement-level gaps, not additional counted registry identities.
Where a related ID exists it is named explicitly, but its existence does not
establish equivalence. **None** is an unassigned review proposal, not a
statement that a shortcut has been approved. Menu placement and any new
mnemonics remain subject to author review; current and projected coverage
remain unknown.

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `assembly.edit` (different workflow); register continuous view | Open/edit chapter, section or collection continuously | Outline, collection, editor | No verified continuous-view binding | None | Shared-buffer identity, boundary-aware selections and contextual dispatch needed | Assembly draft is a separate scene snapshot, not #88; continuous view missing |
| Register | Search, proofread, select and undo across document boundaries | Continuous editor | None verified | None | Preserve pane state and per-document identity/revisions; avoid partial or destructive edits | Requires composite editor and transaction/recovery design |
| Register | Split document at caret or selected title; merge selected documents | Editor/Outline | None verified | None | Metadata/reference remapping, semantic formatting, undo and recovery | Full author workflow not established |
| Register | Group/ungroup selected documents | Outline | None verified | None | Do not reorder or lose children, links or metadata | Full workflow not established |
| `outline.move-up`, `outline.move-down` (related); register repeat | Repeat last structural move | Outline | Move: Shift+Up/Down; repeat: none verified | None for repeat | Respect selected type, scope and hierarchy | Individual move exists; repeat unverified |
| Register | Generate synopsis from selection/opening; set title from selection | Editor/Outline | None verified | None | Preserve Unicode, target identity and explicit replacement consent | Full workflow not established |
| `move_outline_horizontal` (partial handler); register branch actions | Expand/collapse branch, all or to level; reveal current document | Outline/editor | Left/Right for local collapse/expand; other actions none verified | Preserve existing approved local navigation; none for additions | Do not confuse navigation with Shift+Left/Right structural moves | Local collapse exists; full actions and keyboard access not established |
| `search.saved-query`, `search.save-query` (partial); register collection actions | Create/manage manual and dynamic collections, reorder members and edit originals | Outline/Search | No verified default | None | Collection order must not alter manuscript order; deleted references and composite editing need safe handling | Saved scene queries exist; manual collections and full document scope not established |
| `project.template-save`, `story-template-list`, `story-template-import` (related); register individual templates | Create/manage/apply manuscript and character-sheet templates | New document/Story Bible | No verified default | None | Do not overwrite prose silently; distinguish project templates and entity profile templates | Related template services exist; required workflow not established |
| `link.create`, `link.delete`, `link.outgoing` (related) | Manage document-specific manuscript, research and external-reference associations | Editor/Research | No verified default | None | Removing associations must not delete sources | Typed story links exist; full association workflow not established |
| Register | Complete document titles and character names | Editor/dialogues | None verified | None | Tab conflicts with indentation and dialogue focus; acceptance must be explicit | No complete workflow established |
| `search.find-panel`, `search.replace-panel` (related); register formatting actions | Find/preview/replace semantic formatting; copy/paste formatting only | Editor | Ctrl+F/Ctrl+H for related text search, subject to terminal aliases | None for formatting actions | Ctrl+H may arrive as Backspace; preserve undo and scope | Text search exists; semantic property search and formatting clipboard not established |
| Register | Typewriter scrolling and active-line position | Editor pane/display settings | None verified | None | Pane-local settings, wrapping and resize | Full workflow not established |
| Register / Special Character dialogue | Insert non-breaking space or soft line break | Editor | No verified dedicated binding | None | Terminal key combinations may alias ordinary whitespace; distinguish paragraph semantics | Required explicit insertion workflows not established |
| Register | Insert publication fields and profile-conditional content | Editor/Insert | None verified | None | Semantic identity and target diagnostics; no source mutation during compile | Limited compile-time Scrivener placeholder resolution exists |
| Register | Manage named profile-specific compile replacement rules | Publish | None verified | None | Deterministic ordering and profile isolation; no source mutation | Full workflow not established |
| Register | Print or generate printable current document/selection | Editor/Publish | None verified | None | External print availability and selection scope require explicit handling | Full workflow not established |

## WordStar compatibility

Source: `handle_wordstar_editor_key`. The global application bindings take
precedence over the profile; all sequences below are **existing profile
behaviour**, not new Standard defaults. A comma denotes sequential chords.

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| Register; WordStar handler | Move up/right | WordStar editor | Ctrl+E / Ctrl+D | Preserve non-conflicting profile behaviour | Ctrl+D is proposed Standard Duplicate; context/profile precedence required | Handler exists |
| Register; WordStar handler | Scroll page up/down | WordStar editor | Ctrl+R / Ctrl+C | Preserve where not intercepted | Ctrl+C is global Copy; actual dispatch precedence must be verified | Handler exists; reachability uncertain |
| Register; WordStar handler | Move to line start/end | WordStar editor | Ctrl+Q, Ctrl+S / Ctrl+D | Preserve where delivered | Global Ctrl+Q Quit and Ctrl+S Save may intercept prefixes/suffixes | Handler exists; reachability uncertain |
| Register; WordStar handler | Move to document start/end | WordStar editor | Ctrl+Q, Ctrl+R / Ctrl+C | Preserve where delivered | Ctrl+Q Quit and Ctrl+C Copy precedence | Handler exists; reachability uncertain |
| Register; WordStar handler | Mark block start/end | WordStar editor | Ctrl+K, Ctrl+B / Ctrl+K | Preserve where delivered | Ctrl+K conflicts with proposed Standard actions | Handler exists |
| Register; WordStar handler | Copy/delete marked block | WordStar editor | Ctrl+K, Ctrl+C / Ctrl+Y | Preserve where delivered | Ctrl+C/Y global operations and interception require validation | Handler exists; reachability uncertain |
| Register; WordStar handler | Cancel pending WordStar sequence | WordStar editor | Esc | Preserve | Timeout and modal precedence require testing | Handler exists |

## Registered non-menu operation inventory

The following inventory is mechanically derived from the actual registry export
and current review-only TOML. `Declared` is a registry default, not proof of
reachable dispatch; `none` is no explicit proposal, not a claim that no
implicit handler exists. Candidate menu-mapped identities and menu-opening
infrastructure are excluded; three alias pairs count once. Context is the
registry category, which is not necessarily a sufficiently narrow runtime
keybinding context. Argument-taking commands need a usable author form; a
shortcut alone is insufficient. Every row still needs a side-effect and
availability audit.

The registry export can be reproduced without reading or changing user/project
keymaps:

```sh
cargo test --offline -p writers-ide-terminal --bin writers-ide-terminal keymap_proposal::export_registry_inventory -- --ignored --exact --nocapture
```

### Bookmarks and position markers

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `anchor.list` | List Passage Anchors | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `anchor.move` | Reattach Passage Anchor | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.bookmark-jump` | Jump to Passage Bookmark | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.bookmark-list` | List Passage Bookmarks | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.bookmark-save` | Save Passage Bookmark | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.mark-clear` | Clear Temporary Mark | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.mark-jump` | Jump to Temporary Mark | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.mark-list` | List Temporary Marks | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.mark-set` | Set Temporary Mark | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `reading.bookmark-jump` | Jump to Bookmark | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `reading.list-bookmarks` | List Reading Bookmarks | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |

### Clipboard and registers

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `edit.kill-ring-insert` | Insert Kill Ring Entry | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.kill-ring-list` | List Kill Ring | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.yank-pop` | Cycle Previous Yank | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `settings.keybinding-list` | List Command Shortcuts | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `settings.keybinding-remove` | Remove Command Shortcut | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `settings.keybinding-reset` | Reset Project Command Shortcuts | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `settings.keybinding-set` | Bind Command Shortcut | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `settings.keybinding-user-remove` | Remove User Command Shortcut | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `settings.keybinding-user-reset` | Reset User Command Shortcuts | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `settings.keybinding-user-set` | Bind User Command Shortcut | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |

### Dialogue and preview operations

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `compile.preview-inclusions` | Preview Document Inclusions | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `compile.preview-output` | Preview Latest Compile Output | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `git.restore-preview` | Preview Full Project Restore | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `language.typography-preview` | Preview Typography Suggestions | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `mention.confirm` | Confirm Entity Mention | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |

### Manuscript navigation and search

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `compile.jump-diagnostic` | Jump to Compile Diagnostic | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `compile.suppress` | Suppress Compile Finding | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `link.broken` | Find Broken Links | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `mention.jump` | Jump to Story Mention | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `search.clear-query` | Clear Query View | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.find-open` | Find in All Open Files | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.find-project` | Find in Project | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.grep` | Search Manuscript Text | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `search.history-newer` | Next Search Query | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.history-older` | Previous Search Query | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.list-queries` | List Saved Queries | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.occur` | List Current Scene Occurrences | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `search.project` | Search Project | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `search.query-assert-check` | Check Query Assertions | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `search.query-assert-save` | Save Query Assertions | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `search.query-evidence` | Inspect Query Match Evidence | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `search.query-expression` | Set Nested Query Expression | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `search.replace-apply` | Apply Replacement Preview | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.replace-cancel` | Cancel Replacement Preview | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.replace-next` | Replace Next in Current Scene | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.replace-preview` | Preview Find and Replace | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `search.replace-undo` | Undo Last Scoped Replacement | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.save-query` | Save Scene Query | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `search.saved-query` | Run Saved Query | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `search.tags-export` | Export Emacs TAGS Index | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.tags` | Go to Definition | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |

### Multi-cursor and multi-selection

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `edit.cursor-add` | Add Multi-cursor | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.cursor-clear` | Clear Multi-cursors | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.multi-insert` | Multi-cursor Insert | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.multi-replace-matches` | Replace All Active-Buffer Matches | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.multi-replace` | Replace Multiple Selections | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `mention.preview-at-cursor` | Preview Mention at Cursor | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |

### Other author-facing or unclassified registry operations

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `analysis.coverage-add` | Add Coverage Rule | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `analysis.coverage-check` | Check Coverage Rules | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `analysis.coverage-list` | List Coverage Rules | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `analysis.coverage-remove` | Remove Coverage Rule | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `analysis.event-characters-set` | Set Event Participants | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `analysis.event-dependency-add` | Add Event Dependency | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `analysis.event-dependency-check` | Check Event Dependencies | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `analysis.event-dependency-list` | List Event Dependencies | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `analysis.event-dependency-remove` | Remove Event Dependency | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `analysis.event-dependency-update` | Update Event Dependency | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `analysis.event-locations-set` | Set Event Locations | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `analysis.event-relationships` | Show Event Relationships | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `analysis.inspect-unicode` | Inspect Unicode | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `analysis.location-rule-add` | Add Location Conflict Rule | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `analysis.location-rule-check` | Check Location Conflict Rules | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `analysis.location-rule-list` | List Location Conflict Rules | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `analysis.location-rule-remove` | Remove Location Conflict Rule | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `analysis.location-rule-update` | Update Location Conflict Rule | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `analysis.unicode-policy` | Unicode Input Policy… | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `assembly.add-content` | Add Content Unit to Assembly | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `assembly.add` | Add Scene to Assembly | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `assembly.compile` | Compile Assembly | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `assembly.create` | Create Manuscript Assembly | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `assembly.drafts` | List Assembly Drafts | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `assembly.edit` | Edit Assembly Scenes | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `assembly.include` | Include or Exclude Assembly Item | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `assembly.list` | List Manuscript Assemblies | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `assembly.move` | Reorder Assembly Item | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `assembly.resume` | Resume Assembly Draft | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `board.add-scene` | Place Scene on Board | Plan | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `board.add` | Add Planning Card | Plan | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `board.back` | Board List | Plan | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `board.connect` | Connect Planning Cards | Plan | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `board.create` | Create Planning Board | Plan | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `board.export-svg` | Export Planning Board SVG | Plan | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `board.export` | Export Planning Board | Plan | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `board.list` | List Board Items | Plan | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `board.move` | Move Planning Card | Plan | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `board.open` | Open Planning Board | Plan | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `board.resize` | Resize Planning Card | Plan | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `character.alias` | Add Character Alias | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `character.create` | New Character | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `character.link` | Link Character to Scene | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `character.profile` | Show Character Profile | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `character.set` | Edit Character Field | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `character.un-alias` | Remove Character Alias | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `chronology.settings` | Chronology Settings | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `command-macro.list` | List Command Sequences | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `command-macro.record` | Record Command Sequence | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `command-macro.run` | Run Command Sequence | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `command-macro.stop` | Stop Command Recording | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `comment.list` | Scene Comments | Review | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `comment.state` | Resolve or Reopen Comment | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `compile.configuration` | Compile Configuration | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `compile.expand-transclusions` | Compile with Transclusions | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `compile.format` | Compile / Export… | Publish | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `compile.next-diagnostic` | Next Compile Diagnostic | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `compile.open-output-directory` | Open Compile Output Directory | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `compile.previous-diagnostic` | Previous Compile Diagnostic | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `compile.suppressions` | Diagnostic Suppressions | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `compile.unsuppress` | Revoke Diagnostic Suppression | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `content.language` | Set Prose Document Language | Project | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `editor.widen` | Widen Editing View | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `event.create-timed` | New Timed Story Event | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `event.create` | New Story Event | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `event.edit-time-boundaries` | Set Event Interval Boundaries | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `event.edit-time` | Edit Event Chronology | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `event.link` | Link Event to Scene | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `extract.approve` | Approve Candidate | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `extract.dismiss` | Dismiss Candidate | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `extract.knowledge` | List Approved Knowledge | Story Bible | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `extract.propose` | Extract Story Candidates | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `extract.review` | Review Candidate Proposals | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `file.book-type` | Book Type… | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `file.import-document` | Import Document… | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `file.import-scrivener-current` | Import Scrivener into Current Project… | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `file.import-scrivener` | Import Scrivener as New Project… | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `git.back-up` | Back Up Branch to Remote | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `git.diff` | Compare Project Snapshots | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `git.history` | Show Project History | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `git.remote-add` | Add Git Backup Remote | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `git.remotes` | List Git Backup Remotes | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `git.restore-archived-scene` | Restore Archived Scene with Original ID | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `git.restore-deleted-scene` | Recover Deleted Scene as New | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `git.restore-new` | Restore Snapshot as New Project | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `git.restore-project` | Restore Full Project from Snapshot | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `git.restore-scene` | Restore Scene from Snapshot | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `git.retrieve` | Retrieve Remote Branch | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `git.snapshot-on-exit` | Automatic Snapshot on Exit | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `git.snapshot` | Create Project Snapshot | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `help.restart-tutorial` | Restart Tutorial | Help | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `help.resume-tutorial` | Resume Tutorial | Help | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `help.show-welcome` | Show Welcome | Help | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `issue.create` | New Writing Issue | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `issue.link` | Link Issue to Scene | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `issue.status` | Change Issue Status | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `link.backlinks` | Show Backlinks | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `link.create` | Create Story Link | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `link.delete` | Remove Story Link | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `link.outgoing` | Show Outgoing Links | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `location.create` | New Location | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `mention.dismiss` | Dismiss Entity Mention | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `mention.list` | Scene Mentions | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `object.create` | New Story Object | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `project.template-save` | Save Project as Template | Project | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `proofread.grammar-settings` | Grammar Settings | Review | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `review.docx` | Accept or Reject DOCX Revisions | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `review.inspect` | Inspect DOCX Review Markup | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `review.merge` | Merge Editorial Revision | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `review.resolve` | Resolve Editorial Conflicts | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `revision.diff` | Compare Snapshot | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `revision.history` | Show Revision History | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `revision.restore-document` | Restore Entire Document from Snapshot | Review | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `revision.restore` | Restore Snapshot Range | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `revision.snapshot` | Create Snapshot | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `scratchpad.list` | Scratchpad Notes | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `scratchpad.pin` | Pin Scratchpad Note | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `scratchpad.promote` | Promote Scratchpad Note | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `series.add-current` | Add Current Book to Series | Series | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `series.create` | Create Series | Series | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `series.import-scrivener` | Import Scrivener Book into Series | Series | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `series.new-book` | New Book in Series | Series | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `series.open` | Open Series Books | Series | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `series.removed-books` | Show Removed Books | Series | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `settings.keybinding-context-remove` | Remove Context Key Sequence | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `settings.keybinding-context-set` | Bind Context Key Sequence | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `settings.keybinding-user-context-remove` | Remove User Context Key Sequence | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `settings.keybinding-user-context-set` | Bind User Context Key Sequence | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `story-profile-import` | Import Story Bible Profile | Story Bible | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `story-profile-show` | Show Story Bible Profile | Story Bible | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `story-template-import` | Import Story Bible Template | Story Bible | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `story-template-list` | List Story Bible Templates | Story Bible | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.assemblies` | Manuscript Assemblies | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.characters` | Characters | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.dashboard` | Dashboard | View | F1 (declared) | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.follow-scene-card` | Follow Scene Card | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.issues` | Issues | View | F11 (declared) | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.planning-boards` | Planning Boards | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.plot-grid` | Plot Grid | View | F5 (declared) | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.research` | Research | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.revisions` | Revisions | View | F14 (declared) | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.search` | Search | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.series` | Series Books | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.story-bible` | Story Bible | View | F7 (declared) | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `workspace.open` | Open Workspace | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |

### Outline, documents and Scene Cards

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `document.convert-heading` | Change Outline Type… | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `document.delete-selected` | Delete | Outline | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `document.duplicate-selected` | Duplicate | Outline | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `document.new-content-unit` | Create Direct Prose Unit | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `document.open-content-unit` | Open Direct Prose Unit | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `document.remove-content-unit` | Move Prose Document to Removed | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `document.remove-empty-node` | Remove Selected Section or Chapter… | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `document.removed-content-units` | Show Removed Prose Documents | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `document.removed-nodes` | Show Removed Sections and Chapters | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `document.restore-content-unit` | Restore Selected Prose Document | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `document.restore-node` | Restore Selected Section or Chapter | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `document.write-selected-chapter` | Write Selected Chapter | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `scene.edit-time-boundaries` | Set Scene Interval Boundaries | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `scene.edit-time` | Edit Scene Chronology | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `scene.language` | Set Scene Language | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `scene.move-earlier` | Move Scene Earlier | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `scene.move-later` | Move Scene Later | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `scene.move` | Move Scene to Chapter… | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `scene.passage-language` | Tag Passage Language | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `scene.remove` | Move Scene to Removed | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `scene.removed-list` | Show Removed Scenes | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `scene.rename` | Rename Scene | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `scene.restore` | Restore Selected Scene | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `scene.subchapter` | New Chapter in Section | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `scene.toggle-inclusion` | Move Scene Between Included and Excluded | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `scene.word-count-policy` | Set Scene Word-count Policy | Scene | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |

### Pane and buffer operations

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `compile.scrivener-layout` | Compile with Imported Layout… | Publish | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.find-panel` | Find in Manuscript | Edit | Ctrl+F (declared) | Ctrl+F (global) (unapproved) | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.close` | Close Pane | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.grow` | Grow Focused Pane | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.load-layout` | Load Layout… | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.maximize` | Maximize Current Window | View | F12 (declared) | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.next` | Next Pane | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.only` | Single View | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.prefix` | Pane Commands… | View | Ctrl+\ (declared) | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.previous` | Previous Pane | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.restore-layout` | Restore Window Layout | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.return-to-writing` | Return to Writing | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.save-layout` | Save Layout… | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.shrink` | Shrink Focused Pane | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.split-side-by-side` | Split side-by-side | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.split-top-bottom` | Split top-to-bottom | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |

### Research and reference operations

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `edit.preferences` | Editor Preferences… | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `mention.appearances` | Find Confirmed References | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `reading.annotation-jump` | Jump to Annotation | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `reading.jump` | Jump to Reading Offset | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `reading.links` | List Reading Links | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `reading.list-annotations` | List Reading Annotations | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `reading.list-terms` | List Reading Terms | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `research.restore-reference` | Restore Selected Reference | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `search.refs` | Find References | Navigate | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `series.references` | Read Series References | Series | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.pin-reference` | Pin Reference Pane | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.reference-diagnostics` | Open Compile Diagnostics Reference | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.reference-layout` | Set Reference Split Layout | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `view.reference-outline` | Open Outline Reference | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.reference-search` | Open Search Results Reference | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `view.reference-timeline` | Open Timeline Reference | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.toggle-references` | Hide or Show Reference Panes | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.move-reference-earlier` | Move Pane Earlier | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.move-reference-later` | Move Pane Later | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `window.swap-sides` | Swap Editor and Reference Sides | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |

### Text editing and manipulation

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `edit.delete-paragraph` | Delete Paragraph | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.delete-sentence` | Delete Sentence | Edit | None declared; implicit handler not excluded | Ctrl+Shift+Delete (editor) (unapproved) | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.delete-word` | Delete Word | Edit | Ctrl+Backspace (declared) | Ctrl+Backspace (editor) (unapproved) | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.indent` | Indent Paragraph | Format | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.insert-date-time` | Insert Date and Time | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.insert-date` | Insert Date | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.insert-time` | Insert Time | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.lowercase` | lowercase | Format | None declared; implicit handler not excluded | Ctrl+Shift+L (editor) (unapproved) | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.macro-define` | Define Edit Macro | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.macro-preview` | Preview Named Edit Macro | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.macro-record` | Record Edit Macro | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.macro-run` | Run Named Edit Macro | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.macro-stop` | Stop Macro Recording | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.macro` | Run Edit Macro | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.register-insert` | Insert Editor Register | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.register-rotate` | Rotate Editor Registers | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.register-save` | Save Editor Register | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.snippet-preview` | Preview Effective Snippet | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.snippet-save` | Define Session Snippet | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.snippet-user-insert` | Insert Personal Snippet | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.snippet-user-preview` | Preview Personal Snippet | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.snippet-user-remove` | Remove Personal Snippet | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.snippet-user-set` | Define Personal Snippet | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.text-expand` | Expand Abbreviation | Insert | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.text-expansion-remove` | Remove Text Expansion | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.text-expansion-set` | Set Text Expansion | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.text-expansion-user-remove` | Remove Personal Text Expansion | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.text-expansion-user-set` | Set Personal Text Expansion | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.text-expansion-user` | Personal Text Expansion Settings | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.text-expansion` | Project Text Expansion Settings | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.title-case` | Title Case | Format | None declared; implicit handler not excluded | Ctrl+Shift+T (editor) (unapproved) | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.unindent` | Unindent Paragraph | Format | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.uppercase` | UPPERCASE | Format | None declared; implicit handler not excluded | Ctrl+Shift+A (editor) (unapproved) | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `plotline.create` | New Plotline | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `plotline.link` | Link Plotline to Scene | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `plotline.shares` | Set Plotline Word Shares | Plot | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `project.word-count-policy` | Set Word-count Policy | Project | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `view.cards` | Outline — Scene Cards | View | F3 (declared) | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `view.timeline` | Timeline | View | F8 (declared) | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |

### Text selection and related operations

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `comment.create` | Comment on Selection | Review | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `compile.selected-expand-transclusions` | Compile Selected Stages with Transclusions | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `compile.selected` | Compile Selected Stages | Compile | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `edit.delete-selection` | Delete Selection | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.select-paragraph` | Select Paragraph | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.select-sentence` | Select Sentence | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `edit.select-word` | Select Word | Edit | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `editor.narrow-passage` | Narrow to Selection | View | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `revision.restore-hunk` | Restore Selected Revision Hunk | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `revision.restore-lines` | Restore Selected Snapshot Lines | File | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `series.remove-selected-book` | Remove Selected Book from Series… | Series | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `series.restore-selected-book` | Restore Selected Book to Series | Series | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `series.select` | Select Series | Series | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |

### Writing challenges and targets

| Command ID | Operation | Context | Current binding | Proposed binding | Conflict or terminal limitation | Implementation status |
|---|---|---|---|---|---|---|
| `challenge.finish` | Finish Writing Challenge | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; effect and availability unverified |
| `challenge.idle` | Set Kamikaze Idle Threshold | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
| `challenge.start` | Start Writing Challenge | Tools | None declared; implicit handler not excluded | None | Context, inheritance and terminal delivery require audit | Registered; arguments/form and effect require verification |
