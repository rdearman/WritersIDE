# Writer’s IDE — Human User Acceptance Test Plan

**Version:** 1.0 · **Date:** 23 November 2026 · **Status:** Proposed acceptance baseline

## Purpose and release rule

This plan tests whether an author can finish meaningful work, rather than whether isolated features exist. The first three journeys are mandatory release gates. **Any failure that strands the author, corrupts prose, prevents saving or compiling, or requires undocumented navigation is a release blocker.** Tests marked *conditional* apply only when the corresponding feature is implemented and included in the release scope; an unimplemented feature must be recorded as **Not implemented**, never as Pass.

## Execution protocol

- Test **the exact frozen commit/build**, not a moving development checkout. Record commit SHA, binary checksum, OS, terminal, dimensions, keyboard layout and date.
- Start with a clean, disposable user profile and project directory. Retain a separate copy of real Scrivener projects; never test destructive operations on originals.
- Run each mandatory journey **without documentation or developer assistance**. Record every point where the UI does not explain what to do.
- Run once on **Linux Terminator**, once through **Windows SSH to Linux**, and repeat essential navigation at **80×24** and a large terminal (for example **201×60**). Record actual terminal/client combinations.
- Use visible menu routes first; test keyboard shortcuts separately. A shortcut cannot substitute for a discoverable menu command.
- For every test record **Pass / Fail / Blocked / Not implemented / Not applicable**, elapsed time, steps taken, actual result, screenshot/log, issue number and retest build.
- A *Pass* requires observable correct behaviour and, where relevant, persistence after application restart. Do not mark a test passed merely because a unit test exists.

## Mandatory end-to-end journey A — New fiction project

**Fixture:** A fresh disposable project, 60 proposed scenes with distinctive names, two chapters initially, and 500–1,000 words of sample prose. No pre-existing project or settings.

| ID | Action | Acceptance evidence |
|---|---|---|
| F01 | Launch with clean profile | Clear first-run screen; obvious New Project choice; no unexplained panels or errors |
| F02 | Select New Project using visible menus | Project creation starts without typing internal command IDs or raw paths |
| F03 | Choose **Fiction** | Fiction/non-fiction choice is explicit and understandable |
| F04 | Name project and choose folder with file browser | Destination visible, confirmable, no overwrite of existing project |
| F05 | Finish project creation | Opens **visual scene outliner**, not an unexplained editor/dashboard |
| F06 | Create 10 scenes rapidly | Obvious Add Scene; title prompt; no repeated navigation through menus |
| F07 | Create remaining scenes to reach **60** | Usable repeated-entry workflow; no missing/duplicated scene IDs; acceptable responsiveness |
| F08 | Rename and edit synopsis of several scenes | Changes displayed on scene cards and persist |
| F09 | Reorder scenes within a chapter | Card order changes predictably by keyboard and persists |
| F10 | Move scenes between chapters | Correct chapter ownership and ordering; no prose loss |
| F11 | Exclude 5 scenes from manuscript | Included/Excluded distinction obvious; excluded scenes retained and editable |
| F12 | Reinclude 2 scenes | Original prose/metadata retained; deliberate insertion position |
| F13 | Open one scene from outliner | Clear breadcrumb identifying project/chapter/scene; editor has focus |
| F14 | Write 300+ words, including paragraphs and Unicode | Text contiguous and readable; no scattered glyphs, pane leakage or wrapping defects |
| F15 | Save, leave editor, return | Visible save state; exact text and cursor context recoverable |
| F16 | Open another scene | Predictable navigation back to outliner and into selected scene |
| F17 | Start **Write or Die** on that scene | Timer, target, grace/penalty rules and exit clearly explained before start |
| F18 | Draft during Write or Die, pause and resume where allowed | Text remains editable and protected; timers behave as documented |
| F19 | Finish or abort Write or Die | Written prose retained; no unexpected deletion; session results visible |
| F20 | Compile included scenes | Discoverable Publish/Compile path; format and destination chooser work |
| F21 | Generate DOCX and EPUB (plus PDF/HTML if supported) | Output files exist, open, contain correct chapter/scene order and text |
| F22 | Inspect exclusions in output | All excluded scenes absent; included scenes present once |
| F23 | Quit and reopen project | All 60 scenes, order, exclusion state, prose, metadata and saves preserved |
| F24 | Make a final edit and recompile | Updated output reflects edit; no stale compile or duplicate content |

