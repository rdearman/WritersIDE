//! Session checkpoint persistence and workspace restoration orchestration.
//!
//! This module owns the AppState-facing lifecycle methods while the
//! serialization, integrity and atomic-publication helpers remain in
//! `session_recovery`.

use super::*;

impl AppState {
    pub(super) fn save_session(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.save_session_with_project_buffer_recovery(true)
    }
    pub(super) fn save_session_without_project_buffer_recovery(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.save_session_with_project_buffer_recovery(false)
    }
    pub(super) fn save_session_with_project_buffer_recovery(
        &mut self,
        include_project_buffer_recovery: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        diagnostics::observe("session-checkpoint", || {
            self.save_session_impl(include_project_buffer_recovery)
        })
    }
    fn save_session_impl(
        &mut self,
        include_project_buffer_recovery: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Cursor, scroll and selection are owned directly by the focused pane.
        // Persist only document identity and pane-level workspace metadata.
        let focused_id = self.pane_states.focused_id();
        let focused_scene = self
            .writing_challenge
            .active()
            .and_then(|challenge| challenge.previous_scene)
            .or_else(|| self.focused_scene_id());
        let session_workspace = self.writing_challenge.active().map_or_else(
            || {
                self.pane_states
                    .get(focused_id)
                    .map_or(self.workspace, |pane| pane.workspace)
            },
            |challenge| challenge.previous_workspace,
        );
        let editing_content_unit = self
            .writing_challenge
            .active()
            .and_then(|challenge| {
                challenge
                    .previous_buffer_id
                    .strip_prefix("content-unit:")
                    .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
                    .map(story_core::ContentUnitId)
            })
            .or_else(|| self.focused_content_unit_id());
        let session_assembly_draft = self
            .writing_challenge
            .active()
            .and_then(|challenge| {
                challenge
                    .previous_buffer_id
                    .strip_prefix("assembly-draft:")
                    .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
                    .map(story_core::AssemblyDraftId)
            })
            .or_else(|| self.focused_assembly_draft_id());
        if let Some(pane) = self.pane_states.get_mut(focused_id) {
            // Only manuscript buffers are backed by the shared live editor
            // cache. Read-only external text and application tool panes own
            // their cursor/scroll locally and must not inherit the inactive
            // manuscript pane's position during checkpoint.
            let manuscript_buffer = pane.shared_scene
                || pane.source_key.starts_with("scene:")
                || pane.source_key.starts_with("content-unit:")
                || pane.source_key.starts_with("scratch-buffer:")
                || pane.source_key == "manuscript-editor";
            if manuscript_buffer {
                pane.scene_id = if pane.source_key == "manuscript-editor" {
                    focused_scene
                } else {
                    focused_scene.or(pane.scene_id)
                };
            }
        }
        let path = self.session_path();
        let parent = path.parent().ok_or("session file has no parent")?;
        fs::create_dir_all(parent)?;
        let mut buffer_recovery = self.editor.transient_recovery();
        if !include_project_buffer_recovery {
            // An explicit Discard choice must not leave a failed project
            // restore's manuscript/assembly text in session recovery. Keep
            // separate Scratch and external-text buffers recoverable.
            buffer_recovery.retain(|buffer| {
                !buffer.id().starts_with("assembly-draft:")
                    && !buffer
                        .id()
                        .starts_with("scratch-buffer:recovered-manuscript:")
            });
        }
        let snapshot = SessionSnapshot {
            project_id: Some(self.app.get_project()?.id),
            last_file_browser_directory: self
                .file_browser_location
                .last_directory()
                .filter(|directory| directory.is_dir())
                .and_then(|directory| directory.canonicalize().ok())
                .map(|directory| directory.to_string_lossy().into_owned()),
            buffer_recovery,
            workspace: session_workspace.title().to_owned(),
            selected_scene: self.active_scene().map(|id| id.to_string()),
            editing_scene: focused_scene.map(|id| id.to_string()),
            editing_content_unit: editing_content_unit.map(|id| id.to_string()),
            primary_pane_scene: None,
            primary_pane_content_unit: None,
            primary_pane_cursor: (0, 0),
            primary_pane_scroll: 0,
            primary_pane_workspace: Workspace::Editor,
            primary_pane_selected: 0,
            primary_pane_selection_key: None,
            primary_editor_selection: None,
            primary_narrowed_passage: None,
            primary_extra_cursors: Vec::new(),
            cursor: (0, 0),
            selected: 0,
            narrowed_chapter: None,
            narrowed_node: None,
            reading_document: self
                .focused_registered_pane()
                .and_then(|pane| pane.reading_document)
                .map(|id| id.to_string()),
            reading_offset: self
                .pane_states
                .get(focused_id)
                .map_or(0, |pane| pane.reading_offset),
            editor_focus_mode: self.editor_focus.is_enabled(),
            horizontal_split_ratio: self.pane_layout_state.ratios().0,
            vertical_split_ratio: self.pane_layout_state.ratios().1,
            assembly_draft: session_assembly_draft.map(|id| id.to_string()),
            planning_board_id: None,
            planning_board_view: None,
            collapsed_outline_nodes: Vec::new(),
            writing_stats_enabled: self.writing_activity.is_enabled(),
            typed_characters: self.writing_activity.counters().0,
            pasted_characters: self.writing_activity.counters().1,
            successful_saves: self.writing_activity.counters().2,
            reference_scene: None,
            reference_scroll: 0,
            reference_scenes: Vec::new(),
            reference_sources: Vec::new(),
            reference_buffer_contents: Vec::new(),
            reference_scrolls: Vec::new(),
            focused_secondary_index: 0,
            selected_additional_pane_id: None,
            focused_pane_is_secondary: false,
            secondary_panes_hidden: false,
            pane_layout: self.pane_layout.clone(),
            restore_pane_layout: self.restore_pane_layout.clone(),
            pane_view_states: self
                .pane_states
                .panes()
                .iter()
                .map(|pane| {
                    let focused = pane.id() == self.pane_states.focused_id();
                    let challenge_context = self
                        .writing_challenge
                        .active()
                        .filter(|challenge| challenge.previous_pane_id == pane.id());
                    let source_key = challenge_context.map_or_else(
                        || pane.source_key.clone(),
                        |challenge| challenge.previous_buffer_id.clone(),
                    );
                    let scene_id = challenge_context
                        .and_then(|challenge| challenge.previous_scene)
                        .or(pane.scene_id);
                    PaneViewSnapshot {
                        pane_id: pane.id(),
                        insertion_format: pane.insertion_format,
                        layout_id: None,
                        source_key,
                        continuous_edit: pane.continuous_edit.clone(),
                        scene_id: scene_id.map(|id| id.to_string()),
                        workspace: challenge_context
                            .map_or(pane.workspace, |challenge| challenge.previous_workspace),
                        selected: pane.selected,
                        character_group_by: pane.character_group_by.clone(),
                        character_collapsed_groups: pane
                            .character_collapsed_groups
                            .iter()
                            .cloned()
                            .collect(),
                        character_search_query: pane.character_search_query.clone(),
                        character_search_restore_id: pane.character_search_restore_id.clone(),
                        analytics_expanded_categories: pane
                            .analytics_expanded_categories
                            .iter()
                            .cloned()
                            .collect(),
                        selection_key: if focused && is_manuscript_outliner(self.workspace) {
                            outliner_selection_key(self)
                        } else {
                            pane.selection_key.clone()
                        },
                        cursor: challenge_context
                            .map_or(pane.cursor, |challenge| challenge.previous_cursor),
                        scroll: pane.scroll,
                        editor_viewport_width: pane.editor_viewport_width,
                        editor_viewport_height: pane.editor_viewport_height,
                        editor_selection: challenge_context.map_or_else(
                            || pane.editor_selection,
                            |challenge| challenge.previous_selection,
                        ),
                        narrowed_passage: pane.narrowed_passage,
                        extra_cursors: pane.extra_cursors.clone(),
                        follow_context: pane.follow_context,
                        shared_scene: pane.shared_scene,
                        ownership: pane.ownership.clone(),
                        transient_buffer_contents: (pane.workspace == Workspace::Editor
                            && !pane.source_key.starts_with("scene:")
                            && !pane.source_key.starts_with("content-unit:")
                            && !pane.source_key.starts_with("assembly-draft:")
                            && !pane.source_key.starts_with("challenge:"))
                        .then(|| {
                            self.editor
                                .get_buffer(&pane.source_key)
                                .map(|buffer| buffer.join("\n"))
                                .unwrap_or_else(|| pane.content.clone())
                        }),
                        title: Some(pane.title.clone()),
                        display: Some(pane.display),
                        collapsed_outline_nodes: Some(
                            pane.collapsed_outline_nodes
                                .iter()
                                .map(ToString::to_string)
                                .collect(),
                        ),
                        collapsed_outline_scenes: pane
                            .collapsed_outline_scenes
                            .iter()
                            .map(ToString::to_string)
                            .collect(),
                        outline_book_collapsed: pane.outline_book_collapsed,
                        outliner_columns: pane.outliner_columns.clone(),
                        outliner_column_widths: pane.outliner_column_widths.clone(),
                        scene_presentation_sort: pane.scene_presentation_sort,
                        outline_filter_query: pane.outline_filter_query,
                        selected_scenes: pane
                            .selected_scenes
                            .iter()
                            .map(ToString::to_string)
                            .collect(),
                        selected_structural_nodes: pane
                            .selected_structural_nodes
                            .iter()
                            .map(ToString::to_string)
                            .collect(),
                        removed_scenes_list: pane.removed_scenes_list,
                        removed_scenes_return: pane.removed_scenes_return,
                        removed_content_units_list: pane.removed_content_units_list,
                        removed_structural_nodes_list: pane.removed_structural_nodes_list,
                        outline_root: pane.outline_root,
                        scene_search_ids: pane.scene_search_ids.clone(),
                        reading_document: pane.reading_document.map(|id| id.to_string()),
                        reading_offset: pane.reading_offset,
                        reading_focus: pane.reading_focus,
                        reading_selection_start: pane.reading_selection_start,
                        reading_removed_list: pane.reading_removed_list,
                        planning_board_id: pane.planning_board_id.map(|id| id.to_string()),
                        planning_board_view: pane.planning_board_view.clone(),
                    }
                })
                .collect(),
            focused_pane_id: self.pane_states.focused_id(),
            next_pane_id: Some(self.pane_states.next_id()),
            reference_layout_ids: Vec::new(),
            reference_ownership: Vec::new(),
            reference_workspaces: Vec::new(),
            reference_selections: Vec::new(),
            reference_selection_keys: Vec::new(),
            reference_editor_selections: Vec::new(),
            reference_narrowed_passages: Vec::new(),
            reference_extra_cursors: Vec::new(),
            reference_follow_modes: Vec::new(),
            reference_shared_scenes: Vec::new(),
            reference_cursors: Vec::new(),
        };
        let bytes = serde_json::to_vec_pretty(&snapshot)?;
        let previous = match fs::read(&path) {
            Ok(previous) => Some(previous),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        let observed = previous
            .as_ref()
            .map(|previous| story_storage::sha256_bytes(previous));
        if self
            .project_session
            .session_revision()
            .is_some_and(|expected| expected != observed.as_deref())
        {
            return Err(
                "The saved session changed outside WIDE; preserve it and resolve the conflict before checkpointing."
                    .into(),
            );
        }
        if let Some(previous) = &previous {
            if *previous == bytes {
                self.project_session.set_session_revision(Some(observed));
                return Ok(());
            }
            if self.project_session.session_revision().is_none() {
                parse_session_snapshot(&path, self.app.get_project()?.id, previous)?;
            }
        }
        use std::io::Write;
        let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
        temporary.write_all(&bytes)?;
        temporary.as_file().sync_all()?;
        publish_session_checkpoint(temporary, &path, previous.as_deref())?;
        self.project_session
            .set_session_revision(Some(Some(story_storage::sha256_bytes(&bytes))));
        fs::File::open(parent)?.sync_all()?;
        Ok(())
    }
    pub(super) fn restore_session(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if diagnostics::enabled() {
            diagnostics::lifecycle(
                "session-restoration-input",
                if self.session_path().exists() {
                    "present"
                } else {
                    "absent"
                },
            );
        }
        diagnostics::observe("session-restoration", || self.restore_session_impl())
    }
    fn restore_session_impl(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let path = self.session_path();
        let Some((mut snapshot, revision)) =
            read_session_snapshot(&path, self.app.get_project()?.id)?
        else {
            self.project_session.set_session_revision(Some(None));
            return Ok(());
        };
        self.project_session
            .set_session_revision(Some(Some(revision)));
        self.file_browser_location.remember(
            snapshot
                .last_file_browser_directory
                .as_deref()
                .and_then(|directory| fs::canonicalize(directory).ok())
                .filter(|directory| directory.is_dir()),
        );
        self.refresh()?;
        self.editor
            .restore_transient_recovery(std::mem::take(&mut snapshot.buffer_recovery));
        let repaired_pane_ids = match snapshot.repair_duplicate_pane_ids() {
            Ok(repaired) => repaired,
            Err(error) => {
                self.message = format!(
                    "Previous pane arrangement could not be restored: {error}. Recovered buffers remain available through Buffer."
                );
                show_recovered_manuscript_notice(self);
                return Ok(());
            }
        };
        let legacy_layout_identity_map = snapshot.legacy_layout_identity_map();
        // The new-project constructor starts with a single registered pane,
        // but session restoration must build its authoritative tree from the
        // saved pane records (including legacy snapshots with no layout).
        self.pane_layout = None;
        self.restore_pane_layout = None;
        let mut stale_reference = false;
        let externally_changed_documents = self
            .app
            .external_manuscript_text_versions()?
            .into_iter()
            .map(|document| (document.document_type, document.document_id))
            .collect::<BTreeSet<_>>();
        let mut active_document_needs_external_review = false;
        let legacy_outline_root = snapshot
            .narrowed_node
            .as_deref()
            .or(snapshot.narrowed_chapter.as_deref())
            .and_then(|value| value.parse::<uuid::Uuid>().ok())
            .map(story_core::NodeId);
        let structural_ids = self
            .app
            .list_structural_nodes()?
            .into_iter()
            .map(|node| node.id)
            .collect::<BTreeSet<_>>();
        let restore_outline_root =
            |root: Option<NodeId>| root.filter(|id| structural_ids.contains(id));
        let restored_outline_root = restore_outline_root(legacy_outline_root);
        if let Some(pane) = self.pane_states.get_mut(self.pane_states.focused_id()) {
            pane.outline_root = restored_outline_root;
        }
        stale_reference |= restored_outline_root != legacy_outline_root;
        self.selected = snapshot.selected;
        if let Some(scene_id) = snapshot
            .selected_scene
            .as_deref()
            .and_then(|value| value.parse::<uuid::Uuid>().ok())
            .map(SceneId)
            && let Some(index) = self
                .scene_projection
                .scenes()
                .iter()
                .position(|scene| scene.0 == scene_id)
        {
            self.selected = index;
        }
        if let Some(scene_id) = snapshot
            .editing_scene
            .as_deref()
            .and_then(|value| value.parse::<uuid::Uuid>().ok())
            .map(SceneId)
        {
            if self
                .scene_projection
                .scenes()
                .iter()
                .any(|scene| scene.0 == scene_id)
            {
                if externally_changed_documents.contains(&("scene".into(), scene_id.to_string())) {
                    stale_reference = true;
                    active_document_needs_external_review = true;
                    self.clear_focused_manuscript_identity();
                    let buffer_id = self
                        .focused_registered_buffer_identity()
                        .ok_or("recovery scratch buffer is unavailable")?
                        .to_owned();
                    self.editor
                        .get_buffer_mut(&buffer_id)
                        .ok_or("recovery scratch buffer is not loaded")?
                        .replace_lines(vec![String::new()]);
                } else {
                    self.open_scene(scene_id)?;
                    let lines = self
                        .focused_registered_buffer()
                        .ok_or("restored scene buffer is not loaded")?
                        .lines()
                        .to_vec();
                    self.cursor.0 = snapshot.cursor.0.min(lines.len().saturating_sub(1));
                    self.cursor.1 = snapshot.cursor.1.min(grapheme_count(&lines[self.cursor.0]));
                }
            } else {
                stale_reference = true;
                self.clear_focused_manuscript_identity();
            }
        }
        if let Some(content_id) = snapshot
            .editing_content_unit
            .as_deref()
            .and_then(|value| value.parse::<uuid::Uuid>().ok())
            .map(story_core::ContentUnitId)
        {
            if externally_changed_documents
                .contains(&("content-unit".into(), content_id.to_string()))
            {
                stale_reference = true;
                active_document_needs_external_review = true;
                self.clear_focused_manuscript_identity();
                let buffer_id = self
                    .focused_registered_buffer_identity()
                    .ok_or("recovery scratch buffer is unavailable")?
                    .to_owned();
                self.editor
                    .get_buffer_mut(&buffer_id)
                    .ok_or("recovery scratch buffer is not loaded")?
                    .replace_lines(vec![String::new()]);
            } else if self.app.get_content_unit(content_id).is_ok() {
                self.open_content_unit(content_id)?;
                let lines = self
                    .focused_registered_buffer()
                    .ok_or("restored content buffer is not loaded")?
                    .lines()
                    .to_vec();
                self.cursor.0 = snapshot.cursor.0.min(lines.len().saturating_sub(1));
                self.cursor.1 = snapshot.cursor.1.min(grapheme_count(&lines[self.cursor.0]));
            } else {
                stale_reference = true;
                self.clear_focused_manuscript_identity();
            }
        }
        let saved_focused_view = snapshot
            .pane_view_states
            .iter()
            .find(|pane| pane.pane_id == snapshot.focused_pane_id);
        let restored_base_view = snapshot.pane_view_states.first();
        if !snapshot.pane_view_states.is_empty() && saved_focused_view.is_none() {
            stale_reference = true;
        }
        let initial_pane_id = self
            .pane_states
            .panes()
            .first()
            .map(|pane| pane.id())
            .ok_or("session restoration requires an initial registered pane")?;
        let restored_pane_id = restored_base_view.map_or(initial_pane_id, |pane| pane.pane_id);
        if restored_base_view.is_some() && restored_pane_id != initial_pane_id {
            self.pane_states
                .reassign_identity(initial_pane_id, restored_pane_id)?;
            self.pane_states.focus(restored_pane_id)?;
        }
        let restored_scene = restored_base_view
            .and_then(|pane| pane.scene_id.as_deref())
            .and_then(|value| value.parse::<uuid::Uuid>().ok())
            .map(SceneId)
            .or_else(|| {
                restored_base_view
                    .and_then(|pane| pane.source_key.strip_prefix("scene:"))
                    .and_then(|value| value.parse::<uuid::Uuid>().ok())
                    .map(SceneId)
            })
            .or_else(|| {
                snapshot
                    .primary_pane_scene
                    .as_deref()
                    .and_then(|value| value.parse::<uuid::Uuid>().ok())
                    .map(SceneId)
            })
            .or_else(|| {
                self.focused_scene_id()
                    .filter(|_| snapshot.pane_layout.is_some())
            });
        let restored_source = restored_base_view
            .map(|pane| pane.source_key.clone())
            .unwrap_or_else(|| {
                snapshot
                    .primary_pane_content_unit
                    .as_ref()
                    .filter(|value| {
                        value.parse::<uuid::Uuid>().is_ok_and(|id| {
                            self.app
                                .get_content_unit(story_core::ContentUnitId(id))
                                .is_ok()
                        })
                    })
                    .map_or_else(
                        || {
                            restored_scene.map_or_else(
                                || "manuscript-editor".into(),
                                |id| format!("scene:{id}"),
                            )
                        },
                        |id| format!("content-unit:{id}"),
                    )
            });
        if let Some(scene_id) = restored_source
            .strip_prefix("scene:")
            .and_then(|value| value.parse::<uuid::Uuid>().ok())
            .map(SceneId)
            && self.editor.get_buffer(&restored_source).is_none()
        {
            if externally_changed_documents.contains(&("scene".into(), scene_id.to_string())) {
                stale_reference = true;
                active_document_needs_external_review = true;
            } else if self.app.get_scene(scene_id).is_ok() {
                let (text, hash) = self.app.load_scene_text(scene_id)?;
                self.editor
                    .seed_loaded_buffer(restored_source.clone(), manuscript_editor_lines(&text));
                self.editor
                    .get_buffer_mut(&restored_source)
                    .ok_or("restored scene buffer was not initialized")?
                    .saved_hash = hash;
            } else {
                stale_reference = true;
            }
        }
        if let Some(content_id) = restored_source
            .strip_prefix("content-unit:")
            .and_then(|value| value.parse::<uuid::Uuid>().ok())
            .map(story_core::ContentUnitId)
            && self.editor.get_buffer(&restored_source).is_none()
        {
            if externally_changed_documents
                .contains(&("content-unit".into(), content_id.to_string()))
            {
                stale_reference = true;
                active_document_needs_external_review = true;
            } else if self.app.get_content_unit(content_id).is_ok() {
                let (text, hash) = self.app.load_content_unit_text(content_id)?;
                self.editor
                    .seed_loaded_buffer(restored_source.clone(), manuscript_editor_lines(&text));
                self.editor
                    .get_buffer_mut(&restored_source)
                    .ok_or("restored chapter prose buffer was not initialized")?
                    .saved_hash = hash;
            } else {
                stale_reference = true;
            }
        }
        if let Some(contents) =
            restored_base_view.and_then(|pane| pane.transient_buffer_contents.as_ref())
            && self.editor.get_buffer(&restored_source).is_none()
        {
            if restored_source.starts_with("scratch-buffer:") {
                self.editor
                    .restore_legacy_scratch_buffer(&restored_source, contents);
            } else {
                self.editor.seed_loaded_buffer(
                    restored_source.clone(),
                    contents.split('\n').map(str::to_owned).collect(),
                );
            }
        }
        let restored_view = self
            .pane_states
            .get_mut(restored_pane_id)
            .ok_or("restored pane state was not registered")?;
        restored_view.scene_id = restored_scene;
        restored_view.source_key = restored_source;
        if let Some(saved) = restored_base_view {
            restored_view.cursor = saved.cursor;
            restored_view.scroll = saved.scroll;
            restored_view.editor_viewport_width = saved.editor_viewport_width;
            restored_view.editor_viewport_height = saved.editor_viewport_height;
            restored_view.workspace = saved.workspace;
            restored_view.selected = saved.selected;
            restored_view.selection_key = saved.selection_key.clone();
            restored_view.editor_selection = saved.editor_selection;
            restored_view.narrowed_passage = saved.narrowed_passage;
            restored_view.extra_cursors = saved.extra_cursors.clone();
            restored_view.follow_context = saved.follow_context;
            restored_view.shared_scene = saved.shared_scene;
            restored_view.ownership = saved.ownership.clone();
        } else {
            restored_view.cursor = snapshot.primary_pane_cursor;
            restored_view.scroll = snapshot.primary_pane_scroll;
            restored_view.workspace = snapshot.primary_pane_workspace;
            restored_view.selected = snapshot.primary_pane_selected;
            restored_view.selection_key = snapshot.primary_pane_selection_key.clone();
            restored_view.editor_selection = snapshot.primary_editor_selection;
            restored_view.narrowed_passage = snapshot.primary_narrowed_passage;
            restored_view.extra_cursors = snapshot.primary_extra_cursors.clone();
        }
        // Per-view records are authoritative by stable identity. Legacy
        // primary fields are used only when restoring pre-registry snapshots.
        self.editor_focus.set_enabled(snapshot.editor_focus_mode);
        let legacy_planning_board_id = match snapshot.planning_board_id.as_deref() {
            Some(value) => match value.parse::<uuid::Uuid>() {
                Ok(id) => {
                    let id = story_core::PlanningBoardId(id);
                    if self
                        .app
                        .list_planning_boards()?
                        .iter()
                        .any(|board| board.id == id)
                    {
                        Some(id)
                    } else {
                        stale_reference = true;
                        None
                    }
                }
                Err(_) => {
                    stale_reference = true;
                    None
                }
            },
            None => None,
        };
        let legacy_planning_board_view = match snapshot.planning_board_view {
            Some(view)
                if legacy_planning_board_id == Some(view.board_id)
                    && view.x_bounds[0].is_finite()
                    && view.x_bounds[1].is_finite()
                    && view.y_bounds[0].is_finite()
                    && view.y_bounds[1].is_finite()
                    && view.x_bounds[0] < view.x_bounds[1]
                    && view.y_bounds[0] < view.y_bounds[1] =>
            {
                Some(view)
            }
            Some(_) => {
                stale_reference = true;
                None
            }
            None => None,
        };
        let structural_nodes = self.app.list_structural_nodes()?;
        let valid_scene_ids = self
            .app
            .list_scene_placements(true)?
            .into_iter()
            .map(|(id, _)| id)
            .collect::<BTreeSet<_>>();
        let restore_outline_expansion = |values: &[String]| {
            values
                .iter()
                .filter_map(|value| value.parse::<uuid::Uuid>().ok().map(story_core::NodeId))
                .filter(|id| {
                    structural_nodes.iter().any(|node| {
                        node.id == *id && matches!(node.kind.as_str(), "chapter" | "section")
                    })
                })
                .collect::<BTreeSet<_>>()
        };
        let legacy_collapsed_outline_nodes =
            restore_outline_expansion(&snapshot.collapsed_outline_nodes);
        let restore_card_chapter = |key: Option<&str>| {
            key.and_then(parse_card_chapter_selection_key)
                .filter(|(id, _)| {
                    structural_nodes
                        .iter()
                        .any(|node| node.id == *id && node.kind == "chapter")
                })
        };
        self.pane_layout_state.set_ratios(
            snapshot.horizontal_split_ratio,
            snapshot.vertical_split_ratio,
        );
        self.writing_activity.restore_counters(
            snapshot.writing_stats_enabled,
            snapshot.typed_characters,
            snapshot.pasted_characters,
            snapshot.successful_saves,
        );
        let legacy_reference_snapshot = snapshot.pane_view_states.is_empty();
        let mut saved_references = if legacy_reference_snapshot {
            if snapshot.reference_sources.is_empty() {
                snapshot
                    .reference_scenes
                    .iter()
                    .enumerate()
                    .map(|(index, id)| {
                        (
                            snapshot
                                .reference_layout_ids
                                .get(index)
                                .copied()
                                .flatten()
                                .unwrap_or(index as u64 + 2),
                            format!("scene:{id}"),
                        )
                    })
                    .collect::<Vec<_>>()
            } else {
                snapshot
                    .reference_sources
                    .iter()
                    .enumerate()
                    .map(|(index, source)| {
                        (
                            snapshot
                                .reference_layout_ids
                                .get(index)
                                .copied()
                                .flatten()
                                .unwrap_or(index as u64 + 2),
                            source.clone(),
                        )
                    })
                    .collect::<Vec<_>>()
            }
        } else {
            snapshot
                .pane_view_states
                .iter()
                .map(|pane| (pane.pane_id, pane.source_key.clone()))
                .collect::<Vec<_>>()
        };
        if legacy_reference_snapshot
            && snapshot.reference_sources.is_empty()
            && let Some(legacy) = snapshot.reference_scene.as_ref()
            && !saved_references.iter().any(|(_, source)| {
                source == &format!("scene:{legacy}") || source == &format!("scene-card:{legacy}")
            })
        {
            let pane_id = snapshot
                .reference_layout_ids
                .first()
                .copied()
                .flatten()
                .unwrap_or(2);
            saved_references.push((pane_id, format!("scene:{legacy}")));
        }
        let mut restored_panes = if legacy_reference_snapshot {
            let mut panes = self.pane_states.panes().to_vec();
            for pane in &mut panes {
                pane.collapsed_outline_nodes = legacy_collapsed_outline_nodes.clone();
                pane.selected_card_chapter = restore_card_chapter(pane.selection_key.as_deref());
                pane.removed_scenes_list = false;
                pane.removed_scenes_return = None;
                pane.removed_content_units_list = false;
                pane.removed_structural_nodes_list = false;
            }
            panes
        } else {
            Vec::new()
        };
        let valid_query_ids = self
            .app
            .list_saved_queries()
            .unwrap_or_default()
            .into_iter()
            .map(|query| query.id)
            .collect::<Vec<_>>();
        for (index, (saved_pane_id, value)) in saved_references.iter().enumerate() {
            let saved_view = snapshot
                .pane_view_states
                .iter()
                .find(|pane| pane.pane_id == *saved_pane_id);
            let (source_kind, source_id) = value.split_once(':').unwrap_or(("scene", value));
            let loaded = match source_kind {
                "scene" if value == "manuscript-editor" => {
                    Some((None, "Manuscript".into(), String::new()))
                }
                "scene" => source_id
                    .parse::<uuid::Uuid>()
                    .map(SceneId)
                    .ok()
                    .and_then(|id| {
                        let row = self.app.get_scene(id).ok()?;
                        let (content, _) = self.app.load_scene_text(id).ok()?;
                        Some((Some(id), row.scene.title, content))
                    }),
                "scene-card" => source_id
                    .parse::<uuid::Uuid>()
                    .map(SceneId)
                    .ok()
                    .and_then(|id| {
                        let row = self.app.get_scene(id).ok()?;
                        Some((
                            Some(id),
                            row.scene.title.clone(),
                            format_scene_card(&self.app, &row),
                        ))
                    }),
                "content-unit" => source_id
                    .parse::<uuid::Uuid>()
                    .ok()
                    .map(story_core::ContentUnitId)
                    .and_then(|id| {
                        let row = self.app.get_content_unit(id).ok()?;
                        let (content, _) = self.app.load_content_unit_text(id).ok()?;
                        Some((None, row.title, content))
                    }),
                "scratch-buffer" => {
                    let content = saved_view
                        .and_then(|pane| pane.transient_buffer_contents.clone())
                        .or_else(|| snapshot.reference_buffer_contents.get(index).cloned())
                        .unwrap_or_default();
                    if self.editor.get_buffer(value).is_none() {
                        self.editor.restore_legacy_scratch_buffer(value, &content);
                    }
                    Some((None, "Scratch buffer".into(), String::new()))
                }
                "assembly-draft" => source_id
                    .parse::<uuid::Uuid>()
                    .ok()
                    .map(story_core::AssemblyDraftId)
                    .and_then(|id| {
                        let draft = self.app.load_assembly_draft(id).ok()?;
                        let title = self.assembly_title(draft.assembly_id);
                        let content = serde_json::to_string_pretty(&draft).ok()?;
                        Some((None, title, content))
                    }),
                "challenge" if self.editor.get_buffer(value).is_some() => {
                    Some((None, "Writing challenge draft".into(), String::new()))
                }
                "external-text" => {
                    let content = saved_view
                        .and_then(|pane| pane.transient_buffer_contents.clone())
                        .or_else(|| snapshot.reference_buffer_contents.get(index).cloned())
                        .unwrap_or_default();
                    self.editor.seed_loaded_buffer(
                        value.clone(),
                        content.split('\n').map(str::to_owned).collect(),
                    );
                    let title = Path::new(source_id)
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or("External text")
                        .to_owned();
                    Some((
                        None,
                        format!("External · {title} · read-only"),
                        String::new(),
                    ))
                }
                "outline" if source_id == "project" => outline_reference_text(&self.app)
                    .ok()
                    .map(|content| (None, "Outline".into(), content)),
                "scene-cards" if source_id == "project" => {
                    self.app.list_scenes(false).ok().map(|scenes| {
                        let mut content = String::from("Scene Cards\n\n");
                        for row in scenes {
                            content.push_str(&format!(
                                "{} · {} words\n{}\n\n",
                                row.scene.title, row.actual_words, row.scene.synopsis
                            ));
                        }
                        (None, "Scene Cards".into(), content)
                    })
                }
                "workspace" if source_id == "scene-metadata-linked" => Some((
                    None,
                    saved_view
                        .and_then(|pane| pane.title.clone())
                        .unwrap_or_else(|| "Scene Metadata".into()),
                    String::new(),
                )),
                "workspace" => source_id
                    .split(':')
                    .next()
                    .and_then(|title| {
                        Workspace::ALL.iter().copied().find(|workspace| {
                            format!("{workspace:?}").eq_ignore_ascii_case(title)
                                || workspace.title().eq_ignore_ascii_case(title)
                        })
                    })
                    .map(|workspace| {
                        (
                            None,
                            workspace.title().to_owned(),
                            workspace_reference_text(self, workspace),
                        )
                    }),
                "timeline" if source_id == "project" => Some((
                    None,
                    "Story Timeline".into(),
                    timeline_reference_text(&self.app),
                )),
                "diagnostics" if source_id == "project" => {
                    compile_diagnostics_reference_text(&self.app)
                        .ok()
                        .map(|content| (None, "Compile Diagnostics".into(), content))
                }
                "compile-results" if source_id.starts_with("project:") => {
                    let filter = source_id.strip_prefix("project:").unwrap_or_default();
                    compile_results_reference_text(&self.app, filter)
                        .ok()
                        .map(|content| (None, "Compile Results".into(), content))
                }
                "search" => decode_hex(source_id).and_then(|terms| {
                    search_reference_text(&self.app, &terms)
                        .ok()
                        .map(|content| (None, format!("Search: {terms}"), content))
                }),
                "research" => source_id
                    .parse::<uuid::Uuid>()
                    .ok()
                    .map(story_core::ResearchId)
                    .and_then(|id| {
                        let row = self
                            .app
                            .list_research_items()
                            .ok()?
                            .into_iter()
                            .find(|row| row.id == id)?;
                        let content = self.app.load_research_text(id).ok()?;
                        Some((None, row.title, content))
                    }),
                "character" => source_id
                    .parse::<uuid::Uuid>()
                    .ok()
                    .map(story_core::CharacterId)
                    .and_then(|id| {
                        let character = self.app.get_character(id).ok()?;
                        Some((
                            None,
                            character.preferred_name.clone(),
                            format_character_reference(&character),
                        ))
                    }),
                "location" => source_id
                    .parse::<uuid::Uuid>()
                    .ok()
                    .map(story_core::LocationId)
                    .and_then(|id| {
                        let location = self.app.get_location(id).ok()?;
                        Some((
                            None,
                            location.name.clone(),
                            format_location_reference(&location),
                        ))
                    }),
                "plotline" => source_id
                    .parse::<uuid::Uuid>()
                    .ok()
                    .map(story_core::PlotlineId)
                    .and_then(|id| {
                        let row = self
                            .app
                            .list_plotlines()
                            .ok()?
                            .into_iter()
                            .find(|row| row.id == id)?;
                        Some((
                            None,
                            row.name.clone(),
                            format!("Plotline: {}\nScenes: {}", row.name, row.scene_count),
                        ))
                    }),
                "event" => source_id
                    .parse::<uuid::Uuid>()
                    .ok()
                    .map(story_core::EventId)
                    .and_then(|id| {
                        let row = self
                            .app
                            .list_events()
                            .ok()?
                            .into_iter()
                            .find(|row| row.id == id)?;
                        Some((
                            None,
                            row.title.clone(),
                            format!(
                                "Event: {}\nSource time: {}\nStart: {:?}\nEnd: {:?}",
                                row.title, row.source_time, row.start, row.end
                            ),
                        ))
                    }),
                "object" => source_id
                    .parse::<uuid::Uuid>()
                    .ok()
                    .map(story_core::StoryObjectId)
                    .and_then(|id| {
                        let row = self
                            .app
                            .list_story_objects()
                            .ok()?
                            .into_iter()
                            .find(|row| row.id == id)?;
                        Some((
                            None,
                            row.name.clone(),
                            format!("Object: {}\n{}", row.name, row.description),
                        ))
                    }),
                _ => saved_view
                    .and_then(|pane| pane.transient_buffer_contents.as_ref())
                    .map(|content| {
                        if self.editor.get_buffer(value).is_none() {
                            self.editor.seed_loaded_buffer(
                                value.clone(),
                                content.split('\n').map(str::to_owned).collect(),
                            );
                        }
                        (
                            None,
                            saved_view
                                .and_then(|pane| pane.title.clone())
                                .unwrap_or_else(|| "Recovered view".into()),
                            String::new(),
                        )
                    }),
            };
            if let Some((loaded_scene_id, title, content)) = loaded {
                let document_owned = is_editable_buffer_key(value)
                    || source_kind == "external-text"
                    || self.editor.get_buffer(value).is_some();
                if document_owned && self.editor.get_buffer(value).is_none() {
                    self.editor.seed_loaded_buffer(
                        value.clone(),
                        if matches!(source_kind, "scene" | "content-unit") {
                            manuscript_editor_lines(&content)
                        } else {
                            content.split('\n').map(str::to_owned).collect()
                        },
                    );
                    if matches!(source_kind, "scene" | "content-unit") {
                        self.editor
                            .get_buffer_mut(value)
                            .ok_or("restored manuscript buffer was not initialized")?
                            .saved_hash = story_storage::sha256_bytes(content.as_bytes());
                    }
                }
                // Workspace panes keep their selected manuscript item as
                // context, independently from the view used to reconstruct
                // their contents after reopening.
                let scene_id = loaded_scene_id.or_else(|| {
                    saved_view
                        .map_or_else(
                            || snapshot.reference_scenes.get(index).map(String::as_str),
                            |pane| pane.scene_id.as_deref(),
                        )
                        .and_then(|value| value.parse::<uuid::Uuid>().ok())
                        .map(SceneId)
                });
                let fallback_scroll = if Some(source_id) == snapshot.reference_scene.as_deref() {
                    snapshot.reference_scroll
                } else {
                    0
                };
                let requested = saved_view.map_or_else(
                    || {
                        snapshot
                            .reference_scrolls
                            .get(index)
                            .copied()
                            .unwrap_or(fallback_scroll)
                    },
                    |pane| pane.scroll,
                );
                let scroll = if document_owned {
                    requested
                } else {
                    requested.min(content.lines().count().saturating_sub(1))
                };
                let selection_key = saved_view.map_or_else(
                    || {
                        snapshot
                            .reference_selection_keys
                            .get(index)
                            .cloned()
                            .flatten()
                    },
                    |pane| pane.selection_key.clone(),
                );
                let selected_scenes = saved_view
                    .map(|pane| {
                        let scenes = pane
                            .selected_scenes
                            .iter()
                            .filter_map(|id| id.parse::<uuid::Uuid>().ok().map(SceneId))
                            .filter(|id| valid_scene_ids.contains(id))
                            .collect::<BTreeSet<_>>();
                        if scenes.len() != pane.selected_scenes.len() {
                            stale_reference = true;
                        }
                        scenes
                    })
                    .unwrap_or_default();
                let selected_structural_nodes = saved_view
                    .map(|pane| {
                        pane.selected_structural_nodes
                            .iter()
                            .filter_map(|id| id.parse::<uuid::Uuid>().ok().map(NodeId))
                            .filter(|id| structural_nodes.iter().any(|node| node.id == *id))
                            .collect::<BTreeSet<_>>()
                    })
                    .unwrap_or_default();
                let requested_root = saved_view
                    .and_then(|pane| pane.outline_root)
                    .or(legacy_outline_root);
                let outline_root = restore_outline_root(requested_root);
                stale_reference |= outline_root != requested_root;
                let scene_search_ids = saved_view
                    .and_then(|pane| pane.scene_search_ids.as_ref())
                    .map(|ids| {
                        let restored = ids
                            .iter()
                            .copied()
                            .filter(|id| valid_scene_ids.contains(id))
                            .collect::<Vec<_>>();
                        stale_reference |= restored.len() != ids.len();
                        restored
                    });
                restored_panes.push(PaneState {
                    pane_id: *saved_pane_id,
                    insertion_format: saved_view
                        .map(|pane| pane.insertion_format)
                        .unwrap_or_default(),
                    outline_root,
                    scene_search_ids,
                    selected_scenes,
                    selected_structural_nodes,
                    removed_scenes_list: saved_view.is_some_and(|pane| pane.removed_scenes_list),
                    removed_scenes_return: saved_view.and_then(|pane| pane.removed_scenes_return),
                    removed_content_units_list: saved_view
                        .is_some_and(|pane| pane.removed_content_units_list),
                    removed_structural_nodes_list: saved_view
                        .is_some_and(|pane| pane.removed_structural_nodes_list),
                    selected_card_chapter: restore_card_chapter(selection_key.as_deref()),
                    collapsed_outline_nodes: saved_view
                        .and_then(|pane| pane.collapsed_outline_nodes.as_ref())
                        .map_or_else(
                            || legacy_collapsed_outline_nodes.clone(),
                            |collapsed| restore_outline_expansion(collapsed),
                        ),
                    collapsed_outline_scenes: saved_view
                        .map(|pane| {
                            pane.collapsed_outline_scenes
                                .iter()
                                .filter_map(|id| id.parse::<uuid::Uuid>().ok())
                                .map(SceneId)
                                .collect()
                        })
                        .unwrap_or_default(),
                    outline_book_collapsed: saved_view
                        .is_some_and(|pane| pane.outline_book_collapsed),
                    outliner_columns: saved_view
                        .map(|pane| pane.outliner_columns.clone())
                        .filter(|columns| !columns.is_empty())
                        .unwrap_or_else(OutlinerColumn::default_columns),
                    outliner_column_widths: saved_view
                        .map(|pane| pane.outliner_column_widths.clone())
                        .unwrap_or_default(),
                    scene_presentation_sort: saved_view
                        .map(|pane| pane.scene_presentation_sort)
                        .unwrap_or_default(),
                    outline_filter_query: saved_view
                        .and_then(|pane| pane.outline_filter_query)
                        .filter(|query| valid_query_ids.contains(query)),
                    display: saved_view
                        .and_then(|pane| pane.display)
                        .unwrap_or_else(|| EditorDisplay::from(&self.editor_preferences)),
                    workspace: saved_view.map_or_else(
                        || {
                            snapshot
                                .reference_workspaces
                                .get(index)
                                .copied()
                                .unwrap_or_default()
                        },
                        |pane| pane.workspace,
                    ),
                    selected: saved_view.map_or_else(
                        || {
                            snapshot
                                .reference_selections
                                .get(index)
                                .copied()
                                .unwrap_or(0)
                        },
                        |pane| pane.selected,
                    ),
                    analytics_expanded_categories: saved_view
                        .map(|pane| pane.analytics_expanded_categories.iter().cloned().collect())
                        .unwrap_or_default(),
                    analytics_results_focused: false,
                    analytics_selected_result: None,
                    custom_analytics_report: None,
                    analytics_selection_snapshot: None,
                    selection_key,
                    outline_detail_focused: false,
                    outline_detail_field: 0,
                    character_group_by: saved_view
                        .map(|pane| pane.character_group_by.clone())
                        .unwrap_or_else(default_character_group_by),
                    character_collapsed_groups: saved_view
                        .map(|pane| pane.character_collapsed_groups.iter().cloned().collect())
                        .unwrap_or_default(),
                    character_search_query: saved_view
                        .map(|pane| pane.character_search_query.clone())
                        .unwrap_or_default(),
                    character_search_restore_id: saved_view
                        .and_then(|pane| pane.character_search_restore_id.clone()),
                    source_key: value.clone(),
                    continuous_edit: saved_view.and_then(|pane| pane.continuous_edit.clone()),
                    scene_id,
                    title,
                    content: if document_owned {
                        String::new()
                    } else {
                        content
                    },
                    editor_viewport_width: saved_view
                        .map_or_else(default_editor_viewport_width, |pane| {
                            pane.editor_viewport_width
                        }),
                    editor_viewport_height: saved_view
                        .map_or_else(default_editor_viewport_height, |pane| {
                            pane.editor_viewport_height
                        }),
                    editor_screen_area: Rect::default(),
                    scroll,
                    follow_context: saved_view.map_or_else(
                        || {
                            snapshot
                                .reference_follow_modes
                                .get(index)
                                .copied()
                                .unwrap_or(false)
                        },
                        |pane| pane.follow_context,
                    ),
                    shared_scene: saved_view.map_or_else(
                        || {
                            snapshot
                                .reference_shared_scenes
                                .get(index)
                                .copied()
                                .unwrap_or_else(|| {
                                    source_kind == "scene"
                                        && scene_id.is_some()
                                        && scene_id == self.focused_scene_id()
                                })
                        },
                        |pane| pane.shared_scene,
                    ),
                    cursor: saved_view.map_or_else(
                        || {
                            snapshot
                                .reference_cursors
                                .get(index)
                                .copied()
                                .unwrap_or((0, 0))
                        },
                        |pane| pane.cursor,
                    ),
                    selection_anchor: None,
                    text_selection_anchor: None,
                    proofreading: None,
                    proofreading_highlight: None,
                    spelling: None,
                    unicode: None,
                    thesaurus: None,
                    editor_selection: saved_view.map_or_else(
                        || {
                            snapshot
                                .reference_editor_selections
                                .get(index)
                                .copied()
                                .flatten()
                        },
                        |pane| pane.editor_selection,
                    ),
                    narrowed_passage: saved_view.map_or_else(
                        || {
                            snapshot
                                .reference_narrowed_passages
                                .get(index)
                                .copied()
                                .flatten()
                        },
                        |pane| pane.narrowed_passage,
                    ),
                    extra_cursors: saved_view.map_or_else(
                        || {
                            snapshot
                                .reference_extra_cursors
                                .get(index)
                                .cloned()
                                .unwrap_or_default()
                        },
                        |pane| pane.extra_cursors.clone(),
                    ),
                    // Older session snapshots predate ownership metadata. Treat
                    // their panes as author-owned so migration can never cause
                    // an explicit user pane to be reclaimed automatically.
                    ownership: saved_view.map_or_else(
                        || {
                            snapshot
                                .reference_ownership
                                .get(index)
                                .cloned()
                                .unwrap_or(PaneOwnership::Author)
                        },
                        |pane| pane.ownership.clone(),
                    ),
                    reading_document: saved_view
                        .and_then(|pane| pane.reading_document.as_deref())
                        .and_then(|value| value.parse::<uuid::Uuid>().ok())
                        .map(story_core::ReadingId),
                    reading_offset: saved_view.map_or(0, |pane| pane.reading_offset),
                    reading_focus: saved_view.is_some_and(|pane| pane.reading_focus),
                    reading_selection_start: saved_view
                        .and_then(|pane| pane.reading_selection_start),
                    reading_removed_list: saved_view.is_some_and(|pane| pane.reading_removed_list),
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
            } else {
                stale_reference = true;
            }
        }
        if restored_panes.is_empty() {
            let mut fallback = self
                .pane_states
                .panes()
                .first()
                .cloned()
                .ok_or("session restoration has no registered fallback view")?;
            fallback.workspace = Workspace::Outline;
            fallback.source_key = "outline:project".into();
            fallback.scene_id = None;
            fallback.title = "Outline".into();
            fallback.content.clear();
            restored_panes.push(fallback);
            stale_reference = true;
        }
        let valid_planning_board_ids = self
            .app
            .list_planning_boards()?
            .into_iter()
            .map(|board| board.id)
            .collect::<BTreeSet<_>>();
        for pane in &mut restored_panes {
            let Some(saved) = snapshot
                .pane_view_states
                .iter()
                .find(|saved| saved.pane_id == pane.id() && saved.source_key == pane.source_key)
            else {
                continue;
            };
            pane.planning_board_id = saved
                .planning_board_id
                .as_deref()
                .and_then(|value| value.parse::<uuid::Uuid>().ok())
                .map(story_core::PlanningBoardId);
            if saved.planning_board_id.is_some()
                && pane
                    .planning_board_id
                    .is_none_or(|id| !valid_planning_board_ids.contains(&id))
            {
                pane.planning_board_id = None;
                stale_reference = true;
            }
            pane.planning_board_view = match saved.planning_board_view.clone() {
                Some(view)
                    if pane.planning_board_id == Some(view.board_id)
                        && view.x_bounds[0].is_finite()
                        && view.x_bounds[1].is_finite()
                        && view.y_bounds[0].is_finite()
                        && view.y_bounds[1].is_finite()
                        && view.x_bounds[0] < view.x_bounds[1]
                        && view.y_bounds[0] < view.y_bounds[1] =>
                {
                    Some(view)
                }
                Some(_) => {
                    stale_reference = true;
                    None
                }
                None => None,
            };
        }
        self.pane_states
            .replace_all(restored_panes)
            .map_err(std::io::Error::other)?;
        let continuous_panes = self
            .pane_states
            .panes()
            .iter()
            .filter_map(|pane| {
                pane.continuous_edit
                    .as_ref()
                    .map(|context| (pane.id(), context.sources.clone()))
            })
            .collect::<Vec<_>>();
        for (pane_id, sources) in continuous_panes {
            if self.ensure_continuous_source_buffers(&sources).is_err() {
                if let Some(pane) = self.pane_states.get_mut(pane_id) {
                    pane.continuous_edit = None;
                }
                stale_reference = true;
            }
        }
        if self
            .pane_states
            .panes()
            .iter()
            .any(|pane| pane.removed_scenes_list)
        {
            self.refresh_scene_catalog()?;
        }
        self.pane_states
            .restore_allocation_state(snapshot.next_pane_id);
        if legacy_layout_identity_map.as_ref().is_none_or(|mapping| {
            !SessionSnapshot::normalize_legacy_layout_identities(
                mapping,
                &self.pane_states,
                &mut snapshot.pane_layout,
                &mut snapshot.restore_pane_layout,
            )
        }) {
            stale_reference = true;
        }
        if !self.pane_states.has_valid_focus() {
            let fallback = self
                .pane_states
                .panes()
                .first()
                .map(|pane| pane.id())
                .ok_or("session restoration produced no registered panes")?;
            self.pane_states.focus(fallback)?;
            stale_reference = true;
        }
        if snapshot.pane_layout.is_none() {
            if snapshot.pane_view_states.is_empty() && self.pane_states.panes().len() > 1 {
                let root_id = self
                    .pane_states
                    .panes()
                    .first()
                    .map(|pane| pane.id())
                    .ok_or("session restoration requires a registered root pane")?;
                let peers = self
                    .pane_states
                    .panes()
                    .iter()
                    .filter(|pane| pane.id() != root_id)
                    .map(|pane| pane.id())
                    .collect::<Vec<_>>();
                let selected_peer_id = snapshot
                    .selected_additional_pane_id
                    .filter(|pane_id| peers.contains(pane_id))
                    .or_else(|| {
                        peers
                            .get(snapshot.focused_secondary_index)
                            .copied()
                            .or_else(|| peers.first().copied())
                    });
                self.pane_states.preferred_other_pane_id = selected_peer_id;
                let focused = if snapshot.focused_pane_is_secondary {
                    selected_peer_id.unwrap_or(root_id)
                } else {
                    root_id
                };
                self.pane_states.focus(focused)?;
            } else if !snapshot.pane_view_states.is_empty() {
                let focused = if self.pane_states.get(snapshot.focused_pane_id).is_some() {
                    snapshot.focused_pane_id
                } else {
                    stale_reference = true;
                    self.pane_states.panes().first().map_or(1, |pane| pane.id())
                };
                self.pane_states.focus(focused)?;
            }
            let root_id = self
                .pane_states
                .panes()
                .first()
                .map(|pane| pane.id())
                .ok_or("session restoration requires a registered root pane")?;
            if snapshot.pane_view_states.is_empty()
                && self.pane_states.focused_id() != root_id
                && self.focused_registered_pane().is_some_and(|pane| {
                    pane.shared_scene
                        && pane.scene_id.is_some()
                        && pane.scene_id == self.focused_scene_id()
                })
            {
                let focused_id = self.pane_states.focused_id();
                let side_cursor = self
                    .pane_states
                    .get(focused_id)
                    .ok_or("restored focused pane was not registered")?
                    .cursor;
                let focused_buffer_id = self
                    .pane_buffer_identity(focused_id)
                    .ok_or("restored focused pane has no buffer identity")?
                    .to_owned();
                let focused_buffer = self
                    .editor
                    .get_buffer(&focused_buffer_id)
                    .ok_or("restored focused buffer was not registered")?;
                let row = side_cursor
                    .0
                    .min(focused_buffer.lines().len().saturating_sub(1));
                let column = side_cursor
                    .1
                    .min(grapheme_count(&focused_buffer.lines()[row]));
                self.pane_states
                    .get_mut(focused_id)
                    .ok_or("restored focused pane was not registered")?
                    .cursor = self.cursor;
                self.cursor = (row, column);
            }
        }
        // Opening the restored focused document above may have constructed a
        // temporary one-pane layout. Session geometry is authoritative when it
        // is valid; otherwise rebuild from every restored pane below. Keeping
        // that temporary layout here would silently strand the other restored
        // panes outside the visible tree after a stale/corrupt layout record.
        self.pane_layout = None;
        let mut invalid_layout = false;
        if let Some(mut layout) = snapshot.pane_layout.clone() {
            let available = self
                .pane_states
                .panes()
                .iter()
                .map(|pane| pane.id())
                .collect::<Vec<_>>();
            if layout.is_valid_subset_of_panes(&available) {
                let legacy_focus = layout.take_legacy_focus();
                let focused = if layout.contains(snapshot.focused_pane_id)
                    && self.pane_states.get(snapshot.focused_pane_id).is_some()
                {
                    snapshot.focused_pane_id
                } else if let Some(legacy) = legacy_focus.filter(|id| layout.contains(*id)) {
                    legacy
                } else if let Some(first) = layout.panes().first().copied() {
                    stale_reference = true;
                    first
                } else {
                    invalid_layout = true;
                    self.pane_states.focused_id()
                };
                self.pane_layout = Some(layout);
                if self.pane_states.focus(focused).is_err() {
                    invalid_layout = true;
                } else {
                    self.sync_focused_window(focused);
                }
            } else {
                invalid_layout = true;
            }
        }
        self.restore_pane_layout = snapshot.restore_pane_layout.clone().filter(|layout| {
            let available = self
                .pane_states
                .panes()
                .iter()
                .map(|pane| pane.id())
                .collect::<Vec<_>>();
            layout.is_valid_with_panes(&available)
        });
        invalid_layout |=
            snapshot.restore_pane_layout.is_some() && self.restore_pane_layout.is_none();
        // Migrate the old "hide references" flag to the unified pane
        // maximisation model. The complete recursive layout remains available
        // for explicit restore; no pane is removed or given special lifecycle.
        if snapshot.secondary_panes_hidden && self.restore_pane_layout.is_none() {
            if self.pane_layout.is_none() {
                self.ensure_manual_pane_layout()?;
            }
            if let Some(layout) = self.pane_layout.as_mut()
                && layout.pane_count() > 1
            {
                let restore = layout.clone();
                layout.only_focused(self.pane_states.focused_id())?;
                self.restore_pane_layout = Some(restore);
                self.editor_focus.set_enabled(true);
            }
        }
        if let Some(id) = snapshot
            .assembly_draft
            .as_deref()
            .and_then(|v| v.parse::<uuid::Uuid>().ok())
            .map(story_core::AssemblyDraftId)
        {
            match self.app.load_assembly_draft(id) {
                Ok(draft) => {
                    let buffer_key = format!("assembly-draft:{id}");
                    if !self
                        .editor
                        .get_buffer(&buffer_key)
                        .is_some_and(|buffer| buffer.dirty)
                    {
                        let mut lines = format_assembly_draft(&draft)
                            .lines()
                            .map(str::to_owned)
                            .collect::<Vec<_>>();
                        if lines.is_empty() {
                            lines.push(String::new());
                        }
                        self.editor.seed_loaded_buffer(buffer_key.clone(), lines);
                    }
                    self.editor.ensure_buffer(buffer_key);
                    self.set_focused_assembly_draft_identity(Some(id));
                    self.set_focused_pane_source_key(format!("assembly-draft:{id}"));
                    let title = self.assembly_title(draft.assembly_id);
                    if let Some(pane) = self.pane_states.get_mut(self.focused_pane_id()) {
                        pane.title = title;
                    }
                }
                Err(_) => {
                    stale_reference = true;
                    self.set_focused_assembly_draft_identity(None);
                }
            }
        }
        if !self
            .pane_states
            .panes()
            .iter()
            .any(|pane| pane.reading_document.is_some())
            && let Some(reading_id) = snapshot
                .reading_document
                .as_deref()
                .and_then(|value| value.parse::<uuid::Uuid>().ok())
                .map(story_core::ReadingId)
            && let Some(pane) = self.pane_states.get_mut(self.pane_states.focused_id())
        {
            pane.reading_document = Some(reading_id);
            pane.reading_offset = snapshot.reading_offset;
        }
        let mut reading_documents = self.app.list_reading_documents()?;
        reading_documents.extend(self.app.list_removed_reading_documents()?);
        let mut restored_reading_buffers = BTreeSet::new();
        for pane in self.pane_states.panes_mut() {
            let Some(reading_id) = pane.reading_document else {
                continue;
            };
            if let Some(document) = reading_documents
                .iter()
                .find(|document| document.id == reading_id)
            {
                let requested = usize::try_from(pane.reading_offset)?;
                let text = &document.extracted_text;
                let safe_offset = text.floor_char_boundary(requested.min(text.len()));
                pane.reading_offset = safe_offset as u64;
                if let Some(start) = pane.reading_selection_start {
                    let requested_start = usize::try_from(start)?;
                    if requested_start > text.len() {
                        pane.reading_selection_start = None;
                        stale_reference = true;
                    } else {
                        let safe_start = text.floor_char_boundary(requested_start);
                        if safe_start != requested_start {
                            pane.reading_selection_start = Some(safe_start as u64);
                            stale_reference = true;
                        }
                    }
                }
                restored_reading_buffers.insert(reading_id);
            } else {
                pane.reading_document = None;
                pane.reading_offset = 0;
                pane.reading_selection_start = None;
                stale_reference = true;
            }
        }
        for reading_id in restored_reading_buffers {
            let document = reading_documents
                .iter()
                .find(|document| document.id == reading_id)
                .expect("restored reading identity was validated above");
            self.editor.seed_loaded_buffer(
                reading_buffer_key(Some(reading_id), 0),
                document.extracted_text.lines().map(str::to_owned).collect(),
            );
        }
        let has_pane_view_records = !snapshot.pane_view_states.is_empty();
        self.workspace = if active_document_needs_external_review {
            Workspace::Outline
        } else if has_pane_view_records {
            self.focused_registered_pane()
                .map_or(Workspace::Dashboard, |pane| pane.workspace)
        } else {
            Workspace::ALL
                .iter()
                .copied()
                .find(|workspace| workspace.title().eq_ignore_ascii_case(&snapshot.workspace))
                .unwrap_or(Workspace::Dashboard)
        };
        if has_pane_view_records {
            // The focused pane's stable-identity record owns both its view and
            // selection. Top-level scene/workspace fields are only fallbacks
            // for pre-registry sessions and must not override a restored pane.
            self.selected = self
                .focused_registered_pane()
                .map_or(0, |pane| pane.selected);
        } else if matches!(self.workspace, Workspace::Outline | Workspace::Search) {
            let rows = outline_rows(self);
            if let Some(scene) = snapshot
                .selected_scene
                .as_deref()
                .and_then(|value| value.parse::<uuid::Uuid>().ok())
                .map(SceneId)
            {
                if self.workspace == Workspace::Outline {
                    self.selected = rows
                        .iter()
                        .position(|row| *row == OutlineRow::Scene(scene))
                        .unwrap_or_else(|| snapshot.selected.min(rows.len().saturating_sub(1)));
                } else {
                    let scenes = search_scene_rows_for_pane(self, self)?;
                    self.selected = scenes
                        .iter()
                        .position(|row| row.0 == scene)
                        .unwrap_or_else(|| snapshot.selected.min(scenes.len().saturating_sub(1)));
                }
            } else {
                self.selected = snapshot.selected.min(rows.len().saturating_sub(1));
            }
        } else {
            self.selected = snapshot
                .selected
                .min(self.scene_projection.scenes().len().saturating_sub(1));
        }
        let focused_selection_key = self
            .pane_states
            .get(self.pane_states.focused_id())
            .and_then(|pane| pane.selection_key.clone());
        self.restore_outliner_selection_key(focused_selection_key.as_deref());
        // New snapshots carry the pane's complete view state by stable ID.
        // Legacy primary/reference arrays above remain the fallback for old
        // snapshots; applying these keyed records last prevents array order or
        // active-pane aliases from becoming authoritative for a matching view.
        if !snapshot.pane_view_states.is_empty() {
            let restored_focused_id = self.pane_states.focused_id();
            let restored_focused_selection = self.selected;
            for saved in &snapshot.pane_view_states {
                if let Some(pane) = self.pane_states.get_mut(saved.pane_id)
                    && pane.source_key == saved.source_key
                {
                    let selected = if saved.pane_id == restored_focused_id {
                        restored_focused_selection
                    } else {
                        saved.selected
                    };
                    pane.workspace = saved.workspace;
                    pane.selected = selected;
                    pane.character_group_by = saved.character_group_by.clone();
                    pane.character_collapsed_groups =
                        saved.character_collapsed_groups.iter().cloned().collect();
                    pane.character_search_query = saved.character_search_query.clone();
                    pane.character_search_restore_id = saved.character_search_restore_id.clone();
                    pane.selection_key = saved.selection_key.clone();
                    pane.cursor = saved.cursor;
                    pane.scroll = saved.scroll;
                    pane.editor_selection = saved.editor_selection;
                    pane.narrowed_passage = saved.narrowed_passage;
                    pane.extra_cursors = saved.extra_cursors.clone();
                    pane.follow_context = saved.follow_context;
                    pane.shared_scene = saved.shared_scene;
                    pane.ownership = saved.ownership.clone();
                }
            }
            if let Some(saved) = snapshot
                .pane_view_states
                .iter()
                .find(|saved| saved.pane_id == self.pane_states.focused_id())
                && self
                    .pane_states
                    .get(saved.pane_id)
                    .is_some_and(|pane| pane.source_key == saved.source_key)
            {
                self.workspace = saved.workspace;
                self.cursor = saved.cursor;
                self.scroll = saved.scroll;
                self.editor_selection = saved.editor_selection;
                self.narrowed_passage = saved.narrowed_passage;
                self.extra_cursors = saved.extra_cursors.clone();
            }
        }
        // Pre-pane snapshots stored one planning board on the application.
        // Retain that context on the restored focused pane only when its own
        // pane record does not already contain a board.
        let focused_id = self.pane_states.focused_id();
        let needs_legacy_board = self
            .pane_states
            .get(focused_id)
            .is_some_and(|pane| pane.planning_board_id.is_none());
        if needs_legacy_board {
            if let Some(id) = legacy_planning_board_id
                && valid_planning_board_ids.contains(&id)
            {
                if let Some(pane) = self.pane_states.get_mut(focused_id) {
                    pane.planning_board_id = Some(id);
                    pane.planning_board_view =
                        legacy_planning_board_view.filter(|view| view.board_id == id);
                }
            } else if legacy_planning_board_id.is_some() {
                stale_reference = true;
            }
        }
        for pane in self.pane_states.panes_mut() {
            if let Some(path) = self
                .editor
                .get_buffer(&pane.source_key)
                .and_then(|buffer| buffer.named_path.as_deref())
            {
                pane.title = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
            }
        }
        if stale_reference {
            self.message =
                "Previous session restored; one removed scene or reading reference was skipped"
                    .into();
        }
        if active_document_needs_external_review {
            self.workspace = Workspace::Outline;
            if let Some(pane) = self.pane_states.get_mut(self.pane_states.focused_id()) {
                pane.workspace = Workspace::Outline;
            }
            self.message = "The last active manuscript document has external changes. Opened the outline without adopting either version; use Tools > Inspect Unicode for read-only review, then resolve the document conflict before editing or compiling.".into();
        }
        // Keep every successfully restored view addressable through one pane
        // tree. When an older or invalid snapshot has no usable tree, rebuild
        // a safe default from its retained registered views rather than leave
        // a parallel layout-less workspace active.
        if self.pane_layout.is_none() {
            self.ensure_manual_pane_layout()?;
        }
        if repaired_pane_ids {
            if stale_reference || active_document_needs_external_review {
                self.message
                    .push_str("; conflicting pane records were repaired");
            } else {
                self.message = "Previous session restored; conflicting pane records were repaired without changing document buffers".into();
            }
        }
        if invalid_layout {
            self.message
                .push_str("; invalid previous window layout was not restored");
        }
        show_recovered_manuscript_notice(self);
        Ok(())
    }
}

impl AppState {
    pub(super) fn prepare_to_quit(
        &mut self,
        discard_temporary: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.writing_challenge.is_active() {
            self.finish_active_challenge("quit")?;
        }
        if !self.project_transition.discarding_project_changes() {
            diagnostics::observe("shutdown-session-checkpoint", || self.save_session())?;
        }
        if discard_temporary {
            let project = self.app.project_root();
            let session_matches_checkpoint = match fs::read(self.session_path()) {
                Ok(bytes) => {
                    let observed = story_storage::sha256_bytes(&bytes);
                    self.project_session
                        .session_revision()
                        .is_some_and(|expected| expected == Some(observed.as_str()))
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => self
                    .project_session
                    .session_revision()
                    .is_some_and(|revision| revision.is_none()),
                Err(_) => false,
            };
            match self.app.project_has_unsaved_changes_including_files() {
                Ok(false) if session_matches_checkpoint => {
                    if let Err(error) = mark_staged_project_for_discard(project) {
                        self.message = format!(
                            "WIDE can exit, but the temporary project was retained because cleanup could not be recorded: {error}"
                        );
                        return Ok(());
                    }
                    if let Some(recent_path) = self.recent_projects.path()
                        && let Err(error) = forget_recent_project(recent_path, project)
                    {
                        self.message = format!(
                            "The temporary project is marked for safe cleanup, but its recent-project entry could not be updated: {error}"
                        );
                    }
                }
                Ok(true) | Ok(false) => {
                    self.message = format!(
                        "WIDE can exit; temporary project data were retained at {} because project files or the session changed after the discard decision",
                        project.display()
                    );
                }
                Err(error) => {
                    self.message = format!(
                        "WIDE can exit; temporary project data were retained at {} because their final integrity check failed: {error}",
                        project.display()
                    );
                }
            }
        }
        Ok(())
    }

    pub(super) fn checkpoint_for_signal_shutdown(&mut self) -> Vec<String> {
        let mut failures = Vec::new();
        if self.writing_challenge.is_active()
            && let Err(error) = self.finish_active_challenge("quit")
        {
            failures.push(format!("writing challenge recovery: {error}"));
        }
        if let Err(error) = self.save_all_dirty_buffers() {
            failures.push(format!("manuscript buffers: {error}"));
        }
        // Save the session even if a manuscript save conflicted. It holds the
        // still-dirty buffer text as a recovery copy for the next run.
        if let Err(error) = self.save_session() {
            failures.push(format!("session recovery: {error}"));
        }
        failures
    }
}
