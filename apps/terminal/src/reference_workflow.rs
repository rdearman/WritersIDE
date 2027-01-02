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
        self.destructive_actions.set_reading(ReadingRemovalDialog {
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
        self.destructive_actions.clear_reading();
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
    pub(super) fn jump_reading(&mut self, offset: u64) -> Result<(), Box<dyn std::error::Error>> {
        let byte = usize::try_from(offset)?;
        let text = self.reading_text();
        let scroll = text
            .get(..byte)
            .ok_or("reading position is outside the text or splits a UTF-8 character")?
            .matches('\n')
            .count();
        self.set_reading_offset(offset);
        self.set_reading_scroll(scroll);
        self.set_reading_focus(true);
        self.switch(Workspace::Reading);
        Ok(())
    }

    pub(super) fn create_reading_selection(
        &mut self,
        kind: &str,
        body: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let id = self
            .focused_reading_document()
            .ok_or("open a reading document first")?;
        let start = self
            .reading_selection_start()
            .ok_or("press v at the passage start first")?;
        let reading_offset = self.reading_offset();
        let a = start.min(reading_offset) as usize;
        let b = start.max(reading_offset) as usize;
        if a == b {
            return Err("move the reading cursor to select a non-empty passage".into());
        }
        let text = self.reading_text();
        let quote = text
            .get(a..b)
            .ok_or("selection does not align with UTF-8 text boundaries")?
            .to_owned();
        self.app.create_reading_annotation(
            id,
            &story_core::ReadingAnnotationDraft {
                kind: kind.into(),
                start_byte: a as u64,
                end_byte: b as u64,
                quote,
                body: body.into(),
                prefix_context: String::new(),
                suffix_context: String::new(),
            },
        )?;
        self.set_reading_selection_start(None);
        self.message = format!("{kind} saved for selected passage");
        Ok(())
    }
}

impl AppState {
    /// Dispatches legacy research-library and reference-document commands.
    pub(super) fn handle_reference_legacy_command(
        &mut self,
        cmd: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if let Some(rest) = cmd.strip_prefix("research ") {
            let (title, body) = rest.split_once('|').unwrap_or((rest, ""));
            let id =
                self.app
                    .create_research_item(title.trim(), body.trim(), "note", None, None)?;
            self.selected = self
                .app
                .list_research_items()?
                .iter()
                .position(|item| item.id == id)
                .ok_or("created research note was not listed")?;
            self.switch(Workspace::Research);
            self.message = format!("Created research note {id}");
        } else if let Some(rest) = cmd.strip_prefix("read-import ") {
            let path = std::path::Path::new(rest);
            let source = story_reading::import_reference(path)?;
            let id = self.app.import_reading_document(&source, rest)?;
            self.workspace = Workspace::Reading;
            let docs = self.app.list_reading_documents()?;
            self.selected = docs.iter().position(|d| d.id == id).unwrap_or(0);
            self.open_reading_selected()?;
            self.message = format!("Imported reference {}", source.title);
        } else if let Some(rest) = cmd.strip_prefix("read ") {
            let id = story_core::ReadingId(rest.parse()?);
            let doc = self.app.get_reading_document(id)?;
            self.set_focused_reading_document(Some(id))?;
            self.set_reading_text(doc.extracted_text);
            self.set_reading_offset(0);
            self.workspace = Workspace::Reading;
        } else if let Some(rest) = cmd.strip_prefix("highlight ") {
            let (range, quote) = rest
                .split_once(' ')
                .ok_or("use highlight <start>:<end> <quoted text>")?;
            let (start, end) = range.split_once(':').ok_or("range must be start:end")?;
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.app.create_reading_annotation(
                id,
                &story_core::ReadingAnnotationDraft {
                    kind: "highlight".into(),
                    start_byte: start.parse()?,
                    end_byte: end.parse()?,
                    quote: quote.into(),
                    body: String::new(),
                    prefix_context: String::new(),
                    suffix_context: String::new(),
                },
            )?;
            self.message = "Highlight saved".into();
        } else if let Some(rest) = cmd.strip_prefix("note ") {
            let (selection, body) = rest
                .split_once('|')
                .ok_or("use note <start>:<end> <quote> | <annotation>")?;
            let (range, quote) = selection
                .trim()
                .split_once(' ')
                .ok_or("missing quoted passage")?;
            let (start, end) = range.split_once(':').ok_or("range must be start:end")?;
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.app.create_reading_annotation(
                id,
                &story_core::ReadingAnnotationDraft {
                    kind: "note".into(),
                    start_byte: start.parse()?,
                    end_byte: end.parse()?,
                    quote: quote.into(),
                    body: body.trim().into(),
                    prefix_context: String::new(),
                    suffix_context: String::new(),
                },
            )?;
            self.message = "Annotation saved".into();
        } else if let Some(title) = cmd.strip_prefix("bookmark ") {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.app
                .create_reading_bookmark(id, title, self.reading_offset())?;
            self.message = "Bookmark saved".into();
        } else if cmd == "checkpoint" {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.app.set_reading_checkpoint(id, self.reading_offset())?;
            self.message = "Reading checkpoint saved".into();
        } else if let Some(rest) = cmd.strip_prefix("term ") {
            let (kind, name) = rest
                .split_once(' ')
                .ok_or("use term <character|species|term> <name>")?;
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.app.create_reading_term(id, kind, name, "", "")?;
            self.message = "Index entry saved".into();
        } else if let Some(rest) = cmd.strip_prefix("entity-link ") {
            let (kind, id) = rest
                .split_once(' ')
                .ok_or("use entity-link <scene|character|plotline|research> <UUID>")?;
            let doc = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.app
                .link_reading_entity(doc, None, parse_entity(kind, id)?, "references")?;
            self.message = "Reference entity linked".into();
        } else if cmd == "reading-links" {
            let doc = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.message = self
                .app
                .reading_entity_links(doc)?
                .into_iter()
                .map(|link| {
                    format!(
                        "{} {} → {}:{}",
                        link.relation, link.id, link.target_kind, link.target_id
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
        } else if let Some(index) = cmd.strip_prefix("reading-follow ") {
            let doc = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            let link = self
                .app
                .reading_entity_links(doc)?
                .get(index.parse::<usize>()?)
                .cloned()
                .ok_or("reading link index is out of range")?;
            let entity = parse_entity(&link.target_kind, &link.target_id)?;
            match entity {
                story_core::EntityRef::Scene(id) => {
                    self.selected = self
                        .scene_projection
                        .scenes()
                        .iter()
                        .position(|scene| scene.0 == id)
                        .ok_or("linked scene is not in the current scene list")?;
                    self.open_selected()?;
                }
                story_core::EntityRef::Structural(id) => {
                    if !self
                        .app
                        .list_structural_nodes()?
                        .iter()
                        .any(|node| node.id == id)
                    {
                        return Err("linked outline item no longer exists".into());
                    }
                    self.switch(Workspace::Outline);
                    if let Some(pane) = self.focused_registered_pane_mut() {
                        pane.selected_structural_nodes.clear();
                        pane.selected_structural_nodes.insert(id);
                    }
                    self.message = format!("Opened linked outline item {id}");
                }
                story_core::EntityRef::Character(id) => {
                    self.selected = self
                        .app
                        .list_characters()?
                        .iter()
                        .position(|x| x.id == id)
                        .ok_or("linked character no longer exists")?;
                    self.switch(Workspace::StoryBible);
                    self.message = format!("Opened linked character {}", id);
                }
                story_core::EntityRef::Plotline(id) => {
                    let plotline_index = self
                        .app
                        .list_plotlines()?
                        .iter()
                        .position(|x| x.id == id)
                        .ok_or("linked plotline no longer exists")?;
                    self.selected = self.app.list_characters()?.len()
                        + self.app.list_locations()?.len()
                        + plotline_index;
                    self.switch(Workspace::StoryBible);
                    self.message = format!("Opened linked plotline {}", id);
                }
                story_core::EntityRef::Research(id) => {
                    self.selected = self
                        .app
                        .list_research_items()?
                        .iter()
                        .position(|x| x.id == id)
                        .ok_or("linked research item no longer exists")?;
                    self.switch(Workspace::Research);
                    self.message = format!("Opened linked research item {}", id);
                }
                story_core::EntityRef::Reading(id) => {
                    self.selected = self
                        .app
                        .list_reading_documents()?
                        .iter()
                        .position(|document| document.id == id)
                        .ok_or("linked reading document no longer exists")?;
                    self.switch(Workspace::Reading);
                    self.open_reading_selected()?;
                }
            }
        } else if cmd == "annotations" {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.message = self
                .app
                .list_reading_annotations(id)?
                .into_iter()
                .enumerate()
                .map(|(index, annotation)| {
                    format!(
                        "{index}: {} [{}] {}",
                        annotation.kind, annotation.state, annotation.quote
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
        } else if cmd == "bookmarks" {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.message = self
                .app
                .list_reading_bookmarks(id)?
                .into_iter()
                .enumerate()
                .map(|(index, bookmark)| {
                    format!(
                        "{index}: {} @{} [{}]",
                        bookmark.title, bookmark.offset_byte, bookmark.state
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
        } else if let Some(rest) = cmd.strip_prefix("annotation-jump ") {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            let index: usize = rest.parse()?;
            let annotation = self
                .app
                .list_reading_annotations(id)?
                .get(index)
                .cloned()
                .ok_or("annotation index is out of range")?;
            self.jump_reading(annotation.start_byte)?;
            self.message = format!("Jumped to annotation {index}: {}", annotation.quote);
        } else if let Some(rest) = cmd.strip_prefix("bookmark-jump ") {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            let index: usize = rest.parse()?;
            let bookmark = self
                .app
                .list_reading_bookmarks(id)?
                .get(index)
                .cloned()
                .ok_or("bookmark index is out of range")?;
            self.jump_reading(bookmark.offset_byte)?;
            self.message = format!("Jumped to bookmark {index}: {}", bookmark.title);
        } else if cmd == "terms" {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.message = self
                .app
                .list_reading_terms(id)?
                .into_iter()
                .map(|term| format!("{}: {} {}", term.kind, term.name, term.aliases))
                .collect::<Vec<_>>()
                .join(" · ");
        } else if let Some(rest) = cmd.strip_prefix("jump ") {
            self.jump_reading(rest.parse()?)?;
        } else {
            return Ok(false);
        }
        Ok(true)
    }
}