**Gate A:** Fail if any critical step cannot be completed from on-screen controls, if a scene is lost, or if output cannot be produced and inspected.

## Mandatory end-to-end journey B — Import existing Scrivener fiction

**Fixture:** A copied, real half-completed `.scriv` project containing chapters, nested folders, scenes, prose, synopses, research, and a deliberately excluded/draft item if available. Record source counts and representative text hashes before import.

| ID | Action | Acceptance evidence |
|---|---|---|
| S01 | Launch and select Import Project | Import accessible without creating an unrelated series first |
| S02 | Browse to `.scriv` folder / `.scrivx` manifest | Browser navigable; selected path and import action clear; Enter/F5 behaviour consistent |
| S03 | Choose standalone project or existing series | Both routes available when appropriate; no greyed-out dead end |
| S04 | Preview import | Reports chapter/scene counts, unsupported constructs and destination |
| S05 | Execute import | No modification of source; progress/errors visible; no silent omission |
| S06 | Open imported fiction | Scene outliner shown with sensible hierarchy and ordering |
| S07 | Compare 10 representative scenes | Titles, body text, paragraphs, Unicode and order match source |
| S08 | Check synopses, notes and research | Imported where supported; omissions clearly reported |
| S09 | Check included/excluded status | Status mapped or explicitly explained; no silently dropped material |
| S10 | Reorder and create a new scene | Imported project fully editable, not a read-only dump |
| S11 | Write and save 300 words in existing scene | Save and reopen retain both original and new prose |
| S12 | Compile imported project | Correct order, inclusion and readable export |
| S13 | Restart and reopen | Structure and content persist; source Scrivener project remains unchanged |
| S14 | Retry with invalid/missing Scrivener manifest | Clear recoverable error; no partial overwrite or crash |

**Gate B:** Fail if an ordinary Scrivener project cannot be selected, inspected, edited and compiled without developer assistance.

## Mandatory end-to-end journey C — New non-fiction book

**Fixture:** A fresh project with 8 chapters, nested sections, lists, headings, footnotes/citations where supported, and 1,000 words of sample prose.

| ID | Action | Acceptance evidence |
|---|---|---|
| N01 | New Project → **Non-fiction** | Explicit choice; no scene-oriented jargon |
| N02 | Name and create project | Opens chapter/section outline, not scene card workflow |
| N03 | Create 8 chapters rapidly | Clear Add Chapter; order predictable |
| N04 | Add and reorder sections within chapters | Proper hierarchy; no requirement to create scenes |
| N05 | Open a chapter and write prose | Full editor with visible chapter context and save state |
| N06 | Apply headings, lists, emphasis and other supported semantics | Editing and exported semantics preserved |
| N07 | Move a section between chapters | Correct hierarchy and no content loss |
| N08 | Insert research/reference material where supported | Author can distinguish reference from manuscript content |
| N09 | Compile DOCX/EPUB and supported formats | Chapter headings, sections, order and body text correct |
| N10 | Save, exit, reopen, recompile | Structure, formatting and prose persist |

**Gate C:** Fail if non-fiction creation forces the author into scenes or if the chapter workflow cannot produce a book.

## Tutorial and discoverability

| ID | Test | Expected result |
|---|---|---|
| T01 | First-run tutorial begins | One clear action at a time in disposable project |
| T02 | Follow lesson with only visible instructions | Each step completes through actual app actions and verified state |
| T03 | Press wrong key | Corrective hint; no unexplained workspace switch |
| T04 | Open wrong menu/view | Visible Back/Retry restores tutorial target |
| T05 | Pause and resume from unrelated workspace | Exact lesson and step restored without Ctrl shortcut |
| T06 | Exit tutorial and relaunch | Explicit resume/restart choice; no loss of real project |
| T07 | Complete navigation/edit/save/return lesson | No undocumented actions, jammed modal text or dead ends |
| T08 | Test at 80×24 and 201×60 | Instructions, target view and footer legible and clipped correctly |

