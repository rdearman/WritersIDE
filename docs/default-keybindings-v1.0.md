# Proposed Standard keybindings — v1.0

**Review only. Not activated.** Edit [`default-keybindings-v1.0.proposed.toml`](default-keybindings-v1.0.proposed.toml), not this generated reference. No active defaults, user preferences or project keymaps are changed. The permanent Analysis menu and contextual Table menu are approved; this incomplete native proposal requires separate author review before default activation under #83.

## Regenerate and validate

From the repository root:

```sh
cargo test --offline -p writers-ide-terminal --bin writers-ide-terminal keymap_proposal::regenerate_reference -- --ignored --exact
cargo test --offline -p writers-ide-terminal --bin writers-ide-terminal keymap_proposal::proposal_and_reference_are_valid -- --exact
```

The first command reads the editable TOML and regenerates only this document. The second uses the application's actual `KeymapFile`, key parser, command registry and context/conflict validators and checks this reference is current. The 80% usable coverage target remains an open release requirement, not a test of allocated strings. Neither command starts the application or installs a keymap.

## Scope and coverage

Registry: **465 IDs**, **462 distinct dispatch actions**. Aliases sharing an action count once; legacy actions are distinguished by their dispatch target. Palette aliases and alternative shortcuts do not increase the denominator.

| Measure | Evidence |
|---|---|
| Visible menu rows with specified mnemonic | 224/224 (100%) of 224 rows in the current approved-row table have a target sequence. This is specification coverage, not working accessibility. |
| Visible rows with candidate native mapping | 99/224 (44.2%); some candidates are partial and the limited menu bridge requires production verification. |
| Visible rows with verified working keyboard routes | Unknown; every contextual route and effect still needs production verification. |
| Distinct author-facing commands with usable default shortcuts | Unknown; the author-facing denominator, runtime precedence and effects are not fully verified. The minimum remains 80%; generic palette access does not count. |
| Author-facing commands custom-bindable | Unknown; the 100% target remains open pending dispatcher, contexts, implicit operations and argument-dialogue audit. |
| Contextual dialogue accessibility | Not measured; field precedence, modal navigation and individual actions require production and human checks. |
| Proposed / implemented / tested | Candidate mappings are listed below. Native parse/conflict tests do not establish production delivery or human acceptance. |

**Explicit proposal allocation: 104/462 (22.5%)** distinct registry actions have a proposed route, of which **46/462 (10.0%)** have a proposed non-menu binding. The denominator conservatively includes all registry actions, including internal or argument-taking entries; the author-facing denominator has not yet been audited. These are allocation counts, not usable coverage: menu routes need dispatcher work, some underlying commands implement only part of the approved action, and neither terminal delivery nor resulting side effects have been verified for this proposal. The 80% usable author-facing target and 100% visible-route target remain unverified and must not be inferred from these numbers. Inherited bindings are listed separately.

All registry entries are conservatively included, including advanced commands and argument-taking actions. A binding does not establish that its command is complete, available in every workspace or usable without further author-facing forms. Commands absent from the registry are explicitly listed below, outside this denominator.

## Context and inheritance

Native TOML supports `profile`, `[bindings]` (function-key workspaces), `[commands]` (global single chords), and `[contexts.editor|navigation|dialog|menu]` (1–4 chords). This proposal does not invent new schema fields. Modified chords use `+`; sequential strokes use commas. `Alt+F, n` means Alt+F, release, then N.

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
| Analysis | `Alt+Y` | `menu.analysis` |
| Publish | `Alt+P` | `menu.publish` |
| Tools | `Alt+T` | `menu.tools` |
| Help | `Alt+H` | `menu.help` |
| Outline | `Alt+U` | `menu.scene` |
| Research | `Alt+S` | `menu.research` |
| Table | `Alt+A` (target only) | **Requires registration** |

## Approved visible rows and candidate registry mappings

This inventory is generated from the approved design and the editable TOML. An ID identifies a candidate existing command, not complete semantics, availability or a working route. **Unmapped** means no candidate has been assigned; it does not by itself establish that no underlying command exists. Direct shortcuts are approved target assignments, not evidence that they work.

