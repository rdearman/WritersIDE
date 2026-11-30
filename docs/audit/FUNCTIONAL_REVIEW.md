# Functional and author-workflow review

**Audited revision:** `33cd407c97c74f1b9c494fefcc5a6c2c9009191f`

## Overall conclusion

WIDE has a wide set of real capabilities, not merely placeholder commands. The app/storage crates implement projects, content units, metadata, revisions, search, analytics, import staging and publication. Several terminal journeys have production PTY tests. Nevertheless, the approved v1.0 is a usable authoring product, not a feature inventory; the present interface still has a release-blocking pane/focus failure and multiple workflows that are only partly discoverable or human-accepted. The complete requirements status is in `REQUIREMENTS_TRACEABILITY.md`.

## End-to-end workflow assessment

| Workflow | Evidence in source / interface | Finding and remaining acceptance |
|---|---|---|
| Startup/project selection | Recent-project picker, restore session and direct project path in terminal | **Partial.** #79 UAT reported the tutorial being skipped on restored startup; current human test on the fixed candidate is outstanding. Verify fresh, restored, no-project and corrupt-session startup. |
| New fiction/non-fiction; temporary project; Save/Save As/reopen | App project types/templates, staged projects, Save As and journaled writes; author workflow and PTY tests | **Partial.** Project-creation routes exist; UAT across temporary and permanent projects, first Save promotion and close choices is not complete. |
| Scrivener/plain text/Org import | `story-import`, staging/import services, terminal file browser and CLI | **Partial.** Scrivener RTF/text/assets and some format adapters exist, but standalone import/series flow (#53), full Org (#57/#60), loss accounting and fidelity remain open. No source project was imported during this audit. |
| Hierarchical organisation | Structural nodes/content units, fiction Cards and non-fiction Outline; creation/move/delete/recovery operations | **Partial.** Stable IDs and direct chapter prose exist. Full flexible hierarchy, mixed prose/child ordering, complete selection/reveal, duplicate/type conversion, bulk operations and contextual author labels remain. #80 explicitly approves selected-text extraction and structural splitting and is open. |
| Create scene/document from selected or external text | Read-only external text panes, copy selection, clipboard, scene/document services | **Partial.** Clipboard workflow has automated PTY coverage; complete selected-text-to-structure and bulk extraction is still requested. External file author acceptance remains open and depends on pane focus. |
| Multiple panes/editors | Recursive `PaneLayout`, pane records, split/focus/close, mouse hit tests | **Defective.** Focus and buffer ownership have not passed #79 human UAT; see architecture review. Do not infer independence from pane numbers or a shared vector. |
| Clipboard | App-local clipboard and OSC 52 terminal clipboard where supported | **Partial.** App-local copy/paste paths and PTY paths exist; OSC 52 is size-limited and host support varies. Verify selection, external clipboard, pane locality and stale-source safety on actual terminals. |
| Semantic prose editing/Reveal Codes | Rendered Markdown projection, source toggle, selection mapping, insert/delete/undo | **Partial.** #61 remains open. The editor still relies on Markdown-backed behavior and does not provide complete semantic authoring for images/tables/notes and other constructs. |
| Search/replace/regex | Literal/extended/regex engine; scope, previews, history and journaled replacements | **Implemented but not independently verified.** Broad unit/CLI coverage exists; #43 and #12 workflows remain discoverability/acceptance concerns. Verify no partial multi-file mutation after crash/conflict. |
| Undo/redo | Bounded in-memory editor history, structural undo and persistent snapshots | **Partial.** Text undo is session-local; Git snapshots are durable. Cross-document ownership, app restart and all destructive structural operations need end-to-end acceptance. |
| Spell/grammar/thesaurus | Offline analysis engines and terminal Review commands | **Partial.** #33 explicitly requires an interactive Word-style review pane and contextual lookup. The accepted test UI is not a static diagnostics list; focus navigation remains blocked by #79. |
| Research/references | Reading import, annotation, stable links and external text | **Partial.** Source-preserving data and tests exist. Confirm each operation through discoverable author menus; external reference focus is still a gate. |
| Characters, locations, plotlines, chronology | Typed IDs/relations, profiles, analytics and timeline | **Partial.** Strong domain coverage, persistence and uncertainty-aware analysis exist. Location/plot/worldbuilding forms, interactive event editing and complete cross-entity UAT remain. |
| Targets/statistics/narrative analysis | Writing sessions/goals, counts, analytics, story assertions | **Implemented but not independently verified.** Services and reports are present. Validate counting semantics, timezone edge cases, large projects and no mutation by read-only analysis. |
| Templates/profiles | Built-in templates, project template IDs and edition/profile recipes | **Partial.** Custom project template edit/import/export and detailed author prompts remain; publication profile completeness/fidelity remains. |
| Compile/publication | Compile IR and Pandoc renderer for Markdown, TXT, HTML, EPUB3, DOCX, PDF, ODT, RTF, LaTeX, AZW3 and MOBI; LuaLaTeX/Calibre dependencies are local | **Defective or regressed for fidelity.** The outputs can be structurally valid but documented human Calibre review rejected fidelity. Front/back matter, Scrivener per-format mappings and semantic loss coverage remain. |
| Backup/recovery/session restore | SQLite backup, `.wide.zip`, Git snapshots, staged recovery, save journal | **Partial.** Several robust operations and PTYs exist. #70 remains open for rolling whole-project backups/retention and #69 for full author-managed revisions. |

## Discoverability and interaction

- The project has a central registry and palette, but `docs/COMMAND_WORKFLOW_AUDIT.md` reports 384 unique command entries and explicitly marks most as not individually exercised. This is a large surface area, not proof that the author can discover or safely complete each operation.
- The current approved flat-menu design supersedes older cascading-menu proposals. The terminal has progressed toward curated menus, but #54/#77 remain open and all registered capabilities need an author-visible route or explicit internal classification.
- The #79 thread is especially instructive: candidate-specific Linux PTYs passed while actual UAT still failed focus. The author accepted mouse focus in one specific test, then reported the legacy Scenes pane inaccessible to both keyboard and mouse in UAT 58. A later source migration and exact PTY test are promising but not human acceptance.
- The issue comment corrected the “data mutation” framing. The observed `Tab` behavior is ordinary text editing after the prefix failed; there is no confirmed destructive data change from that event. This distinction must be retained in future bug reports.
- Shortcuts, prompts and field navigation remain host-sensitive. Windows Terminal over SSH was not available for this audit.

## Functional requirements that exist but are effectively unusable until gates pass

1. Independent multi-pane editing and reference workflows: blocked by #79 even though split/focus commands exist.
2. Interactive spelling/thesaurus review: the result list is not the approved interactive workflow and cannot be accepted until pane focus works.
3. Import into real projects: automated extraction is not enough; source mappings, non-fiction structure, standalone project selection and author control remain open.
4. Professional publication: validators establish structural format validity only; content fidelity and visual quality remain open, with human rejection already recorded.
5. Safe repeated authoring: autosave and journals exist, but no multi-hour acceptance or representative large-project latency result exists.

## Author acceptance and known defects

- #44/#76/#77/#79 are open release/interaction gates.
- #53/#57/#60/#80 preserve real import/reference/structural requirements; #80 is not optional speculative work per its latest author clarification.
- #61/#33 remain active semantic-editor/proofreading requirements.
- #7/#53/#73 remain publication/import fidelity work. `DEVELOPMENT_STATUS.md` documents that recent source comparisons are provisional/incomplete and human publication fidelity has not passed.
- #69/#70 remain recovery/backups gates even though snapshots, archive backup and SIGHUP recovery have implementation evidence.

No private manuscript content was read, copied into this report, or used to produce outputs.
