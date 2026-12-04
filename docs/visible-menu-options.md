# Currently visible menu options

Snapshot: 4 December 2026, development source `f7758e4`.
This lists the production menus, **not** every registered command and **not**
the proposed keymap. Menu behaviour is unchanged.

The normal File menu has **14 actions plus Search All Commands: 15 entries**.
The dropdown scrolls, so not every entry necessarily fits on screen at once.
Disabled (greyed-out) entries still count as menu entries.

Labels below omit shortcut badges, mnemonic badges and extra argument hints.
The View list assumes a loaded manuscript in a single, unmaximised Editor
pane, with formatting marks off and source hidden. Contextual differences
are recorded below.

| Menu | Entries | Availability |
|---|---:|---|
| File | 15 | 17 in the active Series Books list; 16 in Removed Books |
| Edit | 20 | Always present |
| Insert | 9 | Always present |
| Format | 9 | Always present |
| Navigate | 7 | Always present |
| View | 21 | Baseline above; varies with workspace and panes |
| Buffer | 10 | Always present, after View |
| Review | 12 | Always present |
| Publish | 9 | Hidden in Scene Cards |
| Tools | 11 | Always present |
| Help | 3 | Always present |
| Outline | 28 | Outline and Scene Cards only |
| Research | 18 | Research and Reference only |

## File

1. New Project
2. Open Project
3. Book Type…
4. Recent Projects
5. Close Project
6. Import Scrivener as New Project…
7. Import Scrivener into Current Project…
8. Import Scrivener Book into Series
9. Open Text File…
10. Import Document…
11. Save Project
12. Save Project As…
13. Back Up Project…
14. Quit
15. Search All Commands…

In the active Series Books list, **Remove Selected Book from Series…** and
**Show Removed Books** appear after Import Document. In Removed Books,
**Restore Selected Book to Series** appears there instead.

## Edit

1. Undo
2. Redo
3. Cut Selection
4. Copy Selection
5. Paste
6. Delete Selection
7. Delete Word
8. Delete Sentence
9. Delete Paragraph
10. Join Adjacent Paragraphs
11. Select All
12. Duplicate Selection or Paragraph
13. Select Word
14. Select Sentence
15. Select Paragraph
16. Find Next
17. Find Previous
18. Find in Manuscript
19. Find and Replace
20. Search All Commands…

## Insert

1. Insert Date
2. Insert Time
3. Insert Date and Time
4. Insert File…
5. Special Character…
6. Create Story Link
7. Remove Story Link
8. Insert Snippet…
9. Search All Commands…

## Format

1. Bold Selection
2. Italic Selection
3. Indent Paragraph
4. Unindent Paragraph
5. Reflow Paragraph
6. UPPERCASE
7. lowercase
8. Title Case
9. Search All Commands…

## Navigate

1. Manuscript
2. Outline
3. Reference
4. Open Scene in Focused Pane…
5. Return to Previous Position
6. Return to Next Position
7. Search All Commands…

## View

1. Show Scene Cards
2. Switch View…
3. Show Formatting Marks
4. Show Source
5. Follow Scene Card
6. Open Outline Reference
7. Open Timeline Reference
8. Open Compile Diagnostics Reference
9. Pane Commands…
10. Split side-by-side
11. Split top-to-bottom
12. Grow Focused Pane
13. Shrink Focused Pane
14. Next Pane
15. Previous Pane
16. Close Pane
17. Single View
18. Maximize Current Window
19. Save Layout…
20. Load Layout…
21. Search All Commands…

### View variations

| Entry or group | When it changes or appears |
|---|---|
| Show Scene Cards | Becomes **Show Outline Tree** in Scene Cards |
| Show Formatting Marks | Editor only; becomes **Hide Formatting Marks** when enabled |
| Show Source | Editor or Reference; becomes **Hide Source** when source is shown |
| Follow Scene Card | Editor with a current scene |
| Pin Reference Pane | Editor, with multiple registered panes and a non-root pane focused |
| Hide or Show Reference Panes | Editor with multiple registered panes |
| Open Outline / Timeline / Compile Diagnostics Reference | Editor only |
| Move Pane Earlier / Move Pane Later | Multiple visible windows or multiple registered panes |
| Return to Writing | Editor with a non-root pane focused |
| Save Layout… / Load Layout… | Editor, or multiple windows/panes |
| Swap Editor and Reference Sides | Editor with multiple registered panes |
| Maximize Current Window | Becomes **Restore Windows** while maximised |