## Menus, keyboard, focus and rendering

| ID | Test | Expected result |
|---|---|---|
| U01 | F10 → File → New Project via arrows/Enter | Correct workflow opens |
| U02 | F10 → File → `New Project (n)` → press `n` | New Project opens, **not Navigate** |
| U03 | Ctrl+N outside menus | Advertised command runs, or clearly unavailable; never unrelated navigation |
| U04 | Open every top-level menu | Flat, concise, relevant command labels; no hidden Tab discovery layer |
| U05 | Esc in menu, dialog, editor and viewer | Predictable safe back/cancel, never silent data loss |
| U06 | Tab/Shift+Tab in forms and panes | Visible focus and predictable order |
| U07 | Mouse absent; use only keyboard | All essential author workflows reachable |
| U08 | Type Unicode, combining marks, CJK and long lines | No split graphemes, scattered characters or misaligned cells |
| U09 | Switch editor ↔ reference ↔ outline ↔ tutorial | Old text cleared; no pane bleed or stale buffer |
| U10 | Resize 80×24 ↔ 201×60 while editing | Layout redraw correct; no corruption or lost edits |
| U11 | Repeat essential operations through Windows SSH | F10/arrows/Enter/Esc reliable; Ctrl limitations documented |
| U12 | Save and autosave during navigation | Status accurate; no false saved indication or deadlock |

## Editing, recovery and data integrity

| ID | Test | Expected result |
|---|---|---|
| E01 | Type, delete, undo, redo | Exact text restored; cursor stays valid |
| E02 | Find and replace one/all | Match count, preview, scope and outcome clear |
| E03 | Search across scenes/chapters | Results identify location and open correct text |
| E04 | Edit long scene with Unicode and wrapped paragraphs | Responsive, no loss or visual corruption |
| E05 | Save and force-close application; restart | Journal/autosave recovers committed content; uncommitted loss explained |
| E06 | Attempt quit with unsaved changes | Clear save/discard/cancel choice; no deadlock |
| E07 | Open missing, corrupt or inaccessible project | Actionable error; no overwrite or crash |
| E08 | Simulate failed save/permission error | Save failure visible; recovery available |
| E09 | Undo after accepting proofreading suggestion | Original text restored; stale suggestions rejected |
| E10 | Reopen after proofreading change | Correct text persists; Unicode boundaries intact |

## Import, reference and research workflows

| ID | Test | Expected result |
|---|---|---|
| I01 | Open external `.txt` without import | Read-only viewer; source unchanged |
| I02 | Copy text from external file into scene | Selection/copy/paste work, including Unicode |
| I03 | Import `.org` as one document | Prose and paragraph breaks retained |
| I04 | Import `.org` using headings as hierarchy | Correct chapter/scene structure; unsupported Org constructs reported |
| I05 | Import Markdown/plain text into project | Predictable structure; no silent overwrites |
| I06 | Save external text as project reference | Reference accessible independently of manuscript |
| I07 | Browse folders with spaces, Unicode names and symlinks | Correct path handling; errors remain visible |
| I08 | Reimport same source | Duplicate/replacement policy explicit and safe |
| I09 | Search and open research item | Provenance/source path distinguishable from author prose |

## Publishing and compilation

| ID | Test | Expected result |
|---|---|---|
| P01 | Choose Publish/Compile from menu | Actual format chooser, **not raw command registry** |
| P02 | Compile DOCX | Valid DOCX opens; headings and paragraphs intact |
| P03 | Compile EPUB | Valid EPUB opens; navigation and order correct |
| P04 | Compile PDF/HTML if supported | Files open and content correct |
| P05 | Compile with excluded scenes | Exclusions honoured consistently |
| P06 | Compile after reordering | Output follows latest outline order |
| P07 | Choose unwritable output directory | Clear error and recovery; manuscript unaffected |
| P08 | Repeat compile to same filename | Explicit overwrite/versioning choice |
| P09 | Compile Unicode and long text | No truncation, character loss or invalid output |
| P10 | Compare non-fiction and fiction outputs | Correct hierarchy and appropriate manuscript structure |