| Menu | Mnemonic | Approved action | Approved direct shortcut | Candidate registry ID |
|---|---|---|---|---|
| File | `N` | New Project… | Ctrl+N | `file.new-project` |
| File | `O` | Open Project… | Ctrl+O | `file.open-project` |
| File | `R` | Recent Projects… |  | `file.recent-projects` |
| File | `T` | Open Text File… |  | `file.open-text` |
| File | `I` | Import… |  | **Unmapped** |
| File | `S` | Series… |  | **Unmapped** |
| File | `P` | Project Properties… |  | **Unmapped** |
| File | `V` | Save Project | Ctrl+S | `file.save` |
| File | `A` | Save Project As… | Ctrl+Shift+S | `file.save-as` |
| File | `B` | Back Up Project… |  | `file.backup-archive` |
| File | `C` | Close Project | Ctrl+Shift+W | `file.close-project` |
| File | `L` | Print… |  | **Unmapped** |
| File | `Q` | Quit | Ctrl+Q | `file.quit` |
| File | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Edit | `U` | Undo | Ctrl+Z | `edit.undo` |
| Edit | `R` | Redo | Ctrl+Y | `edit.redo` |
| Edit | `T` | Cut | Ctrl+X | `edit.cut-selection` |
| Edit | `C` | Copy | Ctrl+C | `edit.copy-selection` |
| Edit | `P` | Paste | Ctrl+V | `edit.paste-clipboard` |
| Edit | `S` | Paste Special… |  | **Unmapped** |
| Edit | `M` | Copy Formatting |  | **Unmapped** |
| Edit | `A` | Append Selection To… |  | **Unmapped** |
| Edit | `D` | Duplicate Selection or Paragraph | Ctrl+D | `edit.duplicate-selection` |
| Edit | `J` | Join Adjacent Paragraphs |  | `edit.join-paragraphs` |
| Edit | `L` | Select All | Ctrl+A | `edit.select-all` |
| Edit | `F` | Find and Replace… | Ctrl+F / Ctrl+H | `search.replace-panel` |
| Edit | `N` | Find Next | F3 | `search.find-next` |
| Edit | `B` | Find Previous | Shift+F3 | `search.find-previous` |
| Edit | `V` | Convert Case… |  | **Unmapped** |
| Edit | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Insert | `D` | Date and Time… |  | **Unmapped** |
| Insert | `F` | File… |  | `edit.insert-file` |
| Insert | `C` | Special Character… |  | `edit.insert-special-character` |
| Insert | `S` | Snippet… |  | `edit.snippet-insert` |
| Insert | `P` | Figure… |  | **Unmapped** |
| Insert | `T` | Table… |  | **Unmapped** |
| Insert | `X` | Text Box… |  | **Unmapped** |
| Insert | `E` | Equation… |  | **Unmapped** |
| Insert | `R` | Rule… |  | **Unmapped** |
| Insert | `M` | Mark Index Entry… |  | **Unmapped** |
| Insert | `O` | Cross-Reference… |  | **Unmapped** |
| Insert | `G` | Generated Content… |  | **Unmapped** |
| Insert | `U` | Publication Field… |  | **Unmapped** |
| Insert | `A` | Conditional Content… |  | **Unmapped** |
| Insert | `N` | Note… |  | **Unmapped** |
| Insert | `L` | Link… |  | **Unmapped** |
| Insert | `B` | Break… |  | **Unmapped** |
| Insert | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Format | `B` | Bold | Ctrl+B | `edit.bold-selection` |
| Format | `I` | Italic | Ctrl+I | `edit.italic-selection` |
| Format | `U` | Underline | Ctrl+U | **Unmapped** |
| Format | `S` | Strikethrough |  | **Unmapped** |
| Format | `C` | Character Style… |  | **Unmapped** |
| Format | `F` | Clear Formatting |  | **Unmapped** |
| Format | `T` | Block Style… |  | **Unmapped** |
| Format | `P` | Paragraph… |  | **Unmapped** |
| Format | `A` | Alignment… |  | **Unmapped** |
| Format | `L` | List… |  | **Unmapped** |
| Format | `K` | Keep Together… |  | **Unmapped** |
| Format | `R` | Unwrap Paragraph |  | `edit.reflow-paragraph` |
| Format | `M` | Remove Link |  | **Unmapped** |
| Format | `O` | Object Properties… |  | **Unmapped** |
| Format | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Navigate | `M` | Manuscript |  | `view.editor` |
| Navigate | `O` | Outline |  | `view.outline` |
| Navigate | `R` | Reference |  | `view.reading` |
| Navigate | `L` | Go to Line… | Ctrl+G | **Unmapped** |
| Navigate | `G` | Go To… |  | **Unmapped** |
| Navigate | `S` | Open Scene… |  | `scene.open` |
| Navigate | `P` | Previous Document |  | **Unmapped** |
| Navigate | `N` | Next Document |  | **Unmapped** |
| Navigate | `B` | Return to Previous Position | Alt+Left | `search.return-position` |
| Navigate | `F` | Return to Next Position | Alt+Right | `search.next-position` |
| Navigate | `H` | Return to Last Search |  | **Unmapped** |
| Navigate | `K` | Bookmarks… |  | **Unmapped** |
| Navigate | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| View | `W` | Switch Workspace… |  | `window.switch-view` |
| View | `C` | Show Scene Cards / Outline Tree |  | **Unmapped** |
| View | `F` | Show/Hide Formatting Marks |  | `view.formatting-marks` |
| View | `S` | Show/Hide Source |  | `view.rendered-markdown` |
| View | `N` | Show/Hide Line Numbers |  | **Unmapped** |
| View | `D` | Display Settings… |  | **Unmapped** |
| View | `R` | Open Reference Pane… |  | **Unmapped** |
| View | `P` | Pane Management… |  | **Unmapped** |
| View | `L` | Layouts… |  | **Unmapped** |
| View | `M` | Maximise/Restore Pane | Ctrl+Backslash, M | **Unmapped** |
| View | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Buffer | `L` | List Buffers… |  | `window.list-buffers` |
| Buffer | `B` | Switch Buffer… |  | `window.switch-buffer` |
| Buffer | `P` | Previous Buffer | Ctrl+PgUp | `window.previous-buffer` |
| Buffer | `N` | Next Buffer | Ctrl+PgDn | `window.next-buffer` |
| Buffer | `T` | New Scratch Buffer |  | `buffer.new-scratch` |
| Buffer | `S` | Save Buffer |  | `buffer.save` |
| Buffer | `A` | Save Buffer As… |  | `buffer.save-as` |
| Buffer | `C` | Close Buffer | Ctrl+W | `window.close-buffer` |
| Buffer | `X` | Close Buffer and Pane |  | `window.close-buffer-and-pane` |
| Buffer | `O` | Close Other Buffers… |  | **Unmapped** |
| Buffer | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Review | `S` | Spell Check… |  | `analysis.spellcheck` |
| Review | `G` | Grammar Check… |  | `proofread.grammar-check` |
| Review | `T` | Thesaurus… |  | `analysis.thesaurus` |
| Review | `L` | Language Settings… |  | **Unmapped** |
| Review | `C` | Comments… |  | **Unmapped** |
| Review | `I` | Writing Issues… |  | **Unmapped** |
| Review | `D` | Track Changes |  | **Unmapped** |
| Review | `A` | Review Changes… |  | **Unmapped** |
| Review | `H` | Revision History… |  | **Unmapped** |
| Review | `N` | Snapshots… |  | **Unmapped** |
| Review | `F` | Resolve Save Conflict… |  | `edit.resolve-save-conflict` |
| Review | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Analysis | `O` | Manuscript Overview… |  | **Unmapped** |
| Analysis | `P` | Plots and Subplots… / Topics and Themes… |  | **Unmapped** |
| Analysis | `C` | Characters… / Content Composition… |  | **Unmapped** |
| Analysis | `V` | Point of View… |  | **Unmapped** |
| Analysis | `S` | Structure and Pacing… / Structural Analysis… |  | **Unmapped** |
| Analysis | `T` | Chronology… |  | **Unmapped** |
| Analysis | `L` | Locations… |  | **Unmapped** |
| Analysis | `F` | Conflict Analysis… / Figures and Objects… |  | **Unmapped** |
| Analysis | `W` | Word Budgets… |  | **Unmapped** |
| Analysis | `G` | Writing Progress… |  | `writing.stats` |
| Analysis | `I` | Continuity and Issues… / Consistency and Issues… |  | **Unmapped** |
| Analysis | `A` | Linguistic Analysis… |  | **Unmapped** |
| Analysis | `B` | Report Builder… |  | **Unmapped** |
| Analysis | `R` | Saved Reports… |  | **Unmapped** |
| Analysis | `E` | Export Report… |  | **Unmapped** |
| Analysis | `N` | Terminology and Index… |  | **Unmapped** |
| Analysis | `U` | Research Coverage… |  | **Unmapped** |
| Analysis | `/` | Search All Commands… | Ctrl+P | **Unmapped** |
| Publish | `C` | Compile… |  | `compile.run` |
| Publish | `E` | Export… |  | **Unmapped** |
| Publish | `P` | Publication Profiles… |  | **Unmapped** |
| Publish | `I` | Document Inclusions… |  | **Unmapped** |
| Publish | `A` | Page Layout… |  | **Unmapped** |
| Publish | `S` | Publication Styles… |  | **Unmapped** |
| Publish | `M` | Publication Metadata… |  | **Unmapped** |
| Publish | `V` | Preview… |  | **Unmapped** |
| Publish | `R` | Compile Results… |  | `compile.results` |
| Publish | `G` | Generated Content Settings… |  | **Unmapped** |
| Publish | `N` | Numbering Schemes… |  | **Unmapped** |
| Publish | `T` | Replacement Rules… |  | **Unmapped** |
| Publish | `U` | Regenerate References |  | **Unmapped** |
| Publish | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Tools | `P` | Preferences… |  | **Unmapped** |
| Tools | `K` | Keybinding Manager… |  | `settings.keybinding-manager` |
| Tools | `U` | Unicode Tools… |  | **Unmapped** |
| Tools | `E` | Text Expansion… |  | **Unmapped** |
| Tools | `S` | Manage Snippets… |  | `edit.snippet-list` |
| Tools | `M` | Manuscript Statuses… |  | `project.manuscript-statuses` |
| Tools | `Q` | Quick Capture… |  | `scratchpad.create` |
| Tools | `N` | Name Generator… |  | **Unmapped** |
| Tools | `F` | Metadata Fields… |  | **Unmapped** |
| Tools | `H` | Metadata Schemas… |  | **Unmapped** |
| Tools | `G` | Writing Goals and Targets… |  | **Unmapped** |
| Tools | `C` | Writing Challenges… |  | **Unmapped** |
| Tools | `D` | Write or Die… |  | **Unmapped** |
| Tools | `V` | Version Control… |  | **Unmapped** |
| Tools | `A` | Automation… |  | **Unmapped** |
| Tools | `L` | Local AI… |  | **Unmapped** |
| Tools | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Help | `H` | Context Help | F1 | `help.context` |
| Help | `T` | Start/Resume Tutorial… |  | **Unmapped** |
| Help | `U` | User Guide… |  | **Unmapped** |
| Help | `K` | Keyboard Shortcut Reference… |  | **Unmapped** |
| Help | `D` | Diagnostics… |  | **Unmapped** |
| Help | `A` | About WIDE… |  | **Unmapped** |
| Help | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Outline | `S` | New Section | Alt+Shift+Insert | `structure.section` |
| Outline | `C` | New Chapter | Alt+Insert | `structure.chapter` |
| Outline | `N` | New Scene | Insert | `scene.create` |
| Outline | `I` | Insert Other Item… |  | **Unmapped** |
| Outline | `B` | Insert Multiple Items… |  | `document.insert-multiple` |
| Outline | `O` | Open Item | Enter | `scene.open` |
| Outline | `R` | Rename | Ctrl+R | `document.rename-heading` |
| Outline | `E` | Edit Metadata… |  | `scene.field` |
| Outline | `T` | Change Item Type… |  | `document.convert-heading` |
| Outline | `D` | Duplicate Item |  | **Unmapped** |
| Outline | `X` | Delete Item | Delete | `document.delete-selected` |
| Outline | `M` | Move To… |  | `scene.move` |
| Outline | `U` | Move Earlier | Shift+Up | `outline.move-up` |
| Outline | `L` | Move Later | Shift+Down | `outline.move-down` |
| Outline | `P` | Promote Item | Shift+Left | `outline.promote` |
| Outline | `G` | Demote Item | Shift+Right | `outline.demote` |
| Outline | `A` | Include/Exclude | Space | `scene.toggle-inclusion` |
| Outline | `V` | Set Status… |  | `scene.status` |
| Outline | `H` | Hoist Selected Item |  | `outline.hoist` |
| Outline | `W` | Widen Outline |  | `outline.widen` |
| Outline | `F` | Filter Outline… |  | **Unmapped** |
| Outline | `K` | Outline Columns… |  | **Unmapped** |
| Outline | `Y` | Recover Deleted Items… |  | **Unmapped** |
| Outline | `J` | Split or Merge… |  | **Unmapped** |
| Outline | `Q` | Group or Ungroup… | Ctrl+G / Ctrl+Shift+G | **Unmapped** |
| Outline | `Z` | Outline Utilities… |  | **Unmapped** |
| Outline | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Research | `N` | New Research Note… |  | `research.create` |
| Research | `I` | Import Reference… |  | `research.import` |
| Research | `O` | Open Reference… |  | `research.open` |
| Research | `E` | Edit Reference Properties… |  | **Unmapped** |
| Research | `D` | Remove Reference |  | `research.remove-reference` |
| Research | `R` | Recover Deleted References… |  | `research.removed-references` |
| Research | `H` | Add Highlight |  | `research.highlight` |
| Research | `A` | Add Annotation… |  | `research.annotation` |
| Research | `B` | Add Bookmark |  | `research.bookmark` |
| Research | `T` | Add Term… |  | `research.term` |
| Research | `L` | Link to Story Entity… |  | `research.entity-link` |
| Research | `F` | Follow Link |  | `research.follow-link` |
| Research | `V` | View Annotations… |  | **Unmapped** |
| Research | `K` | View Bookmarks… |  | **Unmapped** |
| Research | `G` | View Glossary… |  | **Unmapped** |
| Research | `S` | Search Research… |  | **Unmapped** |
| Research | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |
| Table | `I` | Insert Row… |  | **Unmapped** |
| Table | `C` | Insert Column… |  | **Unmapped** |
| Table | `R` | Delete Row |  | **Unmapped** |
| Table | `D` | Delete Column |  | **Unmapped** |
| Table | `M` | Merge Cells |  | **Unmapped** |
| Table | `S` | Split Cell… |  | **Unmapped** |
| Table | `H` | Header Settings… |  | **Unmapped** |
| Table | `P` | Table Properties… |  | **Unmapped** |
| Table | `L` | Cell Alignment… |  | **Unmapped** |
| Table | `W` | Select Row |  | **Unmapped** |
| Table | `O` | Select Column |  | **Unmapped** |
| Table | `T` | Select Table |  | **Unmapped** |
| Table | `X` | Delete Table |  | **Unmapped** |
| Table | `/` | Search All Commands… | Ctrl+P | `command.palette-open` |

The single-letter menu mnemonics are approved in [the consolidated design](menu-design-v1.0.md); this proposal includes only rows with candidate existing registry IDs. Some IDs are partial implementations, not equivalent complete dialogues. Missing rows must not be assigned to unrelated IDs. Menus must be visibly labelled and accept rapid input before rendering. The table above reflects the final #83 mnemonics, including #84/#85 additions. Missing registry mappings remain unassigned. The #88–#93 amendments add continuous editing, structural operations, document references, semantic editing and publication controls. Collections, individual document templates, typewriter scrolling, advanced expressions and multiple subject indexes are deferred; related existing IDs are not proof of equivalent workflows.

## Required implementation and conflict audit

**Do not install this proposal yet.** Native parsing and same-context validation pass, but do not prove runtime menu traversal. A limited bridge retains configured menu openers and invokes only matching visible production rows through their existing availability and activation checks. The production menus and their mnemonic labels do not yet match the approved design; terminal delivery, all route effects and modal precedence require broader verification.

- Menu bridge candidate: `Alt+B` → `menu.buffer` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+E` → `menu.edit` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+F` → `menu.file` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+H` → `menu.help` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+I` → `menu.insert` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+N` → `menu.navigate` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+O` → `menu.format` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+P` → `menu.publish` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+R` → `menu.review` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+S` → `menu.research` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+T` → `menu.tools` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+U` → `menu.scene` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+V` → `menu.view` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Menu bridge candidate: `Alt+Y` → `menu.analysis` bridges configured `menu` descendants only when the target is present and enabled in the production menu.
- Proposed global `Ctrl+W` → `window.close-buffer` supersedes inherited `Ctrl+W` → `file.close-project`; approval required.

Further baseline conflicts/constraints: F3 names both Cards and Find Next in the registry (workspace/context precedence matters). Ctrl+Tab is reserved and has historical Reference/pane-navigation conflicts; no new assignment is proposed. Ctrl+W conventionally closes a buffer here, replacing its inherited Close Project role only after approval. Broad navigation bindings must be limited to a valid Outline/Cards selection; editor formatting and editing commands must not intercept reference/review/form input. The native validator does not independently resolve these semantic restrictions.

## Unregistered or not natively expressible

