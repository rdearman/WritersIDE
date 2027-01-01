use super::*;

impl AppState {
    pub(super) fn remember_editor_location(&mut self) {
        if self.focused_pane_buffer_is_dirty() {
            return;
        }
        let Some(bookmark) = self.editor_bookmark_at_cursor() else {
            return;
        };
        self.location_history.push(bookmark);
        self.forward_location_history.clear();
    }
    pub(super) fn editor_bookmark_at_cursor(&self) -> Option<EditorBookmark> {
        let scene_id = self.focused_scene_id()?;
        let buffer = self.focused_registered_buffer()?;
        let offset = editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1);
        let text = buffer.join("\n");
        let line_end = text[offset..]
            .find('\n')
            .map_or(text.len(), |position| offset + position);
        Some(EditorBookmark {
            scene_id,
            offset,
            quote: text[offset..line_end].to_owned(),
        })
    }
    pub(super) fn resolve_editor_bookmark(
        &mut self,
        location: &EditorBookmark,
        direction: &str,
    ) -> Result<Option<ResolvedEditorBookmark>, Box<dyn std::error::Error>> {
        let (text, _) = self.app.load_scene_text(location.scene_id)?;
        let text = text.replace("\r\n", "\n");
        let offset = if location.quote.is_empty() {
            if location.offset > text.len() || !text.is_char_boundary(location.offset) {
                self.message = format!(
                    "{direction} position no longer exists in the source scene; content was left unchanged"
                );
                return Ok(None);
            }
            Some(location.offset)
        } else {
            text.get(location.offset..location.offset.saturating_add(location.quote.len()))
                .filter(|candidate| *candidate == location.quote)
                .map(|_| location.offset)
                .or_else(|| {
                    let mut occurrences = text.match_indices(&location.quote);
                    let first = occurrences.next()?.0;
                    occurrences.next().is_none().then_some(first)
                })
                .or_else(|| {
                    self.message = format!(
                        "{direction} passage is missing or ambiguous; source was left unchanged"
                    );
                    None
                })
        };
        let Some(offset) = offset else {
            return Ok(None);
        };
        let Some(cursor) = editor_position_from_byte(&text, offset) else {
            self.message = format!(
                "{direction} position is not a valid editor boundary; source was left unchanged"
            );
            return Ok(None);
        };
        Ok(Some(ResolvedEditorBookmark {
            scene_id: location.scene_id,
            cursor,
        }))
    }
    pub(super) fn return_to_previous_location(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(location) = self.location_history.last().cloned() else {
            self.message = "No previous manuscript position".into();
            return Ok(());
        };
        if self.focused_pane_buffer_is_dirty() {
            self.message =
                "Save the current manuscript before returning to the previous position".into();
            return Ok(());
        }
        let Some(resolved) = self.resolve_editor_bookmark(&location, "Previous")? else {
            return Ok(());
        };
        let current = self.editor_bookmark_at_cursor();
        self.open_scene(resolved.scene_id)?;
        self.cursor = resolved.cursor;
        self.location_history.pop();
        if let Some(current) = current {
            self.forward_location_history.push(current);
        }
        self.message = "Returned to the previous manuscript position".into();
        Ok(())
    }
    pub(super) fn return_to_next_location(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(location) = self.forward_location_history.last().cloned() else {
            self.message = "No next manuscript position".into();
            return Ok(());
        };
        if self.focused_pane_buffer_is_dirty() {
            self.message =
                "Save the current manuscript before returning to the next position".into();
            return Ok(());
        }
        let Some(resolved) = self.resolve_editor_bookmark(&location, "Next")? else {
            return Ok(());
        };
        let current = self.editor_bookmark_at_cursor();
        self.open_scene(resolved.scene_id)?;
        self.cursor = resolved.cursor;
        self.forward_location_history.pop();
        if let Some(current) = current {
            self.location_history.push(current);
        }
        self.message = "Returned to the next manuscript position".into();
        Ok(())
    }
    pub(super) fn editor_mention_ranges(
        &mut self,
    ) -> Result<Vec<(u64, u64)>, Box<dyn std::error::Error>> {
        if self.focused_pane_buffer_is_dirty() {
            return Ok(Vec::new());
        }
        let Some(scene) = self.focused_scene_id() else {
            return Ok(Vec::new());
        };
        let mentions = self.app.list_scene_mentions(scene)?;
        if mentions.is_empty() {
            return Ok(Vec::new());
        }
        let buffer_id = format!("scene:{scene}");
        let buffer = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("mention source buffer is not loaded")?;
        if !buffer
            .mention_source_cache
            .as_ref()
            .is_some_and(|cache| cache.hash == buffer.saved_hash)
        {
            let (text, hash) = self.app.load_scene_text(scene)?;
            if hash != buffer.saved_hash {
                return Err("scene changed on disk; reload before displaying mentions".into());
            }
            let crlf_starts: Vec<_> = text.match_indices("\r\n").map(|(index, _)| index).collect();
            self.editor
                .get_buffer_mut(&buffer_id)
                .ok_or("mention source buffer is not loaded")?
                .mention_source_cache = Some(pane_registry::MentionSourceCache {
                hash,
                text: text.into(),
                crlf_starts: crlf_starts.into(),
            });
        }
        let cache = self
            .editor
            .get_buffer(&buffer_id)
            .and_then(|buffer| buffer.mention_source_cache.as_ref())
            .ok_or("mention source cache is unavailable")?;
        let editor_offset = |offset: usize| {
            if !cache.text.is_char_boundary(offset)
                || offset > cache.text.len()
                || (offset > 0
                    && cache.text.as_bytes().get(offset - 1) == Some(&b'\r')
                    && cache.text.as_bytes().get(offset) == Some(&b'\n'))
            {
                return None;
            }
            let count = cache
                .crlf_starts
                .partition_point(|start| *start + 1 < offset);
            Some(offset - count)
        };
        Ok(mentions
            .into_iter()
            .filter(|mention| matches!(mention.state.as_str(), "detected" | "confirmed"))
            .filter_map(|mention| {
                let start = usize::try_from(mention.start_byte).ok()?;
                let end = usize::try_from(mention.end_byte).ok()?;
                if cache.text.get(start..end)? != mention.quote {
                    return None;
                }
                Some((
                    u64::try_from(editor_offset(start)?).ok()?,
                    u64::try_from(editor_offset(end)?).ok()?,
                ))
            })
            .collect())
    }
    /// Retire only application-owned panes whose activity has ended. Author
    /// panes are never candidates, and dirty manuscript buffers remain
    /// registered independently of their temporary pane.
    pub(super) fn retire_temporary_panes_except(
        &mut self,
        keep_activity: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let retiring = self
            .pane_states
            .panes()
            .iter()
            .filter_map(|pane| match &pane.ownership {
                PaneOwnership::Author => None,
                PaneOwnership::ApplicationTemporary { activity_id, .. }
                    if keep_activity != Some(activity_id.as_str()) =>
                {
                    Some(pane.pane_id)
                }
                PaneOwnership::ApplicationTemporary { .. } => None,
            })
            .collect::<Vec<_>>();
        self.retire_temporary_pane_ids(retiring)
    }

    /// End application-owned activities that were opened from a pane which is
    /// being closed. Author-created panes are never affected by this cleanup.
    pub(super) fn retire_temporary_panes_for_origin(
        &mut self,
        origin_pane_id: u64,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let associated = self
            .pane_states
            .panes()
            .iter()
            .filter_map(|pane| match &pane.ownership {
                PaneOwnership::ApplicationTemporary {
                    origin_pane_id: Some(origin),
                    ..
                } if *origin == origin_pane_id => Some(pane.pane_id),
                PaneOwnership::Author | PaneOwnership::ApplicationTemporary { .. } => None,
            })
            .collect::<Vec<_>>();
        // A dirty unbacked buffer cannot be retired automatically. Detach it
        // from the closing origin and preserve it as an author-owned pane.
        let mut retiring = Vec::with_capacity(associated.len());
        for pane_id in associated {
            let Some(pane) = self.pane_states.get(pane_id) else {
                continue;
            };
            let dirty_unbacked = self
                .editor
                .get_buffer(&pane.source_key)
                .is_some_and(|buffer| {
                    buffer.dirty
                        && !pane.source_key.starts_with("scene:")
                        && !pane.source_key.starts_with("content-unit:")
                });
            if dirty_unbacked {
                if let Some(pane) = self.pane_states.get_mut(pane_id) {
                    pane.ownership = PaneOwnership::Author;
                }
            } else {
                retiring.push(pane_id);
            }
        }
        self.retire_temporary_pane_ids(retiring)
    }

    /// Escape ends the activity shown in the focused application-owned pane.
    /// Lifecycle is resolved here, once, before view-specific key routing;
    /// author-owned panes are never candidates. If the activity contains an
    /// unbacked dirty buffer, retain it as an author pane rather than losing
    /// the only visible route to that text.
    pub(super) fn dismiss_focused_temporary_activity(
        &mut self,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let pane_id = self.pane_states.focused_id();
        let Some(pane) = self.pane_states.get(pane_id) else {
            return Ok(false);
        };
        let PaneOwnership::ApplicationTemporary { origin_pane_id, .. } = &pane.ownership else {
            return Ok(false);
        };
        let origin_pane_id = *origin_pane_id;
        let source_key = pane.source_key.clone();
        let spelling_source_key = pane.spelling.as_ref().and_then(|review| {
            review
                .scene_id
                .map(|scene| format!("scene:{scene}"))
                .or_else(|| {
                    review
                        .content_unit_id
                        .map(|unit| format!("content-unit:{unit}"))
                })
        });
        let dirty_unbacked = self.editor.get_buffer(&source_key).is_some_and(|buffer| {
            buffer.dirty
                && !source_key.starts_with("scene:")
                && !source_key.starts_with("content-unit:")
        });
        if dirty_unbacked {
            if let Some(pane) = self.pane_states.get_mut(pane_id) {
                pane.ownership = PaneOwnership::Author;
            }
            self.message = "Activity closed safely · unsaved text kept open in this pane".into();
            return Ok(true);
        }

        self.retire_temporary_pane_ids(vec![pane_id])?;
        if let Some(source_key) = spelling_source_key {
            // Spell Check marks a range in the shared document buffer while
            // this temporary activity is open. Dismissing the activity must
            // remove that marker from every pane displaying the same source.
            for pane in self.pane_states.panes_mut() {
                if pane.source_key == source_key {
                    pane.proofreading_highlight = None;
                }
            }
        }
        if let Some(origin) = origin_pane_id
            && self.pane_states.get(origin).is_some()
            && self.pane_states.focused_id() != origin
            && !self.focus_manual_pane(origin)
        {
            self.message = "Activity closed · return pane could not be focused".into();
        } else {
            self.message = "Activity closed · author panes and manuscript buffers retained".into();
        }
        Ok(true)
    }

    pub(super) fn retire_temporary_pane_ids(
        &mut self,
        mut retiring: Vec<u64>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if retiring.is_empty() {
            return Ok(());
        }
        self.ensure_manual_pane_layout()?;
        // Scratch and other non-manuscript buffers have no backing document
        // loader, so keep their pane visible rather than strand unsaved text.
        retiring.retain(|pane_id| {
            let Some(pane) = self.pane_states.get(*pane_id) else {
                return false;
            };
            let buffer = self.editor.get_buffer(&pane.source_key);
            let dirty_unbacked_buffer = buffer.is_some_and(|buffer| {
                buffer.dirty
                    && !pane.source_key.starts_with("scene:")
                    && !pane.source_key.starts_with("content-unit:")
            });
            !dirty_unbacked_buffer
        });
        if retiring.is_empty() {
            return Ok(());
        }
        let mut removed_focused = false;
        for pane_id in retiring {
            removed_focused |= self.pane_states.focused_id() == pane_id;
            if self.pane_states.get(pane_id).is_some()
                && self
                    .pane_layout
                    .as_ref()
                    .is_some_and(|layout| layout.panes().contains(&pane_id))
            {
                let needs_restore = self.pane_layout.as_ref().is_some_and(|layout| {
                    self.restore_pane_layout.as_ref().is_some_and(|restore| {
                        layout.pane_count() < restore.pane_count()
                            && layout.panes().contains(&pane_id)
                            && restore.panes().contains(&pane_id)
                    })
                });
                if needs_restore {
                    self.pane_layout = self.restore_pane_layout.take();
                    self.pane_states.restore_maximized_scroll_positions();
                }
                let visible_count = self
                    .pane_layout
                    .as_ref()
                    .map_or(0, pane_layout::PaneLayout::pane_count);
                if visible_count > 1 {
                    let layout = self.pane_layout.as_mut().expect("layout checked above");
                    let focused_id = self.pane_states.focused_id();
                    if focused_id == pane_id {
                        removed_focused = true;
                    }
                    let next_focus = layout.close(pane_id, focused_id)?;
                    self.pane_states.focus(next_focus)?;
                    self.pane_states.remove_id(pane_id);
                } else {
                    self.reset_temporary_pane_to_outline(pane_id);
                }
            } else if self.pane_states.panes().len() > 1 {
                removed_focused |= self.pane_states.focused_id() == pane_id;
                self.pane_states.remove_id(pane_id);
            } else {
                self.reset_temporary_pane_to_outline(pane_id);
            }
        }
        if removed_focused {
            if let Some(layout) = self.pane_layout.as_ref() {
                let target = layout
                    .panes()
                    .into_iter()
                    .find(|pane_id| self.pane_states.get(*pane_id).is_some());
                if let Some(pane_id) = target {
                    self.pane_states.focus(pane_id)?;
                    if self.focus_manual_pane(pane_id) {
                        return Ok(());
                    }
                    self.message =
                        "A surviving pane could not be focused after activity cleanup".into();
                }
            } else if let Some(focused) = self
                .pane_states
                .preferred_other_pane_id
                .filter(|pane_id| self.pane_states.get(*pane_id).is_some())
                .or_else(|| {
                    self.pane_states
                        .panes()
                        .iter()
                        .map(|pane| pane.pane_id)
                        .min()
                })
            {
                self.pane_states.focus(focused)?;
                if !self.focus_manual_pane(focused) {
                    self.message =
                        "A surviving pane could not be focused after activity cleanup".into();
                }
            }
        }
        Ok(())
    }

    pub(super) fn reset_temporary_pane_to_outline(&mut self, pane_id: u64) {
        if let Some(pane) = self.pane_states.get_mut(pane_id) {
            pane.workspace = Workspace::Outline;
            pane.selected = 0;
            pane.selection_key = None;
            pane.source_key = format!("author-manuscript-outline:{pane_id}");
            pane.scene_id = None;
            pane.title = "Manuscript Outline".into();
            pane.content.clear();
            pane.scroll = 0;
            pane.follow_context = false;
            pane.shared_scene = false;
            pane.proofreading = None;
            pane.spelling = None;
            pane.unicode = None;
            pane.thesaurus = None;
            pane.cursor = (0, 0);
            pane.selection_anchor = None;
            pane.text_selection_anchor = None;
            pane.editor_selection = None;
            pane.narrowed_passage = None;
            pane.extra_cursors.clear();
            pane.ownership = PaneOwnership::Author;
        }
    }

    pub(super) fn focused_registered_pane(&self) -> Option<&PaneState> {
        self.pane_states.get(self.pane_states.focused_id())
    }
    pub(super) fn repair_focused_pane_identity(&mut self) {
        if self.pane_states.repair_focus().is_some() {
            diagnostics::lifecycle("pane-focus-invariant-repaired", "restored");
            self.message = "Workspace focus was recovered to an open pane".into();
        }
    }
    pub(super) fn focused_pane_number_for_source(&self, source_key: &str) -> Option<u64> {
        self.focused_registered_pane()
            .filter(|pane| pane.source_key == source_key)
            .map(|pane| pane.pane_id)
    }
    pub(super) fn focused_pane_id(&self) -> u64 {
        self.pane_states.focused_id()
    }
    pub(super) fn pane_buffer_identity(&self, pane_id: u64) -> Option<&str> {
        self.pane_states
            .get(pane_id)
            .map(|pane| pane.source_key.as_str())
    }
    pub(super) fn focused_content_unit_id(&self) -> Option<story_core::ContentUnitId> {
        self.pane_buffer_identity(self.focused_pane_id())
            .and_then(|identity| identity.strip_prefix("content-unit:"))
            .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
            .map(story_core::ContentUnitId)
    }

    pub(super) fn focused_scene_id(&self) -> Option<SceneId> {
        self.scene_id_for_pane(self.focused_pane_id())
    }

    pub(super) fn scene_id_for_pane(&self, pane_id: u64) -> Option<SceneId> {
        self.pane_buffer_identity(pane_id)
            .and_then(|identity| identity.strip_prefix("scene:"))
            .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
            .map(SceneId)
            .or_else(|| self.pane_states.get(pane_id).and_then(|pane| pane.scene_id))
    }

    pub(super) fn contextual_editor_pane_id(&self, scene: Option<SceneId>) -> Option<u64> {
        let focused_id = self.pane_states.focused_id();
        if self
            .pane_states
            .get(focused_id)
            .is_some_and(|pane| pane.workspace == Workspace::Editor)
            && self.scene_id_for_pane(focused_id).is_some()
        {
            return Some(focused_id);
        }

        if let Some(PaneOwnership::ApplicationTemporary {
            origin_pane_id: Some(origin),
            ..
        }) = self.pane_states.get(focused_id).map(|pane| &pane.ownership)
            && self
                .pane_states
                .get(*origin)
                .is_some_and(|pane| pane.workspace == Workspace::Editor)
            && self.scene_id_for_pane(*origin).is_some()
        {
            return Some(*origin);
        }

        if let Some(scene) = scene {
            let source_key = format!("scene:{scene}");
            if let Some(pane) = self.pane_states.panes().iter().find(|pane| {
                pane.workspace == Workspace::Editor
                    && (self.scene_id_for_pane(pane.pane_id) == Some(scene)
                        || pane.source_key == source_key)
            }) {
                return Some(pane.pane_id);
            }
        }

        self.pane_states
            .panes()
            .iter()
            .find(|pane| {
                pane.workspace == Workspace::Editor
                    && self.scene_id_for_pane(pane.pane_id).is_some()
            })
            .map(|pane| pane.pane_id)
    }

    pub(super) fn focused_assembly_draft_id(&self) -> Option<story_core::AssemblyDraftId> {
        self.pane_buffer_identity(self.focused_pane_id())
            .and_then(|identity| identity.strip_prefix("assembly-draft:"))
            .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
            .map(story_core::AssemblyDraftId)
    }

    pub(super) fn set_focused_pane_source_key(&mut self, source_key: impl Into<String>) {
        let source_key = source_key.into();
        if let Some(pane) = self.pane_states.get_mut(self.focused_pane_id()) {
            pane.source_key = source_key.clone();
        }
        #[cfg(test)]
        if is_editable_buffer_key(&source_key) {
            self.editor.activate(source_key);
        }
    }

    #[cfg(test)]
    pub(super) fn set_focused_scene_identity(&mut self, scene_id: SceneId) {
        let buffer_id = format!("scene:{scene_id}");
        if self.editor.get_buffer(&buffer_id).is_none()
            && let Some(source) = self.editor.get_buffer(self.editor.active_id()).cloned()
        {
            self.editor
                .seed_loaded_buffer(buffer_id.clone(), source.lines().to_vec());
            if let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) {
                buffer.saved_hash = source.saved_hash;
                buffer.dirty = source.dirty;
                buffer.undo_stack = source.undo_stack;
                buffer.redo_stack = source.redo_stack;
            }
        }
        self.editor.ensure_buffer(buffer_id.clone());
        if let Some(pane) = self.pane_states.get_mut(self.focused_pane_id()) {
            pane.workspace = Workspace::Editor;
            pane.source_key = buffer_id.clone();
            pane.scene_id = Some(scene_id);
            pane.shared_scene = true;
        }
        self.editor.activate(buffer_id);
    }

    pub(super) fn clear_focused_manuscript_identity(&mut self) {
        let pane_id = self.focused_pane_id();
        if let Some(pane) = self.pane_states.get_mut(pane_id) {
            pane.source_key = self.editor.create_scratch_buffer();
            pane.scene_id = None;
            pane.shared_scene = false;
            pane.workspace = Workspace::Editor;
        }
        let buffer_id = self
            .focused_registered_pane()
            .map(|pane| pane.source_key.clone());
        if let Some(buffer_id) = buffer_id {
            debug_assert!(self.editor.get_buffer(&buffer_id).is_some());
            #[cfg(test)]
            self.editor.activate(buffer_id);
            self.cursor = (0, 0);
            self.editor_selection = None;
        }
    }

    pub(super) fn set_focused_assembly_draft_identity(
        &mut self,
        draft_id: Option<story_core::AssemblyDraftId>,
    ) {
        if let Some(pane) = self.pane_states.get_mut(self.focused_pane_id()) {
            if let Some(id) = draft_id {
                pane.source_key = format!("assembly-draft:{id}");
            } else if pane.source_key.starts_with("assembly-draft:") {
                pane.source_key = "empty-editor".into();
            }
        }
        #[cfg(test)]
        if let Some(source_key) = self
            .focused_registered_pane()
            .map(|pane| pane.source_key.clone())
            .filter(|source_key| is_editable_buffer_key(source_key))
        {
            self.editor.activate(source_key);
        }
    }
    pub(super) fn focused_manuscript_document_ids(
        &self,
    ) -> (Option<SceneId>, Option<story_core::ContentUnitId>) {
        let source = self
            .pane_buffer_identity(self.focused_pane_id())
            .unwrap_or_default();
        let scene = source
            .strip_prefix("scene:")
            .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
            .map(SceneId);
        let content_unit = source
            .strip_prefix("content-unit:")
            .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
            .map(story_core::ContentUnitId);
        (scene, content_unit)
    }
    pub(super) fn focused_registered_pane_mut(&mut self) -> Option<&mut PaneState> {
        self.pane_states.get_mut(self.pane_states.focused_id())
    }
    pub(super) fn focused_pane_is_scratch_buffer(&self) -> bool {
        self.workspace == Workspace::Editor
            && self
                .pane_buffer_identity(self.focused_pane_id())
                .is_some_and(|identity| identity.starts_with("scratch-buffer:"))
    }
    pub(super) fn focused_pane_buffer_is_dirty(&self) -> bool {
        self.focused_registered_buffer()
            .is_some_and(|buffer| buffer.dirty)
    }
    pub(super) fn focused_registered_buffer_identity(&self) -> Option<&str> {
        self.pane_buffer_identity(self.focused_pane_id())
            .filter(|identity| self.editor.get_buffer(identity).is_some())
    }
    pub(super) fn focused_proofreading_source_buffer_identity(&self) -> Option<String> {
        let pane = self.focused_registered_pane()?;
        let review = pane.proofreading.as_ref()?;
        let finding = review.findings.get(review.selected)?;
        let identity = finding.source_key()?;
        self.editor
            .get_buffer(&identity)
            .is_some()
            .then_some(identity)
    }
    pub(super) fn focused_undo_buffer(&self) -> Option<&DocumentBuffer> {
        if let Some(identity) = self.focused_proofreading_source_buffer_identity() {
            return self.editor.get_buffer(&identity);
        }
        self.focused_registered_buffer()
    }
    pub(super) fn focused_registered_buffer(&self) -> Option<&DocumentBuffer> {
        self.focused_registered_buffer_identity()
            .and_then(|identity| self.editor.get_buffer(identity))
    }
    pub(super) fn focused_registered_buffer_text(&self) -> Option<String> {
        self.focused_registered_buffer()
            .map(|buffer| buffer.lines().join("\n"))
    }
    pub(super) fn revision_scene_buffer_is_dirty(&self) -> bool {
        self.revision_scene
            .is_some_and(|scene| self.scene_buffer_is_dirty(scene))
    }
    pub(super) fn scene_buffer_is_dirty(&self, scene: SceneId) -> bool {
        self.editor
            .get_buffer(&format!("scene:{scene}"))
            .is_some_and(|buffer| buffer.dirty)
    }
    pub(super) fn content_unit_buffer_is_dirty(&self, id: story_core::ContentUnitId) -> bool {
        self.editor
            .get_buffer(&format!("content-unit:{id}"))
            .is_some_and(|buffer| buffer.dirty)
    }
    pub(super) fn focused_pane_is_editable_manuscript_buffer(&self) -> bool {
        self.workspace == Workspace::Editor
            && self
                .pane_buffer_identity(self.focused_pane_id())
                .is_some_and(is_editable_buffer_key)
    }
    pub(super) fn focused_external_text_pane(&self) -> Option<&PaneState> {
        (self.workspace == Workspace::Editor)
            .then(|| self.pane_states.get(self.focused_pane_id()))
            .flatten()
            .filter(|pane| pane.source_key.starts_with("external-text:"))
    }
    pub(super) fn focused_selection_text(&self) -> Option<String> {
        if let Some(pane) = self.focused_external_text_pane() {
            let text = self
                .editor
                .get_buffer(&pane.source_key)
                .map(|buffer| buffer.join("\n"))
                .unwrap_or_else(|| pane.content.clone());
            let range = reference_selection_byte_range(pane, &text)?;
            return text.get(range).map(str::to_owned);
        }
        self.selected_text()
    }
    pub(super) fn focus_editor_pane(&mut self) {
        let target = self
            .focused_registered_pane()
            .filter(|pane| pane.workspace == Workspace::Editor && pane_is_authoring_view(pane))
            .map(|pane| pane.pane_id)
            .or_else(|| {
                self.pane_states
                    .panes()
                    .iter()
                    .find(|pane| {
                        pane_is_authoring_view(pane)
                            && (pane.workspace == Workspace::Editor
                                || pane.source_key == "manuscript-editor")
                    })
                    .map(|pane| pane.pane_id)
            });
        if let Some(target) = target {
            self.focus_manual_pane(target);
        }
    }
    pub(super) fn focus_document_buffer_pane(&mut self, buffer_id: &str) -> bool {
        let target = self
            .pane_states
            .panes()
            .iter()
            .find(|pane| {
                pane.workspace == Workspace::Editor
                    && pane.source_key == buffer_id
                    && is_editable_buffer_key(&pane.source_key)
                    && pane.proofreading.is_none()
                    && pane.spelling.is_none()
                    && pane.unicode.is_none()
                    && pane.thesaurus.is_none()
            })
            .map(|pane| pane.pane_id);
        target.is_some_and(|pane_id| self.focus_manual_pane(pane_id))
    }
    pub(super) fn focus_other_pane(&mut self) {
        if !self.focused_pane_is_editable_manuscript_buffer() {
            return;
        }
        let focused_id = self.pane_states.focused_id();
        let target_id = self
            .pane_states
            .preferred_other_pane_id
            .filter(|pane_id| *pane_id != focused_id)
            .filter(|pane_id| self.pane_states.get(*pane_id).is_some())
            .or_else(|| {
                self.pane_states
                    .panes()
                    .iter()
                    .find(|pane| pane.pane_id != focused_id)
                    .map(|pane| pane.pane_id)
            });
        if let Some(target_id) = target_id
            && self.pane_states.get(target_id).is_some()
        {
            self.focus_manual_pane(target_id);
        }
    }
    pub(super) fn sync_focused_window(&mut self, pane_id: u64) {
        let previous = self.pane_states.focused_id();
        if self.pane_states.get(pane_id).is_some() {
            if self.pane_states.focus(pane_id).is_err() {
                return;
            }
            if previous != pane_id {
                self.pane_states.preferred_other_pane_id = Some(previous);
            }
            #[cfg(test)]
            if let Some(pane) = self.pane_states.get(pane_id)
                && pane.workspace == Workspace::Editor
                && is_editable_buffer_key(&pane.source_key)
                && self.editor.get_buffer(&pane.source_key).is_some()
            {
                self.editor.activate(pane.source_key.clone());
            }
        }
    }
    pub(super) fn ensure_manual_pane_layout(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.pane_layout.is_some() {
            if !self
                .pane_states
                .layouts_reference_registered_panes(&self.pane_layout, &self.restore_pane_layout)
            {
                return Err(
                    "the active pane layout cannot be reconciled to registered panes".into(),
                );
            }
            return Ok(());
        }
        let pane_ids = self
            .pane_states
            .panes()
            .iter()
            .map(|pane| pane.pane_id)
            .collect::<Vec<_>>();
        let Some(root_pane_id) = pane_ids.first().copied() else {
            return Err("cannot build a pane layout without a registered pane".into());
        };
        let mut layout = pane_layout::PaneLayout::single(root_pane_id)?;
        for pane_id in pane_ids.iter().skip(1).copied() {
            let rect = layout
                .rectangles(root_pane_id, self.pane_bounds, 18, 6)
                .into_iter()
                .find(|(id, _)| *id == root_pane_id)
                .map(|(_, rect)| rect)
                .unwrap_or(self.pane_bounds);
            // Reconstruct retained geometry even when resize has hidden panes.
            layout.split_with_existing_id(
                root_pane_id,
                pane_layout::Orientation::Vertical,
                5_000,
                rect,
                0,
                0,
                pane_id,
            )?;
        }
        self.pane_layout = Some(layout);
        Ok(())
    }

    /// Migrate the old editor-side `Scenes` list into the shared pane system.
    /// The sidebar used to be painted beside the editor without a pane ID,
    /// independent selection state, or mouse hit target. Keep the familiar
    /// left-hand navigation, but make it the normal unified Outline view in an
    /// author-owned pane so keyboard focus and mouse focus use the same path
    /// as every other view.
    pub(super) fn ensure_editor_outline_pane(
        &mut self,
        bounds: pane_layout::PaneRect,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self
            .pane_layout
            .as_ref()
            .is_some_and(|layout| layout.pane_count() > 1)
        {
            return Ok(());
        }
        if self.pane_states.panes().len() > 1 {
            return self.ensure_manual_pane_layout();
        }
        let focused_pane_id = self.pane_states.focused_id();
        let Some(focused_pane) = self.pane_states.get(focused_pane_id) else {
            return Err("cannot add an Outline pane without a registered editor pane".into());
        };
        let root_pane_id = focused_pane.pane_id;
        let collapsed_outline_nodes = focused_pane.collapsed_outline_nodes.clone();
        let collapsed_outline_scenes = focused_pane.collapsed_outline_scenes.clone();

        let mut layout = pane_layout::PaneLayout::single(root_pane_id)?;
        // The preset tree survives narrow terminals; visible geometry collapses.
        let pane_id = self.pane_states.allocate_id()?;
        layout.split_before_focused_with_existing_id(
            focused_pane_id,
            pane_layout::Orientation::Vertical,
            3_500,
            bounds,
            0,
            0,
            pane_id,
        )?;
        if self.pane_states.get(focused_pane_id).is_none() {
            return Err("the editor pane disappeared while adding the Outline pane".into());
        }

        let selected_key = self
            .focused_scene_id()
            .map(|scene| format!("scene:{scene}"))
            .or_else(|| {
                self.focused_content_unit_id()
                    .map(|unit| format!("content-unit:{unit}"))
            });
        let selected = selected_key
            .as_deref()
            .and_then(|key| {
                let (kind, identity) = key.split_once(':')?;
                match kind {
                    "scene" => {
                        let id = identity.parse::<uuid::Uuid>().ok().map(SceneId)?;
                        outline_rows(self)
                            .iter()
                            .position(|row| *row == OutlineRow::Scene(id))
                    }
                    "content-unit" => {
                        let id = identity
                            .parse::<uuid::Uuid>()
                            .ok()
                            .map(story_core::ContentUnitId)?;
                        outline_row_for_content_unit(self, id)
                    }
                    _ => None,
                }
            })
            .unwrap_or(0);

        self.pane_states.push(PaneState {
            pane_id,
            insertion_format: pane_registry::InlineFormatState::default(),
            collapsed_outline_nodes,
            collapsed_outline_scenes,
            outline_book_collapsed: false,
            selected_card_chapter: None,
            selected_scenes: BTreeSet::new(),
            selected_structural_nodes: BTreeSet::new(),
            removed_scenes_list: false,
            removed_scenes_return: None,
            removed_content_units_list: false,
            removed_structural_nodes_list: false,
            outline_root: None,
            scene_search_ids: None,
            display: EditorDisplay::from(&self.editor_preferences),
            workspace: Workspace::Outline,
            selected,
            analytics_expanded_categories: BTreeSet::new(),
            analytics_results_focused: false,
            analytics_selected_result: None,
            custom_analytics_report: None,
            analytics_selection_snapshot: None,
            selection_key: selected_key,
            outline_detail_focused: false,
            outline_detail_field: 0,
            character_group_by: "role".into(),
            character_collapsed_groups: BTreeSet::new(),
            character_search_query: String::new(),
            character_search_restore_id: None,
            outliner_columns: OutlinerColumn::default_columns(),
            outliner_column_widths: Vec::new(),
            scene_presentation_sort: ScenePresentationSort::default(),
            outline_filter_query: None,
            source_key: format!("author-manuscript-outline:{pane_id}"),
            continuous_edit: None,
            scene_id: None,
            title: "Manuscript Outline".into(),
            content: String::new(),
            editor_viewport_width: 78,
            editor_viewport_height: 18,
            editor_screen_area: Rect::default(),
            scroll: 0,
            follow_context: false,
            shared_scene: false,
            cursor: (0, 0),
            selection_anchor: None,
            text_selection_anchor: None,
            proofreading: None,
            proofreading_highlight: None,
            spelling: None,
            unicode: None,
            thesaurus: None,
            editor_selection: None,
            narrowed_passage: None,
            extra_cursors: Vec::new(),
            ownership: PaneOwnership::Author,
            reading_document: None,
            reading_offset: 0,
            reading_focus: false,
            reading_selection_start: None,
            reading_removed_list: false,
            planning_board_id: None,
            planning_board_view: None,
            planning_board_area: None,
            planning_drag: None,
            planning_connector_source: None,
            search_hits: Vec::new(),
            search_locations: Vec::new(),
            search_result_rows: Vec::new(),
            search_location_index: 0,
            query_view: None,
            revision_diff: None,
            revision_scene: None,
            revision_index: 0,
            revision_hunk: 0,
            last_compile_diagnostic: None,
            proposal_review_active: false,
            proposal_review_rows: Vec::new(),
            proposal_review_index: 0,
            history: vec![Workspace::Editor],
            history_index: 0,
            location_history: Vec::new(),
            forward_location_history: Vec::new(),
            selected_series_root: None,
            series_reference_view: false,
            series_removed_books_view: false,
            series_references: Vec::new(),
        });
        self.pane_states.preferred_other_pane_id = Some(pane_id);
        self.pane_layout = Some(layout);
        Ok(())
    }
    pub(super) fn split_focused_window(
        &mut self,
        orientation: pane_layout::Orientation,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            return Err("finish the active writing challenge before splitting a pane".into());
        }
        if let Some(restored) = self.restore_pane_layout.take() {
            self.pane_layout = Some(restored);
            self.pane_states.restore_maximized_scroll_positions();
        }
        self.editor_focus_mode = false;
        self.ensure_manual_pane_layout()?;
        let mut layout = self.pane_layout.clone().unwrap_or_default();
        let focused = self.pane_states.focused_id();
        let bounds = layout
            .rectangles(focused, self.pane_bounds, 18, 6)
            .into_iter()
            .find(|(id, _)| *id == focused)
            .map(|(_, rect)| rect)
            .unwrap_or(self.pane_bounds);
        let new_pane_id = self.pane_states.allocate_id()?;
        layout.split_with_existing_id(focused, orientation, 5_000, bounds, 18, 6, new_pane_id)?;
        let new_id = new_pane_id;
        let focused_pane_id = self.pane_states.focused_id();
        let focused_scene = self.focused_scene_id();
        let selected_scene = selected_scene_for_workspace(self);
        let focused_selection_key = is_manuscript_outliner(self.workspace)
            .then(|| outliner_selection_key(self))
            .flatten();
        let focused_selected = self.selected;
        if let Some(pane) = self.pane_states.get_mut(focused_pane_id) {
            if let Some(scene) = focused_scene.or(selected_scene) {
                pane.scene_id = Some(scene);
            }
            if let Some(selection_key) = focused_selection_key {
                pane.selection_key = Some(selection_key);
            }
        }
        let new_pane = PaneState {
            pane_id: new_pane_id,
            insertion_format: pane_registry::InlineFormatState::default(),
            collapsed_outline_nodes: BTreeSet::new(),
            collapsed_outline_scenes: BTreeSet::new(),
            outline_book_collapsed: false,
            selected_card_chapter: None,
            selected_scenes: BTreeSet::new(),
            selected_structural_nodes: BTreeSet::new(),
            removed_scenes_list: false,
            removed_scenes_return: None,
            removed_content_units_list: false,
            removed_structural_nodes_list: false,
            outline_root: None,
            scene_search_ids: None,
            display: EditorDisplay::from(&self.editor_preferences),
            workspace: Workspace::Editor,
            selected: focused_selected,
            analytics_expanded_categories: BTreeSet::new(),
            analytics_results_focused: false,
            analytics_selected_result: None,
            custom_analytics_report: None,
            analytics_selection_snapshot: None,
            selection_key: None,
            outline_detail_focused: false,
            outline_detail_field: 0,
            character_group_by: "role".into(),
            character_collapsed_groups: BTreeSet::new(),
            character_search_query: String::new(),
            character_search_restore_id: None,
            outliner_columns: OutlinerColumn::default_columns(),
            outliner_column_widths: Vec::new(),
            scene_presentation_sort: ScenePresentationSort::default(),
            outline_filter_query: None,
            source_key: self.editor.create_scratch_buffer(),
            continuous_edit: None,
            scene_id: None,
            title: "Scratch buffer".into(),
            content: String::new(),
            editor_viewport_width: 78,
            editor_viewport_height: 18,
            editor_screen_area: Rect::default(),
            scroll: 0,
            follow_context: false,
            shared_scene: false,
            cursor: (0, 0),
            selection_anchor: None,
            text_selection_anchor: None,
            proofreading: None,
            proofreading_highlight: None,
            spelling: None,
            unicode: None,
            thesaurus: None,
            editor_selection: None,
            narrowed_passage: None,
            extra_cursors: Vec::new(),
            ownership: PaneOwnership::Author,
            reading_document: None,
            reading_offset: 0,
            reading_focus: false,
            reading_selection_start: None,
            reading_removed_list: false,
            planning_board_id: None,
            planning_board_view: None,
            planning_board_area: None,
            planning_drag: None,
            planning_connector_source: None,
            search_hits: Vec::new(),
            search_locations: Vec::new(),
            search_result_rows: Vec::new(),
            search_location_index: 0,
            query_view: None,
            revision_diff: None,
            revision_scene: None,
            revision_index: 0,
            revision_hunk: 0,
            last_compile_diagnostic: None,
            proposal_review_active: false,
            proposal_review_rows: Vec::new(),
            proposal_review_index: 0,
            history: vec![Workspace::Editor],
            history_index: 0,
            location_history: Vec::new(),
            forward_location_history: Vec::new(),
            selected_series_root: None,
            series_reference_view: false,
            series_removed_books_view: false,
            series_references: Vec::new(),
        };
        self.pane_states.push(new_pane);
        let new_number = layout.number(new_id).unwrap_or(0);
        self.pane_layout = Some(layout);
        self.sync_focused_window(focused);
        self.message = match orientation {
            pane_layout::Orientation::Vertical => {
                format!(
                    "Split side-by-side · Pane {new_number} opened with an empty scratch buffer"
                )
            }
            pane_layout::Orientation::Horizontal => {
                format!(
                    "Split top-to-bottom · Pane {new_number} opened with an empty scratch buffer"
                )
            }
        };
        self.save_session()?;
        Ok(())
    }
    pub(super) fn focus_window_next(
        &mut self,
        reverse: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Reference panes are also application panes. Promote the legacy
        // reference-only collection to the shared layout before cycling so
        // next/previous always traverses the manuscript editor as well.
        if self.pane_layout.is_none() && self.pane_states.panes().len() > 1 {
            self.ensure_manual_pane_layout()?;
        }
        if let Some(layout) = self.pane_layout.as_mut() {
            let focused = layout.focus_next(self.pane_states.focused_id(), reverse)?;
            if !self.focus_manual_pane(focused) {
                return Ok(());
            }
            self.message = "Focused previous window".into();
            if !reverse {
                self.message = "Focused next window".into();
            }
        } else {
            self.message = "No other window is open".into();
        }
        Ok(())
    }
    pub(super) fn focus_window_number(
        &mut self,
        number: u8,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.pane_layout.is_none() {
            self.ensure_manual_pane_layout()?;
        }
        let Some(layout) = self.pane_layout.as_mut() else {
            self.message = "Only pane 1 is open".into();
            return Ok(());
        };
        let focused = match layout.focus_number(number) {
            Ok(focused) => focused,
            Err(_) => {
                self.message = format!("Pane {number} is not open");
                return Ok(());
            }
        };
        if !self.focus_manual_pane(focused) {
            return Ok(());
        }
        self.message = format!("Focused pane {number}");
        Ok(())
    }
    pub(super) fn resize_focused_window(
        &mut self,
        grow: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(layout) = self.pane_layout.as_mut() else {
            return Err("split the writing view before resizing a window".into());
        };
        layout.resize_focused_parent(self.pane_states.focused_id(), grow)?;
        self.message = if grow {
            "Focused window enlarged · divider moved one step".into()
        } else {
            "Focused window reduced · divider moved one step".into()
        };
        self.save_session()?;
        Ok(())
    }
    pub(super) fn close_focused_window(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            return Err("finish the active writing challenge before closing a pane".into());
        }
        self.ensure_manual_pane_layout()?;
        let Some(mut layout) = self.pane_layout.clone() else {
            let closing = self.pane_states.focused_id();
            if self.pane_states.panes().len() <= 1 {
                self.restore_pane_layout = None;
                self.editor_focus_mode = false;
                self.switch(Workspace::Outline);
                self.message = "Outline restored as the default view".into();
                self.save_session()?;
                return Ok(());
            }
            let closes_author_origin = self
                .pane_states
                .get(closing)
                .is_some_and(|pane| matches!(pane.ownership, PaneOwnership::Author));
            let survivor = self
                .pane_states
                .preferred_other_pane_id
                .filter(|pane_id| *pane_id != closing)
                .or_else(|| {
                    self.pane_states
                        .panes()
                        .iter()
                        .find(|pane| pane.pane_id != closing)
                        .map(|pane| pane.pane_id)
                })
                .ok_or("there is no remaining window to focus")?;
            self.pane_states.remove_id(closing);
            if !self.focus_manual_pane(survivor) {
                return Err("the remaining pane could not be restored safely".into());
            }
            if closes_author_origin {
                self.retire_temporary_panes_for_origin(closing)?;
            }
            self.message = "Pane closed · remaining panes and their buffers are unchanged".into();
            self.save_session()?;
            return Ok(());
        };
        if layout.pane_count() == 1 {
            self.restore_pane_layout = None;
            self.editor_focus_mode = false;
            self.switch(Workspace::Outline);
            self.message = "Outline restored as the default view".into();
            self.save_session()?;
            return Ok(());
        }
        let closing = self.pane_states.focused_id();
        let closing_pane_id = closing;
        if self.pane_states.get(closing_pane_id).is_none() {
            return Err("the focused pane is not registered".into());
        }
        let closes_author_origin = self
            .pane_states
            .get(closing_pane_id)
            .is_some_and(|pane| matches!(pane.ownership, PaneOwnership::Author));
        let surviving_focus = layout.close(closing, self.pane_states.focused_id())?;
        self.pane_states.focus(surviving_focus)?;
        // Activate the survivor before removing the closing pane so the
        // normal focus path can checkpoint its independent cursor and view.
        if !self.focus_manual_pane(surviving_focus) {
            return Err("the remaining pane could not be restored safely".into());
        }
        self.pane_layout = Some(layout);
        self.pane_states.remove_id(closing_pane_id);
        self.sync_focused_window(surviving_focus);
        if closes_author_origin {
            self.retire_temporary_panes_for_origin(closing_pane_id)?;
        }
        self.message = "Pane closed · remaining panes and their buffers are unchanged".into();
        self.save_session()?;
        Ok(())
    }
    pub(super) fn begin_close_buffer(
        &mut self,
        close_pane: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            self.message = "Finish the active writing challenge before closing its buffer".into();
            return Ok(());
        }
        let Some(pane) = self.pane_states.get(self.pane_states.focused_id()) else {
            return Err("the focused pane is no longer registered".into());
        };
        if pane.workspace != Workspace::Editor {
            self.message = "Focus an editor buffer before closing a buffer".into();
            return Ok(());
        }
        let Some(buffer) = self.editor.get_buffer(&pane.source_key) else {
            return Err("the focused editor buffer is not loaded".into());
        };
        if buffer.dirty {
            let can_save = pane.source_key.starts_with("scene:")
                || pane.source_key.starts_with("content-unit:")
                || pane.source_key.starts_with("scratch-buffer:")
                || buffer.named_path.is_some();
            self.mode = Some(if close_pane { 'C' } else { 'B' });
            self.prompt = if can_save && close_pane {
                "Save Buffer and Close Pane (s) · Discard Buffer and Close Pane (d) · Cancel (Esc)"
                    .into()
            } else if can_save {
                "Save Buffer and Close (s) · Discard Buffer and Close (d) · Cancel (Esc)".into()
            } else if close_pane {
                "Discard Buffer and Close Pane (d) · Cancel (Esc)".into()
            } else {
                "Discard Buffer and Close (d) · Cancel (Esc)".into()
            };
            self.message =
                "This buffer has unsaved edits. Closing it affects every pane displaying it."
                    .into();
            return Ok(());
        }
        self.finish_close_buffer(close_pane, false)
    }

    pub(super) fn finish_close_buffer(
        &mut self,
        close_pane: bool,
        discard_dirty: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let focused_pane_id = self.pane_states.focused_id();
        let focused = self
            .pane_states
            .get(focused_pane_id)
            .ok_or("the focused pane is no longer registered")?;
        if focused.workspace != Workspace::Editor {
            return Err("focus an editor buffer before closing a buffer".into());
        }
        let buffer_id = focused.source_key.clone();
        let buffer = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("the focused editor buffer is not loaded")?;
        if buffer.dirty && !discard_dirty {
            return Err("save or explicitly discard this buffer before closing it".into());
        }
        let retain_scratch =
            buffer_id.starts_with("scratch-buffer:") && buffer.named_path.is_none();
        if retain_scratch {
            // The singleton Scratch document is never retired. Closing it
            // means clearing it after the existing discard confirmation,
            // while every pane sharing it keeps the same buffer identity.
            self.editor.clear_scratch_buffer(&buffer_id);
            for pane in self
                .pane_states
                .panes_mut()
                .iter_mut()
                .filter(|pane| pane.source_key == buffer_id)
            {
                pane.title = "Scratch buffer".into();
                pane.cursor = (0, 0);
                pane.scroll = 0;
                pane.editor_selection = None;
                pane.narrowed_passage = None;
                pane.extra_cursors.clear();
                pane.selection_anchor = None;
                pane.text_selection_anchor = None;
                pane.selection_key = None;
            }
            #[cfg(test)]
            self.editor.activate(buffer_id);
            self.cursor = (0, 0);
            self.scroll = 0;
            self.editor_selection = None;
            self.narrowed_passage = None;
            self.extra_cursors.clear();
            self.mode = None;
            self.prompt.clear();
            if close_pane {
                self.close_focused_window()?;
            } else {
                self.message =
                    "Scratch cleared · the shared Scratch buffer remains available".into();
                self.save_session()?;
            }
            return Ok(());
        }
        let affected_panes = self
            .pane_states
            .panes()
            .iter()
            .filter(|pane| pane.source_key == buffer_id)
            .map(|pane| (pane.pane_id, pane.workspace))
            .collect::<Vec<_>>();
        if affected_panes.is_empty()
            || affected_panes
                .iter()
                .any(|(_, workspace)| *workspace != Workspace::Editor)
        {
            return Err("the buffer is also attached to a non-editor view".into());
        }

        let mut focused_scratch = None;
        for (pane_id, _) in affected_panes {
            let scratch_id = self.editor.create_scratch_buffer();
            let pane = self
                .pane_states
                .get_mut(pane_id)
                .ok_or("a pane displaying the buffer is no longer registered")?;
            pane.workspace = Workspace::Editor;
            pane.source_key = scratch_id.clone();
            pane.scene_id = None;
            pane.title = "Scratch buffer".into();
            pane.content.clear();
            pane.shared_scene = false;
            pane.ownership = PaneOwnership::Author;
            pane.cursor = (0, 0);
            pane.scroll = 0;
            pane.editor_selection = None;
            pane.narrowed_passage = None;
            pane.extra_cursors.clear();
            pane.selection_anchor = None;
            pane.text_selection_anchor = None;
            pane.selection_key = None;
            if pane_id == focused_pane_id {
                focused_scratch = Some(scratch_id);
            }
        }

        let focused_scratch = focused_scratch.ok_or("the focused buffer pane was not replaced")?;
        self.editor.ensure_buffer(focused_scratch.clone());
        #[cfg(test)]
        self.editor.activate(focused_scratch);
        self.editor
            .remove_buffer(&buffer_id)
            .ok_or("the buffer could not be retired after its panes switched to scratch buffers")?;
        self.set_focused_assembly_draft_identity(None);
        self.cursor = (0, 0);
        self.scroll = 0;
        self.editor_selection = None;
        self.narrowed_passage = None;
        self.extra_cursors.clear();
        self.mode = None;
        self.prompt.clear();
        if close_pane {
            self.close_focused_window()?;
        } else {
            self.message = "Buffer closed · its panes now show independent scratch buffers".into();
            self.save_session()?;
        }
        Ok(())
    }

    pub(super) fn keep_only_focused_window(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(layout) = self.pane_layout.as_mut() else {
            self.message = "The current view is already the only window".into();
            return Ok(());
        };
        let focused = self.pane_states.focused_id();
        layout.only_focused(focused)?;
        self.sync_focused_window(focused);
        self.message = "Single view · other documents remain open".into();
        self.save_session()?;
        Ok(())
    }
    pub(super) fn toggle_focused_window_maximize(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.restore_pane_layout.is_some() || self.editor_focus_mode {
            if let Some(layout) = self.restore_pane_layout.take() {
                self.pane_layout = Some(layout);
                self.pane_states.restore_maximized_scroll_positions();
                self.focus_manual_pane(self.pane_states.focused_id());
            }
            self.editor_focus_mode = false;
            self.message = "Window layout restored".into();
        } else if let Some(layout) = self.pane_layout.as_mut() {
            self.pane_states.capture_maximized_scroll_positions();
            self.restore_pane_layout = Some(layout.clone());
            layout.only_focused(self.pane_states.focused_id())?;
            self.editor_focus_mode = true;
            self.message =
                "Focused window maximized · Restore Windows returns to the exact split tree".into();
        } else {
            self.editor_focus_mode = true;
            self.message =
                "Focused window maximized · Restore Windows returns to the previous view".into();
        }
        self.save_session()?;
        Ok(())
    }
    pub(super) fn focused_pane_shares_open_scene(&self) -> bool {
        self.focused_registered_pane().is_some_and(|pane| {
            pane.scene_id.is_some()
                && pane.scene_id == self.focused_scene_id()
                && self.editor.get_buffer(&pane.source_key).is_some()
        })
    }
    pub(super) fn focused_pane_is_manuscript_editor(&self) -> bool {
        self.focused_pane_is_editable_manuscript_buffer()
    }
    #[cfg(test)]
    pub(super) fn toggle_reference_focus(&mut self) {
        if let Some(layout) = self.pane_layout.as_ref() {
            let panes = layout.panes();
            if panes.len() > 1 {
                let current = self.pane_states.focused_id();
                let index = panes.iter().position(|id| *id == current).unwrap_or(0);
                if !self.focus_manual_pane(panes[(index + 1) % panes.len()]) {
                    return;
                }
                self.record_tutorial_action("reference-focus");
                return;
            }
        }
        self.cycle_reference(true);
        self.record_tutorial_action("reference-focus");
    }
    pub(super) fn restore_outliner_selection_key(&mut self, key: Option<&str>) {
        let Some(key) = key else { return };
        let Some((kind, identity)) = key.split_once(':') else {
            return;
        };
        if self.workspace == Workspace::Outline {
            let rows = outline_rows(self);
            let row = match kind {
                "section" | "chapter" => identity
                    .parse::<uuid::Uuid>()
                    .ok()
                    .map(story_core::NodeId)
                    .and_then(|id| {
                        rows.iter().position(|row| match row {
                            OutlineRow::Section { id: row_id, .. }
                            | OutlineRow::Chapter { id: row_id, .. } => *row_id == id,
                            _ => false,
                        })
                    }),
                "scene" => identity
                    .parse::<uuid::Uuid>()
                    .ok()
                    .map(SceneId)
                    .and_then(|id| rows.iter().position(|row| *row == OutlineRow::Scene(id))),
                "content-unit" => identity
                    .parse::<uuid::Uuid>()
                    .ok()
                    .map(story_core::ContentUnitId)
                    .and_then(|id| outline_row_for_content_unit(self, id)),
                _ => None,
            };
            if let Some(row) = row {
                self.selected = row;
            }
        } else if self.workspace == Workspace::Cards {
            if let Some((node_id, included)) = parse_card_chapter_selection_key(key) {
                if self.app.list_structural_nodes().is_ok_and(|nodes| {
                    nodes
                        .iter()
                        .any(|node| node.id == node_id && node.kind == "chapter")
                }) {
                    self.selected_card_chapter = Some((node_id, included));
                }
            } else if kind == "scene"
                && let Ok(id) = identity.parse::<uuid::Uuid>()
                && let Some(index) = scene_card_ids(self)
                    .iter()
                    .position(|scene| *scene == SceneId(id))
            {
                self.selected = index;
                self.selected_card_chapter = None;
            }
        }
    }
    pub(super) fn focus_manual_pane(&mut self, pane_id: u64) -> bool {
        if self.pane_layout.is_none() && self.ensure_manual_pane_layout().is_err() {
            return false;
        }
        if !self
            .pane_states
            .layouts_reference_registered_panes(&self.pane_layout, &self.restore_pane_layout)
        {
            return self.reject_pane_focus(
                "invalid-pane-layout-identity",
                "This pane arrangement could not be safely reconciled; restore the workspace",
            );
        }
        let previous_pane = self.focused_pane_id();
        let Some(previous_workspace) = self
            .pane_states
            .get(previous_pane)
            .map(|pane| pane.workspace)
        else {
            return self.reject_pane_focus(
                "focused-pane-unavailable",
                "The focused pane is unavailable; reopen its view",
            );
        };
        let target = self
            .pane_states
            .get(pane_id)
            .map(|pane| (pane.workspace, pane.source_key.clone()));
        let Some((target_workspace, target_source)) = target else {
            return self.reject_pane_focus(
                "pane-unavailable",
                "This pane is unavailable; reopen its view",
            );
        };
        if target_workspace == Workspace::Editor
            && is_editable_buffer_key(&target_source)
            && self.editor.get_buffer(&target_source).is_none()
        {
            return self.reject_pane_focus(
                "document-buffer-unavailable",
                "This document is unavailable; open it again or recover it",
            );
        }
        if self.active_challenge.is_some() && previous_pane != pane_id {
            return self.reject_pane_focus(
                "writing-challenge-active",
                "Finish the active writing challenge before changing panes",
            );
        }
        if let Some(layout) = self.pane_layout.as_ref()
            && layout.validate_focus(pane_id).is_err()
        {
            return self.reject_pane_focus(
                "pane-not-in-layout",
                "This pane is not in the current layout; restore its workspace",
            );
        }
        if previous_pane != pane_id {
            let selection_key =
                is_manuscript_outliner(previous_workspace).then(|| outliner_selection_key(self));
            if is_manuscript_outliner(previous_workspace)
                && let Some(pane) = self.pane_states.get_mut(previous_pane)
            {
                // The selected outline identity is a pane-local navigation
                // bookmark. Text, cursor, selection, and scroll already live
                // on their owning pane and are never checkpointed on focus.
                pane.selection_key = selection_key.flatten();
            }
        }
        self.sync_focused_window(pane_id);
        // Keyboard dispatch and the focused workspace renderer follow the
        // registered pane. A focus change must not leave application-wide
        // handlers attached to the workspace that happened to be active
        // before the click or pane-prefix command.
        self.workspace = target_workspace;
        if let Some((selected, scroll, cursor, selection, narrowed, extra_cursors)) =
            self.pane_states.get(pane_id).map(|pane| {
                (
                    pane.selected,
                    pane.scroll,
                    pane.cursor,
                    pane.editor_selection,
                    pane.narrowed_passage,
                    pane.extra_cursors.clone(),
                )
            })
        {
            self.selected = selected;
            self.scroll = scroll;
            if target_workspace == Workspace::Editor {
                self.cursor = cursor;
                self.editor_selection = selection;
                self.narrowed_passage = narrowed;
                self.extra_cursors = extra_cursors;
            }
        }
        let invalid_target_view = if target_workspace == Workspace::Editor
            && is_editable_buffer_key(&target_source)
        {
            self.pane_states
                .get(pane_id)
                .zip(self.editor.get_buffer(&target_source))
                .is_some_and(|(pane, buffer)| {
                    let lines = buffer.lines();
                    let valid_position = |(row, column): (usize, usize)| {
                        lines
                            .get(row)
                            .is_some_and(|line| column <= grapheme_count(line))
                    };
                    let invalid_narrowing = pane.narrowed_passage.is_some_and(|(start, end)| {
                        let text = lines.join("\n");
                        start > end
                            || end > text.len()
                            || !text.is_char_boundary(start)
                            || !text.is_char_boundary(end)
                    });
                    !valid_position(pane.cursor)
                        || pane
                            .editor_selection
                            .is_some_and(|pos| !valid_position(pos))
                        || pane.extra_cursors.iter().any(|pos| !valid_position(*pos))
                        || invalid_narrowing
                })
        } else {
            false
        };
        if invalid_target_view {
            self.clamp_focused_editor_view_after_text_change(&target_source);
        }
        let focused_pane = self.pane_states.get(self.pane_states.focused_id());
        let target_selection_key = focused_pane.and_then(|pane| pane.selection_key.clone());
        self.restore_outliner_selection_key(target_selection_key.as_deref());
        if target_workspace == Workspace::Editor
            && let Err(error) = self.refresh_following_scene_cards()
        {
            self.message = format!("Linked references could not follow this scene: {error}");
        }
        true
    }
    pub(super) fn reject_pane_focus(
        &mut self,
        reason: &'static str,
        message: &'static str,
    ) -> bool {
        diagnostics::rejected(reason);
        diagnostics::lifecycle("pane-focus-rejected", reason);
        self.message = message.into();
        false
    }
    pub(super) fn cycle_reference(&mut self, forward: bool) {
        if self.pane_states.panes().len() < 2 {
            return;
        }
        if let Some(layout) = self.pane_layout.as_ref()
            && layout.pane_count() > 1
            && let Ok(pane_id) = layout.focus_next(self.pane_states.focused_id(), !forward)
        {
            self.focus_manual_pane(pane_id);
            return;
        }
        let ids = self
            .pane_states
            .panes()
            .iter()
            .map(|pane| pane.pane_id)
            .collect::<Vec<_>>();
        let index = ids
            .iter()
            .position(|id| *id == self.pane_states.focused_id())
            .unwrap_or(0);
        let next = if forward {
            (index + 1) % ids.len()
        } else {
            (index + ids.len() - 1) % ids.len()
        };
        self.focus_manual_pane(ids[next]);
    }
    pub(super) fn move_focused_pane_order(
        &mut self,
        later: bool,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        self.ensure_manual_pane_layout()?;
        let focused_id = self
            .focused_registered_pane()
            .map(|pane| pane.pane_id)
            .ok_or("the focused pane is not registered")?;
        let layout = self
            .pane_layout
            .as_mut()
            .ok_or("the workspace has no pane layout")?;
        let pane_ids = layout.panes();
        let index = pane_ids
            .iter()
            .position(|id| *id == focused_id)
            .ok_or("the focused pane is not in the visible layout")?;
        if (later && index + 1 >= pane_ids.len()) || (!later && index == 0) {
            return Ok(false);
        }
        let target = if later { index + 1 } else { index - 1 };
        layout.swap_positions(focused_id, pane_ids[target])?;
        Ok(true)
    }
    pub(super) fn follow_active_scene_card(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let scene = self
            .focused_scene_id()
            .or(self.active_scene())
            .ok_or("select or open a scene in the Outline first")?;
        let row = self.app.get_scene(scene)?;
        self.open_temporary_activity_buffer(
            "scene-card",
            format!("scene-card:{scene}"),
            Some(scene),
            row.scene.title.clone(),
            format_scene_card(&self.app, &row),
        );
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.follow_context = true;
        }
        self.focus_other_pane();
        Ok(())
    }
    pub(super) fn refresh_following_scene_cards(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(scene) = self.focused_scene_id() else {
            return Ok(());
        };
        let pane_ids = self
            .pane_states
            .panes()
            .iter()
            .filter(|pane| pane.follow_context)
            .map(|pane| pane.pane_id)
            .collect::<Vec<_>>();
        if pane_ids.is_empty() {
            return Ok(());
        }
        let row = self.app.get_scene(scene)?;
        let character_reference = character_reference_text(&self.app, Some(scene));
        let scene_metadata_row = outline_rows(self)
            .iter()
            .position(|row| *row == OutlineRow::Scene(scene));
        for pane_id in pane_ids {
            let pane = self
                .pane_states
                .get_mut(pane_id)
                .ok_or("following pane disappeared during scene-card refresh")?;
            pane.scene_id = Some(scene);
            if pane.workspace == Workspace::CharacterReference {
                pane.title = "Character Reference · linked scene".into();
                pane.content = character_reference.clone();
            } else if pane.source_key == "workspace:scene-metadata-linked" {
                pane.title = "Scene Metadata · linked scene".into();
                if let Some(selected) = scene_metadata_row {
                    pane.selected = selected;
                    pane.selection_key = Some(format!("scene:{scene}"));
                    pane.scroll = selected;
                }
                pane.collapsed_outline_nodes.clear();
            } else {
                pane.source_key = format!("scene-card:{scene}");
                pane.title = row.scene.title.clone();
                pane.content = format_scene_card(&self.app, &row);
            }
            pane.scroll = pane
                .scroll
                .min(pane.content.lines().count().saturating_sub(1));
        }
        Ok(())
    }
    pub(super) fn open_character_reference(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let author_pane = self.pane_states.focused_id();
        let scene = self
            .focused_scene_id()
            .or_else(|| self.active_scene())
            .or_else(|| self.scene_id_for_pane(author_pane));
        let manuscript_pane = self
            .contextual_editor_pane_id(scene)
            .ok_or("Open a manuscript in a pane before opening Character Reference")?;
        let scene = scene.or_else(|| self.scene_id_for_pane(manuscript_pane));
        self.focus_manual_pane(manuscript_pane);
        let key = "character-reference:linked".to_owned();
        self.open_reference_buffer(
            key.clone(),
            scene,
            "Character Reference".into(),
            character_reference_text(&self.app, scene),
        );
        let reference_id = self
            .pane_states
            .panes()
            .iter()
            .find(|pane| pane.source_key == key)
            .map(|pane| pane.pane_id)
            .ok_or("character reference pane was not registered")?;
        if let Some(reference) = self.pane_states.get_mut(reference_id) {
            reference.workspace = Workspace::CharacterReference;
            reference.source_key = "workspace:character-reference".into();
            reference.follow_context = true;
            reference.title = "Character Reference · linked scene".into();
            reference.scene_id = scene;
        }
        if self.pane_states.get(author_pane).is_some() {
            self.focus_manual_pane(author_pane);
        }
        self.message = "Character Reference opened beside the manuscript · follows the active scene · focus remains in the manuscript".into();
        self.save_session()?;
        Ok(())
    }
    pub(super) fn open_scene_metadata_pane(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let author_pane = self.pane_states.focused_id();
        let manuscript_scene = self
            .focused_scene_id()
            .or_else(|| self.active_scene())
            .or_else(|| self.scene_id_for_pane(author_pane))
            .or_else(|| {
                self.contextual_editor_pane_id(None)
                    .and_then(|pane_id| self.scene_id_for_pane(pane_id))
            })
            .ok_or("Open a manuscript scene before opening Scene Metadata")?;
        let pane_id = author_pane;
        if let Some(pane) = self.pane_states.get_mut(pane_id) {
            pane.scene_id = Some(manuscript_scene);
        }
        self.switch_view_in_focused_window(Workspace::Outline)?;
        if let Some(pane) = self.pane_states.get_mut(pane_id) {
            // The linked inspector must reveal its target even when the
            // author's Outline pane has collapsed an ancestor.
            pane.collapsed_outline_nodes.clear();
            pane.collapsed_outline_scenes.clear();
        }
        outline_cache::clear();
        let rows = self
            .pane_states
            .get(pane_id)
            .map(|pane| outline_rows_for_pane(self, pane))
            .unwrap_or_default();
        let selected = rows
            .iter()
            .position(|row| *row == OutlineRow::Scene(manuscript_scene))
            .ok_or("the current manuscript scene is not available in the Outline")?;
        let pane = self
            .pane_states
            .get_mut(pane_id)
            .ok_or("the focused pane is no longer registered")?;
        pane.workspace = Workspace::Outline;
        pane.source_key = "workspace:scene-metadata-linked".into();
        pane.title = "Scene Metadata".into();
        pane.scene_id = Some(manuscript_scene);
        pane.selected = selected;
        pane.selection_key = Some(format!("scene:{manuscript_scene}"));
        pane.follow_context = true;
        pane.shared_scene = false;
        pane.outline_detail_focused = false;
        pane.outline_detail_field = 0;
        pane.collapsed_outline_nodes.clear();
        pane.scroll = selected;
        self.selected = selected;
        self.message = "Scene Metadata opened in this pane · follows the focused manuscript scene · Tab focuses fields · Pin Reference keeps this scene".into();
        self.save_session()?;
        Ok(())
    }
    pub(super) fn open_reference_buffer(
        &mut self,
        source_key: String,
        scene_id: Option<SceneId>,
        title: String,
        content: String,
    ) {
        self.open_pane_buffer(
            source_key,
            scene_id,
            title,
            content,
            PaneOwnership::Author,
            false,
        );
    }

    pub(super) fn open_temporary_activity_buffer(
        &mut self,
        activity_id: &str,
        source_key: String,
        scene_id: Option<SceneId>,
        title: String,
        content: String,
    ) {
        // When one temporary activity replaces another (for example Spell
        // Check followed by Grammar Check), retain the original author pane as
        // the lifecycle owner. Otherwise the currently focused author pane is
        // the origin. A focus change alone never changes this association.
        let focused_id = self.pane_states.focused_id();
        let origin_pane_id = self
            .pane_states
            .get(focused_id)
            .and_then(|pane| match &pane.ownership {
                PaneOwnership::ApplicationTemporary {
                    origin_pane_id: Some(origin),
                    ..
                } => Some(*origin),
                PaneOwnership::Author | PaneOwnership::ApplicationTemporary { .. } => None,
            })
            .unwrap_or(focused_id);
        self.open_pane_buffer(
            source_key,
            scene_id,
            title,
            content,
            PaneOwnership::ApplicationTemporary {
                activity_id: activity_id.to_owned(),
                origin_pane_id: Some(origin_pane_id),
            },
            false,
        );
    }

    pub(super) fn open_pane_buffer(
        &mut self,
        source_key: String,
        scene_id: Option<SceneId>,
        title: String,
        content: String,
        ownership: PaneOwnership,
        reuse_focused_author_pane: bool,
    ) {
        let content = if source_key.starts_with("external-text:")
            || is_editable_buffer_key(&source_key)
        {
            if source_key.starts_with("external-text:")
                || self.editor.get_buffer(&source_key).is_none()
            {
                self.editor.seed_loaded_buffer(
                    source_key.clone(),
                    if source_key.starts_with("scene:") || source_key.starts_with("content-unit:") {
                        manuscript_editor_lines(&content)
                    } else {
                        content.split('\n').map(str::to_owned).collect()
                    },
                );
                if source_key.starts_with("scene:") || source_key.starts_with("content-unit:") {
                    self.editor
                        .get_buffer_mut(&source_key)
                        .expect("explicitly opened buffer was initialized")
                        .saved_hash = story_storage::sha256_bytes(content.as_bytes());
                }
            }
            String::new()
        } else {
            content
        };
        let activity_id = match &ownership {
            PaneOwnership::Author => None,
            PaneOwnership::ApplicationTemporary { activity_id, .. } => Some(activity_id.as_str()),
        };
        if self.pane_layout.is_none()
            && let Err(error) = self.ensure_manual_pane_layout()
        {
            self.message = error.to_string();
            return;
        }
        if !self
            .pane_states
            .layouts_reference_registered_panes(&self.pane_layout, &self.restore_pane_layout)
        {
            self.message =
                "This pane arrangement could not be safely reconciled; restore the workspace"
                    .into();
            return;
        }
        if activity_id.is_some()
            && let Err(error) = self.retire_temporary_panes_except(activity_id)
        {
            self.message = error.to_string();
            return;
        }
        self.editor_focus_mode = false;
        let shared_scene = scene_id.is_some()
            && scene_id == self.focused_scene_id()
            && !source_key.starts_with("scene-card:");
        let focused_pane_id = self.pane_states.focused_id();
        let matching_pane_ids = self
            .pane_states
            .panes()
            .iter()
            .filter(|pane| match &ownership {
                PaneOwnership::Author => pane.source_key == source_key,
                PaneOwnership::ApplicationTemporary { activity_id, .. } => matches!(
                    &pane.ownership,
                    PaneOwnership::ApplicationTemporary { activity_id: existing, .. }
                        if existing == activity_id
                ),
            })
            .map(|pane| pane.pane_id)
            .collect::<Vec<_>>();
        let existing_pane_id = match &ownership {
            // Opening an external text file is an explicit buffer switch in
            // the focused pane. If another pane already displays the same
            // document, both panes may share its DocumentBuffer; do not steal
            // focus from the selected pane or create another pane.
            PaneOwnership::Author if reuse_focused_author_pane => None,
            PaneOwnership::Author
                if matching_pane_ids.len() > 1 && matching_pane_ids.contains(&focused_pane_id) =>
            {
                Some(focused_pane_id)
            }
            PaneOwnership::Author => matching_pane_ids
                .iter()
                .copied()
                .find(|pane_id| *pane_id != focused_pane_id),
            PaneOwnership::ApplicationTemporary { .. } => matching_pane_ids.first().copied(),
        };
        if existing_pane_id.is_none()
            && self.pane_layout.is_some()
            && let focused = self.pane_states.focused_id()
            && self.pane_states.get(focused).is_some_and(|pane| {
                matches!(pane.ownership, PaneOwnership::ApplicationTemporary { .. })
                    || (reuse_focused_author_pane
                        && matches!(pane.ownership, PaneOwnership::Author))
            })
        {
            let cursor = if shared_scene { self.cursor } else { (0, 0) };
            let selected = self.selected;
            if let Some(pane) = self.pane_states.get_mut(focused) {
                let focused_pane_id = pane.pane_id;
                let display = pane.display;
                let collapsed_outline_nodes = pane.collapsed_outline_nodes.clone();
                let collapsed_outline_scenes = pane.collapsed_outline_scenes.clone();
                let selected_card_chapter = pane.selected_card_chapter;
                let analytics_expanded_categories = pane.analytics_expanded_categories.clone();
                let selected_scenes = std::mem::take(&mut pane.selected_scenes);
                let selected_structural_nodes = std::mem::take(&mut pane.selected_structural_nodes);
                let removed_scenes_list = pane.removed_scenes_list;
                let removed_scenes_return = pane.removed_scenes_return;
                let removed_content_units_list = pane.removed_content_units_list;
                let removed_structural_nodes_list = pane.removed_structural_nodes_list;
                let outline_root = pane.outline_root;
                let outline_book_collapsed = pane.outline_book_collapsed;
                let scene_search_ids = pane.scene_search_ids.take();
                *pane = PaneState {
                    pane_id: focused,
                    insertion_format: pane.insertion_format,
                    collapsed_outline_nodes,
                    collapsed_outline_scenes,
                    outline_book_collapsed,
                    selected_card_chapter,
                    selected_scenes,
                    selected_structural_nodes,
                    removed_scenes_list,
                    removed_scenes_return,
                    removed_content_units_list,
                    removed_structural_nodes_list,
                    outline_root,
                    scene_search_ids,
                    display,
                    workspace: Workspace::Editor,
                    selected,
                    analytics_expanded_categories,
                    analytics_results_focused: false,
                    analytics_selected_result: None,
                    custom_analytics_report: None,
                    analytics_selection_snapshot: None,
                    selection_key: None,
                    outline_detail_focused: false,
                    outline_detail_field: 0,
                    character_group_by: "role".into(),
                    character_collapsed_groups: BTreeSet::new(),
                    character_search_query: String::new(),
                    character_search_restore_id: None,
                    outliner_columns: OutlinerColumn::default_columns(),
                    outliner_column_widths: Vec::new(),
                    scene_presentation_sort: ScenePresentationSort::default(),
                    outline_filter_query: None,
                    source_key: source_key.clone(),
                    continuous_edit: None,
                    scene_id,
                    title,
                    content,
                    editor_viewport_width: 78,
                    editor_viewport_height: 18,
                    editor_screen_area: Rect::default(),
                    scroll: 0,
                    follow_context: false,
                    shared_scene,
                    cursor,
                    selection_anchor: None,
                    text_selection_anchor: None,
                    proofreading: None,
                    proofreading_highlight: None,
                    spelling: None,
                    unicode: None,
                    thesaurus: None,
                    editor_selection: None,
                    narrowed_passage: None,
                    extra_cursors: Vec::new(),
                    ownership: ownership.clone(),
                    reading_document: None,
                    reading_offset: 0,
                    reading_focus: false,
                    reading_selection_start: None,
                    reading_removed_list: false,
                    planning_board_id: None,
                    planning_board_view: None,
                    planning_board_area: None,
                    planning_drag: None,
                    planning_connector_source: None,
                    search_hits: Vec::new(),
                    search_locations: Vec::new(),
                    search_result_rows: Vec::new(),
                    search_location_index: 0,
                    query_view: None,
                    revision_diff: None,
                    revision_scene: None,
                    revision_index: 0,
                    revision_hunk: 0,
                    last_compile_diagnostic: None,
                    proposal_review_active: false,
                    proposal_review_rows: Vec::new(),
                    proposal_review_index: 0,
                    history: vec![Workspace::Editor],
                    history_index: 0,
                    location_history: Vec::new(),
                    forward_location_history: Vec::new(),
                    selected_series_root: None,
                    series_reference_view: false,
                    series_removed_books_view: false,
                    series_references: Vec::new(),
                };
                self.focus_manual_pane(focused_pane_id);
                if let Err(error) = self.save_session() {
                    self.message =
                        format!("View opened, but session state could not be saved: {error}");
                }
                return;
            }
        }
        let new_pane_id = if existing_pane_id.is_none() {
            match self.pane_states.allocate_id() {
                Ok(id) => Some(id),
                Err(error) => {
                    self.message = format!("Could not open view: {error}");
                    return;
                }
            }
        } else {
            None
        };
        let selected = self.selected;
        if self.pane_layout.is_some() && existing_pane_id.is_none() {
            let pane_id = new_pane_id.expect("a new pane identity was allocated");
            match self.add_reference_window_to_layout(pane_id) {
                Ok(()) => {}
                Err(error) => {
                    self.message = format!("Could not open view: {error}");
                    return;
                }
            }
        }
        if let Some(pane_id) = existing_pane_id {
            let Some(existing) = self.pane_states.get(pane_id) else {
                return;
            };
            if matches!(existing.ownership, PaneOwnership::Author) {
                self.focus_manual_pane(pane_id);
                return;
            }
            let scroll = existing.scroll;
            let display = existing.display;
            let collapsed_outline_nodes = existing.collapsed_outline_nodes.clone();
            let collapsed_outline_scenes = existing.collapsed_outline_scenes.clone();
            let outline_book_collapsed = existing.outline_book_collapsed;
            let selected_card_chapter = existing.selected_card_chapter;
            let analytics_expanded_categories = existing.analytics_expanded_categories.clone();
            let selected_scenes = existing.selected_scenes.clone();
            let selected_structural_nodes = existing.selected_structural_nodes.clone();
            let removed_scenes_list = existing.removed_scenes_list;
            let removed_scenes_return = existing.removed_scenes_return;
            let removed_content_units_list = existing.removed_content_units_list;
            let removed_structural_nodes_list = existing.removed_structural_nodes_list;
            let outline_root = existing.outline_root;
            let scene_search_ids = existing.scene_search_ids.clone();
            let cursor = if shared_scene {
                self.cursor
            } else {
                existing.cursor
            };
            if let Some(existing) = self.pane_states.get_mut(pane_id) {
                *existing = PaneState {
                    pane_id,
                    insertion_format: existing.insertion_format,
                    collapsed_outline_nodes,
                    collapsed_outline_scenes,
                    outline_book_collapsed,
                    selected_card_chapter,
                    selected_scenes,
                    selected_structural_nodes,
                    removed_scenes_list,
                    removed_scenes_return,
                    removed_content_units_list,
                    removed_structural_nodes_list,
                    outline_root,
                    scene_search_ids,
                    display,
                    workspace: Workspace::Editor,
                    selected,
                    analytics_expanded_categories,
                    analytics_results_focused: false,
                    analytics_selected_result: None,
                    custom_analytics_report: None,
                    analytics_selection_snapshot: None,
                    selection_key: None,
                    outline_detail_focused: false,
                    outline_detail_field: 0,
                    character_group_by: "role".into(),
                    character_collapsed_groups: BTreeSet::new(),
                    character_search_query: String::new(),
                    character_search_restore_id: None,
                    outliner_columns: OutlinerColumn::default_columns(),
                    outliner_column_widths: Vec::new(),
                    scene_presentation_sort: ScenePresentationSort::default(),
                    outline_filter_query: None,
                    source_key: source_key.clone(),
                    continuous_edit: None,
                    scene_id,
                    title,
                    content,
                    editor_viewport_width: 78,
                    editor_viewport_height: 18,
                    editor_screen_area: Rect::default(),
                    scroll,
                    follow_context: false,
                    shared_scene,
                    cursor,
                    selection_anchor: None,
                    text_selection_anchor: None,
                    proofreading: None,
                    proofreading_highlight: None,
                    spelling: None,
                    unicode: None,
                    thesaurus: None,
                    editor_selection: None,
                    narrowed_passage: None,
                    extra_cursors: Vec::new(),
                    ownership: ownership.clone(),
                    reading_document: None,
                    reading_offset: 0,
                    reading_focus: false,
                    reading_selection_start: None,
                    reading_removed_list: false,
                    planning_board_id: None,
                    planning_board_view: None,
                    planning_board_area: None,
                    planning_drag: None,
                    planning_connector_source: None,
                    search_hits: Vec::new(),
                    search_locations: Vec::new(),
                    search_result_rows: Vec::new(),
                    search_location_index: 0,
                    query_view: None,
                    revision_diff: None,
                    revision_scene: None,
                    revision_index: 0,
                    revision_hunk: 0,
                    last_compile_diagnostic: None,
                    proposal_review_active: false,
                    proposal_review_rows: Vec::new(),
                    proposal_review_index: 0,
                    history: vec![Workspace::Editor],
                    history_index: 0,
                    location_history: Vec::new(),
                    forward_location_history: Vec::new(),
                    selected_series_root: None,
                    series_reference_view: false,
                    series_removed_books_view: false,
                    series_references: Vec::new(),
                };
            }
            if self
                .pane_states
                .panes()
                .first()
                .is_some_and(|root| root.pane_id != pane_id)
            {
                self.pane_states.preferred_other_pane_id = Some(pane_id);
            }
        } else {
            let pane_id = new_pane_id.expect("a new view has an allocated stable pane identity");
            self.pane_states.push(PaneState {
                pane_id,
                insertion_format: pane_registry::InlineFormatState::default(),
                collapsed_outline_nodes: BTreeSet::new(),
                collapsed_outline_scenes: BTreeSet::new(),
                outline_book_collapsed: false,
                selected_card_chapter: None,
                selected_scenes: BTreeSet::new(),
                selected_structural_nodes: BTreeSet::new(),
                removed_scenes_list: false,
                removed_scenes_return: None,
                removed_content_units_list: false,
                removed_structural_nodes_list: false,
                outline_root: None,
                scene_search_ids: None,
                display: EditorDisplay::from(&self.editor_preferences),
                workspace: Workspace::Editor,
                selected: self.selected,
                analytics_expanded_categories: BTreeSet::new(),
                analytics_results_focused: false,
                analytics_selected_result: None,
                custom_analytics_report: None,
                analytics_selection_snapshot: None,
                selection_key: None,
                outline_detail_focused: false,
                outline_detail_field: 0,
                character_group_by: "role".into(),
                character_collapsed_groups: BTreeSet::new(),
                character_search_query: String::new(),
                character_search_restore_id: None,
                outliner_columns: OutlinerColumn::default_columns(),
                outliner_column_widths: Vec::new(),
                scene_presentation_sort: ScenePresentationSort::default(),
                outline_filter_query: None,
                source_key: source_key.clone(),
                continuous_edit: None,
                scene_id,
                title,
                content,
                editor_viewport_width: 78,
                editor_viewport_height: 18,
                editor_screen_area: Rect::default(),
                scroll: 0,
                follow_context: false,
                shared_scene,
                cursor: if shared_scene { self.cursor } else { (0, 0) },
                selection_anchor: None,
                text_selection_anchor: None,
                proofreading: None,
                proofreading_highlight: None,
                spelling: None,
                unicode: None,
                thesaurus: None,
                editor_selection: None,
                narrowed_passage: None,
                extra_cursors: Vec::new(),
                ownership: ownership.clone(),
                reading_document: None,
                reading_offset: 0,
                reading_focus: false,
                reading_selection_start: None,
                reading_removed_list: false,
                planning_board_id: None,
                planning_board_view: None,
                planning_board_area: None,
                planning_drag: None,
                planning_connector_source: None,
                search_hits: Vec::new(),
                search_locations: Vec::new(),
                search_result_rows: Vec::new(),
                search_location_index: 0,
                query_view: None,
                revision_diff: None,
                revision_scene: None,
                revision_index: 0,
                revision_hunk: 0,
                last_compile_diagnostic: None,
                proposal_review_active: false,
                proposal_review_rows: Vec::new(),
                proposal_review_index: 0,
                history: vec![Workspace::Editor],
                history_index: 0,
                location_history: Vec::new(),
                forward_location_history: Vec::new(),
                selected_series_root: None,
                series_reference_view: false,
                series_removed_books_view: false,
                series_references: Vec::new(),
            });
            self.pane_states.preferred_other_pane_id = Some(pane_id);
        }
        if let Some(focus_pane_id) = existing_pane_id.or(new_pane_id) {
            self.focus_manual_pane(focus_pane_id);
            if let Err(error) = self.save_session() {
                self.message =
                    format!("View opened, but session state could not be saved: {error}");
            }
        }
    }
    pub(super) fn add_reference_window_to_layout(
        &mut self,
        pane_id: u64,
    ) -> Result<(), pane_layout::LayoutError> {
        let bounds = self.pane_bounds;
        let focused = self.pane_states.focused_id();
        let mut layout = self
            .pane_layout
            .clone()
            .ok_or(pane_layout::LayoutError::UnknownPane)?;
        let rect = layout
            .rectangles(focused, bounds, 18, 6)
            .into_iter()
            .find(|(id, _)| *id == focused)
            .map(|(_, rect)| rect)
            .ok_or(pane_layout::LayoutError::UnknownPane)?;
        layout.split_with_existing_id(
            focused,
            pane_layout::Orientation::Vertical,
            5_000,
            rect,
            18,
            6,
            pane_id,
        )?;

        // A maximised workspace keeps its full layout as a restoration tree.
        // Any activity pane added to the visible reduced tree must also be
        // present in that saved tree; otherwise pane identity validation
        // rejects focus and Escape cannot restore/close the activity safely.
        let restore = if let Some(mut restore) = self.restore_pane_layout.clone() {
            let rect = restore
                .rectangles(focused, bounds, 18, 6)
                .into_iter()
                .find(|(id, _)| *id == focused)
                .map(|(_, rect)| rect)
                .ok_or(pane_layout::LayoutError::UnknownPane)?;
            restore.split_with_existing_id(
                focused,
                pane_layout::Orientation::Vertical,
                5_000,
                rect,
                18,
                6,
                pane_id,
            )?;
            Some(restore)
        } else {
            None
        };
        self.pane_layout = Some(layout);
        self.restore_pane_layout = restore;
        Ok(())
    }
}