## Additional feature coverage (conditional on implemented scope)

| ID | Area | Minimum UAT scenario |
|---|---|---|
| X01 | Keymap preferences | Remap a command, restart, use it, reset safely |
| X02 | Layouts/splits | Split, focus, close, save and restore workspace without hiding manuscript |
| X03 | Reveal Codes / semantic inspector | Inspect and edit semantic markup without damaging prose |
| X04 | Spelling/grammar | British English default, ignore/reject/accept, mixed language, offline |
| X05 | Write or Die penalties | Two grace pauses, end/abort, crash recovery and text safety |
| X06 | Snippets/macros | Insert and undo; preferences separate from Insert menu |
| X07 | Characters/locations/story graph | Create, link, navigate and persist data |
| X08 | Series and book bible | Create series, add/import book, cross-book reference without bleed |
| X09 | LLM provider settings | Offline mode, absent credentials, optional model, no silent upload |
| X10 | Headless mode | Launch and operate without graphical desktop or network |
| X11 | Portability | Open same copied project on supported OS, verify no path corruption |
| X12 | Git/history/snapshots | Recover previous revision without overwriting current draft |
| X13 | DOCX Track Changes | Import reviewer edits, inspect conflicts, accept/reject safely |
| X14 | Word-count targets | Correct counts and persistence across sessions |
| X15 | Accessibility | Usable keyboard focus, terminal contrast, no colour-only statuses |
| X16 | Help | Context-sensitive Help always explains current screen and return route |

## Stress and negative-path tests

| ID | Scenario | Expected result |
|---|---|---|
| R01 | 60 scenes, 10 chapters, repeated reorder/exclude/reinclude | No ID collisions, order drift or loss |
| R02 | 100,000+ word project, search and compile | Bounded responsiveness and valid output |
| R03 | Rapid menu switching and resizing | No render corruption or focus confusion |
| R04 | Import interrupted midway | Transactional/clearly recoverable state |
| R05 | Application killed during save | Recoverable journal; no silent corruption |
| R06 | Two app instances edit same project | Conflict detection or safe locking |
| R07 | Invalid Unicode / unsupported encoding | Explicit error or safe conversion; never silently drop bytes |
| R08 | Low disk space / permissions changed | Clear failure and no false success |
| R09 | Unsupported terminal key sequence | Safe fallback via visible menus |
| R10 | Missing external tool/dictionary/LLM | Core authoring still functions offline |

## UAT run sheet

| Field | Value |
|---|---|
| Build SHA / checksum | |
| Date / tester | |
| OS / terminal / SSH client | |
| Terminal dimensions | |
| Profile / fixture identifiers | |
| Journey A (F01–F24) | Pass / Fail / Blocked |
| Journey B (S01–S14) | Pass / Fail / Blocked |
| Journey C (N01–N10) | Pass / Fail / Blocked |
| Tutorial and navigation | Pass / Fail / Blocked |
| Publishing and persistence | Pass / Fail / Blocked |
| P0 issues and evidence | |
| Overall release decision | Accept / Reject / Retest |

### Defect record template

**Test ID:**  
**Build / environment:**  
**Starting state:**  
**Actions taken:**  
**Expected:**  
**Actual:**  
**Severity:** P0 blocker / P1 major / P2 minor  
**Screenshot/log:**  
**GitHub issue:**  
**Retest result:**  

## Acceptance decision

**Reject the build** if any mandatory journey is blocked, text is unreadable or lost, menu labels invoke unrelated commands, a tutorial learner is stranded, or the app claims success for an unsuccessful save/export. **Do not close human-UAT issues on automated evidence alone.** After all mandatory journeys pass, assess conditional features separately against their documented release scope.