| Requirement | Proposal / reason not assigned in TOML |
|---|---|
| Table menu and cells | Alt+A and the approved contextual Table rows/grid controls require a table context, registered commands and dispatcher support. No fictitious IDs are emitted. |
| Case conversion | Alt+C then U/L/T/S/I is approved. U/L/T use candidate existing IDs; they support selection or word-at-caret/advance, but document-language and semantic editing handling remain incomplete. Sentence and invert lack IDs; all require correct Unicode, language and undo semantics. |
| Numbered bookmarks | Alt+N then 0–9 and the Bookmarks dialogue need registered commands and integration with the menu-prefix bridge; existing passage bookmarks are not equivalent. |
| Outline and Cards | Ctrl+G/group, Ctrl+Shift+G/ungroup, Ctrl+D/duplicate, branch expansion, bare navigation/selection and fine-grained context require additional IDs, reserved-key and dispatcher changes. |
| Underline | Ctrl+U approved; no registered underline command, so no fictitious ID is emitted. |
| Insert in Editor | Toggle insert/overtype (thin underline/block caret); no registered command and bare first-stroke Insert is rejected by the native parser. |
| Insert in Outline/Cards | Existing create-scene behavior retained; bare Insert cannot be restated in native TOML. Editor/Outline reuse needs finer contexts. |
| Forward word deletion | Ctrl+Delete proposed; current `edit.delete-word` does not distinguish backward/forward actions in its registry identity. Verify/add the directional operation rather than bind the wrong action. |
| Cut/copy current line | No new default assigned; no distinct registered line commands. Ctrl+K conflicts with the approved hyperlink intention. |
| Paste Special, paragraph alignment and other #81 additions | Not represented unless a corresponding registry command exists; no invented IDs or claim of scope completion. |
| Unbinding / scoped Outline-only entries | Native override schema has no explicit unbind, inheritance reset or Outline-specific context. Requires implementation before claiming an authoritative replacement default map. |

## Preserved pane commands and ordinary controls

Ctrl+Backslash (raw 0x1C / Crossterm Ctrl+4 alias), then **Tab, Shift+Tab, 1–4, H, V, X, M, P, S, G, R, L, ?, Esc**: next/previous pane, numbered pane, horizontal/vertical split, close pane, maximise/restore, layouts, swap, grow, reduce, context mode, help, cancel. G/R resize the focused pane through the existing prefix; S/L still need implementation and contextual dispatch. These suffixes are not new TOML assignments; the native sequence parser cannot spell bare Tab or Esc as subsequent chords. No F6 or arrow-based pane focus is introduced.

Ordinary cursor/selection keys, Enter/Escape, Tab/Shift+Tab field traversal and mouse interaction remain native controls, not falsely counted registry commands. Shift+Insert remains chapter creation in Outline/Cards, not a global reassignment of terminal paste. Ctrl+Insert/Shift+Insert clipboard alternatives need capability/context resolution rather than overriding accepted structural insertion silently.

## Terminal / SSH compatibility and UAT checklist

This proposal makes **no new target-terminal verification claim**. Local Linux PTYs cannot establish Windows Terminal/SSH/tmux delivery; Alpha 89 recorded no decoded Ctrl+V despite successful menu Paste. Keep that delivery defect open.