Additional entries retain their curated order: Pin Reference Pane and
Hide or Show Reference Panes follow Follow Scene Card; Move Pane Earlier
and Move Pane Later precede Close Pane; Return to Writing follows Single
View; Swap Editor and Reference Sides follows Load Layout.
The separate registered **Restore Window Layout** command is not a visible
menu row: the maximise row supplies the contextual restore action.

## Buffer

1. List Buffers…
2. Switch Buffer…
3. Previous Buffer
4. Next Buffer
5. New Scratch Buffer
6. Save Buffer
7. Save Buffer As…
8. Close Buffer
9. Close Buffer and Pane
10. Search All Commands…

## Review

1. Resolve Save Conflict
2. New Writing Issue
3. Spell Check
4. Thesaurus
5. Grammar Check
6. Grammar Settings
7. Show Revision History
8. Compare Snapshot
9. Create Snapshot
10. Comment on Selection
11. Scene Comments
12. Search All Commands…

## Publish

1. Compile
2. Compile / Export…
3. Compile with Imported Layout…
4. Compile Results
5. Compile Configuration
6. Compile Assembly
7. Preview Latest Compile Output
8. Preview Document Inclusions
9. Search All Commands…

## Tools

1. Search All Commands…
2. Inspect Unicode
3. Unicode Input Policy…
4. Keybinding Manager
5. Manuscript Statuses…
6. Editor Preferences…
7. Project Text Expansion Settings
8. Personal Text Expansion Settings
9. Manage Snippets…
10. Quick Capture
11. Writing Statistics

## Help

1. Start Tutorial / Resume Tutorial / Restart Tutorial
2. Context Help
3. Search Commands

The first entry is one row, labelled according to the saved tutorial state.

## Outline

1. New Section
2. New Chapter
3. New Scene
4. Create Direct Prose Unit
5. Write Selected Chapter
6. Open Item
7. Rename
8. Move To…
9. Change Outline Type…
10. Delete
11. Duplicate
12. Include / Exclude
13. Set Status…
14. Edit Metadata…
15. Move Item Earlier
16. Move Item Later
17. Promote Selected Item
18. Demote Selected Item
19. Narrow Outline to Selection
20. Widen Outline
21. Show Removed Prose Documents
22. Restore Selected Prose Document
23. Insert Multiple Items…
24. Show Removed Sections and Chapters
25. Restore Selected Section or Chapter
26. Show Removed Scenes
27. Restore Selected Scene
28. Search All Commands…

**Show Removed Scenes** becomes **Return to Outline** while that removed-scenes
list is active. Availability of individual actions depends on the selected
item and current outline state.

## Research

1. New Research Note
2. Import Reading Document
3. Open Reading Document
4. Remove Reference from Library
5. Show Removed References
6. Restore Selected Reference
7. Add Reading Highlight
8. Add Reading Note
9. Add Reading Bookmark
10. Add Reading Term
11. Link Reference to Story Entity
12. Follow Reading Link
13. List Reading Annotations
14. List Reading Bookmarks
15. List Reading Terms
16. Jump to Annotation
17. Jump to Bookmark
18. Search All Commands…

## Scope of this reference

These are flat, curated menu lists, including their scrollable rows. The
larger command registry is accessible through command search; those extra
commands are deliberately not listed as visible menu options here. Menu
presence does not establish that a workflow is complete or human accepted.

Source: `apps/terminal/src/main.rs`, specifically `MENU_COMMON_COMMANDS`,
`menu_category_available`, `visible_menu_category_indices`,
`AppState::menu_commands`, `menu_visible_entries` and
`displayed_command_label`.
