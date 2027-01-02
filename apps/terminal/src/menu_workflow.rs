//! Menu availability, category navigation and keyboard interaction.
//!
//! Command metadata remains in the registry; this module projects and routes
//! visible menus using the active authoring context.

use crate::command_palette::{load_command_history, save_command_history};
use crate::command_registry::PUBLISH_MENU_INDEX;
use crate::diagnostics;
use crate::key_sequence::{KEY_SEQUENCE_TIMEOUT, key_sequence_starts_with, key_sequences_equal};
use crate::trace_test_menu_enter;
use crate::{
    AppState, CHARACTER_MENU_COMMANDS, CommandAction, CommandPaletteState, CommandSpec,
    MENU_CATEGORIES, MENU_COMMON_COMMANDS, NAVIGATE_MENU_INDEX, OUTLINE_MENU_INDEX, OutlineRow,
    PLUGIN_MENU_INDEX, PendingCommandSequence, RESEARCH_MENU_INDEX, TABLE_MENU_INDEX,
    VIEW_MENU_INDEX, Workspace, command_by_id, command_registry, focused_outline_row,
    is_manuscript_outliner, load_replace_undo, menu_category, outline_rows, pane_is_authoring_view,
    same_keycode, selected_scene_for_workspace,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::env;
use std::time::Instant;

pub(super) fn menu_workspace(state: &AppState) -> Workspace {
    state
        .focused_registered_pane()
        .map(|pane| pane.workspace)
        .unwrap_or(state.workspace)
}

pub(super) fn menu_category_available(state: &AppState, index: usize) -> bool {
    let workspace = menu_workspace(state);
    if index == PLUGIN_MENU_INDEX {
        return state.plugin_host.as_ref().is_some_and(|host| {
            host.plugins().any(|plugin| {
                !plugin.manifest.commands.is_empty()
                    && host
                        .settings(&plugin.manifest.plugin.id)
                        .is_some_and(|settings| settings.enabled)
            })
        });
    }
    if index == OUTLINE_MENU_INDEX {
        return is_manuscript_outliner(workspace) || workspace == Workspace::Characters;
    }
    if index == RESEARCH_MENU_INDEX {
        return matches!(workspace, Workspace::Research | Workspace::Reading);
    }
    if index == TABLE_MENU_INDEX {
        return state.cursor_is_table_row();
    }
    // The compact card presentation leaves Publish to the command search.
    !(workspace == Workspace::Cards && index == PUBLISH_MENU_INDEX)
}

pub(super) fn menu_category_label(state: &AppState, index: usize) -> &'static str {
    if index == OUTLINE_MENU_INDEX && menu_workspace(state) == Workspace::Characters {
        "Characters"
    } else if index == TABLE_MENU_INDEX {
        "Table"
    } else {
        MENU_CATEGORIES[index]
    }
}

pub(super) fn visible_menu_category_indices(state: &AppState) -> Vec<usize> {
    let mut visible = (0..MENU_CATEGORIES.len())
        .filter(|index| menu_category_available(state, *index))
        .collect::<Vec<_>>();
    let buffer = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Buffer")
        .unwrap();
    visible.retain(|index| *index != buffer);
    let after_view = visible
        .iter()
        .position(|index| *index == VIEW_MENU_INDEX)
        .unwrap()
        + 1;
    visible.insert(after_view, buffer);
    let analysis = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Analysis")
        .unwrap();
    visible.retain(|index| *index != analysis);
    let after_review = visible
        .iter()
        .position(|index| MENU_CATEGORIES[*index] == "Review")
        .unwrap()
        + 1;
    visible.insert(after_review, analysis);
    visible
}

