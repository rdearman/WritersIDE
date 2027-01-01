//! Menu availability, category navigation and keyboard interaction.
//!
//! Command metadata remains in the registry; this module projects and routes
//! visible menus using the active authoring context.

use crate::diagnostics;
use crate::trace_test_menu_enter;
use crate::{
    AppState, CHARACTER_MENU_COMMANDS, CommandAction, CommandSpec, MENU_CATEGORIES,
    MENU_COMMON_COMMANDS, MenuState, NAVIGATE_MENU_INDEX, OUTLINE_MENU_INDEX, OutlineRow,
    PLUGIN_MENU_INDEX, RESEARCH_MENU_INDEX, TABLE_MENU_INDEX, VIEW_MENU_INDEX, Workspace,
    command_by_id, command_registry, focused_outline_row, is_manuscript_outliner,
    load_replace_undo, menu_category, menu_category_available, menu_category_label, menu_workspace,
    outline_rows, pane_is_authoring_view, same_keycode, selected_scene_for_workspace,
    visible_menu_category_indices,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::env;

impl AppState {
    pub(super) fn open_menu_category(&mut self, index: usize) {
        self.pending_command_sequence = None;
        let top = index.min(MENU_CATEGORIES.len().saturating_sub(1));
        let workspace = menu_workspace(self);
        if top == OUTLINE_MENU_INDEX
            && !is_manuscript_outliner(workspace)
            && workspace != Workspace::Characters
        {
            self.menu = None;
            self.message = "Open Outline or Characters to use its workspace actions".into();
            return;
        }
        if top == RESEARCH_MENU_INDEX
            && !matches!(workspace, Workspace::Research | Workspace::Reading)
        {
            self.menu = None;
            self.message = "Open Research or the Reference Library to use research actions".into();
            return;
        }
        if top == PLUGIN_MENU_INDEX && !menu_category_available(self, top) {
            self.menu = None;
            self.message = "No enabled plugin commands are available".into();
            return;
        }
        self.menu = Some(MenuState { top, selected: 0 });
        if self.editor_preferences.contextual_help {
            self.message = format!(
                "{} menu · ↑/↓ choose · Enter runs · Left/Right changes menu · Esc closes",
                menu_category_label(self, top)
            );
        }
    }
    pub(super) fn menu_commands(&self) -> Vec<CommandSpec> {
        let Some(menu) = self.menu else {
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
            && self.scrivener_import.is_none();
        let in_removed_series_books = self.workspace == Workspace::Series
            && self.series_removed_books_view
            && self.scrivener_import.is_none();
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
            let has_authoring_view = self.pane_states.panes.iter().any(|pane| {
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
                || self.pane_states.panes.len() > 1;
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
                if self.active_challenge.is_some() =>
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
            "edit.paste-clipboard" if self.clipboard.is_empty() => {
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
            .map_or(self.pane_states.panes.len(), |layout| layout.pane_count());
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
            "window.maximize" if pane_count <= 1 && !self.editor_focus_mode => {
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
            CommandAction::NewProject if self.active_challenge.is_some() => {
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
        let mut menu = self.menu.ok_or("menu is closed")?;
        match key.code {
            KeyCode::Esc => {
                self.menu = None;
                self.message = "Menu closed; editor focus restored".into();
                return Ok(());
            }
            KeyCode::Left => {
                let visible = visible_menu_category_indices(self);
                let current = visible
                    .iter()
                    .position(|index| *index == menu.top)
                    .unwrap_or(0);
                menu.top = visible[(current + visible.len() - 1) % visible.len()];
                menu.selected = 0;
                self.menu = Some(menu);
                if self
                    .menu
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
                menu.top = visible[(current + 1) % visible.len()];
                menu.selected = 0;
                self.menu = Some(menu);
                if self
                    .menu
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
                        self.menu = Some(menu);
                        return Ok(());
                    }
                    if spec.id == "edit.snippet-insert" {
                        self.menu = None;
                        self.open_snippet_chooser();
                        return Ok(());
                    }
                    if spec.id == "scene.create" {
                        self.menu = None;
                        self.start_scene_creation()?;
                        return Ok(());
                    }
                    if spec.id == "scene.move" {
                        self.menu = None;
                        self.start_scene_move()?;
                        return Ok(());
                    }
                    if spec.id == "proofread.grammar-check" {
                        self.menu = None;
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
                        self.menu = None;
                        return self.dispatch_registered_command_id(spec.id);
                    }
                    if matches!(spec.action, CommandAction::PluginCommandAt(_)) {
                        return self.dispatch_registered_with_args(spec.action, None);
                    }
                    if spec.takes_arguments {
                        if spec.id == "analysis.thesaurus" {
                            self.menu = None;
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
                            self.menu = None;
                            self.prompt_for_registered_command(spec)?;
                            return Ok(());
                        }
                        self.menu = None;
                        self.prompt_for_registered_command(spec)?;
                        return Ok(());
                    }
                    self.menu = None;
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
                        self.menu = Some(menu);
                        return Ok(());
                    }
                    if spec.id == "scene.create" {
                        self.menu = None;
                        self.start_scene_creation()?;
                        return Ok(());
                    }
                    if spec.id == "scene.move" {
                        self.menu = None;
                        self.start_scene_move()?;
                        return Ok(());
                    }
                    if spec.takes_arguments {
                        if spec.id == "analysis.thesaurus" {
                            self.menu = None;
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
                            self.menu = None;
                            self.prompt_for_registered_command(spec)?;
                            return Ok(());
                        }
                        self.menu = None;
                        self.prompt_for_registered_command(spec)?;
                        return Ok(());
                    }
                    self.menu = None;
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
                    menu.top = index;
                    menu.selected = 0;
                    self.menu = Some(menu);
                    return Ok(());
                }
            }
            _ => {}
        }
        menu.selected = menu
            .selected
            .min(self.menu_visible_entries().len().saturating_sub(1));
        self.menu = Some(menu);
        if matches!(key.code, KeyCode::Up | KeyCode::Down)
            && self
                .menu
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
        self.menu.is_some_and(|menu| {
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