- Alt letters commonly arrive as Esc plus letter; terminal/desktop mnemonics may intercept them. Test every approved opener locally and over SSH/tmux, including rapid suffixes and cancellation.
- Ctrl+I/Tab, Ctrl+M/Enter, Ctrl+H/Backspace and Ctrl+[/Esc share legacy encodings. Ctrl+B/I formatting must not break Tab/forms or tmux's Ctrl+B prefix. Retain menu alternatives.
- Ctrl+S/Q can be intercepted by XON/XOFF; Ctrl+C by terminal signal processing; Ctrl+Z by job control; Ctrl+W by browser-hosted terminals. Verify actual events, not shortcut-label presence.
- Ctrl+Shift+letter may collapse to Ctrl+letter without an enhanced keyboard protocol. Ctrl+Shift+C/V is often intercepted by the terminal clipboard; prefer ordinary Ctrl+C/V when delivered and keep menus usable.
- Ctrl+Backspace/Delete, Shift+Insert, Ctrl+Shift+Insert and shifted arrows vary by terminal. Test byte/event decoding and focused-context routing separately. Ctrl+Backslash/Ctrl+4 and Ctrl+//Ctrl+7 aliases must remain safe.
- Verify global/context/inherited precedence, approved overrides, ambiguous prefixes, unavailable commands, invalid-config recovery and guaranteed menu/palette access.
- Verify Standard and user/project override isolation; bundled WordStar compatibility is no longer mandatory. Check manuscript typing, Unicode, selection, clipboard, undo/recovery and form controls remain unchanged.
- Exercise every proposed menu route and direct shortcut through the production event loop; confirm visible mnemonic/action equivalence, no cascading menus, shared-pane safety and unchanged accepted pane prefix.

## Complete registry reference

Within each menu, rows are grouped by proposed context; alternatives share a row. `menu` routes are proposed mnemonic traversal using the limited bridge above. Inherited entries describe current defaults, not new assignments or guaranteed availability. Unbound registry entries, if any after author edits, are explicitly marked.

### File


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Close Project | `Ctrl+Shift+W` (global); `Alt+F, c` (menu) | global defaults replaced by proposed aliases | `file.close-project` — Close this project; previously autosaved manuscript changes remain saved |
| New Project | `Ctrl+N` (global); `Alt+F, n` (menu) | global defaults replaced by proposed aliases | `file.new-project` — Choose Fiction or Non-fiction, then create and open a book project |
| Open File Menu | `Alt+F` (global) | global defaults replaced by proposed aliases | `menu.file` — Open this top-level menu directly |
| Open Project | `Ctrl+O` (global); `Alt+F, o` (menu) | global defaults replaced by proposed aliases | `file.open-project` — Open a Writer's IDE project directory |
| Quit | `Ctrl+Q` (global); `Alt+F, q` (menu) | global defaults replaced by proposed aliases | `file.quit` — Leave Writer's IDE; previously autosaved manuscript changes remain saved |
| Save Project As… | `Ctrl+Shift+S` (global); `Alt+F, a` (menu) |  | `file.save-as` — Create a validated independent copy of the complete project at a new location |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Back Up Project… | `Alt+F, b` (menu) |  | `file.backup-archive` — Create a checksummed whole-project backup archive without changing this project |
| Open Text File… | `Alt+F, t` (menu) |  | `file.open-text` — Open a UTF-8 text, Markdown, or Org file read-only in the focused pane where safe |
| Recent Projects | `Alt+F, r` (menu) |  | `file.recent-projects` — Open a project from the portable list of recently used projects |
| Save Project | `Alt+F, v` (menu) | `Ctrl+S` | `file.save` — Save the current manuscript and project changes; prompts for a permanent location on the first save |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Add Current Book to Series | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `series.add-current` — Register this project in the selected series with a guided title form |
| Automatic Backup Preferences… | **UNBOUND — no explicit proposal; author allocation needed** |  | `file.backup-preferences` — Set periodic whole-project backup interval, destination, and retention |
| Backup Status… | **UNBOUND — no explicit proposal; author allocation needed** |  | `file.backup-status` — Show the latest recorded verified whole-project backup |
| Book Type… | **UNBOUND — no explicit proposal; author allocation needed** |  | `file.book-type` — View or change whether this project is Fiction, Non-fiction, or Custom |
| Close External Reference | **UNBOUND — no explicit proposal; author allocation needed** |  | `file.close-reference` — Close the focused read-only reference buffer while keeping its pane and other documents |
| Create Series | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `series.create` — Create a portable series with a guided directory and title form |
| Export Current Scene… | **UNBOUND — no explicit proposal; author allocation needed** |  | `file.export-current-scene` — Write the focused manuscript Scene to a new external Markdown file without changing the open buffer |
| Export Manuscript as Markdown… | **UNBOUND — no explicit proposal; author allocation needed** |  | `file.export-manuscript-markdown` — Compile the complete manuscript to a new external Markdown file |
| Import Document… | **UNBOUND — no explicit proposal; author allocation needed** |  | `file.import-document` — Preview and import plain text, Markdown, or Org-mode as editable manuscript content |
| Import Scrivener Book into Series | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `series.import-scrivener` — Choose a Scrivener project and book name, then preview and map its binder |
| Import Scrivener as New Project… | **UNBOUND — no explicit proposal; author allocation needed** |  | `file.import-scrivener` — Choose a Scrivener project and import its binder hierarchy as a new book |
| Import Scrivener into Current Project… | **UNBOUND — no explicit proposal; author allocation needed** |  | `file.import-scrivener-current` — Preview and add mapped Scrivener material to the open novel without replacing its content |
| Import Story Bible Profile | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `story-profile-import` — Validate and store a typed profile from JSON |
| Import Story Bible Template | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `story-template-import` — Add a validated TOML profile template |
| New Book in Series | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `series.new-book` — Create and open a separate book with guided folder and title forms |
| New External Text File… | **UNBOUND — no explicit proposal; author allocation needed** |  | `file.new-external-text` — Create a UTF-8 text file outside the project and open it for editing |
| Open Series Books | **UNBOUND — no explicit proposal; author allocation needed** |  | `series.open` — Show books in the selected or current series; Enter opens a book |
| Read Series References | **UNBOUND — no explicit proposal; author allocation needed** |  | `series.references` — Browse imported research and notes from all member books as read-only references |
| Remove Selected Book from Series… | **UNBOUND — no explicit proposal; author allocation needed** |  | `series.remove-selected-book` — Remove only the selected book's series membership; keep its project and manuscript |
| Restore Project Backup… | **UNBOUND — no explicit proposal; author allocation needed** |  | `file.restore-backup` — Restore a verified backup archive into a new project folder without replacing the open project |
| Restore Selected Book to Series | **UNBOUND — no explicit proposal; author allocation needed** |  | `series.restore-selected-book` — Restore the selected book's original series membership and position |
| Select Series | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `series.select` — Open an existing series with a guided directory form |
| Show Removed Books | **UNBOUND — no explicit proposal; author allocation needed** |  | `series.removed-books` — List books removed from the series without deleting their projects |

### Edit


#### editor

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Delete Word | `Ctrl+Backspace` (editor) | `Ctrl+Backspace` | `edit.delete-word` — Delete the word at the cursor; Undo restores it |
| Duplicate Selection or Paragraph | `Ctrl+D` (editor); `Alt+E, d` (menu) |  | `edit.duplicate-selection` — Duplicate selected text or the paragraph containing the cursor |

#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Copy Selection | `Ctrl+C` (global); `Alt+E, c` (menu) | global defaults replaced by proposed aliases | `edit.copy-selection` — Copy selected manuscript text to the local clipboard |
| Cut Selection | `Ctrl+X` (global); `Alt+E, t` (menu) | global defaults replaced by proposed aliases | `edit.cut-selection` — Move selected manuscript text to the local clipboard |
| Find and Replace | `Ctrl+H` (global); `Alt+E, f` (menu) | global defaults replaced by proposed aliases | `search.replace-panel` — Open the bottom Find and Replace panel |
| Find in Manuscript | `Ctrl+F` (global) | global defaults replaced by proposed aliases | `search.find-panel` — Open the bottom Find panel |
| Open Edit Menu | `Alt+E` (global) | global defaults replaced by proposed aliases | `menu.edit` — Open this top-level menu directly |
| Paste | `Ctrl+V` (global); `Alt+E, p` (menu) | global defaults replaced by proposed aliases | `edit.paste-clipboard` — Insert text from WIDE's clipboard at the editor cursor; use the terminal's paste command (often Shift+Insert) for the desktop clipboard |
| Select All | `Ctrl+A` (global); `Alt+E, l` (menu) | global defaults replaced by proposed aliases | `edit.select-all` — Select all text in the current manuscript document |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Change Outline Type… | `Alt+U, t` (menu) |  | `document.convert-heading` — Convert a selected Section, Chapter or Scene while preserving its identity and contents |
| Find Next | `Alt+E, n` (menu) | `F3` | `search.find-next` — Move to the next match in the active search |
| Find Previous | `Alt+E, b` (menu) | `Shift+F3` | `search.find-previous` — Move to the previous match in the active search |
| Join Adjacent Paragraphs | `Alt+E, j` (menu) |  | `edit.join-paragraphs` — Join the current paragraph to the next, or to the previous at document end |
| Redo | `Alt+E, r` (menu) | `Ctrl+Y`; `Ctrl+Shift+Z` | `edit.redo` — Redo the last undone manuscript text edit |
| Undo | `Alt+E, u` (menu) | `Ctrl+Z` | `edit.undo` — Undo the last manuscript edit or scoped replacement |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Accept or Reject DOCX Revisions | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `review.docx` — Choose a tracked-changes view and three-way merge it into a scene |
| Add Multi-cursor | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.cursor-add` — Add an editing cursor at grapheme row and column |
| Clear Multi-cursors | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.cursor-clear` — Return to the primary editor cursor |
| Cycle Previous Yank | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.yank-pop` — Replace the last yank with the next retained kill-ring entry |
| Define Edit Macro | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.macro-define` — Save a reusable, data-only edit macro |
| Delete Paragraph | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.delete-paragraph` — Delete the paragraph at the cursor; Undo restores it |
| Delete Selection | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.delete-selection` — Delete selected manuscript text; Undo restores it |
| Delete Sentence | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.delete-sentence` — Delete the sentence at the cursor; Undo restores it |
| Edit Assembly Scenes | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `assembly.edit` — Open an editable buffer spanning every scene in an assembly |
| Go to Document Beginning | **UNBOUND — no explicit proposal; author allocation needed** | `Ctrl+Home` | `edit.document-start` — Move the manuscript caret to the beginning of the current document |
| Go to Document End | **UNBOUND — no explicit proposal; author allocation needed** | `Ctrl+End` | `edit.document-end` — Move the manuscript caret to the end of the current document |
| Insert Editor Register | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.register-insert` — Insert a named editor register |
| Insert Kill Ring Entry | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.kill-ring-insert` — Insert a retained text entry by its number |
| Inspect DOCX Review Markup | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `review.inspect` — List tracked edits and comments without modifying the source file |
| List Assembly Drafts | **UNBOUND — no explicit proposal; author allocation needed** |  | `assembly.drafts` — Inspect interrupted or pending assembly edits |
| List Command Sequences | **UNBOUND — no explicit proposal; author allocation needed** |  | `command-macro.list` — List saved command sequences |
| List Kill Ring | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.kill-ring-list` — Inspect retained copied and cut manuscript text |
| List Passage Anchors | **UNBOUND — no explicit proposal; author allocation needed** |  | `anchor.list` — Inspect anchors in the selected scene |
| Merge Editorial Revision | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `review.merge` — Three-way merge a reviewed manuscript into a scene and preserve conflicts for inspection |
| Multi-cursor Insert | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.multi-insert` — Insert text at multiple original UTF-8 byte offsets |
| Preview Named Edit Macro | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.macro-preview` — Preview a macro and repetition count without changing manuscript text |
| Preview Typography Suggestions | **UNBOUND — no explicit proposal; author allocation needed** |  | `language.typography-preview` — Show optional non-destructive typography suggestions for the current scene language |
| Reattach Passage Anchor | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `anchor.move` — Explicitly reattach an anchor to selected bytes |
| Record Command Sequence | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `command-macro.record` — Record stable command-registry actions for later replay |
| Record Edit Macro | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.macro-record` — Record editor insertions, deletions, cursor movement, and selection changes |
| Replace All Active-Buffer Matches | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.multi-replace-matches` — Preview replacing every exact match in the active manuscript buffer |
| Replace Multiple Selections | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.multi-replace` — Replace grapheme-bounded ranges in the active buffer as one undoable edit |
| Resolve Editorial Conflicts | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `review.resolve` — Apply explicit base, local, or reviewed choices to each overlapping hunk |
| Resolve or Reopen Comment | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `comment.state` — Change personal comment state |
| Resume Assembly Draft | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `assembly.resume` — Resume a durable multi-scene edit buffer by draft ID |
| Rotate Editor Registers | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.register-rotate` — Rotate values through two or more named registers |
| Run Command Sequence | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `command-macro.run` — Replay a saved command sequence through the shared dispatcher |
| Run Edit Macro | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.macro` — Apply an undoable selection or line edit macro |
| Run Named Edit Macro | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.macro-run` — Apply a saved macro once or a bounded number of times |
| Save Editor Register | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.register-save` — Save the selection or current line in a named register |
| Select Paragraph | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.select-paragraph` — Select the non-empty paragraph containing the editor cursor |
| Select Sentence | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.select-sentence` — Select the sentence containing or following the editor cursor |
| Select Word | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.select-word` — Select the word at or immediately after the editor cursor |
| Split Document at Caret or Selection… | **UNBOUND — no explicit proposal; author allocation needed** |  | `document.split-at-caret` — Split the focused Scene into two adjacent Scenes at the caret or selected passage |
| Stop Command Recording | **UNBOUND — no explicit proposal; author allocation needed** |  | `command-macro.stop` — Save the currently recorded command sequence |
| Stop Macro Recording | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.macro-stop` — Save the currently recorded edit macro |

### Insert


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Insert Menu | `Alt+I` (global) | global defaults replaced by proposed aliases | `menu.insert` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Insert File… | `Alt+I, f` (menu) |  | `edit.insert-file` — Insert UTF-8 text from a selected file at the manuscript cursor |
| Insert Snippet… | `Alt+I, s` (menu) |  | Arguments/author form required; `edit.snippet-insert` — Choose and insert a project or personal snippet |
| Special Character… | `Alt+I, c` (menu) |  | `edit.insert-special-character` — Search and insert a Unicode character or enter its code point |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Create Story Link | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `link.create` — Create a typed link between stable entities |
| Expand Abbreviation | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.text-expand` — Expand the abbreviation immediately before the editor cursor |
| Find Broken Links | **UNBOUND — no explicit proposal; author allocation needed** |  | `link.broken` — Report links with missing entities or anchors |
| Insert Date | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.insert-date` — Insert today's date using the project date format |
| Insert Date and Time | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.insert-date-time` — Insert the current date and time using project formats |
| Insert Time | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.insert-time` — Insert the current local time using the project time format |
| Open Direct Prose Unit | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `document.open-content-unit` — Open a chapter or section prose document by stable ID |
| Picture… | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.insert-picture` — Import a PNG or JPEG into project attachments and insert it at the manuscript cursor |
| Remove Story Link | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `link.delete` — Remove a typed connection by selecting its endpoints and type |
| Show Backlinks | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `link.backlinks` — List links that target an entity |
| Show Outgoing Links | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `link.outgoing` — List outgoing links from an entity |

### Format


#### editor

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Bold Selection | `Ctrl+B` (editor); `Alt+O, b` (menu) |  | `edit.bold-selection` — Apply or remove bold formatting on the selected prose |
| Italic Selection | `Ctrl+I` (editor); `Alt+O, i` (menu) |  | `edit.italic-selection` — Apply or remove italic formatting on the selected prose |
| Title Case | `Alt+C, t` (editor) |  | `edit.title-case` — Capitalise the first letter of each word in the selected text or current paragraph |
| UPPERCASE | `Alt+C, u` (editor) |  | `edit.uppercase` — Change the selected text or current paragraph to uppercase |
| lowercase | `Alt+C, l` (editor) |  | `edit.lowercase` — Change the selected text or current paragraph to lowercase |

#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Format Menu | `Alt+O` (global) | global defaults replaced by proposed aliases | `menu.format` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Unwrap Paragraph | `Alt+O, r` (menu) |  | `edit.reflow-paragraph` — Join imported hard-wrapped lines while preserving paragraph and explicit break boundaries |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Block Quote Selection | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.block-quote-selection` — Toggle block quote formatting for the selected paragraphs |
| Indent Paragraph | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.indent` — Indent the selected paragraphs or the current paragraph |
| Strikethrough Selection | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.strikethrough-selection` — Apply or remove strikethrough formatting on the selected prose |
| Underline Selection | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.underline-selection` — Apply or remove underline formatting on the selected prose |
| Unindent Paragraph | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.unindent` — Remove one indentation level from the selected paragraphs or current paragraph |

### Navigate


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Navigate Menu | `Alt+N` (global) | global defaults replaced by proposed aliases | `menu.navigate` — Open this top-level menu directly |
| Return to Next Position | `Alt+Right` (global); `Alt+N, f` (menu) |  | `search.next-position` — Return to the manuscript location left by Return to Previous Position |
| Return to Previous Position | `Alt+Left` (global); `Alt+N, b` (menu) |  | `search.return-position` — Return to the editor location before the last manuscript jump |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Demote Selected Item | `Alt+U, g` (menu); `Shift+Right` (navigation) | `Shift+Right (Outline/Cards)` | `outline.demote` — Nest a section or chapter under the preceding section |
| Manuscript | `Alt+N, m` (menu) | `F4` | `view.editor` — Write and revise manuscript text |
| Open Scene in Focused Pane… | `Alt+N, s` (menu); `Alt+U, o` (menu) |  | `scene.open` — Choose a manuscript scene to open in the focused editor pane |
| Outline | `Alt+N, o` (menu) | `F2` | `view.outline` — View and organise chapters and scenes |
| Promote Selected Item | `Alt+U, p` (menu); `Shift+Left` (navigation) | `Shift+Left (Outline/Cards)` | `outline.promote` — Move a section or chapter one level towards the manuscript root |
| Reference | `Alt+N, r` (menu) | `F13` | `view.reading` — Browse imported reference materials |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Analytics | **UNBOUND — no explicit proposal; author allocation needed** | `F9` | `view.analytics` — Open an advanced workspace |
| Apply Replacement Preview | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.replace-apply` — Apply the current replacement preview after stale-content checks |
| Apply Saved Outliner View… | **UNBOUND — no explicit proposal; author allocation needed** |  | `outline.apply-view` — Apply a named column, sort and filter arrangement to this pane |
| Browse Selected Character’s Scenes | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.open-scenes` — Browse scenes associated with the selected character and open one in the manuscript |
| Cancel Replacement Preview | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.replace-cancel` — Discard the current replacement preview without changing files |
| Character Relationship Matrix | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.relationship-matrix` — Inspect and edit directional relationships between characters |
| Characters | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.characters` — Open an advanced workspace |
| Check Query Assertions | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `search.query-assert-check` — Evaluate saved count assertions against refreshed results |
| Clear Query View | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.clear-query` — Leave the current virtual collection |
| Clear Temporary Mark | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.mark-clear` — Remove a session-only manuscript mark |
| Configure Outliner Columns… | **UNBOUND — no explicit proposal; author allocation needed** |  | `outline.columns` — Choose a named outline presentation and its visible metadata columns |
| Dashboard | **UNBOUND — no explicit proposal; author allocation needed** | `F1` | `view.dashboard` — Open an advanced workspace |
| Delete Selected Character… | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.delete-selected` — Delete the selected character when no manuscript references depend on it |
| Delete Selected Directional Relationship | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.relationship-delete` — Remove the selected character-to-character relationship |
| Export Emacs TAGS Index | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.tags-export` — Build an etags-compatible index of stable project symbols |
| Filter Outline by Saved Query… | **UNBOUND — no explicit proposal; author allocation needed** |  | `outline.filter` — Show matching scenes and their containing outline hierarchy |
| Find References | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `search.refs` — Find raw prose occurrences of a story name or alias |
| Find in All Open Files | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.find-open` — Open the Find panel scoped to open manuscripts and buffers |
| Find in Project | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.find-project` — Open the Find panel scoped to all manuscript scenes |
| Go to Definition | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `search.tags` — Search stable story symbols and jump to a definition |
| Inspect Query Match Evidence | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `search.query-evidence` — Show stable story-model sources attached to a query result |
| Issues | **UNBOUND — no explicit proposal; author allocation needed** | `F11` | `view.issues` — Open an advanced workspace |
| Jump to Passage Bookmark | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.bookmark-jump` — Navigate to a saved passage, following stable scene identity |
| Jump to Temporary Mark | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.mark-jump` — Jump to a passage marked during this terminal session |
| List Current Scene Occurrences | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `search.occur` — Find a literal term in the current scene and navigate its matches |
| List Passage Bookmarks | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.bookmark-list` — List saved manuscript passage bookmarks |
| List Saved Queries | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.list-queries` — List saved structured queries |
| List Temporary Marks | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.mark-list` — List volatile marks; these are not saved with the project |
| Manuscript Assemblies | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.assemblies` — Open an advanced workspace |
| Narrow to Selection | **UNBOUND — no explicit proposal; author allocation needed** |  | `editor.narrow-passage` — Restrict the editing view to the selected passage without removing surrounding text |
| New Character… | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `character.create` — Create a character record |
| Next Search Query | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.history-newer` — Recall a newer query or restore the in-progress query |
| Open Workspace | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `workspace.open` — Switch to a named workspace |
| Planning Boards | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.planning-boards` — Open an advanced workspace |
| Plot Grid | **UNBOUND — no explicit proposal; author allocation needed** | `F5` | `view.plot-grid` — Open an advanced workspace |
| Preview Find and Replace | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `search.replace-preview` — Review proposed replacements before changing manuscript files |
| Previous Search Query | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.history-older` — Recall an older query in the Find panel |
| Replace Next in Current Scene | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.replace-next` — Replace the next match from the editor cursor as one undoable edit |
| Research | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.research` — Open an advanced workspace |
| Revisions | **UNBOUND — no explicit proposal; author allocation needed** | `F14` | `view.revisions` — Open an advanced workspace |
| Run Saved Query | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `search.saved-query` — Open a saved dynamic scene collection |
| Save Outliner View… | **UNBOUND — no explicit proposal; author allocation needed** |  | `outline.save-view` — Save visible columns, widths, sort and filter as a named view |
| Save Passage Bookmark | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.bookmark-save` — Save a named stable-ID bookmark for the current passage |
| Save Query Assertions | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `search.query-assert-save` — Persist count assertions for a saved query |
| Search | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.search` — Open an advanced workspace |
| Search Manuscript Text | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `search.grep` — Find a literal term across manuscript scenes |
| Search Project | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `search.project` — Search all indexed project content |
| Series Books | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.series` — Open an advanced workspace |
| Set Nested Query Expression | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `search.query-expression` — Set a JSON AND/OR/NOT expression on a saved query |
| Set Temporary Mark | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.mark-set` — Mark the current manuscript passage for this terminal session |
| Sort Scene Rows… | **UNBOUND — no explicit proposal; author allocation needed** |  | `outline.sort-scenes` — Sort scene presentation within chapters without changing manuscript order |
| Story Bible | **UNBOUND — no explicit proposal; author allocation needed** | `F7` | `view.story-bible` — Open an advanced workspace |
| Timeline | **UNBOUND — no explicit proposal; author allocation needed** | `F8` | `view.timeline` — Open an advanced workspace |
| Undo Last Scoped Replacement | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.replace-undo` — Restore all scenes from the last confirmed replacement operation |
| Widen Editing View | **UNBOUND — no explicit proposal; author allocation needed** |  | `editor.widen` — Restore the full scene and outline after narrowing |

### View


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open View Menu | `Alt+V` (global) | global defaults replaced by proposed aliases | `menu.view` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Show Formatting Marks | `Alt+V, f` (menu) |  | `view.formatting-marks` — Toggle display-only paragraph, line-break and tab marks |
| Show Source | `Alt+V, s` (menu) |  | `view.rendered-markdown` — Switch this pane between formatted prose and its canonical Markdown source |
| Switch View… | `Alt+V, w` (menu) |  | `window.switch-view` — Search open and available manuscript and reference views |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Character Reference | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.character-reference` — Open an advanced workspace |
| Close Pane | **UNBOUND — no explicit proposal; author allocation needed** | `Ctrl+\, X` | `window.close` — Close the focused pane without deleting its buffer or project document |
| Follow Scene Card | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.follow-scene-card` — Open a scene-card reference that follows the active scene |
| Grow Focused Pane | **UNBOUND — no explicit proposal; author allocation needed** | `Ctrl+\, G` | `window.grow` — Move the nearest divider to give the focused pane more room |
| Load Layout… | **UNBOUND — no explicit proposal; author allocation needed** |  | `window.load-layout` — Restore a named window arrangement for currently open views |
| Maximize Current Window | **UNBOUND — no explicit proposal; author allocation needed** | `F12`; `Ctrl+\, M` | `window.maximize` — Expand the currently focused editor or reference pane |
| Move Pane Earlier | **UNBOUND — no explicit proposal; author allocation needed** |  | `window.move-reference-earlier` — Move the focused pane earlier in the split order |
| Move Pane Later | **UNBOUND — no explicit proposal; author allocation needed** |  | `window.move-reference-later` — Move the focused pane later in the split order |
| Next Pane | **UNBOUND — no explicit proposal; author allocation needed** | `Ctrl+\, Tab` | `window.next` — Move focus to the next visible pane without changing its buffer |
| Open Compile Diagnostics Reference | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.reference-diagnostics` — Show current compile diagnostics in a read-only reference pane; use compile-jump N to open a source-linked finding |
| Open Outline Reference | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.reference-outline` — Show the manuscript hierarchy in a read-only reference pane |
| Open Scene Metadata Pane | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.reference-scene-metadata` — Open an editable scene inspector that follows the manuscript scene |
| Open Search Results Reference | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `view.reference-search` — Show project search results in a reference pane |
| Open Timeline Reference | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.reference-timeline` — Show chronological scenes and events in a reference pane |
| Outline — Scene Cards | **UNBOUND — no explicit proposal; author allocation needed** | `F3` | `view.cards` — Show the same manuscript outline as ordered scene cards |
| Pane Commands… | **UNBOUND — no explicit proposal; author allocation needed** | `Ctrl+\` | `window.prefix` — Arm the pane command prefix, then choose a pane number or command |
| Pin Reference Pane | **UNBOUND — no explicit proposal; author allocation needed** |  | `view.pin-reference` — Keep the selected reference pane on its current entity |
| Previous Pane | **UNBOUND — no explicit proposal; author allocation needed** | `Ctrl+\, Shift+Tab` | `window.previous` — Move focus to the previous visible pane without changing its buffer |
| Restore Window Layout | **UNBOUND — no explicit proposal; author allocation needed** |  | `window.restore-layout` — Restore the prior split layout |
| Return to Writing | **UNBOUND — no explicit proposal; author allocation needed** |  | `window.return-to-writing` — Return focus to the manuscript editor |
| Save Layout… | **UNBOUND — no explicit proposal; author allocation needed** |  | `window.save-layout` — Save the current recursive window arrangement under a name |
| Save Scene Query… | **UNBOUND — no explicit proposal; author allocation needed** |  | `search.save-query` — Create a reusable scene-status filter for Outline and Scene Cards |
| Shrink Focused Pane | **UNBOUND — no explicit proposal; author allocation needed** | `Ctrl+\, R` | `window.shrink` — Move the nearest divider to give the focused pane less room |
| Single View | **UNBOUND — no explicit proposal; author allocation needed** |  | `window.only` — Keep the focused view and close the other panes |
| Split side-by-side | **UNBOUND — no explicit proposal; author allocation needed** | `Ctrl+\, V` | `window.split-side-by-side` — Add an empty scratch buffer to the right of the focused pane |
| Split top-to-bottom | **UNBOUND — no explicit proposal; author allocation needed** | `Ctrl+\, H` | `window.split-top-bottom` — Add an empty scratch buffer below the focused pane |
| Swap Editor and Reference Sides | **UNBOUND — no explicit proposal; author allocation needed** |  | `window.swap-sides` — Swap the spatial positions of the editor and reference pane group |

### Buffer


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Close Buffer | `Ctrl+W` (global); `Alt+B, c` (menu) |  | `window.close-buffer` — Close the focused document buffer without closing its pane |
| Next Buffer | `Ctrl+PageDown` (global); `Alt+B, n` (menu) |  | `window.next-buffer` — Display the next loaded document buffer in the focused pane |
| Open Buffer Menu | `Alt+B` (global) | global defaults replaced by proposed aliases | `menu.buffer` — Open this top-level menu directly |
| Previous Buffer | `Ctrl+PageUp` (global); `Alt+B, p` (menu) |  | `window.previous-buffer` — Display the previous loaded document buffer in the focused pane |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Close Buffer and Pane | `Alt+B, x` (menu) |  | `window.close-buffer-and-pane` — Close the focused document buffer and its pane |
| List Buffers… | `Alt+B, l` (menu) |  | `window.list-buffers` — List loaded document buffers and their save and pane status |
| New Scratch Buffer | `Alt+B, t` (menu) |  | `buffer.new-scratch` — Open a new empty scratch buffer in the focused pane |
| Save Buffer | `Alt+B, s` (menu) |  | `buffer.save` — Save the focused buffer |
| Save Buffer As… | `Alt+B, a` (menu) |  | `buffer.save-as` — Save the focused buffer to a new destination |
| Switch Buffer… | `Alt+B, b` (menu) |  | `window.switch-buffer` — Choose any loaded document buffer for the focused pane |

### Review


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Review Menu | `Alt+R` (global) | global defaults replaced by proposed aliases | `menu.review` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Grammar Check | `Alt+R, g` (menu) |  | `proofread.grammar-check` — Check the current scene or manuscript using the offline grammar engine |
| Resolve Save Conflict | `Alt+R, f` (menu) |  | `edit.resolve-save-conflict` — Review or recover the unsaved buffer while preserving the saved copy |
| Spell Check | `Alt+R, s` (menu) |  | `analysis.spellcheck` — Check the current manuscript document; choose a broader scope in review |
| Thesaurus | `Alt+R, t` (menu) |  | Arguments/author form required; `analysis.thesaurus` — Look up synonyms in an installed offline thesaurus |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Add Character Alias | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `character.alias` — Add a searchable character alias |
| Add Coverage Rule | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `analysis.coverage-add` — Add a project-local character, plotline, POV, location, or event coverage requirement |
| Add Event Dependency | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `analysis.event-dependency-add` — Record a story-time precedence or prerequisite assertion |
| Add Location Conflict Rule | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `analysis.location-rule-add` — Record two locations that cannot overlap in time |
| Change Issue Status | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `issue.status` — Update an issue's workflow status |
| Check Coverage Rules | **UNBOUND — no explicit proposal; author allocation needed** |  | `analysis.coverage-check` — Evaluate saved coverage requirements without changing story data |
| Check Event Dependencies | **UNBOUND — no explicit proposal; author allocation needed** |  | `analysis.event-dependency-check` — Evaluate saved event-order assertions with uncertainty |
| Check Location Conflict Rules | **UNBOUND — no explicit proposal; author allocation needed** |  | `analysis.location-rule-check` — Inspect scenes against location rules |
| Comment on Selection | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `comment.create` — Attach a personal note to selected manuscript text |
| Compare Snapshot | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `revision.diff` — Compare current text to a snapshot |
| Create Snapshot | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `revision.snapshot` — Create a labelled scene snapshot |
| Edit Character Field | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `character.set` — Update a structured character profile field |
| Edit Event Chronology | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `event.edit-time` — Update story-time bounds while preserving manuscript order |
| Find Confirmed References | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `mention.appearances` — Navigate confirmed textual mentions; participation remains separate |
| Grammar Settings | **UNBOUND — no explicit proposal; author allocation needed** |  | `proofread.grammar-settings` — Enable or disable proofreading categories, change severity, or exclude terms |
| Link Character to Scene | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `character.link` — Record character participation in a scene |
| Link Event to Scene | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `event.link` — Associate a story event with a scene |
| Link Issue to Scene | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `issue.link` — Associate an issue with a scene |
| Link Plotline to Scene | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `plotline.link` — Assign a plotline and attribution policy |
| List Coverage Rules | **UNBOUND — no explicit proposal; author allocation needed** |  | `analysis.coverage-list` — List project-local coverage requirements |
| List Event Dependencies | **UNBOUND — no explicit proposal; author allocation needed** |  | `analysis.event-dependency-list` — Show saved event-order assertions |
| List Location Conflict Rules | **UNBOUND — no explicit proposal; author allocation needed** |  | `analysis.location-rule-list` — Show author-defined location incompatibilities |
| New Location | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `location.create` — Create a location record |
| New Plotline | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `plotline.create` — Create a plotline |
| New Story Event | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `event.create` — Create a story event |
| New Story Object | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `object.create` — Create an object for mention detection |
| New Timed Story Event | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `event.create-timed` — Create an event with start and end intervals |
| New Writing Issue | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `issue.create` — Create an issue |
| Remove Character Alias | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `character.un-alias` — Remove an alias from a character profile |
| Remove Coverage Rule | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `analysis.coverage-remove` — Remove a coverage requirement by ID |
| Remove Event Dependency | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `analysis.event-dependency-remove` — Delete a saved event-order assertion |
| Remove Location Conflict Rule | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `analysis.location-rule-remove` — Delete an author-defined location rule |
| Restore Entire Document from Snapshot | **UNBOUND — no explicit proposal; author allocation needed** |  | `revision.restore-document` — Replace this document with the selected snapshot after confirmation |
| Restore Selected Revision Hunk | **UNBOUND — no explicit proposal; author allocation needed** |  | `revision.restore-hunk` — Restore the highlighted snapshot diff hunk |
| Restore Selected Snapshot Lines | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `revision.restore-lines` — Restore a line range from a snapshot through the durable save journal |
| Restore Snapshot Range | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `revision.restore` — Restore selected snapshot text |
| Scene Comments | **UNBOUND — no explicit proposal; author allocation needed** |  | `comment.list` — List personal notes and anchor status |
| Set Event Interval Boundaries | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `event.edit-time-boundaries` — Choose inclusive or exclusive story-time interval endpoints |
| Set Event Locations | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `analysis.event-locations-set` — Replace an event's explicit location associations |
| Set Event Participants | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `analysis.event-characters-set` — Replace an event's explicit character participation |
| Set Plotline Word Shares | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `plotline.shares` — Set complete basis-point allocations |
| Show Character Profile | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `character.profile` — Inspect structured character information |
| Show Event Relationships | **UNBOUND — no explicit proposal; author allocation needed** |  | `analysis.event-relationships` — Inspect explicit event participants and locations |
| Show Revision History | **UNBOUND — no explicit proposal; author allocation needed** |  | `revision.history` — List snapshots for a scene |
| Update Event Dependency | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `analysis.event-dependency-update` — Edit the note on a saved event assertion |
| Update Location Conflict Rule | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `analysis.location-rule-update` — Enable, disable or rename a location incompatibility |

### Analysis


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Analysis Menu | `Alt+Y` (global) | global defaults replaced by proposed aliases | `menu.analysis` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Writing Progress | `Alt+Y, g` (menu) | `F9` | `writing.stats` — View manuscript, chapter, scene, session, and target progress |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Add or Edit Story Deadline | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `chronology.deadline` — Set a named fictional deadline as NAME \| YYYY-MM-DD HH:MM |
| Chronology Settings | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `chronology.settings` — Enable optional story-time analysis and missing-date prompts for this book |
| Edit Scene Chronology | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `scene.edit-time` — Set start/end dates or story-time intervals for the selected scene |
| Export Report… | **UNBOUND — no explicit proposal; author allocation needed** |  | `analysis.export` — Choose a tabular format for the current project's analysis report |
| Set Active Story Deadline | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `chronology.active-deadline` — Choose the named deadline used by the Timeline story clock |
| Set Story Start Date and Time | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `chronology.story-start` — Set the fictional calendar origin as YYYY-MM-DD HH:MM |

### Publish


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Publish Menu | `Alt+P` (global) | global defaults replaced by proposed aliases | `menu.publish` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Compile | `Alt+P, c` (menu) |  | `compile.run` — Run the manuscript processing pipeline |
| Compile Results | `Alt+P, r` (menu) |  | Arguments/author form required; `compile.results` — Open recent Compile runs, outputs and source-linked findings |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Add Content Unit to Assembly | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `assembly.add-content` — Add front matter, chapter prose, or back matter by stable identity |
| Add Scene to Assembly | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `assembly.add` — Add a scene without changing canonical placement |
| Compile / Export… | **UNBOUND — no explicit proposal; author allocation needed** |  | `compile.format` — Choose an output format and destination, then compile the manuscript |
| Compile Assembly | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `assembly.compile` — Render an assembly through Compile IR |
| Compile Configuration | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `compile.configuration` — List, create, run, rebuild, or clean named project Compile Configurations |
| Compile Selected Stages | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `compile.selected` — Run selected processing stages and their dependencies |
| Compile Selected Stages with Transclusions | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `compile.selected-expand-transclusions` — Run selected stages with scene inclusions expanded |
| Compile with Imported Layout… | **UNBOUND — no explicit proposal; author allocation needed** |  | `compile.scrivener-layout` — Choose a saved Scrivener layout, then select a WIDE output format and destination |
| Compile with Transclusions | **UNBOUND — no explicit proposal; author allocation needed** |  | `compile.expand-transclusions` — Compile a derived view with scene inclusions expanded |
| Create Manuscript Assembly | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `assembly.create` — Create an independent edition ordering |
| Diagnostic Suppressions | **UNBOUND — no explicit proposal; author allocation needed** |  | `compile.suppressions` — Review active, stale, expired, and revoked finding suppressions |
| Heading and Contents for Selected Item… | **UNBOUND — no explicit proposal; author allocation needed** |  | `compile.selected-item-presentation` — Override publication heading visibility and contents-page inclusion for the selected section, chapter or scene |
| Include or Exclude Assembly Item | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `assembly.include` — Control edition membership |
| Jump to Compile Diagnostic | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `compile.jump-diagnostic` — Open the source entity for a numbered Compile diagnostic |
| List Manuscript Assemblies | **UNBOUND — no explicit proposal; author allocation needed** |  | `assembly.list` — Inspect alternate manuscript arrangements |
| Next Compile Diagnostic | **UNBOUND — no explicit proposal; author allocation needed** |  | `compile.next-diagnostic` — Navigate to the next current Compile finding |
| Open Compile Output Directory | **UNBOUND — no explicit proposal; author allocation needed** |  | `compile.open-output-directory` — Open the directory containing the latest successful Compile artifact |
| Preview Document Inclusions | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `compile.preview-inclusions` — Preview a derived scene inclusion view |
| Preview Latest Compile Output | **UNBOUND — no explicit proposal; author allocation needed** |  | `compile.preview-output` — Open the latest successful Compile artifact in the system viewer |
| Previous Compile Diagnostic | **UNBOUND — no explicit proposal; author allocation needed** |  | `compile.previous-diagnostic` — Navigate to the previous current Compile finding |
| Publication Headings and Contents… | **UNBOUND — no explicit proposal; author allocation needed** |  | `compile.publication-presentation` — Configure heading visibility by structural type and independent contents-page inclusion for a named publication profile |
| Quick Compile | **UNBOUND — no explicit proposal; author allocation needed** |  | `compile.quick` — Compile the Book to its configured review format and project-folder output |
| Reorder Assembly Item | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `assembly.move` — Reorder content in an assembly only |
| Revoke Diagnostic Suppression | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `compile.unsuppress` — Revoke a persisted diagnostic suppression by ID |
| Suppress Compile Finding | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `compile.suppress` — Suppress a current finding by rule, scene, or exact finding with a reason |

### Tools


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Command Palette | `Ctrl+P` (global); `Alt+A, /` (menu); `Alt+B, /` (menu); `Alt+E, /` (menu); `Alt+F, /` (menu); `Alt+H, /` (menu); `Alt+I, /` (menu); `Alt+N, /` (menu); `Alt+O, /` (menu); `Alt+P, /` (menu); `Alt+R, /` (menu); `Alt+S, /` (menu); `Alt+T, /` (menu); `Alt+U, /` (menu); `Alt+V, /` (menu) | global defaults replaced by proposed aliases | `command.palette-open` — Search the registered command set and dispatch an action |
| Main Menu | `Alt+M` (global); `Ctrl+/` (global) | global defaults replaced by proposed aliases | `menu.main` — Open the hierarchical command menu |
| Open Tools Menu | `Alt+T` (global) | global defaults replaced by proposed aliases | `menu.tools` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Insert Multiple Items… | `Alt+U, b` (menu) |  | `document.insert-multiple` — Generate a numbered run of chapters or sections, with optional scenes under each chapter |
| Keybinding Manager | `Alt+T, k` (menu) |  | `settings.keybinding-manager` — Search commands, inspect effective bindings, capture shortcuts, remove bindings, and reset a scope |
| Manage Snippets… | `Alt+T, s` (menu) |  | `edit.snippet-list` — Find commands to add, preview, insert, or remove project and personal snippets |
| Manuscript Statuses… | `Alt+T, m` (menu) |  | `project.manuscript-statuses` — Rename, reorder or disable project drafting-status choices |
| Quick Capture | `Alt+T, q` (menu) |  | Arguments/author form required; `scratchpad.create` — Capture a note without leaving the current scene |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Add Git Backup Remote | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.remote-add` — Configure a local or SSH Git remote without embedding credentials in its URL |
| Add Planning Card | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `board.add` — Place a supported story entity on a planning board |
| Approve Candidate | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `extract.approve` — Approve a candidate after evidence validation |
| Automatic Snapshot on Exit | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.snapshot-on-exit` — Enable or disable a final local snapshot when closing Writer's IDE: git-auto-snapshot-exit <on\|off> |
| Back Up Branch to Remote | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.back-up` — Create a local safety snapshot and push the selected branch without force |
| Bind Command Shortcut | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `settings.keybinding-set` — Assign a validated modified-key chord to a stable command ID |
| Bind Context Key Sequence | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `settings.keybinding-context-set` — Bind one to four simultaneous-key chords in editor, navigation, dialogue, or menu context; list sequential chords with commas |
| Bind User Command Shortcut | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `settings.keybinding-user-set` — Assign a command shortcut in the per-user keymap, overridden by project bindings |
| Bind User Context Key Sequence | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `settings.keybinding-user-context-set` — Bind a user context sequence; commas separate sequential chords and project sequences take precedence |
| Board List | **UNBOUND — no explicit proposal; author allocation needed** |  | `board.back` — Return to planning board list |
| Book Metadata… | **UNBOUND — no explicit proposal; author allocation needed** |  | `project.book-metadata` — Open the selectable Book root and focus its publication metadata inspector |
| Character Profiles | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.show-profiles` — Return to the cast and selected character profile |
| Clear Character Search | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.clear-search` — Remove the cast name/alias filter |
| Compare Project Snapshots | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.diff` — Compare two local project snapshots |
| Confirm Entity Mention | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `mention.confirm` — Confirm a detected story-bible reference |
| Connect Planning Cards | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `board.connect` — Add a labeled relationship between cards on one board |
| Create Planning Board | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `board.create` — Create a spatial planning canvas |
| Create Project Snapshot | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.snapshot` — Commit consistent prose and SQL metadata to local Git history |
| Define Personal Snippet | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.snippet-user-set` — Save a reusable snippet in the user's offline TOML configuration |
| Define Session Snippet | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.snippet-save` — Store a reusable snippet with an optional ${cursor} marker |
| Dismiss Candidate | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `extract.dismiss` — Dismiss a provisional claim while retaining its evidence |
| Dismiss Entity Mention | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `mention.dismiss` — Dismiss a false positive mention |
| Duplicate | **UNBOUND — no explicit proposal; author allocation needed** |  | `document.duplicate-selected` — Make an adjacent copy of the selected scene or prose document, retaining its text and authoring details |
| Edit Selected Character | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.edit-selected` — Focus the selected character profile; Tab and arrow keys select fields |
| Edit Selected Relationship | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.relationship-edit` — Focus the selected directional relationship fields |
| Editor Preferences… | **UNBOUND — no explicit proposal; author allocation needed** |  | `edit.preferences` — Choose project-local editing, formatting mark, date and time preferences |
| Export Planning Board | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `board.export` — Render a portable Markdown table of this board's cards |
| Export Planning Board SVG | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `board.export-svg` — Render a portable SVG diagram with cards and connectors |
| Extract Story Candidates | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `extract.propose` — Create provisional Ollama candidates |
| Find Characters… | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.search` — Filter the cast by character name or alias |
| Finish Writing Challenge | **UNBOUND — no explicit proposal; author allocation needed** |  | `challenge.finish` — Record words written and finish the active timed challenge |
| Flat Alphabetical Cast | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.group-flat` — Show characters in one alphabetical list |
| Group by Character Category… | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.group-custom` — Choose an author-defined categorical Character field |
| Group by Primary Plotline | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.group-plotline` — Show collapsible groups using each character’s primary plotline |
| Group by Role | **UNBOUND — no explicit proposal; author allocation needed** |  | `character.group-role` — Show collapsible Major, Supporting and Walk-on cast groups |
| Insert Personal Snippet | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.snippet-user-insert` — Insert a personal snippet even when a project snippet uses the same name |
| Inspect Unicode | **UNBOUND — no explicit proposal; author allocation needed** |  | `analysis.inspect-unicode` — Find unusual whitespace and invisible characters in the open manuscript document |
| Jump to Story Mention | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `mention.jump` — Navigate to a detected passage |
| List Approved Knowledge | **UNBOUND — no explicit proposal; author allocation needed** |  | `extract.knowledge` — Show evidence-linked approved claims |
| List Board Items | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `board.list` — Inspect entities placed on a planning board |
| List Command Shortcuts | **UNBOUND — no explicit proposal; author allocation needed** |  | `settings.keybinding-list` — Inspect project-local command shortcuts |
| List Git Backup Remotes | **UNBOUND — no explicit proposal; author allocation needed** |  | `git.remotes` — Show configured project remotes |
| List Story Bible Templates | **UNBOUND — no explicit proposal; author allocation needed** |  | `story-template-list` — Inspect reusable profile templates |
| Merge Selected Scenes… | **UNBOUND — no explicit proposal; author allocation needed** |  | `document.merge-selected-scenes` — Join adjacent selected Scene documents in manuscript order |
| Move Planning Card | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `board.move` — Change a card's canvas coordinates without affecting story order |
| Open Planning Board | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `board.open` — Open a board to inspect and move its cards |
| Personal Text Expansion Settings | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.text-expansion-user` — Enable, disable, or list user-wide text expansions |
| Pin Scratchpad Note | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `scratchpad.pin` — Pin or unpin a quick-capture note |
| Place Scene on Board | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `board.add-scene` — Place a scene without changing manuscript order |
| Preview Effective Snippet | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.snippet-preview` — Review expanded text before inserting a project or personal snippet |
| Preview Full Project Restore | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.restore-preview` — Compare a historical snapshot with committed and working-tree project files |
| Preview Mention at Cursor | **UNBOUND — no explicit proposal; author allocation needed** |  | `mention.preview-at-cursor` — Show the story-bible context for the mention under the manuscript cursor |
| Preview Personal Snippet | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.snippet-user-preview` — Review personal snippet text before inserting it |
| Project Text Expansion Settings | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.text-expansion` — Enable, disable, or list project text expansions |
| Promote Scratchpad Note | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `scratchpad.promote` — Link a note to a scene or story-bible entity |
| Recover Deleted Scene as New | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.restore-deleted-scene` — Restore historical prose and core metadata under a fresh scene ID in a chosen chapter |
| Remove Command Shortcut | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `settings.keybinding-remove` — Remove a command chord by its key combination |
| Remove Context Key Sequence | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `settings.keybinding-context-remove` — Remove a context-specific key sequence |
| Remove Personal Snippet | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.snippet-user-remove` — Remove a personal snippet without changing project snippets |
| Remove Personal Text Expansion | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.text-expansion-user-remove` — Remove a mapping from the user-wide dictionary |
| Remove Text Expansion | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.text-expansion-remove` — Remove a mapping from the project dictionary |
| Remove User Command Shortcut | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `settings.keybinding-user-remove` — Remove a command shortcut from the per-user keymap |
| Remove User Context Key Sequence | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `settings.keybinding-user-context-remove` — Remove a context sequence from the user keymap |
| Reset Project Command Shortcuts | **UNBOUND — no explicit proposal; author allocation needed** |  | `settings.keybinding-reset` — Remove the project keymap and use per-user/default bindings |
| Reset User Command Shortcuts | **UNBOUND — no explicit proposal; author allocation needed** |  | `settings.keybinding-user-reset` — Remove per-user key overrides and return to project/default bindings |
| Resize Planning Card | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `board.resize` — Change a planning card's canvas width and height |
| Restore Archived Scene with Original ID | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.restore-archived-scene` — Reactivate an archived scene from a snapshot while preserving its stable identity |
| Restore Full Project from Snapshot | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.restore-project` — Requires COMMIT --confirm after reviewing the restore preview |
| Restore Scene from Snapshot | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.restore-scene` — Restore one scene's historical prose through the journal after snapshotting current state |
| Restore Snapshot as New Project | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.restore-new` — Reconstruct a validated historical project in a new directory |
| Retrieve Remote Branch | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `git.retrieve` — Fetch and apply a fast-forward only after taking a local safety snapshot |
| Review Candidate Proposals | **UNBOUND — no explicit proposal; author allocation needed** |  | `extract.review` — List provisional, approved, and dismissed candidate claims |
| Review Challenge Drafts… | **UNBOUND — no explicit proposal; author allocation needed** |  | `challenge.recoveries` — Recover, save or discard isolated writing challenge drafts |
| Save Project as Template | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `project.template-save` — Save the current document structure and custom-field definitions without prose |
| Scene Mentions | **UNBOUND — no explicit proposal; author allocation needed** |  | `mention.list` — Inspect candidate story-bible mentions in the current scene |
| Scratchpad Notes | **UNBOUND — no explicit proposal; author allocation needed** |  | `scratchpad.list` — List active and promoted scratchpad notes |
| Set Kamikaze Idle Threshold | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `challenge.idle` — Set the project-local inactivity threshold for Kamikaze mode |
| Set Personal Text Expansion | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.text-expansion-user-set` — Add a literal abbreviation and replacement to the user-wide dictionary |
| Set Prose Document Language | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `content.language` — Override the project language for chapter or section prose |
| Set Text Expansion | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `edit.text-expansion-set` — Add a literal abbreviation and replacement to the project dictionary |
| Set Word-count Policy | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `project.word-count-policy` — Choose Unicode word boundaries or selected unspaced-script grapheme units |
| Show Project History | **UNBOUND — no explicit proposal; author allocation needed** |  | `git.history` — List local project snapshots |
| Show Story Bible Profile | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `story-profile-show` — Inspect typed values for a story entity |
| Unicode Input Policy… | **UNBOUND — no explicit proposal; author allocation needed** |  | `analysis.unicode-policy` — Choose how this project handles unusual characters pasted into manuscript text |
| Write or Die… | **UNBOUND — no explicit proposal; author allocation needed** |  | `challenge.start` — Configure and start an isolated timed writing challenge |

### Help


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Help Menu | `Alt+H` (global) | global defaults replaced by proposed aliases | `menu.help` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Context Help | `Alt+H, h` (menu) |  | `help.context` — Show keyboard and command help |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Restart Tutorial | **UNBOUND — no explicit proposal; author allocation needed** |  | `help.restart-tutorial` — Restart the guided tutorial from its first step |
| Resume Tutorial | **UNBOUND — no explicit proposal; author allocation needed** |  | `help.resume-tutorial` — Start the tutorial or return to the saved lesson in its disposable sample project |
| Search Commands | **UNBOUND — no explicit proposal; author allocation needed** |  | `help.search` — Search registered command names, descriptions and shortcuts offline |
| Show Welcome | **UNBOUND — no explicit proposal; author allocation needed** |  | `help.show-welcome` — Reopen the startup chooser and restore its next-launch preference |

### Outline


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Outline Menu | `Alt+U` (global) | global defaults replaced by proposed aliases | `menu.scene` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Delete | `Alt+U, x` (menu) |  | `document.delete-selected` — Safely remove the selected manuscript item while retaining recoverable content |
| Edit Metadata… | `Alt+U, e` (menu) |  | `scene.field` — Edit planning metadata for the selected scene |
| Move Outline Item Down | `Alt+U, l` (menu); `Shift+Down` (navigation) | `Shift+Down (Outline/Cards)` | `outline.move-down` — Move the selected chapter or section after its sibling |
| Move Outline Item Up | `Alt+U, u` (menu); `Shift+Up` (navigation) | `Shift+Up (Outline/Cards)` | `outline.move-up` — Move the selected chapter or section before its sibling |
| Move Scene Between Included and Excluded | `Alt+U, a` (menu) |  | `scene.toggle-inclusion` — Keep a scene safely while excluding it from the planned manuscript and compile |
| Move To… | `Alt+U, m` (menu) |  | Arguments/author form required; `scene.move` — Move the selected manuscript item to a valid outline destination |
| Narrow Outline to Selection | `Alt+U, h` (menu) |  | `outline.hoist` — Show only the selected branch in this pane |
| New Chapter | `Alt+U, c` (menu); `Alt+Insert` (navigation) | `Shift+Insert (Outline/Cards)` | Arguments/author form required; `structure.chapter` — Create a chapter at the selected outline location |
| New Scene | `Alt+U, n` (menu) | `Insert (Outline/Cards)` | `scene.create` — Create a scene without choosing a chapter; assign its manuscript position later |
| New Section | `Alt+U, s` (menu); `Alt+Shift+Insert` (navigation) | `Ctrl+Shift+Insert (Outline/Cards)` | Arguments/author form required; `structure.section` — Create a section at the selected outline location |
| Rename | `Alt+U, r` (menu); `Ctrl+R` (navigation) | `Ctrl+R (Outline/Cards)` | `document.rename-heading` — Change the title of the selected section, chapter, scene or prose document |
| Set Status… | `Alt+U, v` (menu) |  | `scene.status` — Set a project manuscript status for the current or selected scenes |
| Widen Outline | `Alt+U, w` (menu) |  | `outline.widen` — Show the complete manuscript outline in this pane |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Create Direct Prose Unit | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `document.new-content-unit` — Add chapter or section prose without creating scenes |
| Move Prose Document to Removed | **UNBOUND — no explicit proposal; author allocation needed** |  | `document.remove-content-unit` — Reversibly remove selected chapter or section prose while retaining its identity and text |
| Move Scene Earlier | **UNBOUND — no explicit proposal; author allocation needed** |  | `scene.move-earlier` — Move the selected scene one position earlier in the manuscript |
| Move Scene Later | **UNBOUND — no explicit proposal; author allocation needed** |  | `scene.move-later` — Move the selected scene one position later in the manuscript |
| Move Scene to Removed | **UNBOUND — no explicit proposal; author allocation needed** |  | `scene.remove` — Reversibly remove the selected scene while preserving its prose and relationships |
| New Chapter at Selected Location | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `scene.subchapter` — Create a Chapter at the selected outline location using a valid parent and mixed sibling order |
| Remove Selected Section or Chapter… | **UNBOUND — no explicit proposal; author allocation needed** |  | `document.remove-empty-node` — Choose how to retain, rehome or recoverably remove its contents |
| Rename Scene | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `scene.rename` — Rename a scene without changing its identity |
| Restore Selected Prose Document | **UNBOUND — no explicit proposal; author allocation needed** |  | `document.restore-content-unit` — Restore removed chapter or section prose to its original location |
| Restore Selected Scene | **UNBOUND — no explicit proposal; author allocation needed** |  | `scene.restore` — Return the selected removed scene with its original identity, placement and metadata |
| Restore Selected Section or Chapter | **UNBOUND — no explicit proposal; author allocation needed** |  | `document.restore-node` — Return a removed section or chapter to its original place |
| Set Character Participation… | **UNBOUND — no explicit proposal; author allocation needed** |  | `scene.characters` — Edit character participation and roles for the selected scene or scenes |
| Set End Location… | **UNBOUND — no explicit proposal; author allocation needed** |  | `scene.end-location` — Choose an end location for the selected scene or scenes |
| Set POV Character… | **UNBOUND — no explicit proposal; author allocation needed** |  | `scene.pov` — Choose a POV character for the selected scene or scenes |
| Set Planned Words… | **UNBOUND — no explicit proposal; author allocation needed** |  | `scene.planned-words` — Set or clear the planned word target for the selected scene or scenes |
| Set Scene Interval Boundaries | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `scene.edit-time-boundaries` — Choose inclusive or exclusive story-time interval endpoints |
| Set Scene Language | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `scene.language` — Override the project language for a scene or restore inheritance |
| Set Scene Word-count Policy | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `scene.word-count-policy` — Override the project word-count policy for a scene or restore inheritance |
| Set Start Location… | **UNBOUND — no explicit proposal; author allocation needed** |  | `scene.start-location` — Choose a start location for the selected scene or scenes |
| Show Removed Prose Documents | **UNBOUND — no explicit proposal; author allocation needed** |  | `document.removed-content-units` — Browse removed chapter and section prose documents |
| Show Removed Scenes | **UNBOUND — no explicit proposal; author allocation needed** |  | `scene.removed-list` — Browse scenes that can be restored to the manuscript |
| Show Removed Sections and Chapters | **UNBOUND — no explicit proposal; author allocation needed** |  | `document.removed-nodes` — Browse empty sections and chapters that can be restored |
| Tag Passage Language | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `scene.passage-language` — Attach a language tag to a stable UTF-8 passage range |
| Write Selected Chapter | **UNBOUND — no explicit proposal; author allocation needed** |  | `document.write-selected-chapter` — Open or create direct chapter prose without requiring scenes |

### Research


#### global

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Open Research Menu | `Alt+S` (global) | global defaults replaced by proposed aliases | `menu.research` — Open this top-level menu directly |

#### menu

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Add Reading Bookmark | `Alt+S, b` (menu) |  | Arguments/author form required; `research.bookmark` — Bookmark the current reading position |
| Add Reading Highlight | `Alt+S, h` (menu) |  | Arguments/author form required; `research.highlight` — Anchor a highlight to a reference passage |
| Add Reading Note | `Alt+S, a` (menu) |  | Arguments/author form required; `research.annotation` — Anchor an annotation to a reference passage |
| Add Reading Term | `Alt+S, t` (menu) |  | Arguments/author form required; `research.term` — Add a character, species, or term index entry |
| Follow Reading Link | `Alt+S, f` (menu) |  | Arguments/author form required; `research.follow-link` — Navigate to a linked story entity |
| Import Reading Document | `Alt+S, i` (menu) |  | Arguments/author form required; `research.import` — Import a text, Markdown, or EPUB reference |
| Link Reference to Story Entity | `Alt+S, l` (menu) |  | Arguments/author form required; `research.entity-link` — Link a reading source to a story entity |
| New Research Note | `Alt+S, n` (menu) |  | Arguments/author form required; `research.create` — Create a research note |
| Open Reading Document | `Alt+S, o` (menu) |  | Arguments/author form required; `research.open` — Open a reference by stable ID |
| Remove Reference from Library | `Alt+S, d` (menu) |  | `research.remove-reference` — Hide the selected reference from the library; restore it later from Removed References |
| Show Removed References | `Alt+S, r` (menu) |  | `research.removed-references` — Browse references that can be restored to the library |

#### unbound

| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |
|---|---|---|---|
| Jump to Annotation | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `reading.annotation-jump` — Navigate to a saved annotation anchor |
| Jump to Bookmark | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `reading.bookmark-jump` — Navigate to a saved bookmark anchor |
| Jump to Reading Offset | **UNBOUND — no explicit proposal; author allocation needed** |  | Arguments/author form required; `reading.jump` — Navigate to a source byte position |
| List Reading Annotations | **UNBOUND — no explicit proposal; author allocation needed** |  | `reading.list-annotations` — List annotations in the current document |
| List Reading Bookmarks | **UNBOUND — no explicit proposal; author allocation needed** |  | `reading.list-bookmarks` — List bookmarks in the current document |
| List Reading Links | **UNBOUND — no explicit proposal; author allocation needed** |  | `reading.links` — List entity links from the current document |
| List Reading Terms | **UNBOUND — no explicit proposal; author allocation needed** |  | `reading.list-terms` — List the current document's terminology index |
| Restore Selected Reference | **UNBOUND — no explicit proposal; author allocation needed** |  | `research.restore-reference` — Return the selected removed reference to the library |
