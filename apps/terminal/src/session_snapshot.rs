use super::*;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct SessionSnapshot {
    #[serde(default)]
    pub(super) project_id: Option<story_core::ProjectId>,
    /// Shared file-browser location for author dialogs. A missing or stale
    /// directory is ignored during restoration and each dialog uses its
    /// normal starting location.
    #[serde(default)]
    pub(super) last_file_browser_directory: Option<String>,
    #[serde(default)]
    #[serde(alias = "scratch_recovery")]
    pub(super) buffer_recovery: Vec<pane_registry::RecoveryBuffer>,
    /// Read only as a fallback for legacy sessions without pane records.
    #[serde(default, skip_serializing)]
    pub(super) workspace: String,
    /// Read only for legacy selection restoration; modern selection is local
    /// to each pane's view snapshot.
    #[serde(default, skip_serializing)]
    pub(super) selected_scene: Option<String>,
    /// Read for legacy sessions only. New sessions store each pane's buffer
    /// identity in `pane_view_states` and must not persist a global active
    /// manuscript document identity.
    #[serde(default, skip_serializing)]
    pub(super) editing_scene: Option<String>,
    #[serde(default, skip_serializing)]
    pub(super) editing_content_unit: Option<String>,
    #[serde(default, skip_serializing)]
    pub(super) primary_pane_scene: Option<String>,
    #[serde(default, skip_serializing)]
    pub(super) primary_pane_content_unit: Option<String>,
    #[serde(default, skip_serializing)]
    pub(super) primary_pane_cursor: (usize, usize),
    #[serde(default, skip_serializing)]
    pub(super) primary_pane_scroll: usize,
    #[serde(default, skip_serializing)]
    pub(super) primary_pane_workspace: Workspace,
    #[serde(default, skip_serializing)]
    pub(super) primary_pane_selected: usize,
    #[serde(default, skip_serializing)]
    pub(super) primary_pane_selection_key: Option<String>,
    #[serde(default, skip_serializing)]
    pub(super) primary_editor_selection: Option<(usize, usize)>,
    #[serde(default, skip_serializing)]
    pub(super) primary_narrowed_passage: Option<(usize, usize)>,
    #[serde(default, skip_serializing)]
    pub(super) primary_extra_cursors: Vec<(usize, usize)>,
    #[serde(default, skip_serializing)]
    pub(super) cursor: (usize, usize),
    #[serde(default, skip_serializing)]
    pub(super) selected: usize,
    #[serde(default)]
    pub(super) narrowed_chapter: Option<String>,
    #[serde(default)]
    pub(super) narrowed_node: Option<String>,
    /// Legacy fallback; modern reading identity and offset belong to a pane.
    #[serde(default, skip_serializing)]
    pub(super) reading_document: Option<String>,
    #[serde(default, skip_serializing)]
    pub(super) reading_offset: u64,
    #[serde(default)]
    pub(super) editor_focus_mode: bool,
    #[serde(default = "default_split_ratio")]
    pub(super) horizontal_split_ratio: u16,
    #[serde(default = "default_split_ratio")]
    pub(super) vertical_split_ratio: u16,
    /// Retained for reading older session files; assembly identity is now in
    /// the owning pane's stable source key.
    #[serde(default, skip_serializing)]
    pub(super) assembly_draft: Option<String>,
    /// Legacy single-view fallback. Modern snapshots store board identity and
    /// viewport with the pane that displays them.
    #[serde(default, skip_serializing)]
    pub(super) planning_board_id: Option<String>,
    #[serde(default, skip_serializing)]
    pub(super) planning_board_view: Option<PlanningBoardView>,
    #[serde(default, skip_serializing)]
    pub(super) collapsed_outline_nodes: Vec<String>,
    #[serde(default)]
    pub(super) writing_stats_enabled: bool,
    #[serde(default)]
    pub(super) typed_characters: u64,
    #[serde(default)]
    pub(super) pasted_characters: u64,
    #[serde(default)]
    pub(super) successful_saves: u64,
    #[serde(default, skip_serializing)]
    pub(super) reference_scene: Option<String>,
    #[serde(default, skip_serializing)]
    pub(super) reference_scroll: usize,
    #[serde(default, skip_serializing)]
    pub(super) reference_scenes: Vec<String>,
    #[serde(default, skip_serializing)]
    pub(super) reference_sources: Vec<String>,
    #[serde(default, skip_serializing)]
    pub(super) reference_buffer_contents: Vec<String>,
    #[serde(default, skip_serializing)]
    pub(super) focused_secondary_index: usize,
    #[serde(default, skip_serializing)]
    pub(super) selected_additional_pane_id: Option<u64>,
    #[serde(default, skip_serializing)]
    pub(super) reference_scrolls: Vec<usize>,
    #[serde(default, skip_serializing)]
    pub(super) focused_pane_is_secondary: bool,
    #[serde(default, skip_serializing)]
    pub(super) reference_follow_modes: Vec<bool>,
    #[serde(default, skip_serializing)]
    pub(super) reference_shared_scenes: Vec<bool>,
    #[serde(default, skip_serializing)]
    pub(super) reference_cursors: Vec<(usize, usize)>,
    #[serde(default, skip_serializing)]
    pub(super) secondary_panes_hidden: bool,
    #[serde(default)]
    pub(super) pane_layout: Option<pane_layout::PaneLayout>,
    #[serde(default)]
    pub(super) restore_pane_layout: Option<pane_layout::PaneLayout>,
    /// Pane-local state keyed by stable identity. Legacy primary/reference
    /// arrays below remain readable while older session files are migrated.
    #[serde(default)]
    pub(super) pane_view_states: Vec<PaneViewSnapshot>,
    #[serde(default = "default_focused_pane_id")]
    pub(super) focused_pane_id: u64,
    #[serde(default)]
    pub(super) next_pane_id: Option<u64>,
    #[serde(default, skip_serializing)]
    pub(super) reference_layout_ids: Vec<Option<u64>>,
    #[serde(default, skip_serializing)]
    pub(super) reference_ownership: Vec<PaneOwnership>,
    #[serde(default, skip_serializing)]
    pub(super) reference_workspaces: Vec<Workspace>,
    #[serde(default, skip_serializing)]
    pub(super) reference_selections: Vec<usize>,
    #[serde(default, skip_serializing)]
    pub(super) reference_selection_keys: Vec<Option<String>>,
    #[serde(default, skip_serializing)]
    pub(super) reference_editor_selections: Vec<Option<(usize, usize)>>,
    #[serde(default, skip_serializing)]
    pub(super) reference_narrowed_passages: Vec<Option<(usize, usize)>>,
    #[serde(default, skip_serializing)]
    pub(super) reference_extra_cursors: Vec<Vec<(usize, usize)>>,
}

