#!/usr/bin/env python3
"""Generate a static AppState field/access inventory for architecture work.

The reader/writer columns are syntax-based candidates, not a Rust AST proof.
Review their call sites before assigning ownership or claiming exclusivity.
"""

import argparse
import csv
from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "apps/terminal/src"
OWNER_HINTS = {
    "app": "WriterApp / project application façade",
    "editor": "DocumentBuffers",
    "pane_navigation": "PaneNavigationState",
    "pane_states": "PaneStates",
    "command_input": "CommandInputState (prompt edit history and protected command-prefix lifecycle)",
    "pane_layout_state": "PaneLayoutState (viewport bounds and split preferences)",
    "pane_layout": "PaneLayout tree (runtime layout, coordinated by AppState)",
    "restore_pane_layout": "PaneLayout tree (pending session restoration)",
    "horizontal_split_ratio": "Pane layout owner (extraction pending)",
    "vertical_split_ratio": "Pane layout owner (extraction pending)",
    "writing_activity": "WritingActivityState",
    "project_transition": "ProjectTransitionState",
    "project_session": "ProjectSessionState",
    "outline_movement": "OutlineMovementState",
    "command_bindings": "Keymap / command-binding owner (split boundary)",
    "context_command_bindings": "Keymap / command-binding owner (split boundary)",
    "function_bindings": "Keymap / command-binding owner (split boundary)",
    "file_browser": "FileBrowserState (dialog lifecycle owner)",
    "file_browser_location": "FileBrowserLocationState",
    "recent_projects": "RecentProjectsState",
    "kill_ring_state": "KillRingState",
    "outline_clipboard_state": "OutlineClipboardState",
    "find_replace_state": "FindReplaceState (query, staged preview, and preview selection owner)",
    "document_insertion_state": "DocumentInsertionState (pending semantic index and publication insertion lifecycle)",
    "scene_association_state": "SceneAssociationState (pending character/plotline creation and association edits)",
    "clipboard_state": "ClipboardState (local text, format-only and one-shot terminal clipboard payload)",
    "snippet_state": "SnippetState (project/personal definitions and chooser/preview lifecycle)",
    "writing_challenge": "WritingChallengeState (isolated challenge and workspace restoration owner)",
    "print_execution": "PrintExecutionState (background system-print worker lifecycle)",
    "outline_return": "OutlineReturnState (single-use outline-to-manuscript return context)",
    "scene_split": "SceneSplitState (pending split source snapshot and confirmation lifecycle)",
    "destructive_actions": "DestructiveActionState (typed pending removal-confirmation lifecycle)",
    "scene_projection": "SceneProjectionState (active/removed Scene-row cache and word-count updates)",
    "passage_marks": "PassageMarkState (persistent bookmarks and ephemeral session marks)",
    "tutorial_session": "TutorialSessionState (preference path and current progress label)",
    "menu_state": "MenuInteractionState (open root and active selection owner)",
    "custom_metadata_state": "CustomMetadataState (pending custom-field definition lifecycle)",
    "command_palette_state": "CommandPaletteSession (command-search and buffer-choice lifecycle)",
    "scene_query_builder": "SceneQueryBuilderState (saved query construction lifecycle)",
    "scene_open_picker_state": "SceneOpenPickerState (focused-pane scene selection dialog lifecycle)",
    "scrivener_import_state": "ScrivenerImportState (interactive import wizard lifecycle)",
    "special_character_picker_state": "SpecialCharacterPickerState (temporary Unicode picker lifecycle)",
    "macro_preview_state": "MacroPreviewState (document-bound destructive macro preview lifecycle)",
    "unicode_dialog_state": "UnicodeDialogState (inspection, policy and safe-paste dialogue lifecycle)",
    "editor_focus": "EditorFocusState (focused-editor presentation mode lifecycle)",
    "outline_dialog_state": "OutlineDialogState (structural conversion and batch insertion dialogue lifecycle)",
    "recent_project_picker_state": "RecentProjectPickerState (recent project selection dialogue lifecycle)",
    "writing_challenge": "WritingChallengeState (active challenge, setup and recoverable draft lifecycle)",
    "grammar_worker": "GrammarBackgroundWorker (task lifecycle owner)",
    "plugin_host": "PluginHost (plugin subsystem owner)",
}
MUTATING_METHODS = re.compile(
    r"^\s*\.\s*(?:append|clear|drain|extend|insert|pop|push|remove|retain|"
    r"sort|take|truncate|try_reserve|resize|replace)\s*\("
)


def app_state_fields(source: str) -> list[tuple[str, str]]:
    start = source.index("struct AppState {") + len("struct AppState {")
    depth = 1
    index = start
    while depth:
        if source[index] == "{":
            depth += 1
        elif source[index] == "}":
            depth -= 1
        index += 1
    fields = []
    for line in source[start : index - 1].splitlines():
        match = re.match(r"\s{4}([A-Za-z_]\w*)\s*:\s*(.*)$", line)
        if match:
            fields.append((match.group(1), match.group(2).strip().rstrip(",")))
    return fields


def candidate_accesses(field: str, text: str) -> tuple[int, int, int]:
    access = re.compile(r"\b(?:state|s|self|app_state)\s*\.\s*" + re.escape(field) + r"\b")
    reads = direct_writes = mutator_calls = 0
    for match in access.finditer(text):
        tail = text[match.end() :]
        if re.match(r"\s*(?:=|\+=|-=|\*=|/=|\|=|&=|\^=)", tail):
            direct_writes += 1
        elif MUTATING_METHODS.match(tail):
            mutator_calls += 1
        else:
            reads += 1
    return reads, direct_writes, mutator_calls


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, help="write CSV here instead of stdout")
    args = parser.parse_args()

    fields = app_state_fields((SOURCE / "main.rs").read_text(encoding="utf-8"))
    modules = [
        (path, path.read_text(encoding="utf-8", errors="replace"))
        for path in sorted(SOURCE.rglob("*.rs"))
    ]
    output = args.output.open("w", encoding="utf-8", newline="") if args.output else sys.stdout
    try:
        writer = csv.writer(output, lineterminator="\n")
        writer.writerow(
            [
                "field",
                "declared_type_hint",
                "current_owner_hint",
                "read_or_uncertain_accesses",
                "direct_assignment_candidates",
                "mutating_method_candidates",
                "access_modules",
                "direct_write_candidate_modules",
                "scope_note",
            ]
        )
        for field, type_hint in fields:
            access_modules = []
            write_modules = []
            totals = [0, 0, 0]
            for path, text in modules:
                counts = candidate_accesses(field, text)
                if sum(counts):
                    relative = path.relative_to(ROOT).as_posix()
                    access_modules.append(relative)
                    totals = [a + b for a, b in zip(totals, counts)]
                    if counts[1] or counts[2]:
                        write_modules.append(relative)
            writer.writerow(
                [
                    field,
                    type_hint,
                    OWNER_HINTS.get(field, "AppState-local; ownership boundary not yet extracted"),
                    totals[0],
                    totals[1],
                    totals[2],
                    ";".join(access_modules),
                    ";".join(write_modules),
                    "static syntax candidates; validate against Rust control flow and receiver types",
                ]
            )
    finally:
        if args.output:
            output.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
