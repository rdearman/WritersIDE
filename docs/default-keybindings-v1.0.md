# Proposed Standard keybindings — v1.0

**Review only. Not activated.** Edit [`default-keybindings-v1.0.proposed.toml`](default-keybindings-v1.0.proposed.toml), not this generated reference. No active defaults, user preferences or project keymaps are changed. Individual assignments require author approval and a separate implementation issue.

## Regenerate and validate

From the repository root:

```sh
cargo test --offline -p writers-ide-terminal --bin writers-ide-terminal keymap_proposal::regenerate_reference -- --ignored --exact
cargo test --offline -p writers-ide-terminal --bin writers-ide-terminal keymap_proposal::proposal_and_reference_are_valid -- --exact
```

The first command reads the editable TOML and regenerates only this document. The second uses the application's actual `KeymapFile`, key parser, command registry and context/conflict validators, checks this reference is current and enforces the 80% proposed-allocation target. Neither command starts the application or installs a keymap.

## Scope and coverage

Registry: **417 IDs**, **414 distinct dispatch actions**. Aliases sharing an action count once; legacy actions are distinguished by their dispatch target. Palette aliases and alternative shortcuts do not increase the denominator.

**Proposed allocation: 414/414 (100.0%)** distinct actions have an explicit proposed route. **44/414 (10.6%)** have a proposed non-menu binding. These are configuration coverage measures, not functional acceptance or measured terminal reachability. In particular, menu descendants need the dispatcher work below; inherited bindings are listed separately and do not inflate proposed coverage.

All registry entries are conservatively included, including advanced commands and argument-taking actions. A binding does not establish that its command is complete, available in every workspace or usable without further author-facing forms. Commands absent from the registry are explicitly listed below, outside this denominator.

## Context and inheritance

Native TOML supports `profile`, `[bindings]` (function-key workspaces), `[commands]` (global single chords), and `[contexts.editor|navigation|dialog|menu]` (1–4 chords). This proposal does not invent new schema fields. Modified chords use `+`; sequential strokes use commas. Examples: `Alt+F, n, p` means Alt+F, release, N, release, P.

`global` bindings are checked before contextual ones. `editor` currently means the Editor workspace, including some read-only activities; `navigation` means every other non-modal workspace, not Outline alone. Dialog and menu capture precede ordinary editing. The approved finer-grained authoring contexts must be enforced before activation.

Unspecified bindings inherit Standard, then user overrides, then project overrides; this is an override file, not a replacement/unbinding schema. A configured global alias replaces that command's displayed inherited alternatives. Contextual aliases do not remove its global defaults. Reserved Ctrl+S/Z/Y/Shift+Z/G/Tab and F3/Shift+F3 cannot currently be restated in TOML; their actual registry defaults are shown as inherited. Optional F-keys never provide the only proposed route.

## Approved menu families

| Menu | Opener | Stable command |
|---|---|---|
| File | `Alt+F` | `menu.file` |
| Edit | `Alt+E` | `menu.edit` |
| Insert | `Alt+I` | `menu.insert` |
| Format | `Alt+O` | `menu.format` |
| Navigate | `Alt+N` | `menu.navigate` |
| View | `Alt+V` | `menu.view` |
| Buffer | `Alt+B` | `menu.buffer` |
| Review | `Alt+R` | `menu.review` |
| Publish | `Alt+P` | `menu.publish` |
| Tools | `Alt+T` | `menu.tools` |
| Help | `Alt+H` | `menu.help` |
| Outline | `Alt+U` | `menu.scene` |
| Research | `Alt+S` | `menu.research` |

Menu descendants below are flat mnemonic labels, not cascading visual submenus. The two-letter command labels are proposals, not already-approved individual assignments. They allow large menus without arbitrary Ctrl-prefix families; they must be visibly labelled, prefix-free and accept rapid input before rendering.

## Required implementation and conflict audit

**Do not install this proposal yet.** Native parsing and same-context validation pass, but do not prove runtime menu traversal. Current global menu openers consume the first chord, whereas native sequences expect to receive the whole sequence in one context. A menu bridge must retain the opener, display mnemonic labels and dispatch subsequent printable strokes; arbitrary cross-context sequences must not bypass modal capture. This is a known implementation dependency, not a resolved conflict.

