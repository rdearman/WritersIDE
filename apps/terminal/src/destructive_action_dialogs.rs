//! Key handling for destructive actions requiring explicit confirmation.
//!
//! This boundary centralises the author-visible confirm/cancel transitions
//! for series membership, outline, prose, scene and reference removal.

use super::*;

#[derive(Default)]
pub(super) struct DestructiveActionState {
    reading: Option<ReadingRemovalDialog>,
    scene: Option<SceneRemovalDialog>,
    content_unit: Option<ContentUnitRemovalDialog>,
    structural_node: Option<StructuralNodeRemovalDialog>,
    series_book: Option<story_series::SeriesBook>,
}

impl DestructiveActionState {
    pub(super) fn reading(&self) -> Option<&ReadingRemovalDialog> {
        self.reading.as_ref()
    }

    pub(super) fn set_reading(&mut self, dialog: ReadingRemovalDialog) {
        self.reading = Some(dialog);
    }

    pub(super) fn clear_reading(&mut self) {
        self.reading = None;
    }

    pub(super) fn scene(&self) -> Option<&SceneRemovalDialog> {
        self.scene.as_ref()
    }

    pub(super) fn set_scene(&mut self, dialog: SceneRemovalDialog) {
        self.scene = Some(dialog);
    }

    pub(super) fn clear_scene(&mut self) {
        self.scene = None;
    }

    pub(super) fn content_unit(&self) -> Option<&ContentUnitRemovalDialog> {
        self.content_unit.as_ref()
    }

    pub(super) fn set_content_unit(&mut self, dialog: ContentUnitRemovalDialog) {
        self.content_unit = Some(dialog);
    }

    pub(super) fn clear_content_unit(&mut self) {
        self.content_unit = None;
    }

    pub(super) fn structural_node(&self) -> Option<&StructuralNodeRemovalDialog> {
        self.structural_node.as_ref()
    }

    pub(super) fn structural_node_mut(&mut self) -> Option<&mut StructuralNodeRemovalDialog> {
        self.structural_node.as_mut()
    }

    pub(super) fn set_structural_node(&mut self, dialog: StructuralNodeRemovalDialog) {
        self.structural_node = Some(dialog);
    }

    pub(super) fn clear_structural_node(&mut self) {
        self.structural_node = None;
    }

    pub(super) fn series_book(&self) -> Option<&story_series::SeriesBook> {
        self.series_book.as_ref()
    }

    pub(super) fn set_series_book(&mut self, book: story_series::SeriesBook) {
        self.series_book = Some(book);
    }

    pub(super) fn clear_series_book(&mut self) {
        self.series_book = None;
    }
}

