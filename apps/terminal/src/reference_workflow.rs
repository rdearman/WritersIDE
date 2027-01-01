use super::*;

impl AppState {
    pub(super) fn focused_reading_document(&self) -> Option<story_core::ReadingId> {
        self.focused_registered_pane()
            .and_then(|pane| pane.reading_document)
    }

    pub(super) fn focused_reading_view(&self) -> Option<&PaneState> {
        self.focused_registered_pane()
    }

    pub(super) fn focused_reading_view_mut(&mut self) -> Option<&mut PaneState> {
        self.focused_registered_pane_mut()
    }

    pub(super) fn reading_offset(&self) -> u64 {
        self.focused_reading_view()
            .map_or(0, |pane| pane.reading_offset)
    }

    pub(super) fn set_reading_offset(&mut self, offset: u64) {
        if let Some(pane) = self.focused_reading_view_mut() {
            pane.reading_offset = offset;
        }
    }

    pub(super) fn reading_has_focus(&self) -> bool {
        self.focused_reading_view()
            .is_some_and(|pane| pane.reading_focus)
    }

    pub(super) fn set_reading_focus(&mut self, focused: bool) {
        if let Some(pane) = self.focused_reading_view_mut() {
            pane.reading_focus = focused;
        }
    }

    pub(super) fn reading_selection_start(&self) -> Option<u64> {
        self.focused_reading_view()
            .and_then(|pane| pane.reading_selection_start)
    }

    pub(super) fn set_reading_selection_start(&mut self, start: Option<u64>) {
        if let Some(pane) = self.focused_reading_view_mut() {
            pane.reading_selection_start = start;
        }
    }

    pub(super) fn reading_removed_list(&self) -> bool {
        self.focused_reading_view()
            .is_some_and(|pane| pane.reading_removed_list)
    }

    pub(super) fn set_reading_removed_list(&mut self, removed: bool) {
        if let Some(pane) = self.focused_reading_view_mut() {
            pane.reading_removed_list = removed;
        }
    }

    pub(super) fn reading_list_selection(&self) -> usize {
        self.focused_reading_view().map_or(0, |pane| pane.selected)
    }

    pub(super) fn set_reading_list_selection(&mut self, selected: usize) {
        if let Some(pane) = self.focused_reading_view_mut() {
            pane.selected = selected;
        }
    }

    pub(super) fn reading_scroll(&self) -> usize {
        self.focused_reading_view().map_or(0, |pane| pane.scroll)
    }

    pub(super) fn set_reading_scroll(&mut self, scroll: usize) {
        if let Some(pane) = self.focused_reading_view_mut() {
            pane.scroll = scroll;
        }
    }

    pub(super) fn set_focused_reading_document(
        &mut self,
        reading_document: Option<story_core::ReadingId>,
    ) -> Result<(), &'static str> {
        self.focused_registered_pane_mut()
            .ok_or("the focused Reference Library pane is unavailable")?
            .reading_document = reading_document;
        Ok(())
    }

    pub(super) fn reading_text(&self) -> String {
        let pane_id = self.focused_pane_id();
        let key = reading_buffer_key(self.focused_reading_document(), pane_id);
        self.editor
            .get_buffer(&key)
            .map(|buffer| buffer.join("\n"))
            .unwrap_or_default()
    }
    pub(super) fn set_reading_text(&mut self, text: String) {
        let pane_id = self.focused_pane_id();
        let key = reading_buffer_key(self.focused_reading_document(), pane_id);
        self.editor
            .seed_loaded_buffer(key, text.split('\n').map(str::to_owned).collect());
    }
    pub(super) fn open_reading_selected(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let docs = self.listed_reading_documents()?;
        if let Some(doc) = docs.get(self.reading_list_selection()) {
            if doc.archived != self.reading_removed_list() {
                self.message = "Reference list changed; choose an item again".into();
                return Ok(());
            }
            self.set_focused_reading_document(Some(doc.id))?;
            self.set_reading_text(doc.extracted_text.clone());
            let offset = self.app.reading_checkpoint(doc.id)?.unwrap_or(0);
            self.set_reading_offset(offset);
            let offset = usize::try_from(offset)?;
            let text = self.reading_text();
            let scroll = text
                .get(..offset)
                .ok_or("stored reading checkpoint no longer matches document")?
                .matches('\n')
                .count();
            self.set_reading_scroll(scroll);
            self.message = format!("{} · {}", doc.title, doc.media_type);
        }
        Ok(())
    }
    pub(super) fn listed_reading_documents(
        &self,
    ) -> Result<Vec<story_storage::ReadingDocumentRecord>, Box<dyn std::error::Error>> {
        Ok(if self.reading_removed_list() {
            self.app.list_removed_reading_documents()?
        } else {
            self.app.list_reading_documents()?
        })
    }
    pub(super) fn toggle_removed_readings(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Reading {
            self.switch(Workspace::Reading);
        }
        let removed = !self.reading_removed_list();
        self.set_reading_removed_list(removed);
        self.set_reading_list_selection(0);
        self.set_focused_reading_document(None)?;
        self.set_reading_text(String::new());
        self.set_reading_offset(0);
        self.set_reading_scroll(0);
        self.set_reading_focus(false);
        self.message = if self.reading_removed_list() {
            "Removed References · select an item and choose Restore Selected Reference".into()
        } else {
            "Reference Library · active references".into()
        };
        Ok(())
    }
    pub(super) fn begin_reading_removal(
        &mut self,
        restoring: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Reading {
            self.message = "Open the Reference Library and select a reference first".into();
            return Ok(());
        }
        if restoring != self.reading_removed_list() {
            self.message = if restoring {
                "Show Removed References and select an item to restore".into()
            } else {
                "Select an active reference to remove".into()
            };
            return Ok(());
        }
        let Some(document) = self
            .listed_reading_documents()?
            .get(self.reading_list_selection())
            .cloned()
        else {
            self.message = if restoring {
                "There are no removed references to restore".into()
            } else {
                "Select a reference to remove".into()
            };
            return Ok(());
        };
        self.pending_reading_removal = Some(ReadingRemovalDialog {
            id: document.id,
            title: document.title,
            restoring,
        });
        Ok(())
    }
    pub(super) fn finish_reading_removal(
        &mut self,
        dialog: ReadingRemovalDialog,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if dialog.restoring {
            self.app.restore_reading_document(dialog.id)?;
        } else {
            self.app.remove_reading_document(dialog.id)?;
            if self.focused_reading_document() == Some(dialog.id) {
                self.set_focused_reading_document(None)?;
                self.set_reading_text(String::new());
                self.set_reading_offset(0);
                self.set_reading_scroll(0);
            }
        }
        self.pending_reading_removal = None;
        let selected = self
            .reading_list_selection()
            .saturating_sub(usize::from(!dialog.restoring));
        self.set_reading_list_selection(selected);
        self.message = if dialog.restoring {
            format!("Restored reference '{}'", dialog.title)
        } else {
            format!(
                "Moved '{}' to Removed References · original source unchanged",
                dialog.title
            )
        };
        Ok(())
    }
}