impl AppState {
    pub(super) fn open_menu_category(&mut self, index: usize) {
        self.keybinding_interaction.clear_pending_sequence();
        let top = index.min(MENU_CATEGORIES.len().saturating_sub(1));
        let workspace = menu_workspace(self);
        if top == OUTLINE_MENU_INDEX
            && !is_manuscript_outliner(workspace)
            && workspace != Workspace::Characters
        {
            self.menu_state.close();
            self.message = "Open Outline or Characters to use its workspace actions".into();
            return;
        }
        if top == RESEARCH_MENU_INDEX
            && !matches!(workspace, Workspace::Research | Workspace::Reading)
        {
            self.menu_state.close();
            self.message = "Open Research or the Reference Library to use research actions".into();
            return;
        }
        if top == PLUGIN_MENU_INDEX && !menu_category_available(self, top) {
            self.menu_state.close();
            self.message = "No enabled plugin commands are available".into();
            return;
        }
        self.menu_state.open(top, 0);
        if self.editor_preferences.contextual_help {
            self.message = format!(
                "{} menu · ↑/↓ choose · Enter runs · Left/Right changes menu · Esc closes",
                menu_category_label(self, top)
            );
        }
    }
    pub(super) fn menu_commands(&self) -> Vec<CommandSpec> {
        let Some(menu) = self.menu_state.current() else {
            return Vec::new();
        };
        let menu_index = menu.top.min(MENU_CATEGORIES.len() - 1);
        let top = MENU_CATEGORIES[menu_index];
        let commands = command_registry();
        let focused_workspace = self
            .focused_registered_pane()
            .map_or(self.workspace, |pane| pane.workspace);
        if menu_index == OUTLINE_MENU_INDEX {
            if self.workspace == Workspace::Characters {
                let mut direct = CHARACTER_MENU_COMMANDS
                    .iter()
                    .filter_map(|id| commands.iter().find(|spec| spec.id == *id).copied())
                    .collect::<Vec<_>>();
                direct.extend(self.plugin_commands_for_menu("characters"));
                return direct;
            }
            let mut direct = MENU_COMMON_COMMANDS[menu_index]
                .iter()
                .filter_map(|id| commands.iter().find(|spec| spec.id == *id).copied())
                .map(|mut spec| {
                    match spec.id {
                        "scene.removed-list" if self.removed_scenes_list => {
                            spec.label = "Return to Outline";
                        }
                        "scene.open" => {
                            spec.label = "Open Item";
                            spec.takes_arguments = false;
                        }
                        "document.open-selected-continuous" => {
                            spec.takes_arguments = false;
                        }
                        "scene.field" => {
                            spec.label = "Edit Metadata…";
                            spec.takes_arguments = false;
                        }
                        "document.remove-content-unit"
                            if matches!(
                                outline_rows(self).get(self.selected),
                                Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. })
                            ) =>
                        {
                            spec.label = "Move Own Prose to Removed…";
                            spec.takes_arguments = false;
                        }
                        "scene.move" => {
                            spec.label = "Move To…";
                            spec.takes_arguments = false;
                        }
                        "outline.move-up" => {
                            spec.label = "Move Item Earlier";
                            spec.takes_arguments = false;
                        }
                        "outline.move-down" => {
                            spec.label = "Move Item Later";
                            spec.takes_arguments = false;
                        }
                        "scene.toggle-inclusion" => {
                            spec.label = "Include / Exclude";
                        }
                        _ => {}
                    }
                    spec
                })
                .collect::<Vec<_>>();
            direct.extend(self.plugin_commands_for_menu("outline"));
            return direct;
        }
        if menu_index == TABLE_MENU_INDEX {
            return MENU_COMMON_COMMANDS[menu_index]
                .iter()
                .filter_map(|id| commands.iter().find(|spec| spec.id == *id).copied())
                .collect();
        }
        if menu_index == PLUGIN_MENU_INDEX {
            return self.plugin_commands_for_menu("plugins");
        }
        let mut direct = MENU_COMMON_COMMANDS[menu_index]
            .iter()
            .filter_map(|id| {
                commands
                    .iter()
                    .find(|spec| {
                        spec.id == *id
                            && (menu_category(spec) == top
                                || (spec.id == "view.analytics" && top == "Analysis"))
                    })
                    .copied()
            })
            .collect::<Vec<_>>();
        let in_series_books = self.workspace == Workspace::Series
            && !self.series_reference_view
            && !self.series_removed_books_view
            && !self.scrivener_import_state.is_open();
        let in_removed_series_books = self.workspace == Workspace::Series
            && self.series_removed_books_view
            && !self.scrivener_import_state.is_open();
        direct.retain(|command| match command.id {
            "series.remove-selected-book" => in_series_books,
            "series.removed-books" => in_series_books,
            "series.restore-selected-book" => in_removed_series_books,
            "file.close-reference" => self
                .focused_registered_pane()
                .is_some_and(|pane| pane.source_key.starts_with("external-text:")),
            _ => true,
        });
        direct.extend(self.plugin_commands_for_menu(&top.to_ascii_lowercase()));
        if menu_index == NAVIGATE_MENU_INDEX {
            for command in &mut direct {
                if command.id == "scene.open" {
                    command.label = "Open Scene in Focused Pane…";
                    command.takes_arguments = false;
                }
            }
        }
        if menu_index == VIEW_MENU_INDEX {
            let focused_reference = self
                .focused_registered_pane()
                .is_some_and(|pane| !pane_is_authoring_view(pane));
            let has_authoring_view = self.pane_states.panes().iter().any(|pane| {
                pane_is_authoring_view(pane)
                    && (pane.workspace == Workspace::Editor
                        || pane.source_key == "manuscript-editor")
            });
            // View actions that operate on manuscript panes remain available
            // when another pane's workspace (for example Characters) is the
            // app-wide active workspace. The registered pane set is the
            // authoritative context in a multi-pane layout.
            let editor = self.workspace == Workspace::Editor || has_authoring_view;
            let multiple_windows = self
                .pane_layout
                .as_ref()
                .is_some_and(|layout| layout.pane_count() > 1)
                || self.pane_states.panes().len() > 1;
            direct.retain(|command| match command.id {
                "view.formatting-marks" => editor,
                "view.rendered-markdown" => editor || self.workspace == Workspace::Reading,
                "view.follow-scene-card" => editor && self.focused_scene_id().is_some(),
                "view.character-reference" => editor && self.focused_scene_id().is_some(),
                // Pinning applies to the focused registered reference pane,
                // regardless of the legacy app-wide workspace value. A
                // Characters/Outline pane elsewhere must not hide this
                // context-specific lifecycle command.
                "view.pin-reference" => focused_reference && multiple_windows,
                "view.reference-outline"
                | "view.reference-scene-metadata"
                | "view.reference-timeline"
                | "view.reference-diagnostics" => editor,
                // Keep pane operations discoverable in the single-pane state.
                // Their disabled reasons explain what must happen first; hiding
                // them until after the first split made the View menu circular.
                "window.maximize"
                | "window.split-side-by-side"
                | "window.split-top-bottom"
                | "window.grow"
                | "window.shrink"
                | "window.next"
                | "window.previous"
                | "window.close"
                | "window.close-buffer"
                | "window.close-buffer-and-pane"
                | "window.only" => true,
                "window.move-reference-earlier" | "window.move-reference-later" => multiple_windows,
                "window.return-to-writing" => editor && focused_reference && has_authoring_view,
                // The visible maximize action becomes the matching restore
                // action while maximized. Keep the stable restore command in
                // Search All Commands for keybindings and automation.
                "window.restore-layout" => false,
                "window.save-layout" | "window.load-layout" => editor || multiple_windows,
                "window.swap-sides" => editor && multiple_windows,
                _ => true,
            });
        }
        for command in &mut direct {
            if command.id == "view.cards" {
                command.label = if focused_workspace == Workspace::Cards {
                    "Show Outline Tree"
                } else {
                    "Show Scene Cards"
                };
            }
        }
        if top != "Tools"
            && top != "Help"
            && let Some(search) = commands
                .iter()
                .find(|spec| spec.id == "command.palette-open")
        {
            direct.push(*search);
        }
        direct
    }
    pub(super) fn menu_visible_entries(&self) -> Vec<CommandSpec> {
        self.menu_commands()
    }
    pub(super) fn command_disabled_reason(&self, spec: CommandSpec) -> Option<&'static str> {
        if spec.category == "Table" && !self.cursor_is_table_row() {
            return Some("Place the manuscript cursor inside a table row first");
        }
        if spec.id == "xref.create"
            && self
                .focused_scene_id()
                .or_else(|| selected_scene_for_workspace(self))
                .is_none()
        {
            return Some("Open or select a manuscript Scene first");
        }
        if matches!(spec.id, "outline.group" | "outline.ungroup") {
            if self.workspace != Workspace::Outline {
                return Some("Open Outline first");
            }
            if self.removed_scenes_list
                || self.removed_content_units_list
                || self.removed_structural_nodes_list
            {
                return Some("Return to the active manuscript first");
            }
            if spec.id == "outline.group" {
                if self.selected_scenes.len()
                    + self
                        .focused_registered_pane()
                        .map_or(0, |pane| pane.selected_structural_nodes.len())
                    < 2
                {
                    return Some("Select at least two sibling items with Ctrl+Space");
                }
            } else {
                let Some(OutlineRow::Section { id, .. }) = focused_outline_row(self) else {
                    return Some("Select a Group first");
                };
                if !self.app.list_structural_nodes().is_ok_and(|nodes| {
                    nodes
                        .iter()
                        .any(|node| node.id == id && node.kind == "group")
                }) {
                    return Some("Select a Group first");
                }
            }
        }
        if spec.id == "document.open-selected-continuous" {
            if self.workspace != Workspace::Outline {
                return Some("Open Outline first");
            }
            let structural_count = self
                .focused_registered_pane()
                .map_or(0, |pane| pane.selected_structural_nodes.len());
            if self.selected_scenes.len() + structural_count < 2 {
                return Some("Select at least two Outline items with Ctrl+Space");
            }
        }
        if spec.id == "document.merge-selected-scenes" {
            if self.workspace != Workspace::Outline {
                return Some("Open Outline first");
            }
            if self.selected_scenes.len() < 2 {
                return Some("Select at least two Scenes with Ctrl+Space");
            }
        }
        if matches!(spec.id, "outline.hoist" | "outline.widen") {
            if !is_manuscript_outliner(self.workspace) {
                return Some("Open Outline or Scene Cards first");
            }
            if self.removed_scenes_list
                || self.removed_content_units_list
                || self.removed_structural_nodes_list
            {
                return Some("Return to the active manuscript first");
            }
            if spec.id == "outline.widen"
                && self
                    .focused_registered_pane()
                    .is_none_or(|pane| pane.outline_root.is_none())
            {
                return Some("This pane already shows the complete outline");
            }
            if spec.id == "outline.hoist" && self.selected_outline_branch().is_none() {
                return Some("Select a chapter or section heading first");
            }
        }
        if matches!(
            spec.id,
            "edit.cut-selection"
                | "edit.copy-selection"
                | "edit.paste-clipboard"
                | "edit.delete-selection"
                | "edit.delete-word"
                | "edit.delete-sentence"
                | "edit.delete-paragraph"
                | "edit.select-all"
                | "edit.duplicate-selection"
                | "edit.select-word"
                | "edit.select-sentence"
                | "edit.select-paragraph"
                | "edit.insert-date"
                | "edit.insert-time"
                | "edit.insert-date-time"
                | "edit.insert-footnote"
                | "edit.manage-notes"
                | "edit.insert-table"
                | "edit.insert-file"
                | "edit.insert-picture"
                | "edit.picture-alt-text"
                | "edit.insert-special-character"
                | "edit.indent"
                | "edit.unindent"
                | "edit.reflow-paragraph"
                | "edit.uppercase"
                | "edit.lowercase"
                | "edit.title-case"
                | "search.find-next"
                | "search.find-previous"
        ) && self.workspace != Workspace::Editor
        {
            return Some("Open a manuscript document first");
        }
        if matches!(
            spec.id,
            "edit.cut-selection"
                | "edit.copy-selection"
                | "edit.paste-clipboard"
                | "edit.delete-selection"
                | "edit.delete-word"
                | "edit.delete-sentence"
                | "edit.delete-paragraph"
                | "edit.select-all"
                | "edit.duplicate-selection"
                | "edit.select-word"
                | "edit.select-sentence"
                | "edit.select-paragraph"
                | "edit.insert-date"
                | "edit.insert-time"
                | "edit.insert-date-time"
                | "edit.insert-footnote"
                | "edit.manage-notes"
                | "edit.insert-table"
                | "edit.insert-file"
                | "edit.insert-picture"
                | "edit.picture-alt-text"
                | "edit.insert-special-character"
                | "edit.indent"
                | "edit.unindent"
                | "edit.reflow-paragraph"
                | "edit.uppercase"
                | "edit.lowercase"
                | "edit.title-case"
        ) && !self.focused_pane_is_manuscript_editor()
            && !(self.focused_external_text_pane().is_some()
                && matches!(spec.id, "edit.copy-selection" | "edit.select-all"))
        {
            return Some("Focus the manuscript pane first");
        }
        if matches!(
            spec.id,
            "edit.insert-date"
                | "edit.insert-time"
                | "edit.insert-date-time"
                | "edit.insert-footnote"
                | "edit.insert-table"
        ) && self.workspace == Workspace::Editor
            && self.focused_scene_id().is_none()
            && self.focused_content_unit_id().is_none()
        {
            return Some("Open a chapter, section, or scene document first");
        }
        match spec.id {
            "window.switch-buffer"
            | "window.list-buffers"
            | "window.next-buffer"
            | "window.previous-buffer"
            | "buffer.new-scratch"
            | "buffer.save"
            | "buffer.save-as"
            | "window.close-buffer"
            | "window.close-buffer-and-pane"
                if self.writing_challenge.is_active() =>
            {
                return Some("Finish the active writing challenge first");
            }
            "window.close-buffer" | "window.close-buffer-and-pane"
                if self
                    .pane_states
                    .get(self.pane_states.focused_id())
                    .is_none_or(|pane| pane.workspace != Workspace::Editor) =>
            {
                return Some("Focus an editor buffer before closing a buffer");
            }
            "buffer.save" | "buffer.save-as"
                if self
                    .pane_states
                    .get(self.pane_states.focused_id())
                    .is_none_or(|pane| pane.workspace != Workspace::Editor) =>
            {
                return Some("Focus an editor buffer before saving a buffer");
            }
            "window.next-buffer" | "window.previous-buffer"
                if self.editor.loaded_buffer_ids().len() < 2 =>
            {
                return Some("Load another document before switching buffers");
            }
            "edit.undo"
                if self
                    .focused_undo_buffer()
                    .is_none_or(|buffer| buffer.undo_stack.is_empty())
                    && load_replace_undo(self.app.project_root())
                        .ok()
                        .flatten()
                        .is_none()
                    && !self.app.has_scene_merge_undo()
                    && self
                        .app
                        .latest_structural_removal(false)
                        .ok()
                        .flatten()
                        .is_none()
                    && self
                        .app
                        .latest_structural_batch_creation(false)
                        .ok()
                        .flatten()
                        .is_none()
                    && self
                        .app
                        .latest_structural_reorder(false)
                        .ok()
                        .flatten()
                        .is_none()
                    && self
                        .app
                        .latest_structural_conversion(false)
                        .ok()
                        .flatten()
                        .is_none()
                    && self
                        .app
                        .latest_outline_group(false)
                        .ok()
                        .flatten()
                        .is_none()
                    && !self.app.can_undo_plugin_character_creation()
                    && !self.app.can_undo_plugin_character_association()
                    && !self.app.can_undo_plugin_character_relationship()
                    && !self.app.can_undo_plugin_character_update()
                    && !self.app.can_undo_plugin_custom_metadata() =>
            {
                return Some("There is no edit or structural change to undo");
            }
            "edit.redo"
                if self
                    .focused_undo_buffer()
                    .is_none_or(|buffer| buffer.redo_stack.is_empty())
                    && self
                        .app
                        .latest_structural_removal(true)
                        .ok()
                        .flatten()
                        .is_none()
                    && self
                        .app
                        .latest_structural_batch_creation(true)
                        .ok()
                        .flatten()
                        .is_none()
                    && self
                        .app
                        .latest_structural_reorder(true)
                        .ok()
                        .flatten()
                        .is_none()
                    && self
                        .app
                        .latest_structural_conversion(true)
                        .ok()
                        .flatten()
                        .is_none()
                    && self.app.latest_outline_group(true).ok().flatten().is_none()
                    && !self.app.has_scene_merge_redo()
                    && !self.app.can_redo_plugin_character_creation()
                    && !self.app.can_redo_plugin_character_association()
                    && !self.app.can_redo_plugin_character_relationship()
                    && !self.app.can_redo_plugin_character_update()
                    && !self.app.can_redo_plugin_custom_metadata() =>
            {
                return Some("There is no edit or structural change to redo");
            }
            "edit.copy-selection" if self.focused_selection_text().is_none() => {
                return Some(if self.focused_external_text_pane().is_some() {
                    "Select text in the read-only reference first"
                } else {
                    "Select manuscript text first"
                });
            }
            "edit.cut-selection" | "edit.delete-selection" if self.selected_text().is_none() => {
                return Some("Select manuscript text first");
            }
            "edit.paste-clipboard" if self.clipboard_state.text().is_empty() => {
                return Some("The local clipboard is empty");
            }
            "search.find-next" | "search.find-previous" if !self.has_active_search_results() => {
                return Some("Run a search before navigating matches");
            }
            _ => {}
        }
        if spec.id == "research.remove-reference" {
            return if self.workspace != Workspace::Reading {
                Some("Open the Reference Library first")
            } else if self.reading_removed_list() {
                Some("Select an active reference from the Reference Library")
            } else if self
                .app
                .list_reading_documents()
                .is_ok_and(|items| items.is_empty())
            {
                Some("Select a reference first")
            } else {
                None
            };
        }
        if spec.id == "window.load-layout"
            && self
                .named_window_layout_names()
                .is_ok_and(|layouts| layouts.is_empty())
        {
            return Some("Save a window layout first");
        }
        let pane_count = self
            .pane_layout
            .as_ref()
            .map_or(self.pane_states.panes().len(), |layout| layout.pane_count());
        match spec.id {
            "window.split-side-by-side" | "window.split-top-bottom" if pane_count >= 4 => {
                return Some("All four visible panes are already in use");
            }
            "window.grow" | "window.shrink" if pane_count <= 1 => {
                return Some("Split the view before resizing a pane");
            }
            "window.next" | "window.previous" | "window.close" | "window.only"
                if pane_count <= 1 =>
            {
                return Some("Open a second pane first");
            }
            "window.maximize" if pane_count <= 1 && !self.editor_focus.is_enabled() => {
                return Some("Open a second pane before maximising a pane");
            }
            _ => {}
        }
        if spec.id == "research.restore-reference" {
            return if self.workspace != Workspace::Reading || !self.reading_removed_list() {
                Some("Show Removed References first")
            } else if self
                .app
                .list_removed_reading_documents()
                .is_ok_and(|items| items.is_empty())
            {
                Some("Select a removed reference first")
            } else {
                None
            };
        }
        if spec.id == "research.removed-references" && self.workspace != Workspace::Reading {
            return Some("Open the Reference Library first");
        }
        if spec.id == "scene.remove" {
            return if !is_manuscript_outliner(self.workspace) {
                Some("Open the manuscript Outline first")
            } else if self.removed_scenes_list {
                Some("Select a scene in Included or Excluded first")
            } else if selected_scene_for_workspace(self).is_none() {
                Some("Select a scene in the manuscript Outline first")
            } else {
                None
            };
        }
        if spec.id == "document.rename-heading" {
            return if !is_manuscript_outliner(self.workspace) {
                Some("Open Outline and select a document first")
            } else if self.removed_content_units_list || self.removed_scenes_list {
                Some("Restore the selected item before renaming it")
            } else if self.workspace == Workspace::Cards
                && selected_scene_for_workspace(self).is_none()
                && self.selected_card_chapter.is_none()
            {
                Some("Select a scene or chapter heading to rename")
            } else if self.workspace == Workspace::Outline
                && outline_rows(self).get(self.selected).is_none()
            {
                Some("Select an outline item to rename")
            } else {
                None
            };
        }
        if spec.id == "document.delete-selected" {
            return if !is_manuscript_outliner(self.workspace) {
                Some("Open Outline and select a manuscript item first")
            } else if self.removed_structural_nodes_list
                || self.removed_content_units_list
                || self.removed_scenes_list
            {
                Some("Return to the active Outline before deleting an item")
            } else if self.workspace == Workspace::Cards
                && selected_scene_for_workspace(self).is_none()
                && self.selected_card_chapter.is_none()
            {
                Some("Select a scene or chapter heading to delete")
            } else if self.workspace == Workspace::Outline
                && outline_rows(self).get(self.selected).is_none()
            {
                Some("Select a manuscript item to delete")
            } else {
                None
            };
        }
        if spec.id == "document.duplicate-selected" {
            return if !is_manuscript_outliner(self.workspace) {
                Some("Open the manuscript Outline first")
            } else if self.removed_structural_nodes_list
                || self.removed_content_units_list
                || self.removed_scenes_list
            {
                Some("Return to the active Outline before duplicating an item")
            } else if selected_scene_for_workspace(self).is_none()
                && !(self.workspace == Workspace::Cards && self.selected_card_chapter.is_some())
                && !(self.workspace == Workspace::Outline
                    && matches!(
                        outline_rows(self).get(self.selected),
                        Some(
                            OutlineRow::Section { .. }
                                | OutlineRow::Chapter { .. }
                                | OutlineRow::ContentUnit(_)
                        )
                    ))
            {
                Some("Select a manuscript item to duplicate")
            } else {
                None
            };
        }
        if matches!(spec.id, "outline.promote" | "outline.demote") {
            let selected_structural = if self.workspace == Workspace::Cards {
                self.selected_card_chapter.is_some()
            } else if self.workspace == Workspace::Outline {
                matches!(
                    outline_rows(self).get(self.selected),
                    Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. })
                )
            } else {
                false
            };
            return if !is_manuscript_outliner(self.workspace) {
                Some("Open the manuscript Outline first")
            } else if self.removed_structural_nodes_list
                || self.removed_content_units_list
                || !selected_structural
            {
                Some("Select a section or chapter to change its outline level")
            } else {
                None
            };
        }
        if spec.id == "document.convert-heading" {
            return if !is_manuscript_outliner(self.workspace) {
                Some("Open Outline first")
            } else if self.removed_structural_nodes_list || self.removed_content_units_list {
                Some("Return to the active Outline first")
            } else if self.selected_convertible_outline_item().is_none() {
                Some("Select a section, chapter or scene first")
            } else {
                None
            };
        }
        if spec.id == "document.insert-multiple" {
            return if self.workspace != Workspace::Outline {
                Some("Open Outline first")
            } else if self.removed_structural_nodes_list || self.removed_content_units_list {
                Some("Return to the active Outline first")
            } else {
                None
            };
        }
        if spec.id == "scene.status" && selected_scene_for_workspace(self).is_none() {
            return Some("Select a scene in the manuscript Outline first");
        }
        if spec.id == "scene.move"
            && selected_scene_for_workspace(self).is_none()
            && !(self.workspace == Workspace::Outline
                && matches!(
                    outline_rows(self).get(self.selected),
                    Some(
                        OutlineRow::Section { .. }
                            | OutlineRow::Chapter { .. }
                            | OutlineRow::ContentUnit(_)
                    )
                )
                || self.workspace == Workspace::Cards && self.selected_card_chapter.is_none())
        {
            return Some("Select a manuscript item that can be moved first");
        }
        if spec.id == "scene.restore" {
            return if self.workspace != Workspace::Cards || !self.removed_scenes_list {
                Some("Show Removed Scenes first")
            } else if selected_scene_for_workspace(self).is_none() {
                Some("Select a removed scene first")
            } else {
                None
            };
        }
        if spec.id == "document.remove-content-unit" {
            return if self.workspace != Workspace::Outline {
                Some("Open Outline first")
            } else if self.removed_content_units_list {
                Some("Return to the active Outline first")
            } else if self.selected_content_unit_for_removal().is_none() {
                Some("Select a chapter or section with its own prose first")
            } else {
                None
            };
        }
        if spec.id == "document.restore-content-unit" {
            return if self.workspace != Workspace::Outline || !self.removed_content_units_list {
                Some("Show Removed Prose Documents first")
            } else if !matches!(
                outline_rows(self).get(self.selected),
                Some(OutlineRow::ContentUnit(_))
            ) {
                Some("Select a removed prose document first")
            } else {
                None
            };
        }
        if spec.id == "document.remove-empty-node" {
            return if self.workspace != Workspace::Outline {
                Some("Open Outline first")
            } else if self.removed_structural_nodes_list || self.removed_content_units_list {
                Some("Return to the active Outline first")
            } else if !matches!(
                outline_rows(self).get(self.selected),
                Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. })
            ) {
                Some("Select a section or chapter first")
            } else {
                None
            };
        }
        if spec.id == "document.rename-heading" {
            return if self.workspace != Workspace::Outline {
                Some("Open Outline first")
            } else if self.removed_structural_nodes_list || self.removed_content_units_list {
                Some("Return to the active Outline first")
            } else if !matches!(
                outline_rows(self).get(self.selected),
                Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. })
            ) {
                Some("Select a section or chapter first")
            } else {
                None
            };
        }
        if spec.id == "document.restore-node" {
            return if self.workspace != Workspace::Outline || !self.removed_structural_nodes_list {
                Some("Show Removed Sections and Chapters first")
            } else if !matches!(
                outline_rows(self).get(self.selected),
                Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. })
            ) {
                Some("Select a removed section or chapter first")
            } else {
                None
            };
        }
        if self.workspace == Workspace::Outline
            && self.removed_content_units_list
            && spec.id.starts_with("document.")
            && !matches!(
                spec.id,
                "document.removed-content-units" | "document.restore-content-unit"
            )
        {
            return Some("Restore the prose document before changing it");
        }
        if self.workspace == Workspace::Cards
            && self.removed_scenes_list
            && menu_category(&spec) == "Scene"
            && !matches!(
                spec.id,
                "scene.removed-list" | "scene.restore" | "scene.open"
            )
        {
            return Some("Restore the scene before changing its manuscript data");
        }
        match spec.action {
            CommandAction::NewProject if self.editor.has_dirty_buffers() => {
                Some("Save all manuscript buffers before creating a project")
            }
            CommandAction::NewProject if self.writing_challenge.is_active() => {
                Some("Finish or quit the writing challenge before creating a project")
            }
            CommandAction::WriteSelectedChapter
                if self.workspace != Workspace::Outline
                    || !matches!(
                        outline_rows(self).get(self.selected),
                        Some(OutlineRow::Chapter { .. })
                    ) =>
            {
                Some("Select a chapter in Outline first")
            }
            CommandAction::OpenMenuCategory(index)
                if index == OUTLINE_MENU_INDEX
                    && !is_manuscript_outliner(self.workspace)
                    && self.workspace != Workspace::Characters =>
            {
                Some("Open Outline or Characters to use its workspace actions")
            }
            CommandAction::MoveOutlineUp
                if self.workspace == Workspace::Outline && !self.outline_entry_can_move(false) =>
            {
                Some("There is no earlier item of this type")
            }
            CommandAction::MoveOutlineDown
                if self.workspace == Workspace::Outline && !self.outline_entry_can_move(true) =>
            {
                Some("There is no later item of this type")
            }
            CommandAction::MoveSceneEarlier | CommandAction::MoveSceneLater
                if !is_manuscript_outliner(self.workspace)
                    || selected_scene_for_workspace(self).is_none() =>
            {
                Some("Select a scene first")
            }
            CommandAction::ResolveSaveConflict if !self.focused_pane_buffer_is_dirty() => {
                Some("There are no unsaved manuscript changes to resolve")
            }
            CommandAction::ResolveSaveConflict
                if self.focused_scene_id().is_none()
                    && self.focused_content_unit_id().is_none() =>
            {
                Some("Open an unsaved scene or chapter document first")
            }
            CommandAction::RestoreRevisionHunk if self.revision_diff.is_none() => {
                Some("Open a revision diff first")
            }
            CommandAction::RestoreRevisionHunk if self.revision_scene_buffer_is_dirty() => {
                Some("Save the selected scene's buffer first")
            }
            CommandAction::RestoreRevisionDocument if self.revision_diff.is_none() => {
                Some("Open a revision diff first")
            }
            CommandAction::RestoreRevisionDocument if self.revision_scene_buffer_is_dirty() => {
                Some("Save the selected scene's buffer first")
            }
            _ if matches!(
                spec.id,
                "series.add-current" | "series.new-book" | "series.references"
            ) && self.selected_series_root.is_none() =>
            {
                Some("Select or create a series first")
            }
            _ => None,
        }
    }

    pub(super) fn handle_menu_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        diagnostics::handler("menu", "handle_menu_key");
        let mut menu = self.menu_state.current().ok_or("menu is closed")?;
        match key.code {
            KeyCode::Esc => {
                self.menu_state.close();
                self.message = "Menu closed; editor focus restored".into();
                return Ok(());
            }
            KeyCode::Left => {
                let visible = visible_menu_category_indices(self);
                let current = visible
                    .iter()
                    .position(|index| *index == menu.top)
                    .unwrap_or(0);
                self.menu_state
                    .set_top(visible[(current + visible.len() - 1) % visible.len()]);
                self.menu_state.set_selected(0);
                if self
                    .menu_state
                    .current()
                    .is_some_and(|menu| MENU_CATEGORIES[menu.top] == "Navigate")
                {
                    self.record_tutorial_action("navigate-menu");
                }
                return Ok(());
            }
            KeyCode::Right => {
                let visible = visible_menu_category_indices(self);
                let current = visible
                    .iter()
                    .position(|index| *index == menu.top)
                    .unwrap_or(0);
                self.menu_state
                    .set_top(visible[(current + 1) % visible.len()]);
                self.menu_state.set_selected(0);
                if self
                    .menu_state
                    .current()
                    .is_some_and(|menu| MENU_CATEGORIES[menu.top] == "Navigate")
                {
                    self.record_tutorial_action("navigate-menu");
                }
                return Ok(());
            }
            KeyCode::Up => {
                let count = self.menu_visible_entries().len();
                if count > 0 {
                    menu.selected = (menu.selected + count - 1) % count;
                }
            }
            KeyCode::Down => {
                let count = self.menu_visible_entries().len();
                if count > 0 {
                    menu.selected = (menu.selected + 1) % count;
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                let entries = self.menu_visible_entries();
                if env::var_os("WIDE_TEST_MENU_TRACE").is_some() {
                    trace_test_menu_enter(menu, &entries);
                }
                if let Some(spec) = entries.get(menu.selected).copied() {
                    if let Some(reason) = self.command_disabled_reason(spec) {
                        self.message = format!("{} unavailable: {reason}", spec.label);
                        self.menu_state.set(menu);
                        return Ok(());
                    }
                    if spec.id == "edit.snippet-insert" {
                        self.menu_state.close();
                        self.open_snippet_chooser();
                        return Ok(());
                    }
                    if spec.id == "scene.create" {
                        self.menu_state.close();
                        self.start_scene_creation()?;
                        return Ok(());
                    }
                    if spec.id == "scene.move" {
                        self.menu_state.close();
                        self.start_scene_move()?;
                        return Ok(());
                    }
                    if spec.id == "proofread.grammar-check" {
                        self.menu_state.close();
                        if self
                            .focused_registered_pane()
                            .is_some_and(|pane| pane.continuous_edit.is_some())
                        {
                            return self.execute_legacy_palette_command("grammar-check");
                        }
                        let scene = self
                            .focused_scene_id()
                            .or_else(|| self.active_scene())
                            .ok_or("select a scene first")?;
                        if self.scene_buffer_is_dirty(scene) {
                            return Err("save the manuscript before running Grammar Check so suggestions match the saved source".into());
                        }
                        self.queue_manual_grammar_check(scene)?;
                        let title = self.app.get_scene(scene)?.scene.title;
                        self.message = format!(
                            "Grammar check started · {title} · results will appear in the reference pane"
                        );
                        self.record_recent_command(spec.id);
                        return Ok(());
                    }
                    if spec.id == "analysis.inspect-unicode" {
                        self.open_unicode_scope_picker();
                        self.record_recent_command(spec.id);
                        return Ok(());
                    }
                    if spec.id == "analysis.unicode-policy" {
                        self.open_unicode_policy_dialog()?;
                        self.record_recent_command(spec.id);
                        return Ok(());
                    }
                    if spec.id == "analysis.spellcheck" {
                        self.menu_state.close();
                        return self.dispatch_registered_command_id(spec.id);
                    }
                    if matches!(spec.action, CommandAction::PluginCommandAt(_)) {
                        return self.dispatch_registered_with_args(spec.action, None);
                    }
                    if spec.takes_arguments {
                        if spec.id == "analysis.thesaurus" {
                            self.menu_state.close();
                            self.dispatch_registered_command_id(spec.id)?;
                            return Ok(());
                        }
                        if spec.category == "Series"
                            || matches!(spec.id, "link.create" | "link.delete" | "xref.create")
                        {
                            self.start_series_form(spec.id)?;
                            return Ok(());
                        }
                        if matches!(
                            spec.action,
                            CommandAction::CreateSection | CommandAction::CreateChapter
                        ) {
                            self.menu_state.close();
                            self.prompt_for_registered_command(spec)?;
                            return Ok(());
                        }
                        self.menu_state.close();
                        self.prompt_for_registered_command(spec)?;
                        return Ok(());
                    }
                    self.menu_state.close();
                    if matches!(spec.action, CommandAction::PluginCommandAt(_)) {
                        self.dispatch_registered_with_args(spec.action, None)?;
                    } else {
                        self.dispatch_registered_command_id(spec.id)?;
                    }
                    return Ok(());
                }
                return Ok(());
            }
            KeyCode::Char(ch)
                if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
            {
                // Resolve an action mnemonic in the current menu before a
                // same-letter top-level category. File > New Project [n] must
                // not jump to Navigate [n]. Categories remain reachable with
                // Left/Right and the menu shortcuts.
                if let Some((index, spec)) = self
                    .menu_visible_entries()
                    .iter()
                    .enumerate()
                    .find_map(|(index, spec)| {
                        if spec
                            .mnemonic
                            .is_some_and(|mnemonic| mnemonic.eq_ignore_ascii_case(&ch))
                        {
                            Some((index, *spec))
                        } else {
                            None
                        }
                    })
                {
                    menu.selected = index;
                    if let Some(reason) = self.command_disabled_reason(spec) {
                        self.message = format!("{} unavailable: {reason}", spec.label);
                        self.menu_state.set(menu);
                        return Ok(());
                    }
                    if spec.id == "scene.create" {
                        self.menu_state.close();
                        self.start_scene_creation()?;
                        return Ok(());
                    }
                    if spec.id == "scene.move" {
                        self.menu_state.close();
                        self.start_scene_move()?;
                        return Ok(());
                    }
                    if spec.takes_arguments {
                        if spec.id == "analysis.thesaurus" {
                            self.menu_state.close();
                            self.dispatch_registered_command_id(spec.id)?;
                            return Ok(());
                        }
                        if spec.category == "Series"
                            || matches!(spec.id, "link.create" | "link.delete" | "xref.create")
                        {
                            self.start_series_form(spec.id)?;
                            return Ok(());
                        }
                        if matches!(
                            spec.action,
                            CommandAction::CreateSection | CommandAction::CreateChapter
                        ) {
                            self.menu_state.close();
                            self.prompt_for_registered_command(spec)?;
                            return Ok(());
                        }
                        self.menu_state.close();
                        self.prompt_for_registered_command(spec)?;
                        return Ok(());
                    }
                    self.menu_state.close();
                    if matches!(spec.action, CommandAction::PluginCommandAt(_)) {
                        self.dispatch_registered_with_args(spec.action, None)?;
                    } else {
                        self.dispatch_registered_command_id(spec.id)?;
                    }
                    return Ok(());
                } else if let Some(index) =
                    visible_menu_category_indices(self)
                        .into_iter()
                        .find(|index| {
                            MENU_CATEGORIES[*index]
                                .chars()
                                .next()
                                .is_some_and(|first| first.eq_ignore_ascii_case(&ch))
                        })
                {
                    self.menu_state.set_top(index);
                    self.menu_state.set_selected(0);
                    return Ok(());
                }
            }
            _ => {}
        }
        menu.selected = menu
            .selected
            .min(self.menu_visible_entries().len().saturating_sub(1));
        self.menu_state.set(menu);
        if matches!(key.code, KeyCode::Up | KeyCode::Down)
            && self
                .menu_state
                .current()
                .is_some_and(|menu| MENU_CATEGORIES[menu.top] == "Navigate")
            && self
                .menu_visible_entries()
                .get(menu.selected)
                .is_some_and(|command| command.id == "view.outline")
        {
            self.record_tutorial_action("outline-select");
        }
        Ok(())
    }
    pub(super) fn is_configured_opener_for_current_menu(&self, key: KeyEvent) -> bool {
        self.menu_state.current().is_some_and(|menu| {
            self.command_bindings.iter().any(|(event, id)| {
                same_keycode(event.code, key.code)
                    && event.modifiers == key.modifiers
                    && command_by_id(id).is_some_and(|command| {
                        command.action == CommandAction::OpenMenuCategory(menu.top)
                    })
            })
        })
    }
}