pub(super) fn handle_pending_removal_key(
    s: &mut AppState,
    k: KeyEvent,
) -> Result<bool, Box<dyn std::error::Error>> {
    if let Some(book) = s.destructive_actions.series_book().cloned() {
        match k.code {
            KeyCode::Enter | KeyCode::Char('y' | 'Y') => {
                let root = s.series_root()?;
                let mut series = story_series::SeriesStore::open(&root)?;
                series.remove_book(book.id)?;
                s.destructive_actions.clear_series_book();
                s.series_removed_books_view = true;
                s.selected = 0;
                s.message = format!(
                    "Removed '{}' from the series · project and manuscript retained · Enter restores",
                    book.title
                );
            }
            KeyCode::Esc | KeyCode::Char('n' | 'N') => {
                s.destructive_actions.clear_series_book();
                s.message = "Cancelled · book remains in the series".into();
            }
            _ => {}
        }
        return Ok(true);
    }
    if let Some(dialog) = s.destructive_actions.structural_node().cloned() {
        match k.code {
            KeyCode::Up
                if dialog.can_rehome_scenes
                    || dialog.can_promote_children
                    || dialog.can_rehome_section_prose =>
            {
                if let Some(active) = s.destructive_actions.structural_node_mut() {
                    active.choice = active.choice.saturating_sub(1);
                }
            }
            KeyCode::Down
                if dialog.can_rehome_scenes
                    || dialog.can_promote_children
                    || dialog.can_rehome_section_prose =>
            {
                if let Some(active) = s.destructive_actions.structural_node_mut() {
                    let max_choice = if active.can_rehome_scenes || active.can_promote_children {
                        2
                    } else if active.can_rehome_section_prose {
                        1
                    } else {
                        0
                    };
                    active.choice = (active.choice + 1).min(max_choice);
                }
            }
            KeyCode::Left | KeyCode::Right
                if dialog.can_rehome_section_prose
                    && dialog.keep_section_prose
                    && (!dialog.can_promote_children
                        || k.modifiers.contains(KeyModifiers::SHIFT))
                    && !dialog.target_prose_sections.is_empty() =>
            {
                if let Some(active) = s.destructive_actions.structural_node_mut() {
                    if k.code == KeyCode::Right {
                        active.target_prose_section_index = (active.target_prose_section_index + 1)
                            % active.target_prose_sections.len();
                    } else {
                        active.target_prose_section_index = active
                            .target_prose_section_index
                            .checked_sub(1)
                            .unwrap_or(active.target_prose_sections.len() - 1);
                    }
                }
            }
            KeyCode::Char('p' | 'P')
                if dialog.can_promote_children
                    && dialog.choice < 2
                    && dialog.owned_content_unit_count > 0
                    && !dialog.target_prose_sections.is_empty() =>
            {
                if let Some(active) = s.destructive_actions.structural_node_mut() {
                    active.keep_section_prose = !active.keep_section_prose;
                }
            }
            KeyCode::Left | KeyCode::Right
                if dialog.can_rehome_scenes
                    && dialog.choice == 1
                    && dialog.scene_count > 0
                    && !dialog.target_chapters.is_empty() =>
            {
                if let Some(active) = s.destructive_actions.structural_node_mut() {
                    if k.code == KeyCode::Right {
                        active.target_index =
                            (active.target_index + 1) % active.target_chapters.len();
                    } else {
                        active.target_index = active
                            .target_index
                            .checked_sub(1)
                            .unwrap_or(active.target_chapters.len() - 1);
                    }
                }
            }
            KeyCode::Left | KeyCode::Right
                if dialog.content_unit_count > 0
                    && dialog.keep_chapter_prose
                    && !dialog.target_chapters.is_empty() =>
            {
                if let Some(active) = s.destructive_actions.structural_node_mut() {
                    if k.code == KeyCode::Right {
                        active.target_index =
                            (active.target_index + 1) % active.target_chapters.len();
                    } else {
                        active.target_index = active
                            .target_index
                            .checked_sub(1)
                            .unwrap_or(active.target_chapters.len() - 1);
                    }
                }
            }
            KeyCode::Char('p' | 'P')
                if dialog.content_unit_count > 0
                    && dialog.scene_count > 0
                    && dialog.choice < 2
                    && !dialog.target_chapters.is_empty() =>
            {
                if let Some(active) = s.destructive_actions.structural_node_mut() {
                    active.keep_chapter_prose = !active.keep_chapter_prose;
                }
            }
            KeyCode::Left | KeyCode::Right
                if dialog.can_promote_children
                    && dialog.choice == 1
                    && !dialog.target_sections.is_empty() =>
            {
                if let Some(active) = s.destructive_actions.structural_node_mut() {
                    if k.code == KeyCode::Right {
                        active.target_section_index =
                            (active.target_section_index + 1) % active.target_sections.len();
                    } else {
                        active.target_section_index = active
                            .target_section_index
                            .checked_sub(1)
                            .unwrap_or(active.target_sections.len() - 1);
                    }
                }
            }
            KeyCode::Enter | KeyCode::Char('y' | 'Y') => {
                s.finish_structural_node_removal(dialog)?
            }
            KeyCode::Esc | KeyCode::Char('n' | 'N') => {
                s.destructive_actions.clear_structural_node();
                s.message = "Cancelled · section or chapter unchanged".into();
            }
            _ => {}
        }
        return Ok(true);
    }
    if let Some(dialog) = s.destructive_actions.content_unit().cloned() {
        match k.code {
            KeyCode::Enter | KeyCode::Char('y' | 'Y') => {
                s.finish_content_unit_removal(dialog)?;
            }
            KeyCode::Esc | KeyCode::Char('n' | 'N') => {
                s.destructive_actions.clear_content_unit();
                s.message = "Cancelled · prose document unchanged".into();
            }
            _ => {}
        }
        return Ok(true);
    }
    if let Some(dialog) = s.destructive_actions.scene().cloned() {
        match k.code {
            KeyCode::Enter | KeyCode::Char('y' | 'Y') => {
                s.finish_scene_removal(dialog)?;
            }
            KeyCode::Esc | KeyCode::Char('n' | 'N') => {
                s.destructive_actions.clear_scene();
                s.message = "Cancelled · scene unchanged".into();
            }
            _ => {}
        }
        return Ok(true);
    }
    if let Some(dialog) = s.destructive_actions.reading().cloned() {
        match k.code {
            KeyCode::Enter | KeyCode::Char('y' | 'Y') => {
                s.finish_reading_removal(dialog)?;
            }
            KeyCode::Esc | KeyCode::Char('n' | 'N') => {
                s.destructive_actions.clear_reading();
                s.message = "Cancelled · reference unchanged".into();
            }
            _ => {}
        }
        return Ok(true);
    }
    Ok(false)
}