impl SessionSnapshot {
    pub(super) fn legacy_layout_identity_map(&self) -> Option<BTreeMap<u64, u64>> {
        let mut legacy_to_pane = BTreeMap::new();
        if self.pane_view_states.is_empty() {
            legacy_to_pane.insert(1, 1);
            for layout_id in self.reference_layout_ids.iter().flatten() {
                legacy_to_pane.insert(*layout_id, *layout_id);
            }
        } else {
            for pane in &self.pane_view_states {
                if let Some(layout_id) = pane.layout_id
                    && legacy_to_pane.insert(layout_id, pane.pane_id).is_some()
                {
                    return None;
                }
            }
        }
        Some(legacy_to_pane)
    }

    pub(super) fn normalize_legacy_layout_identities(
        legacy_to_pane: &BTreeMap<u64, u64>,
        panes: &PaneStates,
        active: &mut Option<pane_layout::PaneLayout>,
        restore: &mut Option<pane_layout::PaneLayout>,
    ) -> bool {
        fn remap(
            layout: &mut pane_layout::PaneLayout,
            legacy_to_pane: &BTreeMap<u64, u64>,
            panes: &PaneStates,
        ) -> bool {
            let mut mapping = Vec::new();
            let mut destinations = BTreeSet::new();
            for layout_id in layout.panes() {
                let pane_id = legacy_to_pane
                    .get(&layout_id)
                    .copied()
                    .or_else(|| panes.get(layout_id).map(|pane| pane.pane_id));
                let Some(pane_id) = pane_id.filter(|pane_id| panes.get(*pane_id).is_some()) else {
                    return false;
                };
                if !destinations.insert(pane_id) {
                    return false;
                }
                mapping.push((layout_id, pane_id));
            }
            layout.remap_panes(&mapping).is_ok()
        }

        let mut normalized_active = active.clone();
        let mut normalized_restore = restore.clone();
        if normalized_active
            .as_mut()
            .is_some_and(|layout| !remap(layout, legacy_to_pane, panes))
            || normalized_restore
                .as_mut()
                .is_some_and(|layout| !remap(layout, legacy_to_pane, panes))
        {
            return false;
        }
        *active = normalized_active;
        *restore = normalized_restore;
        true
    }