impl AppState {
    pub(super) fn toggle_menu(&mut self) {
        self.keybinding_interaction.clear_pending_sequence();
        self.command_palette_state.close();
        self.recent_project_picker_state.clear();
        if self.menu_state.take().is_some() {
            self.message = "Menu closed; editor focus restored".into();
        } else {
            self.menu_state.open(0, 0);
            if self.editor_preferences.contextual_help {
                self.message = "Main menu · arrows navigate · Enter selects · Esc closes".into();
            }
            self.record_tutorial_action("menu");
        }
    }
    pub(super) fn record_recent_command(&mut self, command_id: &str) {
        if command_id == "command.palette-open"
            || command_id == "menu.main"
            || command_id.starts_with("menu.")
            // Command-history persistence uses a durable atomic write (file
            // and directory fsync). Never put that synchronous convenience
            // write after a project lifecycle command: on a stalled journal
            // it can freeze the UI after Close Project has started its
            // cancellable background inspection, or after Save/Open/Quit has
            // otherwise completed its author-facing action.
            || matches!(
                command_id,
                "file.open-project"
                    | "file.close-project"
                    | "file.save"
                    | "file.save-as"
                    | "file.backup-archive"
                    | "file.restore-backup"
                    | "file.quit"
            )
        {
            return;
        }
        let mut recent_commands = match load_command_history(self.app.project_root()) {
            Ok(commands) => commands,
            Err(error) => {
                self.message = format!("Command ran; recent-command history unavailable: {error}");
                return;
            }
        };
        recent_commands.retain(|id| id != command_id);
        recent_commands.insert(0, command_id.to_owned());
        recent_commands.truncate(12);
        match save_command_history(self.app.project_root(), &recent_commands) {
            Ok(()) => {
                if let Some(palette) = self.command_palette_state.current_mut() {
                    palette.recent_commands.clone_from(&recent_commands);
                }
            }
            Err(error) => {
                self.message =
                    format!("Command ran; recent-command history was not saved: {error}");
            }
        }
    }