// Global pane-prefix key routing into the existing pane operations.

pub(super) fn handle_window_prefix_key(
    state: &mut AppState,
    key: KeyEvent,
) -> Result<(), Box<dyn std::error::Error>> {
    let command = match key.code {
        KeyCode::Tab => "window.next",
        KeyCode::BackTab => "window.previous",
        KeyCode::Char('1'..='4') => "window.focus-number",
        KeyCode::Char('h' | 'H') => "window.split-top-bottom",
        KeyCode::Char('v' | 'V') => "window.split-side-by-side",
        KeyCode::Char('x' | 'X') => "window.close",
        KeyCode::Char('m' | 'M') => "window.maximize",
        KeyCode::Char('p' | 'P') => "window.layouts",
        KeyCode::Char('g' | 'G') => "window.grow",
        KeyCode::Char('r' | 'R') => "window.shrink",
        KeyCode::Char('?') => "window.help",
        KeyCode::Esc => "window.cancel-prefix",
        _ => "window.unsupported",
    };
    diagnostics::command(
        command,
        "global-window-prefix-handler",
        "handle_window_prefix_key",
    );
    diagnostics::handler("global-window-prefix-handler", "handle_window_prefix_key");
    state.pane_navigation.set_prefix_active(false);
    if key.code == KeyCode::Esc && key.modifiers.is_empty() {
        state.message = "Window command cancelled · no pane or manuscript changes".into();
        return Ok(());
    }

    let action_result = match key.code {
        KeyCode::Char(number @ '1'..='4') if key.modifiers.is_empty() => {
            state.focus_window_number(number as u8 - b'0')
        }
        KeyCode::Tab | KeyCode::BackTab
            if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
        {
            state.focus_window_next(
                key.code == KeyCode::BackTab || key.modifiers == KeyModifiers::SHIFT,
            )
        }
        KeyCode::Char(character)
            if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
        {
            match character.to_ascii_lowercase() {
                'h' => state.split_focused_window(pane_layout::Orientation::Horizontal),
                'v' => state.split_focused_window(pane_layout::Orientation::Vertical),
                'x' => state.close_focused_window(),
                'm' => state.dispatch_registered_command_id("window.maximize"),
                'p' => {
                    state.open_window_layout_picker();
                    Ok(())
                }
                'g' => state.dispatch_registered_command_id("window.grow"),
                'r' => state.dispatch_registered_command_id("window.shrink"),
                '?' => {
                    state.help_panel = Some(HelpPanel {
                        title: "Window Management".into(),
                        lines: vec![
                            r"Prefix: Ctrl+\ (Control and Backslash together; terminal byte 0x1C)".into(),
                            r"After the prefix: Tab cycles panes; 1–4 focuses a numbered pane".into(),
                            "1–4 focuses the pane with that stable number".into(),
                            "Tab / Shift+Tab focuses the next / previous pane".into(),
                            "H / V splits horizontally / vertically".into(),
                            "X closes the focused pane · M maximises/restores it".into(),
                            "G grows and R reduces the focused pane".into(),
                            "P selects a saved workspace layout · Esc cancels the prefix".into(),
                            "Click a pane to focus it; pane numbers remain stable while open".into(),
                            "On conventional terminals Ctrl+\\ arrives as Ctrl+4; those two physical chords share byte 0x1C".into(),
                        ],
                        scroll: 0,
                    });
                    state.message = "Window shortcuts · Esc closes this help".into();
                    Ok(())
                }
                _ => Err("unsupported window command".into()),
            }
        }
        _ => Err("unsupported window command".into()),
    };
    if let Err(error) = action_result {
        diagnostics::rejected(if error.to_string() == "unsupported window command" {
            "unsupported window command"
        } else {
            "window command failed; see application status"
        });
        state.message = if error.to_string() == "unsupported window command" {
            format!(
                "Window command not recognised (received {}) · no action taken",
                format_key_event(key)
            )
        } else {
            format!("Window command could not be completed: {error}")
        };
    }
    Ok(())
}
