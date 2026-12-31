# WIDE author guide

This guide describes the current terminal workflows for starting a book,
planning scenes, writing, and working with multiple panes. WIDE is still in
Beta development: keep an independent copy of important projects and inspect
imports and compiled output before relying on them.

## Start or open a project

Choose **File → New Project**, select Fiction or Non-fiction, and enter a
project title. WIDE starts it in private temporary storage. The first
**File → Save Project** prompts you to choose a permanent folder and creates
the project there. To reopen a saved project, choose **File → Open Project**.
You can also launch WIDE with a project path:

```sh
cargo run -p writers-ide-terminal -- /path/to/project
```

The optional browser planning workspace is available from the CLI with
`cargo run -p writers-ide -- browse /path/to/project [loopback-port]`. It
serves on loopback; planning metadata and relationships are editable there,
while manuscript prose remains read-only.

Use **File → Save Project** or **Ctrl+S** to save. Check the status line for
save or conflict messages. Use **File → Save Project As** to make a separate
project copy. Do not treat a successful command response as proof that a
conflicted save was applied; follow the visible recovery instructions.

For series projects, use the flat **File** menu to **Create Series**,
**Select Series**, **Open Series Books**, add the current book, create a new
series book, or browse read-only series references. Creation and selection use
guided folder/title forms; book removal keeps its project and can be restored.
The File menu letters are **C**, **L**, **B**, **A**, **W**, and **E** for
Create, Select, Open, Add, New Book, and References, respectively.

## Plan and write

The Outline shows the Book root and its Sections, Chapters, and Scenes. Select
an item, then use **Insert** or the contextual **Outline** menu for available
structural actions. Use **Left/Right** to collapse or expand a selected
container. Press **Enter** on a manuscript item to open its prose. The selected
outline item panel lets you edit applicable planning fields; **Tab** moves
through fields and **Enter** opens the selected editor or choice dialogue.

Use **Ctrl+S** to save while editing. Use **Esc** to return to the originating
view where that editor workflow supports it. To locate a command without
memorising a shortcut, open **Search All Commands** with **Ctrl+P**, type part
of its name, and choose the matching command. The menus remain the source of
author-facing operations; shortcuts provide additional routes. Search results
show each command's menu location and its effective keyboard shortcut when
one is configured. Contextual commands remain visible when unavailable and
show the prerequisite needed to use them.

### Find the main workspaces and compile quickly

Use the flat **Navigate** menu to open **Story Bible**, **Planning Boards**,
**Timeline**, or **Analytics** in the focused pane. Their menu letters are
**B**, **P**, **T**, and **A** respectively; the command palette also finds
them with terms such as “worldbuilding”, “plot board”, “chronology”, and
“analysis dashboard”, “plot distribution”, “word budget”, and “continuity
report”. **Analysis → Analytics** and **Navigate → Analytics** open the same
report workspace. Use **Publish → Quick Compile** (menu letter **Q**) to
compile with the Book's saved Quick Compile format and project output
settings. It reports the verified output path and protects an unrecognised
existing file.

For a print-ready PDF, choose **File → Print** (menu letter **L**). The
dialogue opens with PDF selected. **Enter** saves the PDF to the chosen folder;
**F5** sends the PDF to the default printer through a CUPS-compatible `lp`
service. **Alt+S** cycles through Selection, Current Document, Current
Continuous View, and Entire Manuscript. **F2** changes the output format when
you want another format saved to a file. Printer dispatch requires `lp` and a
configured system print queue. The separate **Publish → Compile / Export**
workflow includes the Typst PDF option when its local tools are installed.

To add a subject index locator, select the relevant passage in a Scene and
choose **Insert → Mark Index Entry**. Set its term and optional subentry,
sort-as value, and See/See Also references. **Insert → Manage Index Entries**
lists, edits, and removes those marks. HTML and EPUB generated index entries
link to the marked passage; print page-range locators and DOCX/PDF verification
remain incomplete.

