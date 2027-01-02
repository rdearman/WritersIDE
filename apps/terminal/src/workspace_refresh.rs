//! Refresh workspace projections while preserving stable selection anchors.

use super::*;

impl AppState {
    pub(super) fn refresh(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let character_anchors = self
            .pane_states
            .panes()
            .iter()
            .filter(|pane| {
                pane.workspace == Workspace::Characters
                    && pane.source_key != "workspace:character-matrix"
                    && !pane.source_key.starts_with("workspace:character-scenes:")
            })
            .filter_map(|pane| {
                character_workspace_selected_id(self, pane, pane.selected)
                    .map(|character| (pane.id(), character))
            })
            .collect::<Vec<_>>();
        let unfocused_outline_anchors = self
            .pane_states
            .panes()
            .iter()
            .filter(|pane| {
                pane.workspace == Workspace::Outline && pane.id() != self.pane_states.focused_id()
            })
            .map(|pane| {
                let rows = outline_rows_for_pane(self, pane);
                let selected_key = pane
                    .selection_key
                    .clone()
                    .or_else(|| rows.get(pane.selected).map(outline_row_selection_key));
                (
                    pane.id(),
                    selected_key.clone(),
                    if pane.scroll == pane.selected {
                        selected_key
                    } else {
                        rows.get(pane.scroll).map(outline_row_selection_key)
                    },
                    pane.selected,
                    pane.scroll,
                )
            })
            .collect::<Vec<_>>();
        let selected_outline_row = (self.workspace == Workspace::Outline)
            .then(|| outline_rows(self).get(self.selected).cloned())
            .flatten();
        let selected_card = (self.workspace == Workspace::Cards)
            .then(|| selected_scene_for_workspace(self))
            .flatten();
        let selected_search_scene = (self.workspace == Workspace::Search)
            .then(|| selected_scene_for_workspace(self))
            .flatten();
        let timeline_anchors = self
            .pane_states
            .panes()
            .iter()
            .filter(|pane| pane.workspace == Workspace::Timeline)
            .map(|pane| {
                let items = timeline_items(&self.app);
                (
                    pane.id(),
                    pane.selection_key
                        .clone()
                        .or_else(|| items.get(pane.selected).map(timeline_item_selection_key)),
                    if pane.scroll == pane.selected {
                        items.get(pane.selected).map(timeline_item_selection_key)
                    } else {
                        items.get(pane.scroll).map(timeline_item_selection_key)
                    },
                    pane.selected,
                    pane.scroll,
                )
            })
            .collect::<Vec<_>>();
        self.refresh_scene_catalog()?;
        if self.workspace == Workspace::Outline {
            let rows = outline_rows(self);
            self.selected = selected_outline_row
                .and_then(|selected| rows.iter().position(|row| *row == selected))
                .unwrap_or_else(|| self.selected.min(rows.len().saturating_sub(1)));
        } else if self.workspace == Workspace::Cards {
            let cards = scene_card_ids(self);
            self.selected = selected_card
                .and_then(|scene| cards.iter().position(|id| *id == scene))
                .unwrap_or_else(|| self.selected.min(cards.len().saturating_sub(1)));
        } else if self.workspace == Workspace::Search {
            if self.search_hits.is_empty() {
                let rows = search_scene_rows_for_pane(self, self)?;
                self.selected = selected_search_scene
                    .and_then(|scene| rows.iter().position(|row| row.0 == scene))
                    .unwrap_or_else(|| self.selected.min(rows.len().saturating_sub(1)));
            } else {
                self.selected = self.selected.min(self.search_hits.len().saturating_sub(1));
            }
        } else if self.workspace == Workspace::Characters {
            // Character selection belongs to the cast/matrix view, not to the
            // manuscript scene catalogue. Clamping against `self.scene_projection.scenes()` here
            // silently redirected a selected character after a dossier save,
            // especially in empty or small manuscripts, so a second edit
            // could target a different character.
            let row_count = workspace_items(self).len();
            self.selected = self.selected.min(row_count.saturating_sub(1));
        } else if self.workspace == Workspace::Timeline {
            let items = timeline_items(&self.app);
            self.selected = self.selected.min(items.len().saturating_sub(1));
        } else if !self.scene_projection.scenes().is_empty() {
            self.selected = self.selected.min(self.scene_projection.scenes().len() - 1);
        }
        for (pane_id, character) in character_anchors {
            let Some(index) = self
                .pane_states
                .get(pane_id)
                .and_then(|pane| character_workspace_row_for_id(self, pane, character))
            else {
                continue;
            };
            if let Some(pane) = self.pane_states.get_mut(pane_id) {
                pane.selected = index;
            }
            if pane_id == self.pane_states.focused_id() {
                self.selected = index;
            }
        }
        // Structural changes can shift rows while another pane owns focus.
        // Preserve every unfocused Outline pane's selected identity and
        // viewport anchor instead of leaving stale numeric row offsets that
        // silently select a different manuscript item.
        let outline_view_updates = unfocused_outline_anchors
            .into_iter()
            .filter_map(|(pane_id, selected_key, scroll_key, selected, scroll)| {
                let pane = self.pane_states.get(pane_id)?;
                let rows = outline_rows_for_pane(self, pane);
                let selected = selected_key
                    .and_then(|key| {
                        rows.iter()
                            .position(|row| outline_row_selection_key(row) == key)
                    })
                    .unwrap_or_else(|| selected.min(rows.len().saturating_sub(1)));
                let scroll = scroll_key
                    .and_then(|key| {
                        rows.iter()
                            .position(|row| outline_row_selection_key(row) == key)
                    })
                    .unwrap_or_else(|| scroll.min(rows.len().saturating_sub(1)));
                Some((pane_id, selected, scroll))
            })
            .collect::<Vec<_>>();
        for (pane_id, selected, scroll) in outline_view_updates {
            if let Some(pane) = self.pane_states.get_mut(pane_id) {
                pane.selected = selected;
                pane.scroll = scroll;
            }
        }
        // Chronology edits reorder the Timeline independently of manuscript
        // order. Preserve the selected event/scene identity across refresh so
        // a changed date cannot silently redirect subsequent author input.
        let timeline_view_updates = timeline_anchors
            .into_iter()
            .filter_map(|(pane_id, selected_key, scroll_key, selected, scroll)| {
                let items = timeline_items(&self.app);
                let selected = selected_key
                    .as_deref()
                    .and_then(|key| timeline_item_index_for_key(&items, key))
                    .unwrap_or_else(|| selected.min(items.len().saturating_sub(1)));
                let scroll = scroll_key
                    .as_deref()
                    .and_then(|key| timeline_item_index_for_key(&items, key))
                    .unwrap_or_else(|| scroll.min(items.len().saturating_sub(1)));
                Some((pane_id, selected, scroll))
            })
            .collect::<Vec<_>>();
        for (pane_id, selected, scroll) in timeline_view_updates {
            if let Some(pane) = self.pane_states.get_mut(pane_id) {
                pane.selected = selected;
                pane.scroll = scroll;
            }
            if pane_id == self.pane_states.focused_id() || self.workspace == Workspace::Timeline {
                self.selected = selected;
            }
        }
        if self
            .pane_states
            .panes()
            .iter()
            .any(|pane| pane.selected_card_chapter.is_some())
        {
            let chapters = self
                .app
                .list_structural_nodes()?
                .into_iter()
                .filter(|node| node.kind == "chapter")
                .map(|node| node.id)
                .collect::<BTreeSet<_>>();
            for pane in self.pane_states.panes_mut() {
                if pane
                    .selected_card_chapter
                    .is_some_and(|(chapter, _)| !chapters.contains(&chapter))
                {
                    pane.selected_card_chapter = None;
                    if pane
                        .selection_key
                        .as_deref()
                        .and_then(parse_card_chapter_selection_key)
                        .is_some()
                    {
                        pane.selection_key = None;
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn refresh_scene_catalog(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let include_removed = self
            .pane_states
            .panes()
            .iter()
            .any(|pane| pane.removed_scenes_list);
        let mut active = Vec::new();
        let mut removed = Vec::new();
        for record in self.app.list_scenes(include_removed)? {
            let archived = record.scene.archived;
            let row = (
                record.scene.id,
                record.scene.title,
                record.scene.status,
                record.actual_words,
            );
            if archived {
                removed.push(row);
            } else {
                active.push(row);
            }
        }
        self.scene_projection.replace_scenes(active);
        self.scene_projection.replace_removed(removed);
        Ok(())
    }
}