    pub(super) fn repair_duplicate_pane_ids(&mut self) -> Result<bool, pane_layout::LayoutError> {
        let identities = self
            .pane_view_states
            .iter()
            .map(|pane| pane.pane_id)
            .collect::<BTreeSet<_>>();
        if identities.len() == self.pane_view_states.len() {
            return Ok(false);
        }
        let mut next = identities
            .last()
            .copied()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(pane_layout::LayoutError::PaneIdExhausted)?
            .max(self.next_pane_id.unwrap_or(1));
        // The legacy layout focus disambiguates duplicate pane records. The
        // standalone session focus ID may itself collide with a stale pane ID.
        let focused_layout = self
            .pane_layout
            .as_mut()
            .and_then(pane_layout::PaneLayout::take_legacy_focus);
        let mut retained = BTreeSet::new();
        for pane in &mut self.pane_view_states {
            if retained.insert(pane.pane_id) {
                continue;
            }
            let identity = next;
            next = next
                .checked_add(1)
                .ok_or(pane_layout::LayoutError::PaneIdExhausted)?;
            pane.pane_id = identity;
            if focused_layout.is_some() && pane.layout_id == focused_layout {
                self.focused_pane_id = identity;
            }
        }
        self.next_pane_id = Some(next);
        Ok(true)
    }
}

pub(super) fn read_session_snapshot(
    path: &Path,
    project_id: story_core::ProjectId,
) -> Result<Option<(SessionSnapshot, String)>, Box<dyn std::error::Error>> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Could not read the previous session: {error}").into()),
    };
    Ok(Some((
        parse_session_snapshot(path, project_id, &bytes)?,
        story_storage::sha256_bytes(&bytes),
    )))
}

pub(super) fn parse_session_snapshot(
    path: &Path,
    project_id: story_core::ProjectId,
    bytes: &[u8],
) -> Result<SessionSnapshot, Box<dyn std::error::Error>> {
    let snapshot: SessionSnapshot = serde_json::from_slice(bytes).map_err(|error| {
        format!(
            "The saved session at {} is invalid: {error}. Preserve and move that file before opening this project.",
            path.display()
        )
    })?;
    if let Some(id) = snapshot.project_id
        && id != project_id
    {
        return Err(format!(
            "The saved session at {} belongs to another project. Preserve and move that file before opening this project.",
            path.display()
        )
        .into());
    }
    if snapshot
        .buffer_recovery
        .iter()
        .any(|buffer| !buffer.has_lines())
    {
        return Err(format!(
            "The saved session at {} is invalid: a recovered buffer has no lines. Preserve and move that file before opening this project.",
            path.display()
        )
        .into());
    }
    let mut identities = std::collections::BTreeSet::new();
    if snapshot
        .buffer_recovery
        .iter()
        .any(|buffer| !buffer.has_supported_identity() || !identities.insert(buffer.id()))
    {
        return Err(format!(
            "The saved session at {} is invalid: recovered buffers have an unsupported or duplicate identity. Preserve and move that file before opening this project.",
            path.display()
        )
        .into());
    }
    Ok(snapshot)
}

pub(super) fn publish_session_checkpoint(
    temporary: tempfile::NamedTempFile,
    path: &Path,
    previous: Option<&[u8]>,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::Read;
    let unchanged = match (fs::File::open(path), previous) {
        (Err(error), None) if error.kind() == io::ErrorKind::NotFound => true,
        (Err(error), Some(_)) if error.kind() == io::ErrorKind::NotFound => false,
        (Err(error), _) => return Err(error.into()),
        (Ok(_), None) => false,
        (Ok(mut file), Some(expected)) => {
            let mut buffer = [0; 8192];
            let mut matches = true;
            for chunk in expected.chunks(buffer.len()) {
                match file.read_exact(&mut buffer[..chunk.len()]) {
                    Ok(()) if &buffer[..chunk.len()] == chunk => {}
                    Ok(()) => {
                        matches = false;
                        break;
                    }
                    Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                        matches = false;
                        break;
                    }
                    Err(error) => return Err(error.into()),
                }
            }
            matches && file.read(&mut buffer[..1])? == 0
        }
    };
    if !unchanged {
        return Err(
            "The saved session changed outside WIDE; preserve it and resolve the conflict before checkpointing."
                .into(),
        );
    }
    temporary.persist(path)?;
    Ok(())
}