To create a passage-to-passage cross-reference, select the source text and
choose **Insert → Cross-Reference**. Choose a destination Scene, then enter an
exact distinctive phrase from that Scene (optional) and a display label. The
phrase must occur only once in the destination text; WIDE reports an absent or
ambiguous phrase and does not create the reference. Generated cross-reference
content links to both passage anchors when they remain current; otherwise
compilation reports a stale-anchor warning and falls back to the containing
Scene.

For an HTML, EPUB, DOCX, or LaTeX publication profile, **Publish → Publication
Headings and Contents…** also switches semantic note references between normal
footnotes and an end-of-publication endnote section. The choice belongs to that
named profile and does not rewrite manuscript text. Other output profiles
retain footnotes.
Choose **Insert → Note** (mnemonic **N**) at the manuscript cursor to create
the semantic note reference and edit its body. The selected publication
profile determines whether that note is rendered as a footnote or endnote.
When prose is selected, the reference is inserted at the selection's trailing
edge and the selected manuscript text is preserved.
Choose **Insert → Manage Notes…** to list notes in the focused manuscript;
Enter jumps to a note body. Delete opens a confirmation to remove the note and
all its references, and one Undo restores the complete operation.
If you select a note reference and use **Edit → Delete Selection**, WIDE also
removes that note's definition when no other reference uses it. Indented
continuation lines and additional note paragraphs are removed with the body;
Undo restores the reference and complete note together.
To add a publication cross-reference from the current Scene, choose
**Insert → Cross-Reference…**, select a destination Scene, and optionally enter
a short label. If you select source prose first, WIDE stores a revision-aware
anchor to that passage. The generated cross-reference list links the selected
excerpt back to its exact source passage and links the label to the destination
Scene. The operation does not insert markup into canonical prose. Use
**Insert → Create Story Link** for other typed relationships between story
entities.

Each named publication profile can independently include or omit its generated
cross-reference list. Open **Publish → Publication Headings and Contents…**,
edit the profile, and toggle **Generated cross-references**. This affects the
generated list and its destination anchors, not manuscript inclusion or the
underlying story links.

The **Navigate** menu also exposes **Save Passage Bookmark**, **List Passage
Bookmarks**, and **Jump to Passage Bookmark**. Saving and jumping use a guided
name prompt; they preserve a stable scene-and-passage reference across later
scene movement.

### Fictional chronology and story deadlines

Choose **Analysis → Set Story Start Date and Time** and enter the book's
fictional calendar origin as `YYYY-MM-DD HH:MM`. Choose **Analysis → Add or
Edit Story Deadline** to enter a deadline name and its exact fictional date
and time. **Analysis → Set Active Story Deadline** chooses which named
deadline the Timeline displays. These guided fields use fictional story time;
they do not use the computer clock or the author's writing-session duration.
Scene dates and times are edited separately through Scene Metadata. Open
**Navigate → Timeline** to inspect scenes in chronological order without
changing manuscript order. From **Analysis**, **New Timed Story Event** opens
fields for an event title, start and end story time, and the source-time
description; **Edit Event Chronology** lets you choose an existing event and
change those fields. The event editor keeps the current workspace open, so a
Timeline pane remains available while event chronology is changed. Event times
accept exact ticks, unknown (`?`), approximate (`~nominal,lower,upper`) and
bounded (`lower..upper`) values.

### Macros and command sequences

The flat **Tools** menu exposes both editor macros and command sequences. Use
**Define Edit Macro**, **Record Edit Macro**, **Stop Macro Recording**,
**Preview Named Edit Macro**, and **Run Named Edit Macro** for reusable,
undoable manuscript edits. **Run Edit Macro** applies the supported edit
operation to the current selection or line. Separately, **Record Command
Sequence**, **Stop Command Recording**, **List Command Sequences**, and **Run
Command Sequence** record and replay registered WIDE commands. The command
palette also finds these with terms such as “automation”, “repeat edit macro”,
and “replay command sequence”. The Tools menu letters are **A** Run Edit
Macro, **C** Record Command Sequence, **D** Define Edit Macro, **L** List
Command Sequences, **M** Record Edit Macro, **R** Run Named Edit Macro, **S**
Stop Command Recording, **U** Run Command Sequence, **V** Preview Named Edit
Macro and **X** Stop Macro Recording. Edit macros change manuscript text;
command sequences replay application commands.