- Menu bridge required: global `Alt+B` → `menu.buffer` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+E` → `menu.edit` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+F` → `menu.file` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+H` → `menu.help` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+I` → `menu.insert` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+N` → `menu.navigate` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+O` → `menu.format` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+P` → `menu.publish` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+R` → `menu.review` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+S` → `menu.research` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+T` → `menu.tools` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+U` → `menu.scene` currently consumes the opener before `menu` descendants can complete.
- Menu bridge required: global `Alt+V` → `menu.view` currently consumes the opener before `menu` descendants can complete.
- Proposed global `Ctrl+W` → `window.close-buffer` supersedes inherited `Ctrl+W` → `file.close-project`; approval required.

Further baseline conflicts/constraints: F3 names both Cards and Find Next in the registry (workspace/context precedence matters). Ctrl+Tab is reserved and has historical Reference/pane-navigation conflicts; no new assignment is proposed. Ctrl+W conventionally closes a buffer here, replacing its inherited Close Project role only after approval. Broad navigation bindings must be limited to a valid Outline/Cards selection; editor formatting and editing commands must not intercept reference/review/form input. The native validator does not independently resolve these semantic restrictions.

## Unregistered or not natively expressible

| Requirement | Proposal / reason not assigned in TOML |
|---|---|
| Underline | Ctrl+U proposed; no registered underline command, so no fictitious ID is emitted. |
| Insert in Editor | Toggle insert/overtype (thin underline/block caret); no registered command and bare first-stroke Insert is rejected by the native parser. |
| Insert in Outline/Cards | Existing create-scene behavior retained; bare Insert cannot be restated in native TOML. Editor/Outline reuse needs finer contexts. |
| Forward word deletion | Ctrl+Delete proposed; current `edit.delete-word` does not distinguish backward/forward actions in its registry identity. Verify/add the directional operation rather than bind the wrong action. |
| Cut/copy current line | Ctrl+K / Ctrl+Shift+C proposed, subject to terminal interception; no distinct registered line commands. Preserve selection precedence; do not silently relabel selection-only actions. |
| Paste Special, paragraph alignment and other #81 additions | Not represented unless a corresponding registry command exists; no invented IDs or claim of scope completion. |
| Unbinding / scoped Outline-only entries | Native override schema has no explicit unbind, inheritance reset or Outline-specific context. Requires implementation before claiming an authoritative replacement default map. |

## Preserved pane commands and ordinary controls

Ctrl+Backslash (raw 0x1C / Crossterm Ctrl+4 alias), then **Tab, Shift+Tab, 1–4, H, V, X, M, P, ?, Esc** remains unchanged: next/previous pane, numbered pane, horizontal/vertical split, close pane, maximise/restore, layouts, help, cancel. These built-in suffixes are not new TOML assignments; the native sequence parser cannot spell bare Tab or Esc as subsequent chords. No F6 or arrow-based pane focus is introduced.

Ordinary cursor/selection keys, Enter/Escape, Tab/Shift+Tab field traversal and mouse interaction remain native controls, not falsely counted registry commands. Shift+Insert remains chapter creation in Outline/Cards, not a global reassignment of terminal paste. Ctrl+Insert/Shift+Insert clipboard alternatives need capability/context resolution rather than overriding accepted structural insertion silently.

## Terminal / SSH compatibility and UAT checklist

This proposal makes **no new target-terminal verification claim**. Local Linux PTYs cannot establish Windows Terminal/SSH/tmux delivery; Alpha 89 recorded no decoded Ctrl+V despite successful menu Paste. Keep that delivery defect open.

- Alt letters commonly arrive as Esc plus letter; terminal/desktop mnemonics may intercept them. Test every approved opener locally and over SSH/tmux, including rapid suffixes and cancellation.
- Ctrl+I/Tab, Ctrl+M/Enter, Ctrl+H/Backspace and Ctrl+[/Esc share legacy encodings. Ctrl+B/I formatting must not break Tab/forms or tmux's Ctrl+B prefix. Retain menu alternatives.
- Ctrl+S/Q can be intercepted by XON/XOFF; Ctrl+C by terminal signal processing; Ctrl+Z by job control; Ctrl+W by browser-hosted terminals. Verify actual events, not shortcut-label presence.
- Ctrl+Shift+letter may collapse to Ctrl+letter without an enhanced keyboard protocol. Ctrl+Shift+C/V is often intercepted by the terminal clipboard; prefer ordinary Ctrl+C/V when delivered and keep menus usable.
- Ctrl+Backspace/Delete, Shift+Insert, Ctrl+Shift+Insert and shifted arrows vary by terminal. Test byte/event decoding and focused-context routing separately. Ctrl+Backslash/Ctrl+4 and Ctrl+//Ctrl+7 aliases must remain safe.
- Verify global/context/inherited precedence, approved overrides, ambiguous prefixes, unavailable commands, invalid-config recovery and guaranteed menu/palette access.
- Verify Standard, WordStar and user/project override isolation; proposal tests never write those locations. Check manuscript typing, Unicode, selection, clipboard, undo/recovery and form controls remain unchanged.
- Exercise every proposed menu route and direct shortcut through the production event loop; confirm visible mnemonic/action equivalence, no cascading menus, shared-pane safety and unchanged accepted pane prefix.

## Complete registry reference

Within each menu, rows are grouped by proposed context; alternatives share a row. `menu` routes are proposed mnemonic traversal and require the bridge above. Inherited entries describe current defaults, not new assignments or guaranteed availability. Unbound registry entries, if any after author edits, are explicitly marked.

### File


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Close Project | `Ctrl+Shift+W` (global); `Alt+F, c, p` (menu) | global defaults replaced by proposed aliases | `file.close-project` — Close this project; previously autosaved manuscript changes remain saved |
| New Project | `Ctrl+N` (global); `Alt+F, n, p` (menu) | global defaults replaced by proposed aliases | `file.new-project` — Choose Fiction or Non-fiction, then create and open a book project |
| Open File Menu | `Alt+F` (global) |  | `menu.file` — Open this top-level menu directly |
| Open Project | `Ctrl+O` (global); `Alt+F, o, p` (menu) | global defaults replaced by proposed aliases | `file.open-project` — Open a Writer's IDE project directory |
| Quit | `Ctrl+Q` (global); `Alt+F, q, u` (menu) | global defaults replaced by proposed aliases | `file.quit` — Leave Writer's IDE; previously autosaved manuscript changes remain saved |
| Save Project As… | `Ctrl+Shift+S` (global); `Alt+F, s, a` (menu) |  | `file.save-as` — Create a validated independent copy of the complete project at a new location |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Add Current Book to Series | `Alt+F, a, c` (menu) |  | Arguments/author form required; `series.add-current` — Register this project in the selected series with a guided title form |
| Back Up Project… | `Alt+F, b, u` (menu) |  | `file.backup-archive` — Create a checksummed whole-project backup archive without changing this project |
| Book Type… | `Alt+F, b, t` (menu) |  | `file.book-type` — View or change whether this project is Fiction, Non-fiction, or Custom |
| Create Series | `Alt+F, c, s` (menu) |  | Arguments/author form required; `series.create` — Create a portable series with a guided directory and title form |
| Import Document… | `Alt+F, i, d` (menu) |  | `file.import-document` — Preview and import plain text, Markdown, or Org-mode as editable manuscript content |
| Import Scrivener Book into Series | `Alt+F, i, b` (menu) |  | Arguments/author form required; `series.import-scrivener` — Choose a Scrivener project and book name, then preview and map its binder |
| Import Scrivener as New Project… | `Alt+F, i, s` (menu) |  | `file.import-scrivener` — Choose a Scrivener project and import its binder hierarchy as a new book |
| Import Scrivener into Current Project… | `Alt+F, i, i` (menu) |  | `file.import-scrivener-current` — Preview and add mapped Scrivener material to the open novel without replacing its content |
| Import Story Bible Profile | `Alt+F, i, p` (menu) |  | Arguments/author form required; `story-profile-import` — Validate and store a typed profile from JSON |
| Import Story Bible Template | `Alt+F, i, t` (menu) |  | Arguments/author form required; `story-template-import` — Add a validated TOML profile template |
| New Book in Series | `Alt+F, n, b` (menu) |  | Arguments/author form required; `series.new-book` — Create and open a separate book with guided folder and title forms |
| Open Series Books | `Alt+F, o, s` (menu) |  | `series.open` — Show books in the selected or current series; Enter opens a book |
| Open Text File… | `Alt+F, o, t` (menu) |  | `file.open-text` — Open a UTF-8 text, Markdown, or Org file read-only in the focused pane where safe |
| Read Series References | `Alt+F, r, r` (menu) |  | `series.references` — Browse imported research and notes from all member books as read-only references |
| Recent Projects | `Alt+F, r, p` (menu) |  | `file.recent-projects` — Open a project from the portable list of recently used projects |
| Remove Selected Book from Series… | `Alt+F, r, s` (menu) |  | `series.remove-selected-book` — Remove only the selected book's series membership; keep its project and manuscript |
| Restore Selected Book to Series | `Alt+F, r, b` (menu) |  | `series.restore-selected-book` — Restore the selected book's original series membership and position |
| Save Project | `Alt+F, s, p` (menu) | `Ctrl+S` | `file.save` — Save the current manuscript and project changes; prompts for a permanent location on the first save |
| Select Series | `Alt+F, s, s` (menu) |  | Arguments/author form required; `series.select` — Open an existing series with a guided directory form |
| Show Removed Books | `Alt+F, s, r` (menu) |  | `series.removed-books` — List books removed from the series without deleting their projects |

### Edit


#### editor

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Delete Sentence | `Ctrl+Shift+Delete` (editor); `Alt+E, s, d` (menu) |  | `edit.delete-sentence` — Delete the sentence at the cursor; Undo restores it |
| Delete Word | `Ctrl+Backspace` (editor); `Alt+E, d, w` (menu) | `Ctrl+Backspace` | `edit.delete-word` — Delete the word at the cursor; Undo restores it |
| Duplicate Selection or Paragraph | `Ctrl+D` (editor); `Alt+E, d, o` (menu) |  | `edit.duplicate-selection` — Duplicate selected text or the paragraph containing the cursor |

#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Copy Selection | `Ctrl+C` (global); `Alt+E, s, c` (menu) | global defaults replaced by proposed aliases | `edit.copy-selection` — Copy selected manuscript text to the local clipboard |
| Cut Selection | `Ctrl+X` (global); `Alt+E, c, s` (menu) | global defaults replaced by proposed aliases | `edit.cut-selection` — Move selected manuscript text to the local clipboard |
| Find and Replace | `Ctrl+H` (global); `Alt+E, f, a` (menu) | global defaults replaced by proposed aliases | `search.replace-panel` — Open the bottom Find and Replace panel |
| Find in Manuscript | `Ctrl+F` (global); `Alt+E, f, i` (menu) | global defaults replaced by proposed aliases | `search.find-panel` — Open the bottom Find panel |
| Open Edit Menu | `Alt+E` (global) |  | `menu.edit` — Open this top-level menu directly |
| Paste | `Ctrl+V` (global); `Alt+E, p, a` (menu) | global defaults replaced by proposed aliases | `edit.paste-clipboard` — Insert text from the local clipboard at the editor cursor |
| Select All | `Ctrl+A` (global); `Alt+E, s, a` (menu) | global defaults replaced by proposed aliases | `edit.select-all` — Select all text in the current manuscript document |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Accept or Reject DOCX Revisions | `Alt+E, a, o` (menu) |  | Arguments/author form required; `review.docx` — Choose a tracked-changes view and three-way merge it into a scene |
| Add Multi-cursor | `Alt+E, a, m` (menu) |  | Arguments/author form required; `edit.cursor-add` — Add an editing cursor at grapheme row and column |
| Change Outline Type… | `Alt+E, c, o` (menu) |  | `document.convert-heading` — Change a structural item's type when its contents are compatible |
| Clear Multi-cursors | `Alt+E, c, m` (menu) |  | `edit.cursor-clear` — Return to the primary editor cursor |
| Clear Temporary Mark | `Alt+E, c, t` (menu) |  | Arguments/author form required; `edit.mark-clear` — Remove a session-only manuscript mark |
| Cycle Previous Yank | `Alt+E, c, p` (menu) |  | `edit.yank-pop` — Replace the last yank with the next retained kill-ring entry |
| Define Edit Macro | `Alt+E, d, e` (menu) |  | Arguments/author form required; `edit.macro-define` — Save a reusable, data-only edit macro |
| Delete Paragraph | `Alt+E, d, p` (menu) |  | `edit.delete-paragraph` — Delete the paragraph at the cursor; Undo restores it |
| Delete Selection | `Alt+E, d, s` (menu) |  | `edit.delete-selection` — Delete selected manuscript text; Undo restores it |
| Edit Assembly Scenes | `Alt+E, e, a` (menu) |  | Arguments/author form required; `assembly.edit` — Open an editable buffer spanning every scene in an assembly |
| Find Next | `Alt+E, f, n` (menu) | `F3` | `search.find-next` — Move to the next match in the active search |
| Find Previous | `Alt+E, f, p` (menu) | `Shift+F3` | `search.find-previous` — Move to the previous match in the active search |
| Insert Editor Register | `Alt+E, i, e` (menu) |  | Arguments/author form required; `edit.register-insert` — Insert a named editor register |
| Insert Kill Ring Entry | `Alt+E, i, k` (menu) |  | Arguments/author form required; `edit.kill-ring-insert` — Insert a retained text entry by its number |
| Insert Multiple Items… | `Alt+E, i, m` (menu) |  | `document.insert-multiple` — Add a numbered run of chapters or sections in outline order |
| Inspect DOCX Review Markup | `Alt+E, i, d` (menu) |  | Arguments/author form required; `review.inspect` — List tracked edits and comments without modifying the source file |
| Join Adjacent Paragraphs | `Alt+E, j, a` (menu) |  | `edit.join-paragraphs` — Join the current paragraph to the next, or to the previous at document end |
| Jump to Passage Bookmark | `Alt+E, j, t` (menu) |  | Arguments/author form required; `edit.bookmark-jump` — Navigate to a saved passage, following stable scene identity |
| Jump to Temporary Mark | `Alt+E, j, m` (menu) |  | Arguments/author form required; `edit.mark-jump` — Jump to a passage marked during this terminal session |
| List Assembly Drafts | `Alt+E, l, a` (menu) |  | `assembly.drafts` — Inspect interrupted or pending assembly edits |
| List Command Sequences | `Alt+E, l, c` (menu) |  | `command-macro.list` — List saved command sequences |
| List Kill Ring | `Alt+E, l, k` (menu) |  | `edit.kill-ring-list` — Inspect retained copied and cut manuscript text |
| List Passage Anchors | `Alt+E, l, p` (menu) |  | `anchor.list` — Inspect anchors in the selected scene |
| List Passage Bookmarks | `Alt+E, l, b` (menu) |  | `edit.bookmark-list` — List saved manuscript passage bookmarks |
| List Temporary Marks | `Alt+E, l, t` (menu) |  | `edit.mark-list` — List volatile marks; these are not saved with the project |
| Merge Editorial Revision | `Alt+E, m, e` (menu) |  | Arguments/author form required; `review.merge` — Three-way merge a reviewed manuscript into a scene and preserve conflicts for inspection |
| Multi-cursor Insert | `Alt+E, m, c` (menu) |  | Arguments/author form required; `edit.multi-insert` — Insert text at multiple original UTF-8 byte offsets |
| Preview Named Edit Macro | `Alt+E, p, n` (menu) |  | Arguments/author form required; `edit.macro-preview` — Preview a macro and repetition count without changing manuscript text |
| Preview Typography Suggestions | `Alt+E, p, t` (menu) |  | `language.typography-preview` — Show optional non-destructive typography suggestions for the current scene language |
| Reattach Passage Anchor | `Alt+E, r, p` (menu) |  | Arguments/author form required; `anchor.move` — Explicitly reattach an anchor to selected bytes |
| Record Command Sequence | `Alt+E, r, c` (menu) |  | Arguments/author form required; `command-macro.record` — Record stable command-registry actions for later replay |
| Record Edit Macro | `Alt+E, e, r` (menu) |  | Arguments/author form required; `edit.macro-record` — Record editor insertions, deletions, cursor movement, and selection changes |
| Redo | `Alt+E, r, e` (menu) | `Ctrl+Y`; `Ctrl+Shift+Z` | `edit.redo` — Redo the last undone manuscript text edit |
| Replace All Active-Buffer Matches | `Alt+E, r, b` (menu) |  | Arguments/author form required; `edit.multi-replace-matches` — Preview replacing every exact match in the active manuscript buffer |
| Replace Multiple Selections | `Alt+E, m, r` (menu) |  | Arguments/author form required; `edit.multi-replace` — Replace grapheme-bounded ranges in the active buffer as one undoable edit |
| Resolve Editorial Conflicts | `Alt+E, e, c` (menu) |  | Arguments/author form required; `review.resolve` — Apply explicit base, local, or reviewed choices to each overlapping hunk |
| Resolve or Reopen Comment | `Alt+E, r, o` (menu) |  | Arguments/author form required; `comment.state` — Change personal comment state |
| Resume Assembly Draft | `Alt+E, r, a` (menu) |  | Arguments/author form required; `assembly.resume` — Resume a durable multi-scene edit buffer by draft ID |
| Rotate Editor Registers | `Alt+E, r, r` (menu) |  | Arguments/author form required; `edit.register-rotate` — Rotate values through two or more named registers |
| Run Command Sequence | `Alt+E, r, s` (menu) |  | Arguments/author form required; `command-macro.run` — Replay a saved command sequence through the shared dispatcher |
| Run Edit Macro | `Alt+E, r, m` (menu) |  | Arguments/author form required; `edit.macro` — Apply an undoable selection or line edit macro |
| Run Named Edit Macro | `Alt+E, r, n` (menu) |  | Arguments/author form required; `edit.macro-run` — Apply a saved macro once or a bounded number of times |
| Save Editor Register | `Alt+E, s, e` (menu) |  | Arguments/author form required; `edit.register-save` — Save the selection or current line in a named register |
| Save Passage Bookmark | `Alt+E, s, b` (menu) |  | Arguments/author form required; `edit.bookmark-save` — Save a named stable-ID bookmark for the current passage |
| Select Paragraph | `Alt+E, s, p` (menu) |  | `edit.select-paragraph` — Select the non-empty paragraph containing the editor cursor |
| Select Sentence | `Alt+E, s, s` (menu) |  | `edit.select-sentence` — Select the sentence containing or following the editor cursor |
| Select Word | `Alt+E, s, w` (menu) |  | `edit.select-word` — Select the word at or immediately after the editor cursor |
| Set Temporary Mark | `Alt+E, s, t` (menu) |  | Arguments/author form required; `edit.mark-set` — Mark the current manuscript passage for this terminal session |
| Stop Command Recording | `Alt+E, s, r` (menu) |  | `command-macro.stop` — Save the currently recorded command sequence |
| Stop Macro Recording | `Alt+E, s, m` (menu) |  | `edit.macro-stop` — Save the currently recorded edit macro |
| Undo | `Alt+E, u, n` (menu) | `Ctrl+Z` | `edit.undo` — Undo the last manuscript edit or scoped replacement |

### Insert


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Insert Menu | `Alt+I` (global) |  | `menu.insert` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Create Story Link | `Alt+I, c, s` (menu) |  | Arguments/author form required; `link.create` — Create a typed link between stable entities |
| Expand Abbreviation | `Alt+I, e, a` (menu) |  | `edit.text-expand` — Expand the abbreviation immediately before the editor cursor |
| Find Broken Links | `Alt+I, f, b` (menu) |  | `link.broken` — Report links with missing entities or anchors |
| Insert Date | `Alt+I, i, d` (menu) |  | `edit.insert-date` — Insert today's date using the project date format |
| Insert Date and Time | `Alt+I, i, a` (menu) |  | `edit.insert-date-time` — Insert the current date and time using project formats |
| Insert File… | `Alt+I, i, f` (menu) |  | `edit.insert-file` — Insert UTF-8 text from a selected file at the manuscript cursor |
| Insert Snippet… | `Alt+I, i, s` (menu) |  | Arguments/author form required; `edit.snippet-insert` — Choose and insert a project or personal snippet |
| Insert Time | `Alt+I, i, t` (menu) |  | `edit.insert-time` — Insert the current local time using the project time format |
| Open Direct Prose Unit | `Alt+I, o, d` (menu) |  | Arguments/author form required; `document.open-content-unit` — Open a chapter or section prose document by stable ID |
| Remove Story Link | `Alt+I, r, s` (menu) |  | Arguments/author form required; `link.delete` — Remove a typed connection by selecting its endpoints and type |
| Show Backlinks | `Alt+I, s, b` (menu) |  | Arguments/author form required; `link.backlinks` — List links that target an entity |
| Show Outgoing Links | `Alt+I, s, o` (menu) |  | Arguments/author form required; `link.outgoing` — List outgoing links from an entity |
| Special Character… | `Alt+I, s, c` (menu) |  | `edit.insert-special-character` — Search and insert a Unicode character or enter its code point |

### Format


#### editor

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Bold Selection | `Ctrl+B` (editor); `Alt+O, b, s` (menu) |  | `edit.bold-selection` — Apply or remove bold formatting on the selected prose |
| Italic Selection | `Ctrl+I` (editor); `Alt+O, i, s` (menu) |  | `edit.italic-selection` — Apply or remove italic formatting on the selected prose |
| Title Case | `Ctrl+Shift+T` (editor); `Alt+O, t, c` (menu) |  | `edit.title-case` — Capitalise the first letter of each word in the selected text or current paragraph |
| UPPERCASE | `Ctrl+Shift+A` (editor); `Alt+O, u, e` (menu) |  | `edit.uppercase` — Change the selected text or current paragraph to uppercase |
| lowercase | `Ctrl+Shift+L` (editor); `Alt+O, l, o` (menu) |  | `edit.lowercase` — Change the selected text or current paragraph to lowercase |

#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Format Menu | `Alt+O` (global) |  | `menu.format` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Indent Paragraph | `Alt+O, i, p` (menu) |  | `edit.indent` — Indent the selected paragraphs or the current paragraph |
| Reflow Paragraph | `Alt+O, r, p` (menu) |  | `edit.reflow-paragraph` — Wrap the selected paragraphs or current paragraph to a readable width |
| Unindent Paragraph | `Alt+O, u, p` (menu) |  | `edit.unindent` — Remove one indentation level from the selected paragraphs or current paragraph |

### Navigate


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Navigate Menu | `Alt+N` (global) |  | `menu.navigate` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Analytics | `Alt+N, a, n` (menu) | `F9` | `view.analytics` — Open an advanced workspace |
| Apply Replacement Preview | `Alt+N, a, r` (menu) |  | `search.replace-apply` — Apply the current replacement preview after stale-content checks |
| Cancel Replacement Preview | `Alt+N, c, r` (menu) |  | `search.replace-cancel` — Discard the current replacement preview without changing files |
| Characters | `Alt+N, c, h` (menu) |  | `view.characters` — Open an advanced workspace |
| Check Query Assertions | `Alt+N, c, a` (menu) |  | Arguments/author form required; `search.query-assert-check` — Evaluate saved count assertions against refreshed results |
| Clear Query View | `Alt+N, c, q` (menu) |  | `search.clear-query` — Leave the current virtual collection |
| Dashboard | `Alt+N, d, a` (menu) | `F1` | `view.dashboard` — Open an advanced workspace |
| Demote Selected Item | `Alt+N, d, s` (menu); `Shift+Right` (navigation) | `Shift+Right (Outline/Cards)` | `outline.demote` — Nest a section or chapter under the preceding section |
| Export Emacs TAGS Index | `Alt+N, e, e` (menu) |  | `search.tags-export` — Build an etags-compatible index of stable project symbols |
| Find References | `Alt+N, f, r` (menu) |  | Arguments/author form required; `search.refs` — Find raw prose occurrences of a story name or alias |
| Find in All Open Files | `Alt+N, f, i` (menu) |  | `search.find-open` — Open the Find panel scoped to open manuscripts and buffers |
| Find in Project | `Alt+N, f, p` (menu) |  | `search.find-project` — Open the Find panel scoped to all manuscript scenes |
| Go to Definition | `Alt+N, g, t` (menu) |  | Arguments/author form required; `search.tags` — Search stable story symbols and jump to a definition |
| Inspect Query Match Evidence | `Alt+N, i, q` (menu) |  | Arguments/author form required; `search.query-evidence` — Show stable story-model sources attached to a query result |
| Issues | `Alt+N, i, s` (menu) | `F11` | `view.issues` — Open an advanced workspace |
| List Current Scene Occurrences | `Alt+N, l, c` (menu) |  | Arguments/author form required; `search.occur` — Find a literal term in the current scene and navigate its matches |
| List Saved Queries | `Alt+N, l, s` (menu) |  | `search.list-queries` — List saved structured queries |
| Manuscript | `Alt+N, m, a` (menu) | `F4` | `view.editor` — Write and revise manuscript text |
| Manuscript Assemblies | `Alt+N, a, m` (menu) |  | `view.assemblies` — Open an advanced workspace |
| Narrow to Selection | `Alt+N, n, t` (menu) |  | `editor.narrow-passage` — Restrict the editing view to the selected passage without removing surrounding text |
| Next Search Query | `Alt+N, n, s` (menu) |  | `search.history-newer` — Recall a newer query or restore the in-progress query |
| Open Scene in Focused Pane… | `Alt+N, o, s` (menu) |  | `scene.open` — Choose a manuscript scene to open in the focused editor pane |
| Open Workspace | `Alt+N, o, w` (menu) |  | Arguments/author form required; `workspace.open` — Switch to a named workspace |
| Outline | `Alt+N, o, u` (menu) | `F2` | `view.outline` — View and organise chapters and scenes |
| Planning Boards | `Alt+N, p, b` (menu) |  | `view.planning-boards` — Open an advanced workspace |
| Plot Grid | `Alt+N, p, g` (menu) | `F5` | `view.plot-grid` — Open an advanced workspace |
| Preview Find and Replace | `Alt+N, p, f` (menu) |  | Arguments/author form required; `search.replace-preview` — Review proposed replacements before changing manuscript files |
| Previous Search Query | `Alt+N, p, q` (menu) |  | `search.history-older` — Recall an older query in the Find panel |
| Promote Selected Item | `Alt+N, p, s` (menu); `Shift+Left` (navigation) | `Shift+Left (Outline/Cards)` | `outline.promote` — Move a section or chapter one level towards the manuscript root |
| Reference | `Alt+N, r, e` (menu) | `F13` | `view.reading` — Browse imported reference materials |
| Replace Next in Current Scene | `Alt+N, r, i` (menu) |  | `search.replace-next` — Replace the next match from the editor cursor as one undoable edit |
| Research | `Alt+N, r, a` (menu) |  | `view.research` — Open an advanced workspace |
| Return to Next Position | `Alt+N, r, n` (menu) |  | `search.next-position` — Return to the manuscript location left by Return to Previous Position |
| Return to Previous Position | `Alt+N, r, t` (menu) |  | `search.return-position` — Return to the editor location before the last manuscript jump |
| Revisions | `Alt+N, r, v` (menu) | `F14` | `view.revisions` — Open an advanced workspace |
| Run Saved Query | `Alt+N, r, s` (menu) |  | Arguments/author form required; `search.saved-query` — Open a saved dynamic scene collection |
| Save Query Assertions | `Alt+N, s, q` (menu) |  | Arguments/author form required; `search.query-assert-save` — Persist count assertions for a saved query |
| Save Scene Query | `Alt+N, s, s` (menu) |  | Arguments/author form required; `search.save-query` — Save structured scene filters |
| Search | `Alt+N, s, e` (menu) |  | `view.search` — Open an advanced workspace |
| Search Manuscript Text | `Alt+N, s, m` (menu) |  | Arguments/author form required; `search.grep` — Find a literal term across manuscript scenes |
| Search Project | `Alt+N, s, p` (menu) |  | Arguments/author form required; `search.project` — Search all indexed project content |
| Series Books | `Alt+N, s, b` (menu) |  | `view.series` — Open an advanced workspace |
| Set Nested Query Expression | `Alt+N, s, n` (menu) |  | Arguments/author form required; `search.query-expression` — Set a JSON AND/OR/NOT expression on a saved query |
| Story Bible | `Alt+N, b, s` (menu) | `F7` | `view.story-bible` — Open an advanced workspace |
| Timeline | `Alt+N, t, i` (menu) | `F8` | `view.timeline` — Open an advanced workspace |
| Undo Last Scoped Replacement | `Alt+N, u, l` (menu) |  | `search.replace-undo` — Restore all scenes from the last confirmed replacement operation |
| Widen Editing View | `Alt+N, w, e` (menu) |  | `editor.widen` — Restore the full scene and outline after narrowing |

### View


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open View Menu | `Alt+V` (global) |  | `menu.view` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Close Pane | `Alt+V, c, p` (menu) | `Ctrl+\, X` | `window.close` — Close the focused pane without deleting its buffer or project document |
| Follow Scene Card | `Alt+V, f, s` (menu) |  | `view.follow-scene-card` — Open a scene-card reference that follows the active scene |
| Grow Focused Pane | `Alt+V, g, f` (menu) |  | `window.grow` — Move the nearest divider to give the focused pane more room |
| Hide or Show Reference Panes | `Alt+V, h, o` (menu) |  | `view.toggle-references` — Temporarily hide reference panes without closing their buffers |
| Load Layout… | `Alt+V, l, l` (menu) |  | `window.load-layout` — Restore a named window arrangement for currently open views |
| Maximize Current Window | `Alt+V, m, c` (menu) | `F12`; `Ctrl+\, M` | `window.maximize` — Expand the currently focused editor or reference pane |
| Move Pane Earlier | `Alt+V, m, p` (menu) |  | `window.move-reference-earlier` — Move the focused pane earlier in the split order |
| Move Pane Later | `Alt+V, m, l` (menu) |  | `window.move-reference-later` — Move the focused pane later in the split order |
| Next Pane | `Alt+V, n, p` (menu) | `Ctrl+\, Tab` | `window.next` — Move focus to the next visible pane without changing its buffer |
| Open Compile Diagnostics Reference | `Alt+V, o, c` (menu) |  | `view.reference-diagnostics` — Show current compile diagnostics in a read-only reference pane; use compile-jump N to open a source-linked finding |
| Open Outline Reference | `Alt+V, o, o` (menu) |  | `view.reference-outline` — Show the manuscript hierarchy in a read-only reference pane |
| Open Search Results Reference | `Alt+V, o, r` (menu) |  | Arguments/author form required; `view.reference-search` — Show project search results in a reference pane |
| Open Timeline Reference | `Alt+V, o, t` (menu) |  | `view.reference-timeline` — Show chronological scenes and events in a reference pane |
| Outline — Scene Cards | `Alt+V, o, s` (menu) | `F3` | `view.cards` — Show the same manuscript outline as ordered scene cards |
| Pane Commands… | `Alt+V, p, c` (menu) | `Ctrl+\` | `window.prefix` — Arm the pane command prefix, then choose a pane number or command |
| Pin Reference Pane | `Alt+V, p, r` (menu) |  | `view.pin-reference` — Keep the selected reference pane on its current entity |
| Previous Pane | `Alt+V, p, p` (menu) | `Ctrl+\, Shift+Tab` | `window.previous` — Move focus to the previous visible pane without changing its buffer |
| Restore Window Layout | `Alt+V, r, w` (menu) |  | `window.restore-layout` — Restore the prior split layout |
| Return to Writing | `Alt+V, r, t` (menu) |  | `window.return-to-writing` — Return focus to the manuscript editor |
| Save Layout… | `Alt+V, s, l` (menu) |  | `window.save-layout` — Save the current recursive window arrangement under a name |
| Set Reference Split Layout | `Alt+V, s, r` (menu) |  | Arguments/author form required; `view.reference-layout` — Choose automatic, side-by-side, or stacked editor/reference panes |
| Show Formatting Marks | `Alt+V, s, f` (menu) |  | `view.formatting-marks` — Toggle display-only paragraph, line-break and tab marks |
| Show Source | `Alt+V, s, s` (menu) |  | `view.rendered-markdown` — Switch this pane between formatted prose and its canonical Markdown source |
| Shrink Focused Pane | `Alt+V, s, p` (menu) |  | `window.shrink` — Move the nearest divider to give the focused pane less room |
| Single View | `Alt+V, v, s` (menu) |  | `window.only` — Keep the focused view and close the other panes |
| Split side-by-side | `Alt+V, s, b` (menu) | `Ctrl+\, V` | `window.split-side-by-side` — Add an empty scratch buffer to the right of the focused pane |
| Split top-to-bottom | `Alt+V, s, t` (menu) | `Ctrl+\, H` | `window.split-top-bottom` — Add an empty scratch buffer below the focused pane |
| Swap Editor and Reference Sides | `Alt+V, s, e` (menu) |  | `window.swap-sides` — Swap the spatial positions of the editor and reference pane group |
| Switch View… | `Alt+V, s, v` (menu) |  | `window.switch-view` — Search open and available manuscript and reference views |

### Buffer


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Close Buffer | `Ctrl+W` (global); `Alt+B, c, b` (menu) |  | `window.close-buffer` — Close the focused document buffer without closing its pane |
| Next Buffer | `Ctrl+PageDown` (global); `Alt+B, n, b` (menu) |  | `window.next-buffer` — Display the next loaded document buffer in the focused pane |
| Open Buffer Menu | `Alt+B` (global) |  | `menu.buffer` — Open this top-level menu directly |
| Previous Buffer | `Ctrl+PageUp` (global); `Alt+B, p, b` (menu) |  | `window.previous-buffer` — Display the previous loaded document buffer in the focused pane |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Close Buffer and Pane | `Alt+B, c, a` (menu) |  | `window.close-buffer-and-pane` — Close the focused document buffer and its pane |
| List Buffers… | `Alt+B, l, b` (menu) |  | `window.list-buffers` — List loaded document buffers and their save and pane status |
| New Scratch Buffer | `Alt+B, n, s` (menu) |  | `buffer.new-scratch` — Open a new empty scratch buffer in the focused pane |
| Save Buffer | `Alt+B, b, s` (menu) |  | `buffer.save` — Save the focused buffer |
| Save Buffer As… | `Alt+B, s, a` (menu) |  | `buffer.save-as` — Save the focused buffer to a new destination |
| Switch Buffer… | `Alt+B, s, b` (menu) |  | `window.switch-buffer` — Choose any loaded document buffer for the focused pane |

### Review


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Review Menu | `Alt+R` (global) |  | `menu.review` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Add Character Alias | `Alt+R, a, a` (menu) |  | Arguments/author form required; `character.alias` — Add a searchable character alias |
| Add Coverage Rule | `Alt+R, a, c` (menu) |  | Arguments/author form required; `analysis.coverage-add` — Add a project-local character or plotline appearance requirement |
| Add Event Dependency | `Alt+R, a, e` (menu) |  | Arguments/author form required; `analysis.event-dependency-add` — Record a story-time precedence or prerequisite assertion |
| Add Location Conflict Rule | `Alt+R, a, l` (menu) |  | Arguments/author form required; `analysis.location-rule-add` — Record two locations that cannot overlap in time |
| Change Issue Status | `Alt+R, c, i` (menu) |  | Arguments/author form required; `issue.status` — Update an issue's workflow status |
| Check Coverage Rules | `Alt+R, c, c` (menu) |  | `analysis.coverage-check` — Evaluate saved coverage requirements without changing story data |
| Check Event Dependencies | `Alt+R, c, e` (menu) |  | `analysis.event-dependency-check` — Evaluate saved event-order assertions with uncertainty |
| Check Location Conflict Rules | `Alt+R, c, l` (menu) |  | `analysis.location-rule-check` — Inspect scenes against location rules |
| Chronology Settings | `Alt+R, c, h` (menu) |  | Arguments/author form required; `chronology.settings` — Enable optional story-time analysis and missing-date prompts for this book |
| Comment on Selection | `Alt+R, c, o` (menu) |  | Arguments/author form required; `comment.create` — Attach a personal note to selected manuscript text |
| Compare Snapshot | `Alt+R, c, s` (menu) |  | Arguments/author form required; `revision.diff` — Compare current text to a snapshot |
| Create Snapshot | `Alt+R, c, r` (menu) |  | Arguments/author form required; `revision.snapshot` — Create a labelled scene snapshot |
| Edit Character Field | `Alt+R, e, c` (menu) |  | Arguments/author form required; `character.set` — Update a structured character profile field |
| Edit Event Chronology | `Alt+R, e, e` (menu) |  | Arguments/author form required; `event.edit-time` — Update story-time bounds while preserving manuscript order |
| Find Confirmed References | `Alt+R, f, c` (menu) |  | Arguments/author form required; `mention.appearances` — Navigate confirmed textual mentions; participation remains separate |
| Grammar Check | `Alt+R, g, c` (menu) |  | `proofread.grammar-check` — Check the current scene or manuscript using the offline grammar engine |
| Grammar Settings | `Alt+R, g, s` (menu) |  | `proofread.grammar-settings` — Enable or disable proofreading categories, change severity, or exclude terms |
| Link Character to Scene | `Alt+R, l, t` (menu) |  | Arguments/author form required; `character.link` — Record character participation in a scene |
| Link Event to Scene | `Alt+R, l, s` (menu) |  | Arguments/author form required; `event.link` — Associate a story event with a scene |
| Link Issue to Scene | `Alt+R, l, i` (menu) |  | Arguments/author form required; `issue.link` — Associate an issue with a scene |
| Link Plotline to Scene | `Alt+R, l, p` (menu) |  | Arguments/author form required; `plotline.link` — Assign a plotline and attribution policy |
| List Coverage Rules | `Alt+R, l, c` (menu) |  | `analysis.coverage-list` — List project-local coverage requirements |
| List Event Dependencies | `Alt+R, l, e` (menu) |  | `analysis.event-dependency-list` — Show saved event-order assertions |
| List Location Conflict Rules | `Alt+R, l, l` (menu) |  | `analysis.location-rule-list` — Show author-defined location incompatibilities |
| New Character | `Alt+R, n, c` (menu) |  | Arguments/author form required; `character.create` — Create a character record |
| New Location | `Alt+R, n, l` (menu) |  | Arguments/author form required; `location.create` — Create a location record |
| New Plotline | `Alt+R, n, p` (menu) |  | Arguments/author form required; `plotline.create` — Create a plotline |
| New Story Event | `Alt+R, n, s` (menu) |  | Arguments/author form required; `event.create` — Create a story event |
| New Story Object | `Alt+R, n, o` (menu) |  | Arguments/author form required; `object.create` — Create an object for mention detection |
| New Timed Story Event | `Alt+R, n, t` (menu) |  | Arguments/author form required; `event.create-timed` — Create an event with start and end intervals |
| New Writing Issue | `Alt+R, n, w` (menu) |  | Arguments/author form required; `issue.create` — Create an issue |
| Remove Character Alias | `Alt+R, r, a` (menu) |  | Arguments/author form required; `character.un-alias` — Remove an alias from a character profile |
| Remove Coverage Rule | `Alt+R, r, c` (menu) |  | Arguments/author form required; `analysis.coverage-remove` — Remove a coverage requirement by ID |
| Remove Event Dependency | `Alt+R, r, e` (menu) |  | Arguments/author form required; `analysis.event-dependency-remove` — Delete a saved event-order assertion |
| Remove Location Conflict Rule | `Alt+R, r, l` (menu) |  | Arguments/author form required; `analysis.location-rule-remove` — Delete an author-defined location rule |
| Resolve Save Conflict | `Alt+R, r, s` (menu) |  | `edit.resolve-save-conflict` — Review or recover the unsaved buffer while preserving the saved copy |
| Restore Entire Document from Snapshot | `Alt+R, r, d` (menu) |  | `revision.restore-document` — Replace this document with the selected snapshot after confirmation |
| Restore Selected Revision Hunk | `Alt+R, r, h` (menu) |  | `revision.restore-hunk` — Restore the highlighted snapshot diff hunk |
| Restore Selected Snapshot Lines | `Alt+R, s, s` (menu) |  | Arguments/author form required; `revision.restore-lines` — Restore a line range from a snapshot through the durable save journal |
| Restore Snapshot Range | `Alt+R, r, r` (menu) |  | Arguments/author form required; `revision.restore` — Restore selected snapshot text |
| Scene Comments | `Alt+R, s, e` (menu) |  | `comment.list` — List personal notes and anchor status |
| Set Event Interval Boundaries | `Alt+R, s, i` (menu) |  | Arguments/author form required; `event.edit-time-boundaries` — Choose inclusive or exclusive story-time interval endpoints |
| Set Event Locations | `Alt+R, s, l` (menu) |  | Arguments/author form required; `analysis.event-locations-set` — Replace an event's explicit location associations |
| Set Event Participants | `Alt+R, s, p` (menu) |  | Arguments/author form required; `analysis.event-characters-set` — Replace an event's explicit character participation |
| Set Plotline Word Shares | `Alt+R, s, w` (menu) |  | Arguments/author form required; `plotline.shares` — Set complete basis-point allocations |
| Show Character Profile | `Alt+R, c, p` (menu) |  | Arguments/author form required; `character.profile` — Inspect structured character information |
| Show Event Relationships | `Alt+R, e, s` (menu) |  | `analysis.event-relationships` — Inspect explicit event participants and locations |
| Show Revision History | `Alt+R, s, r` (menu) |  | `revision.history` — List snapshots for a scene |
| Spell Check | `Alt+R, s, c` (menu) |  | `analysis.spellcheck` — Check the current manuscript document; choose a broader scope in review |
| Thesaurus | `Alt+R, t, h` (menu) |  | Arguments/author form required; `analysis.thesaurus` — Look up synonyms in an installed offline thesaurus |
| Update Event Dependency | `Alt+R, u, e` (menu) |  | Arguments/author form required; `analysis.event-dependency-update` — Edit the note on a saved event assertion |
| Update Location Conflict Rule | `Alt+R, u, l` (menu) |  | Arguments/author form required; `analysis.location-rule-update` — Enable, disable or rename a location incompatibility |

### Publish


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Publish Menu | `Alt+P` (global) |  | `menu.publish` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Add Content Unit to Assembly | `Alt+P, a, c` (menu) |  | Arguments/author form required; `assembly.add-content` — Add front matter, chapter prose, or back matter by stable identity |
| Add Scene to Assembly | `Alt+P, a, s` (menu) |  | Arguments/author form required; `assembly.add` — Add a scene without changing canonical placement |
| Compile | `Alt+P, c, o` (menu) |  | `compile.run` — Run the manuscript processing pipeline |
| Compile / Export… | `Alt+P, c, e` (menu) |  | `compile.format` — Choose an output format and destination, then compile the manuscript |
| Compile Assembly | `Alt+P, c, a` (menu) |  | Arguments/author form required; `assembly.compile` — Render an assembly through Compile IR |
| Compile Configuration | `Alt+P, c, c` (menu) |  | Arguments/author form required; `compile.configuration` — List, create, run, rebuild, or clean named project Compile Configurations |
| Compile Results | `Alt+P, c, r` (menu) |  | Arguments/author form required; `compile.results` — Open recent Compile runs, outputs and source-linked findings |
| Compile Selected Stages | `Alt+P, c, s` (menu) |  | Arguments/author form required; `compile.selected` — Run selected processing stages and their dependencies |
| Compile Selected Stages with Transclusions | `Alt+P, s, c` (menu) |  | Arguments/author form required; `compile.selected-expand-transclusions` — Run selected stages with scene inclusions expanded |
| Compile with Imported Layout… | `Alt+P, c, w` (menu) |  | `compile.scrivener-layout` — Choose a saved Scrivener layout, then select a WIDE output format and destination |
| Compile with Transclusions | `Alt+P, c, t` (menu) |  | `compile.expand-transclusions` — Compile a derived view with scene inclusions expanded |
| Create Manuscript Assembly | `Alt+P, c, m` (menu) |  | Arguments/author form required; `assembly.create` — Create an independent edition ordering |
| Diagnostic Suppressions | `Alt+P, d, s` (menu) |  | `compile.suppressions` — Review active, stale, expired, and revoked finding suppressions |
| Include or Exclude Assembly Item | `Alt+P, i, o` (menu) |  | Arguments/author form required; `assembly.include` — Control edition membership |
| Jump to Compile Diagnostic | `Alt+P, j, t` (menu) |  | Arguments/author form required; `compile.jump-diagnostic` — Open the source entity for a numbered Compile diagnostic |
| List Manuscript Assemblies | `Alt+P, l, m` (menu) |  | `assembly.list` — Inspect alternate manuscript arrangements |
| Next Compile Diagnostic | `Alt+P, n, c` (menu) |  | `compile.next-diagnostic` — Navigate to the next current Compile finding |
| Open Compile Output Directory | `Alt+P, o, c` (menu) |  | `compile.open-output-directory` — Open the directory containing the latest successful Compile artifact |
| Preview Document Inclusions | `Alt+P, p, d` (menu) |  | Arguments/author form required; `compile.preview-inclusions` — Preview a derived scene inclusion view |
| Preview Latest Compile Output | `Alt+P, p, l` (menu) |  | `compile.preview-output` — Open the latest successful Compile artifact in the system viewer |
| Previous Compile Diagnostic | `Alt+P, p, c` (menu) |  | `compile.previous-diagnostic` — Navigate to the previous current Compile finding |
| Reorder Assembly Item | `Alt+P, r, a` (menu) |  | Arguments/author form required; `assembly.move` — Reorder content in an assembly only |
| Revoke Diagnostic Suppression | `Alt+P, r, d` (menu) |  | Arguments/author form required; `compile.unsuppress` — Revoke a persisted diagnostic suppression by ID |
| Suppress Compile Finding | `Alt+P, s, f` (menu) |  | Arguments/author form required; `compile.suppress` — Suppress a current finding by rule, scene, or exact finding with a reason |

### Tools


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Command Palette | `Ctrl+P` (global); `Ctrl+Shift+P` (global); `Alt+T, c, p` (menu) | global defaults replaced by proposed aliases | `command.palette-open` — Search the registered command set and dispatch an action |
| Main Menu | `Alt+M` (global); `Ctrl+/` (global); `Alt+T, m, m` (menu) | global defaults replaced by proposed aliases | `menu.main` — Open the hierarchical command menu |
| Open Tools Menu | `Alt+T` (global) |  | `menu.tools` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Add Git Backup Remote | `Alt+T, a, g` (menu) |  | Arguments/author form required; `git.remote-add` — Configure a local or SSH Git remote without embedding credentials in its URL |
| Add Planning Card | `Alt+T, a, p` (menu) |  | Arguments/author form required; `board.add` — Place a supported story entity on a planning board |
| Approve Candidate | `Alt+T, a, c` (menu) |  | Arguments/author form required; `extract.approve` — Approve a candidate after evidence validation |
| Automatic Snapshot on Exit | `Alt+T, a, s` (menu) |  | Arguments/author form required; `git.snapshot-on-exit` — Enable or disable a final local snapshot when closing Writer's IDE: git-auto-snapshot-exit <on\|off> |
| Back Up Branch to Remote | `Alt+T, b, u` (menu) |  | Arguments/author form required; `git.back-up` — Create a local safety snapshot and push the selected branch without force |
| Bind Command Shortcut | `Alt+T, b, s` (menu) |  | Arguments/author form required; `settings.keybinding-set` — Assign a validated modified-key chord to a stable command ID |
| Bind Context Key Sequence | `Alt+T, b, c` (menu) |  | Arguments/author form required; `settings.keybinding-context-set` — Bind one to four simultaneous-key chords in editor, navigation, dialogue, or menu context; list sequential chords with commas |
| Bind User Command Shortcut | `Alt+T, u, b` (menu) |  | Arguments/author form required; `settings.keybinding-user-set` — Assign a command shortcut in the per-user keymap, overridden by project bindings |
| Bind User Context Key Sequence | `Alt+T, b, k` (menu) |  | Arguments/author form required; `settings.keybinding-user-context-set` — Bind a user context sequence; commas separate sequential chords and project sequences take precedence |
| Board List | `Alt+T, b, l` (menu) |  | `board.back` — Return to planning board list |
| Compare Project Snapshots | `Alt+T, c, s` (menu) |  | Arguments/author form required; `git.diff` — Compare two local project snapshots |
| Confirm Entity Mention | `Alt+T, c, e` (menu) |  | Arguments/author form required; `mention.confirm` — Confirm a detected story-bible reference |
| Connect Planning Cards | `Alt+T, c, c` (menu) |  | Arguments/author form required; `board.connect` — Add a labeled relationship between cards on one board |
| Create Planning Board | `Alt+T, c, b` (menu) |  | Arguments/author form required; `board.create` — Create a spatial planning canvas |
| Create Project Snapshot | `Alt+T, p, c` (menu) |  | Arguments/author form required; `git.snapshot` — Commit consistent prose and SQL metadata to local Git history |
| Define Personal Snippet | `Alt+T, d, p` (menu) |  | Arguments/author form required; `edit.snippet-user-set` — Save a reusable snippet in the user's offline TOML configuration |
| Define Session Snippet | `Alt+T, d, s` (menu) |  | Arguments/author form required; `edit.snippet-save` — Store a reusable snippet with an optional ${cursor} marker |
| Dismiss Candidate | `Alt+T, d, c` (menu) |  | Arguments/author form required; `extract.dismiss` — Dismiss a provisional claim while retaining its evidence |
| Dismiss Entity Mention | `Alt+T, d, e` (menu) |  | Arguments/author form required; `mention.dismiss` — Dismiss a false positive mention |
| Duplicate | `Alt+T, d, u` (menu) |  | `document.duplicate-selected` — Make an adjacent copy of the selected scene or prose document, retaining its text and authoring details |
| Editor Preferences… | `Alt+T, e, p` (menu) |  | `edit.preferences` — Choose project-local editing, formatting mark, date and time preferences |
| Export Planning Board | `Alt+T, e, b` (menu) |  | Arguments/author form required; `board.export` — Render a portable Markdown table of this board's cards |
| Export Planning Board SVG | `Alt+T, e, s` (menu) |  | Arguments/author form required; `board.export-svg` — Render a portable SVG diagram with cards and connectors |
| Extract Story Candidates | `Alt+T, e, c` (menu) |  | Arguments/author form required; `extract.propose` — Create provisional Ollama candidates |
| Finish Writing Challenge | `Alt+T, f, w` (menu) |  | `challenge.finish` — Record words written and finish the active timed challenge |
| Insert Personal Snippet | `Alt+T, i, p` (menu) |  | Arguments/author form required; `edit.snippet-user-insert` — Insert a personal snippet even when a project snippet uses the same name |
| Inspect Unicode | `Alt+T, i, u` (menu) |  | `analysis.inspect-unicode` — Find unusual whitespace and invisible characters in the open manuscript document |
| Jump to Story Mention | `Alt+T, j, t` (menu) |  | Arguments/author form required; `mention.jump` — Navigate to a detected passage |
| Keybinding Manager | `Alt+T, k, m` (menu) |  | `settings.keybinding-manager` — Search commands, inspect effective bindings, capture shortcuts, remove bindings, and reset a scope |
| List Approved Knowledge | `Alt+T, l, a` (menu) |  | `extract.knowledge` — Show evidence-linked approved claims |
| List Board Items | `Alt+T, l, b` (menu) |  | Arguments/author form required; `board.list` — Inspect entities placed on a planning board |
| List Command Shortcuts | `Alt+T, l, c` (menu) |  | `settings.keybinding-list` — Inspect project-local command shortcuts |
| List Git Backup Remotes | `Alt+T, l, g` (menu) |  | `git.remotes` — Show configured project remotes |
| List Story Bible Templates | `Alt+T, l, s` (menu) |  | `story-template-list` — Inspect reusable profile templates |
| Manage Snippets… | `Alt+T, s, m` (menu) |  | `edit.snippet-list` — Find commands to add, preview, insert, or remove project and personal snippets |
| Manuscript Statuses… | `Alt+T, m, s` (menu) |  | `project.manuscript-statuses` — Rename, reorder or disable project drafting-status choices |
| Move Planning Card | `Alt+T, m, p` (menu) |  | Arguments/author form required; `board.move` — Change a card's canvas coordinates without affecting story order |
| Open Planning Board | `Alt+T, o, p` (menu) |  | Arguments/author form required; `board.open` — Open a board to inspect and move its cards |
| Personal Text Expansion Settings | `Alt+T, p, e` (menu) |  | Arguments/author form required; `edit.text-expansion-user` — Enable, disable, or list user-wide text expansions |
| Pin Scratchpad Note | `Alt+T, p, n` (menu) |  | Arguments/author form required; `scratchpad.pin` — Pin or unpin a quick-capture note |
| Place Scene on Board | `Alt+T, p, s` (menu) |  | Arguments/author form required; `board.add-scene` — Place a scene without changing manuscript order |
| Preview Effective Snippet | `Alt+T, s, e` (menu) |  | Arguments/author form required; `edit.snippet-preview` — Review expanded text before inserting a project or personal snippet |
| Preview Full Project Restore | `Alt+T, p, f` (menu) |  | Arguments/author form required; `git.restore-preview` — Compare a historical snapshot with committed and working-tree project files |
| Preview Mention at Cursor | `Alt+T, p, m` (menu) |  | `mention.preview-at-cursor` — Show the story-bible context for the mention under the manuscript cursor |
| Preview Personal Snippet | `Alt+T, p, p` (menu) |  | Arguments/author form required; `edit.snippet-user-preview` — Review personal snippet text before inserting it |
| Project Text Expansion Settings | `Alt+T, p, t` (menu) |  | Arguments/author form required; `edit.text-expansion` — Enable, disable, or list project text expansions |
| Promote Scratchpad Note | `Alt+T, n, p` (menu) |  | Arguments/author form required; `scratchpad.promote` — Link a note to a scene or story-bible entity |
| Quick Capture | `Alt+T, q, c` (menu) |  | Arguments/author form required; `scratchpad.create` — Capture a note without leaving the current scene |
| Recover Deleted Scene as New | `Alt+T, r, d` (menu) |  | Arguments/author form required; `git.restore-deleted-scene` — Restore historical prose and core metadata under a fresh scene ID in a chosen chapter |
| Remove Command Shortcut | `Alt+T, c, r` (menu) |  | Arguments/author form required; `settings.keybinding-remove` — Remove a command chord by its key combination |
| Remove Context Key Sequence | `Alt+T, r, k` (menu) |  | Arguments/author form required; `settings.keybinding-context-remove` — Remove a context-specific key sequence |
| Remove Personal Snippet | `Alt+T, r, s` (menu) |  | Arguments/author form required; `edit.snippet-user-remove` — Remove a personal snippet without changing project snippets |
| Remove Personal Text Expansion | `Alt+T, r, e` (menu) |  | Arguments/author form required; `edit.text-expansion-user-remove` — Remove a mapping from the user-wide dictionary |
| Remove Text Expansion | `Alt+T, r, t` (menu) |  | Arguments/author form required; `edit.text-expansion-remove` — Remove a mapping from the project dictionary |
| Remove User Command Shortcut | `Alt+T, u, r` (menu) |  | Arguments/author form required; `settings.keybinding-user-remove` — Remove a command shortcut from the per-user keymap |
| Remove User Context Key Sequence | `Alt+T, r, u` (menu) |  | Arguments/author form required; `settings.keybinding-user-context-remove` — Remove a context sequence from the user keymap |
| Reset Project Command Shortcuts | `Alt+T, p, r` (menu) |  | `settings.keybinding-reset` — Remove the project keymap and use per-user/default bindings |
| Reset User Command Shortcuts | `Alt+T, u, c` (menu) |  | `settings.keybinding-user-reset` — Remove per-user key overrides and return to project/default bindings |
| Resize Planning Card | `Alt+T, r, p` (menu) |  | Arguments/author form required; `board.resize` — Change a planning card's canvas width and height |
| Restore Archived Scene with Original ID | `Alt+T, r, a` (menu) |  | Arguments/author form required; `git.restore-archived-scene` — Reactivate an archived scene from a snapshot while preserving its stable identity |
| Restore Full Project from Snapshot | `Alt+T, r, f` (menu) |  | Arguments/author form required; `git.restore-project` — Requires COMMIT --confirm after reviewing the restore preview |
| Restore Scene from Snapshot | `Alt+T, s, r` (menu) |  | Arguments/author form required; `git.restore-scene` — Restore one scene's historical prose through the journal after snapshotting current state |
| Restore Snapshot as New Project | `Alt+T, r, n` (menu) |  | Arguments/author form required; `git.restore-new` — Reconstruct a validated historical project in a new directory |
| Retrieve Remote Branch | `Alt+T, r, r` (menu) |  | Arguments/author form required; `git.retrieve` — Fetch and apply a fast-forward only after taking a local safety snapshot |
| Review Candidate Proposals | `Alt+T, r, c` (menu) |  | `extract.review` — List provisional, approved, and dismissed candidate claims |
| Save Project as Template | `Alt+T, s, a` (menu) |  | Arguments/author form required; `project.template-save` — Save the current document structure and custom-field definitions without prose |
| Scene Mentions | `Alt+T, s, c` (menu) |  | `mention.list` — Inspect candidate story-bible mentions in the current scene |
| Scratchpad Notes | `Alt+T, s, n` (menu) |  | `scratchpad.list` — List active and promoted scratchpad notes |
| Set Kamikaze Idle Threshold | `Alt+T, s, k` (menu) |  | Arguments/author form required; `challenge.idle` — Set the project-local inactivity threshold for Kamikaze mode |
| Set Personal Text Expansion | `Alt+T, t, s` (menu) |  | Arguments/author form required; `edit.text-expansion-user-set` — Add a literal abbreviation and replacement to the user-wide dictionary |
| Set Prose Document Language | `Alt+T, s, p` (menu) |  | Arguments/author form required; `content.language` — Override the project language for chapter or section prose |
| Set Text Expansion | `Alt+T, s, t` (menu) |  | Arguments/author form required; `edit.text-expansion-set` — Add a literal abbreviation and replacement to the project dictionary |
| Set Word-count Policy | `Alt+T, w, c` (menu) |  | Arguments/author form required; `project.word-count-policy` — Choose Unicode word boundaries or selected unspaced-script grapheme units |
| Show Project History | `Alt+T, s, h` (menu) |  | `git.history` — List local project snapshots |
| Show Story Bible Profile | `Alt+T, s, s` (menu) |  | Arguments/author form required; `story-profile-show` — Inspect typed values for a story entity |
| Start Writing Challenge | `Alt+T, s, w` (menu) |  | Arguments/author form required; `challenge.start` — Start a timed word target; opt-in Kamikaze mode reacts to inactivity |
| Unicode Input Policy… | `Alt+T, u, i` (menu) |  | `analysis.unicode-policy` — Choose how this project handles unusual characters pasted into manuscript text |
| Writing Statistics | `Alt+T, w, s` (menu) | `F9` | `writing.stats` — View manuscript, chapter, scene, session, and target progress |

### Help


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Help Menu | `Alt+H` (global) |  | `menu.help` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Context Help | `Alt+H, c, h` (menu) |  | `help.context` — Show keyboard and command help |
| Restart Tutorial | `Alt+H, t, r` (menu) |  | `help.restart-tutorial` — Restart the guided tutorial from its first step |
| Resume Tutorial | `Alt+H, r, t` (menu) |  | `help.resume-tutorial` — Start the tutorial or return to the saved lesson in its disposable sample project |
| Search Commands | `Alt+H, s, c` (menu) |  | `help.search` — Search registered command names, descriptions and shortcuts offline |
| Show Welcome | `Alt+H, s, w` (menu) |  | `help.show-welcome` — Reopen the startup chooser and restore its next-launch preference |

### Outline


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Outline Menu | `Alt+U` (global) |  | `menu.scene` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Create Direct Prose Unit | `Alt+U, c, d` (menu) |  | Arguments/author form required; `document.new-content-unit` — Add chapter or section prose without creating scenes |
| Delete | `Alt+U, d, e` (menu) |  | `document.delete-selected` — Safely remove the selected manuscript item while retaining recoverable content |
| Edit Metadata… | `Alt+U, e, m` (menu) |  | `scene.field` — Edit planning metadata for the selected scene |
| Edit Scene Chronology | `Alt+U, e, s` (menu) |  | Arguments/author form required; `scene.edit-time` — Set optional start and end story-time intervals for a scene |
| Move Outline Item Down | `Alt+U, m, i` (menu); `Shift+Down` (navigation) | `Shift+Down (Outline/Cards)` | `outline.move-down` — Move the selected chapter or section after its sibling |
| Move Outline Item Up | `Alt+U, m, o` (menu); `Shift+Up` (navigation) | `Shift+Up (Outline/Cards)` | `outline.move-up` — Move the selected chapter or section before its sibling |
| Move Prose Document to Removed | `Alt+U, m, p` (menu) |  | `document.remove-content-unit` — Reversibly remove selected chapter or section prose while retaining its identity and text |
| Move Scene Between Included and Excluded | `Alt+U, m, b` (menu) |  | `scene.toggle-inclusion` — Keep a scene safely while excluding it from the planned manuscript and compile |
| Move Scene Earlier | `Alt+U, m, e` (menu) |  | `scene.move-earlier` — Move the selected scene one position earlier in the manuscript |
| Move Scene Later | `Alt+U, m, l` (menu) |  | `scene.move-later` — Move the selected scene one position later in the manuscript |
| Move Scene to Chapter… | `Alt+U, m, s` (menu) |  | Arguments/author form required; `scene.move` — Move a scene to a chapter and position |
| Move Scene to Removed | `Alt+U, m, t` (menu) |  | `scene.remove` — Reversibly remove the selected scene while preserving its prose and relationships |
| Narrow Outline to Selection | `Alt+U, n, o` (menu) |  | `outline.hoist` — Show only the selected branch in this pane |
| New Chapter | `Alt+U, n, c` (menu); `Shift+Insert` (navigation) | `Shift+Insert (Outline/Cards)` | Arguments/author form required; `structure.chapter` — Create a chapter at the selected outline location |
| New Chapter in Section | `Alt+U, n, i` (menu) |  | Arguments/author form required; `scene.subchapter` — Create a chapter under a section |
| New Scene | `Alt+U, s, n` (menu) | `Insert (Outline/Cards)` | `scene.create` — Create a scene without choosing a chapter; assign its manuscript position later |
| New Section | `Alt+U, n, s` (menu); `Ctrl+Shift+Insert` (navigation) | `Ctrl+Shift+Insert (Outline/Cards)` | Arguments/author form required; `structure.section` — Create a section in the manuscript outline |
| Remove Selected Section or Chapter… | `Alt+U, r, c` (menu) |  | `document.remove-empty-node` — Choose how to retain, rehome or recoverably remove its contents |
| Rename | `Alt+U, r, e` (menu); `Ctrl+R` (navigation) | `Ctrl+R (Outline/Cards)` | `document.rename-heading` — Change the title of the selected section, chapter, scene or prose document |
| Rename Scene | `Alt+U, r, n` (menu) |  | Arguments/author form required; `scene.rename` — Rename a scene without changing its identity |
| Restore Selected Prose Document | `Alt+U, r, s` (menu) |  | `document.restore-content-unit` — Restore removed chapter or section prose to its original location |
| Restore Selected Scene | `Alt+U, r, t` (menu) |  | `scene.restore` — Return the selected removed scene with its original identity, placement and metadata |
| Restore Selected Section or Chapter | `Alt+U, r, o` (menu) |  | `document.restore-node` — Return a removed section or chapter to its original place |
| Set Scene Interval Boundaries | `Alt+U, s, i` (menu) |  | Arguments/author form required; `scene.edit-time-boundaries` — Choose inclusive or exclusive story-time interval endpoints |
| Set Scene Language | `Alt+U, s, l` (menu) |  | Arguments/author form required; `scene.language` — Override the project language for a scene or restore inheritance |
| Set Scene Word-count Policy | `Alt+U, s, w` (menu) |  | Arguments/author form required; `scene.word-count-policy` — Override the project word-count policy for a scene or restore inheritance |
| Set Status… | `Alt+U, s, s` (menu) |  | `scene.status` — Choose a project manuscript status for the selected scene |
| Show Removed Prose Documents | `Alt+U, s, r` (menu) |  | `document.removed-content-units` — Browse removed chapter and section prose documents |
| Show Removed Scenes | `Alt+U, s, h` (menu) |  | `scene.removed-list` — Browse scenes that can be restored to the manuscript |
| Show Removed Sections and Chapters | `Alt+U, s, a` (menu) |  | `document.removed-nodes` — Browse empty sections and chapters that can be restored |
| Tag Passage Language | `Alt+U, t, p` (menu) |  | Arguments/author form required; `scene.passage-language` — Attach a language tag to a stable UTF-8 passage range |
| Widen Outline | `Alt+U, w, o` (menu) |  | `outline.widen` — Show the complete manuscript outline in this pane |
| Write Selected Chapter | `Alt+U, w, s` (menu) |  | `document.write-selected-chapter` — Open or create direct chapter prose without requiring scenes |

### Research


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Research Menu | `Alt+S` (global) |  | `menu.research` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Add Reading Bookmark | `Alt+S, a, b` (menu) |  | Arguments/author form required; `research.bookmark` — Bookmark the current reading position |
| Add Reading Highlight | `Alt+S, a, r` (menu) |  | Arguments/author form required; `research.highlight` — Anchor a highlight to a reference passage |
| Add Reading Note | `Alt+S, a, n` (menu) |  | Arguments/author form required; `research.annotation` — Anchor an annotation to a reference passage |
| Add Reading Term | `Alt+S, a, t` (menu) |  | Arguments/author form required; `research.term` — Add a character, species, or term index entry |
| Follow Reading Link | `Alt+S, f, r` (menu) |  | Arguments/author form required; `research.follow-link` — Navigate to a linked story entity |
| Import Reading Document | `Alt+S, i, r` (menu) |  | Arguments/author form required; `research.import` — Import a text, Markdown, or EPUB reference |
| Jump to Annotation | `Alt+S, j, t` (menu) |  | Arguments/author form required; `reading.annotation-jump` — Navigate to a saved annotation anchor |
| Jump to Bookmark | `Alt+S, j, b` (menu) |  | Arguments/author form required; `reading.bookmark-jump` — Navigate to a saved bookmark anchor |
| Jump to Reading Offset | `Alt+S, j, r` (menu) |  | Arguments/author form required; `reading.jump` — Navigate to a source byte position |
| Link Reference to Story Entity | `Alt+S, l, r` (menu) |  | Arguments/author form required; `research.entity-link` — Link a reading source to a story entity |
| List Reading Annotations | `Alt+S, l, a` (menu) |  | `reading.list-annotations` — List annotations in the current document |
| List Reading Bookmarks | `Alt+S, l, b` (menu) |  | `reading.list-bookmarks` — List bookmarks in the current document |
| List Reading Links | `Alt+S, l, l` (menu) |  | `reading.links` — List entity links from the current document |
| List Reading Terms | `Alt+S, l, t` (menu) |  | `reading.list-terms` — List the current document's terminology index |
| New Research Note | `Alt+S, n, r` (menu) |  | Arguments/author form required; `research.create` — Create a research note |
| Open Reading Document | `Alt+S, o, r` (menu) |  | Arguments/author form required; `research.open` — Open a reference by stable ID |
| Remove Reference from Library | `Alt+S, r, r` (menu) |  | `research.remove-reference` — Hide the selected reference from the library; restore it later from Removed References |
| Restore Selected Reference | `Alt+S, r, s` (menu) |  | `research.restore-reference` — Return the selected removed reference to the library |
| Show Removed References | `Alt+S, s, r` (menu) |  | `research.removed-references` — Browse references that can be restored to the library |
