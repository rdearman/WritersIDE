use super::*;

impl AppState {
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
            if let Some(pane) = self.pane_states.panes.iter().find(|pane| {
                pane.workspace == Workspace::Editor
                    && (self.scene_id_for_pane(pane.pane_id) == Some(scene)
                        || pane.source_key == source_key)
            }) {
                return Some(pane.pane_id);
            }
        }

        self.pane_states
            .panes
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
                    .panes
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
            .panes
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
                    .panes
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
            .panes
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
        if self.pane_states.panes.len() > 1 {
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
        if self.pane_layout.is_none() && self.pane_states.panes.len() > 1 {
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
            if self.pane_states.panes.len() <= 1 {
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
                        .panes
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
                .panes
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
            .panes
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
}