## Use independent panes

Choose **View → Split side-by-side** or **View → Split top-to-bottom** to add a
pane. Splitting retains focus in the existing pane and opens the new pane with
an empty Scratch buffer. Focus changes do not move or replace other panes. Use
**Ctrl+\\**, then **Tab** to cycle focus, or **Ctrl+\\** followed by a pane
number to focus that pane directly. These are two key presses: hold
Ctrl+Backslash, release, then press Tab or the number. Mouse-clicking a pane
also focuses it. The status line shows the focused pane number. **View → Split
side-by-side** and **View → Split top-to-bottom** are the author-facing split
commands. **Ctrl+\\**, then **M** maximises/restores the focused pane;
**Ctrl+\\**, then **X** closes it. Maximising retains the other panes and
restores the previous split layout when toggled again.

### Build an editor, Characters, and Scene Metadata workspace

1. Open a manuscript Scene in an Editor pane. This will be Pane 1 in a new
   project.
2. Choose **View → Split side-by-side**. Focus remains in Pane 1 and Pane 2 is
   added. Press **Ctrl+\\**, release, then **2**. Choose **Navigate →
   Characters** to make Pane 2 an interactive cast workspace. The **Characters**
   menu appears while that workspace is active. Choose **New Character…** to
   create a character; select the name and press **Tab** to focus dossier
   fields, **Up/Down** to select a field, and **Enter** to edit it.
3. Focus Pane 1 with **Ctrl+\\**, release, **1**. Choose **View → Split
   side-by-side** to add Pane 3. Use **Ctrl+\\**, release, **3** to focus it,
   then choose **View → Open Scene Metadata Pane**. This turns Pane 3 into an
   editable inspector linked to a manuscript Scene. It follows the Scene in the
   focused Editor pane; its **Tab** key visits fields and **Enter** edits the
   selected field or opens its selection dialogue.
4. Return to the manuscript with **Ctrl+\\**, release, **1**. Write or edit
   prose; focus changes leave the other pane buffers and view positions in
   place. When another Editor pane becomes focused, linked Scene Metadata
   follows that pane's current Scene. To keep the inspector on one Scene while
   navigating, focus the reference pane and use **View → Pin Reference Pane**
   when the command is available. Reopen the linked inspector from an Editor
   pane to resume following.
5. Save with **Ctrl+S** or **File → Save Project**. On reopening, check the
   pane numbers, workspace contents and manuscript text. A saved workspace
   layout is restored as part of the project session.

These commands change the view in the focused pane. Before opening a file or
changing a pane's view, focus the intended pane using the approved prefix or a
mouse click. A split creates an empty Scratch buffer; it does not silently
duplicate the source document.

To open an external UTF-8 text, Markdown, or Org file as a read-only reference,
focus the pane that should hold it and choose **File → Open Text File**. You
can select and copy reference text; editing commands do not change the
external file.

### Copy and paste between panes and terminals

WIDE's manuscript **Ctrl+C** and **Ctrl+V** copy and paste through WIDE's
internal clipboard, so they work between WIDE panes. Copying also asks the
terminal to update its host clipboard using OSC 52. In tmux, that terminal
clipboard request is wrapped for tmux passthrough; tmux must permit passthrough
(`set -g allow-passthrough on`) and the terminal must permit OSC 52 clipboard
writes. If the terminal intercepts a key, use **Edit → Copy** or **Edit →
Paste**. To paste text from the desktop/host clipboard into WIDE, use the
terminal's paste action, commonly **Shift+Insert**; it arrives as a terminal
paste event. WIDE cannot force a terminal or SSH client to grant clipboard
access, so test the host-terminal path separately from WIDE's internal
cross-pane clipboard.