    pub(super) fn handle_context_command_key(
        &mut self,
        key: KeyEvent,
        context: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let pending = self.keybinding_interaction.take_pending_sequence();
        let had_pending = pending.is_some();
        let mut prefix = Vec::new();
        if let Some(pending) = pending
            && pending.context == context
            && (pending.started.elapsed() < KEY_SEQUENCE_TIMEOUT
                || (context == "menu"
                    && pending
                        .sequence
                        .first()
                        .is_some_and(|first| self.is_configured_opener_for_current_menu(*first))))
        {
            prefix = pending.sequence;
        }
        let sequence_key = match (context, key.code, key.modifiers) {
            ("menu", KeyCode::Char(character), KeyModifiers::SHIFT)
                if character.is_ascii_alphabetic() && !prefix.is_empty() =>
            {
                let unshifted = KeyEvent::new(
                    KeyCode::Char(character.to_ascii_lowercase()),
                    KeyModifiers::NONE,
                );
                let mut exact = prefix.clone();
                exact.push(key);
                let mut fallback = prefix.clone();
                fallback.push(unshifted);
                if !self.context_command_bindings.iter().any(|binding| {
                    binding.context == context
                        && key_sequence_starts_with(&binding.sequence, &exact)
                }) && self.context_command_bindings.iter().any(|binding| {
                    binding.context == context
                        && key_sequence_starts_with(&binding.sequence, &fallback)
                }) {
                    unshifted
                } else {
                    key
                }
            }
            _ => key,
        };
        prefix.push(sequence_key);
        let candidates = self
            .context_command_bindings
            .iter()
            .filter(|binding| {
                binding.context == context && key_sequence_starts_with(&binding.sequence, &prefix)
            })
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return if had_pending {
                self.handle_context_command_key(key, context)
            } else {
                Ok(false)
            };
        }
        if let Some(binding) = candidates
            .iter()
            .find(|binding| key_sequences_equal(&binding.sequence, &prefix))
        {
            let command_id = binding.command_id.clone();
            let menu_bridge = context == "menu"
                && prefix.len() > 1
                && self.is_configured_opener_for_current_menu(prefix[0]);
            if menu_bridge {
                if let Some(index) = self
                    .menu_visible_entries()
                    .iter()
                    .position(|command| command.id == command_id)
                {
                    self.menu_state.set_selected(index);
                    return self
                        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
                        .map(|()| true);
                }
                self.message = "That command is not available in this menu".into();
                return Ok(true);
            }
            self.message.clear();
            self.dispatch_registered_command_id(&command_id)?;
            diagnostics::handler("contextual-command-binding", "handle_context_command_key");
            return Ok(true);
        }
        self.keybinding_interaction
            .set_pending_sequence(PendingCommandSequence {
                context: context.to_owned(),
                sequence: prefix,
                started: Instant::now(),
            });
        self.message = format!(
            "Key sequence pending for {context} · next chord within {} ms; Esc cancels",
            KEY_SEQUENCE_TIMEOUT.as_millis()
        );
        Ok(true)
    }

    pub(super) fn dispatch_registered(
        &mut self,
        action: CommandAction,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.dispatch_registered_with_args(action, None)
    }
    pub(super) fn open_command_palette(&mut self, view_only: bool) {
        self.menu_state.close();
        let recent_commands = match load_command_history(self.app.project_root()) {
            Ok(commands) => commands,
            Err(error) => {
                self.message = format!("Recent commands unavailable: {error}");
                Vec::new()
            }
        };
        self.command_palette_state.set(CommandPaletteState {
            query: String::new(),
            selected: 0,
            recent_commands,
            exclude_command_id: None,
            view_only,
            buffer_only: false,
            buffer_choices: Vec::new(),
        });
        if self.message.is_empty() || !self.message.starts_with("Recent commands unavailable") {
            self.message = if view_only {
                "Switch View · search open and available views · Enter selects · Esc returns".into()
            } else {
                "Search commands · recent commands appear first".into()
            };
        }
    }
    pub(super) fn prompt_for_registered_command(
        &mut self,
        command: CommandSpec,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.command_input.clear_hidden_command_prefix();
        if command.id == "compile.configuration" {
            return self.open_compile_configurations();
        }
        match command.action {
            CommandAction::CreateSection => {
                self.mode = Some('P');
                self.prompt.clear();
                self.message =
                    "New section · enter a title · Enter creates it at the selected outline location · Esc cancels".into();
                return Ok(());
            }
            CommandAction::CreateChapter => {
                self.mode = Some('H');
                self.prompt.clear();
                self.message = "New chapter · enter a title · Enter creates it at the selected outline location · Esc cancels".into();
                return Ok(());
            }
            CommandAction::EditPictureAltText => {
                self.start_picture_alt_text_edit();
                return Ok(());
            }
            CommandAction::ReplacePicture => {
                self.start_picture_replacement()?;
                return Ok(());
            }
            _ => {}
        }
        if command.id == "scene.subchapter" {
            self.execute_legacy_palette_command("subchapter")?;
            return Ok(());
        }
        let prefix = command
            .palette_prefix
            .or_else(|| command.palette_aliases.first().copied())
            .ok_or("argument command has no command-palette invocation")?;
        self.mode = Some(':');
        self.prompt = format!("{prefix} ");
        self.command_input.hide_command_prefix(&self.prompt);
        self.message = format!(
            "{} · enter the requested details · Enter runs · Esc cancels",
            command.description
        );
        Ok(())
    }
}
