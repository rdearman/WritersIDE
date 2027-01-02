//! Workspace transitions and stable authoring-position preservation.

use super::*;

impl AppState {
    pub(super) fn switch(&mut self, w: Workspace) {
        if w == Workspace::Analytics
            && let Some(pane) = self.pane_states.get_mut(self.focused_pane_id())
        {
            pane.custom_analytics_report = None;
        }
        if self.workspace != w {
            self.outline_return.clear();
        }
        if self.writing_challenge.is_active() && w != Workspace::Editor {
            self.message = "Finish the active writing challenge before changing workspace".into();
            return;
        }
        if self.workspace != w {
            let analytics_selection_snapshot = if w == Workspace::Analytics {
                self.analytics_selection_snapshot()
            } else {
                None
            };
            if w == Workspace::Analytics {
                self.selected = 0;
                self.scroll = 0;
            }
            let previous = self.workspace;
            if w == Workspace::Outline
                && let Err(error) = self.retire_temporary_panes_except(None)
            {
                self.message = error.to_string();
            }
            let outline_selection = (previous == Workspace::Outline)
                .then(|| outline_rows(self).get(self.selected).cloned())
                .flatten();
            let card_chapter = self.selected_card_chapter;
            let selected_container = matches!(
                &outline_selection,
                Some(
                    OutlineRow::Section { .. }
                        | OutlineRow::Chapter { .. }
                        | OutlineRow::ContentUnit(_)
                )
            ) || card_chapter.is_some();
            let chapter_body_parent = (previous == Workspace::Editor && w == Workspace::Outline)
                .then_some(self.focused_content_unit_id())
                .flatten()
                .and_then(|unit| self.app.get_content_unit(unit).ok())
                .filter(|unit| {
                    matches!(
                        unit.kind,
                        story_core::ContentUnitKind::ChapterBody
                            | story_core::ContentUnitKind::SectionBody
                    )
                })
                .and_then(|unit| unit.parent_id);
            let current_scene = selected_scene_for_workspace(self).or_else(|| {
                (!selected_container && chapter_body_parent.is_none())
                    .then(|| self.focused_scene_id().or_else(|| self.active_scene()))
                    .flatten()
            });
            if is_manuscript_outliner(previous) && is_manuscript_outliner(w) {
                // Scene Cards and the hierarchical Outline are two views of
                // one manuscript outliner. Keep the editor's return target
                // aligned with the presentation the author most recently
                // used, rather than leaving a stale sibling view in history.
                let history_index = self.history_index;
                if self.history.is_empty() {
                    self.history.push(w);
                    self.history_index = 0;
                } else if history_index < self.history.len() {
                    self.history[history_index] = w;
                    self.history.truncate(history_index + 1);
                }
            } else {
                let history_index = self.history_index;
                let previous_workspace = self.workspace;
                if history_index + 1 < self.history.len() {
                    self.history.truncate(history_index + 1);
                }
                self.history.push(previous_workspace);
                self.history_index = self.history.len() - 1;
            }
            if w == Workspace::Cards {
                if let Some(scene) = current_scene {
                    self.selected = scene_card_ids(self)
                        .iter()
                        .position(|id| *id == scene)
                        .unwrap_or(0);
                    self.selected_card_chapter = None;
                } else if let Some(OutlineRow::Chapter { id, .. }) = outline_selection {
                    self.selected_card_chapter = Some((id, true));
                    self.selected = 0;
                }
            } else if w == Workspace::Outline {
                let rows = outline_rows(self);
                if let Some(chapter) = chapter_body_parent {
                    self.selected = rows
                        .iter()
                        .position(
                            |row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter),
                        )
                        .unwrap_or(self.selected.min(rows.len().saturating_sub(1)));
                } else if let Some(scene) = current_scene {
                    self.selected = rows
                        .iter()
                        .position(|row| *row == OutlineRow::Scene(scene))
                        .unwrap_or(self.selected.min(rows.len().saturating_sub(1)));
                } else if let Some(content_unit) = self.focused_content_unit_id() {
                    self.selected = rows
                        .iter()
                        .position(|row| *row == OutlineRow::ContentUnit(content_unit))
                        .unwrap_or(self.selected.min(rows.len().saturating_sub(1)));
                } else if let Some((chapter, _)) = card_chapter {
                    self.selected = rows
                        .iter()
                        .position(
                            |row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter),
                        )
                        .unwrap_or(self.selected.min(rows.len().saturating_sub(1)));
                } else {
                    self.selected = self.selected.min(rows.len().saturating_sub(1));
                }
            } else if previous == Workspace::Cards && w != Workspace::Outline {
                self.selected = current_scene
                    .and_then(|scene| {
                        self.scene_projection
                            .scenes()
                            .iter()
                            .position(|row| row.0 == scene)
                    })
                    .unwrap_or(0);
            }
            if w == Workspace::Revisions {
                self.revision_index = 0;
                self.revision_diff = None;
                self.revision_scene = None;
                self.revision_hunk = 0;
            }
            if w == Workspace::Research {
                self.proposal_review_active = false;
                self.proposal_review_rows.clear();
                self.proposal_review_index = 0;
            }
            self.workspace = w;
            let focused_pane_id = self.pane_states.focused_id();
            if let Some(pane) = self.pane_states.get_mut(focused_pane_id) {
                pane.analytics_selection_snapshot = analytics_selection_snapshot;
                if w == Workspace::Analytics {
                    pane.analytics_selected_result = None;
                }
            }
            if w == Workspace::Analytics {
                refresh_analytics_result_selection(self);
            }
            if w == Workspace::Outline {
                self.record_tutorial_action("outline");
                self.record_tutorial_action("show-outline");
            } else if w == Workspace::Cards {
                self.record_tutorial_action("cards");
            }
        }
    }
}