To inspect planning information beside a manuscript, open a scene in an
Editor pane, then choose **View → Open Scene Metadata Pane**. The linked
inspector follows the scene shown by the focused manuscript pane. Its fields
are editable. Use the available pin-reference command only when you want the
inspector to stay with a particular scene while navigating elsewhere. To
inspect a different manuscript without replacing the visible workspaces, focus
the desired Editor pane and use **Navigate → Open Scene in Focused Pane…**.

## Develop the cast

Choose **Navigate → Characters** to open the cast workspace. You can also use
**Search All Commands** with **Ctrl+P** and search for **Characters**. The
**Characters** menu is contextual to that workspace. Use **New Character** to
add a cast member, select a name, and press **Tab** to edit dossier fields.
Use the menu's relationship matrix command to inspect and edit directional
relationships. Select a source character and target character deliberately:
the relationship from A to B can differ from B to A. Return to **Character
Profiles** from the same menu.

When the Scene Metadata pane is linked, associate characters and other
planning entities with the current scene through its fields. Save the project
and verify the selected character, relationships, and scene associations after
reopening.

## Find, review, and publish

Use **Edit → Find and Replace** to enter a search and replacement, move between
matches, choose case and whole-word options, and apply individual or bulk
changes. Use Undo immediately if the visible result is not what you intended.

Use **Review → Spell Check** to inspect spelling findings. The checker can
remain focused while the manuscript follows the current finding. Verify each
suggestion before replacing text.

English Grammar Check uses the embedded, offline Harper provider by default.
To select an optional LanguageTool installation, open **Review → Grammar
Engine Settings…** (also searchable as “grammar engine”, “proofreading
language”, or “language settings”). Choose the provider and, when using
LanguageTool, edit its local server address in the same dialogue, then press
Ctrl+S to save. WIDE never sends manuscript text to the public LanguageTool
service. Return to Harper from the same dialogue at any time.
LanguageTool is an optional external Java dependency and its installed language
modules determine which language tags it accepts. Its result offsets are mapped
back to WIDE UTF-8 text and spelling findings remain in Spell Check. This
adapter currently sends source text as plain text, so semantic Markdown-aware
span handling and a fully asynchronous continuous-view request remain
outstanding. Do not configure a non-local server.

To configure individual checks, open **Review → Grammar Rule Settings…**. The
dialogue lists available Harper rules or rule IDs already configured for the
selected provider. Use the arrow keys to move, Space or Enter to enable or
disable a rule, and Ctrl+S to save. With LanguageTool selected, Ctrl+N lets you
add a rule ID supported by your local LanguageTool installation; the ID is
sent as an enabled rule to that local server. Disabled and enabled rule IDs
are passed through LanguageTool's local check request. Press Esc to leave
without saving. Search the command
palette for “grammar rules” or “proofreading rules” to find this dialogue.

Use the **Publish** menu to configure or run a supported compile. Select an
output destination in the file browser and inspect the generated file. Check
for missing assets or other diagnostics before sharing the result; format
validation does not guarantee that every layout detail matches your intent.

To add a table, use **Insert → Insert Table**, enter `rows x columns`, and
edit its cells with Tab and Shift+Tab. While the cursor is in a table row,
**Table** appears as a contextual flat menu (Alt+A). It can add a row above or
below, add a column to the left or right, delete the current body row or
column, align the current column left/centre/right, or delete the whole table.
Each table operation supports Undo and stores column alignment in the
manuscript's semantic Markdown source. The full grid editor, table properties,
cell merge and split controls are still outstanding.

## Learn commands and report problems

The **Help** menu provides in-app help and the guided tutorial. For a complete
current command listing, see the [menu reference](../menu.md); for approved
interaction and pane behaviour, see the [interaction design](interaction-design-v1.0.md).
Some commands are contextual and appear only when their workspace or selected
item makes them applicable.

When reporting a problem, include the Alpha/commit, terminal and multiplexer
(for example tmux), terminal size, exact key sequence, visible result, and
whether the change persisted after reopening. Do not attach private manuscript
text or screenshots without permission.
