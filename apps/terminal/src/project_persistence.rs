//! Buffer persistence and project save/discard transitions.
//!
//! These operations preserve the existing revision checks and explicit author
//! decisions while keeping persistence transitions out of the terminal root.

use super::*;

impl AppState {
    pub(super) fn save_buffer(&mut self, as_new: bool) -> Result<(), Box<dyn std::error::Error>> {
        let id = self
            .focused_registered_buffer_identity()
            .ok_or("no buffer is focused")?
            .to_owned();
        if as_new {
            return self.start_file_browser(FileBrowserPurpose::SaveBufferAs);
        }
        let buffer = self
            .editor
            .get_buffer(&id)
            .ok_or("focused buffer is not loaded")?;
        if let Some(path) = buffer.named_path.clone() {
            self.save_named_buffer(&id, &path, false)
        } else if id.starts_with("scratch-buffer:") {
            self.start_file_browser(FileBrowserPurpose::SaveBufferAs)
        } else if id.starts_with("scene:") || id.starts_with("content-unit:") {
            self.persist_manuscript_buffer(&id)?;
            self.message = "Buffer written to project working state; Save Project commits the project baseline".into();
            Ok(())
        } else if id.starts_with("assembly-draft:") {
            self.save_assembly_buffer(&id)?;
            self.message = "Assembly written to project working state; Save Project commits the project baseline".into();
            Ok(())
        } else {
            Err("This buffer has no writable document destination; use Save Buffer As".into())
        }
    }

    pub(super) fn save_named_buffer(
        &mut self,
        id: &str,
        path: &Path,
        first_save: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        diagnostics::observe_buffer_persistence(id, "buffer-file-save", || {
            self.save_named_buffer_impl(id, path, first_save)
        })
    }

    pub(super) fn write_new_external_text_file(
        &self,
        destination: &Path,
        text: &str,
    ) -> Result<PathBuf, Box<dyn std::error::Error>> {
        use std::io::Write as _;

        let parent = destination
            .parent()
            .ok_or("choose a destination folder")?
            .canonicalize()?;
        let project_root = self.app.project_root().canonicalize()?;
        if parent.starts_with(&project_root) {
            return Err("Choose a folder outside the project so the export remains independent of manuscript storage".into());
        }
        let file_name = destination
            .file_name()
            .filter(|name| !name.is_empty())
            .ok_or("enter a filename")?;
        let destination = parent.join(file_name);
        if fs::symlink_metadata(&destination).is_ok() {
            return Err(format!(
                "{} already exists; choose another filename. Existing files are never overwritten",
                destination.display()
            )
            .into());
        }
        let mut output = tempfile::NamedTempFile::new_in(&parent)?;
        output.write_all(text.as_bytes())?;
        output.as_file().sync_all()?;
        output
            .persist_noclobber(&destination)
            .map_err(|error| error.error)?;
        fs::File::open(parent)?.sync_all()?;
        Ok(destination)
    }

    pub(super) fn save_named_buffer_impl(
        &mut self,
        id: &str,
        path: &Path,
        first_save: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write as _;
        let buffer = self
            .editor
            .get_buffer(id)
            .ok_or("source buffer is no longer loaded")?;
        let text = buffer.join("\n");
        let expected = buffer.saved_hash.clone();
        let parent = path.parent().ok_or("choose a destination directory")?;
        if parent
            .canonicalize()?
            .starts_with(self.app.project_root().canonicalize()?)
        {
            return Err(
                "Choose a destination outside the project folder so the buffer remains independent of project recovery and discard".into(),
            );
        }
        let mut output = tempfile::NamedTempFile::new_in(parent)?;
        output.write_all(text.as_bytes())?;
        output.as_file().sync_all()?;
        if first_save {
            output
                .persist_noclobber(path)
                .map_err(|error| error.error)?;
        } else {
            let metadata = fs::symlink_metadata(path)?;
            if !metadata.file_type().is_file()
                || story_storage::sha256_bytes(&fs::read(path)?) != expected
            {
                return Err("The destination changed outside WIDE; use Save Buffer As or resolve the conflict".into());
            }
            output.persist(path).map_err(|error| error.error)?;
        }
        fs::File::open(parent)?.sync_all()?;
        let hash = story_storage::sha256_bytes(text.as_bytes());
        let saved_id = if id.starts_with("scratch-buffer:") {
            id.to_owned()
        } else {
            let copy = self
                .editor
                .get_buffer(id)
                .ok_or("saved buffer is no longer loaded")?
                .clone();
            let new_id = self.editor.create_scratch_buffer();
            *self
                .editor
                .get_buffer_mut(&new_id)
                .ok_or("named buffer allocation failed")? = copy;
            let pane = self
                .pane_states
                .get_mut(self.pane_states.focused_id())
                .ok_or("focused pane is no longer registered")?;
            pane.source_key = new_id.clone();
            pane.scene_id = None;
            pane.shared_scene = false;
            new_id
        };
        let buffer = self
            .editor
            .get_buffer_mut(&saved_id)
            .ok_or("saved buffer is no longer loaded")?;
        buffer.named_path = Some(path.to_owned());
        buffer.saved_hash = hash;
        buffer.dirty = false;
        if saved_id.starts_with("scratch-buffer:") {
            for pane in &mut self.pane_states.panes {
                if pane.source_key == saved_id {
                    pane.title = path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                }
            }
        }
        self.message = "Buffer saved".into();
        self.save_session()?;
        Ok(())
    }

    pub(super) fn save(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            self.persist_challenge_draft()?;
            let buffer_id = self
                .focused_registered_buffer_identity()
                .ok_or("challenge buffer is not loaded")?
                .to_owned();
            self.editor
                .get_buffer_mut(&buffer_id)
                .ok_or("challenge buffer is not loaded")?
                .dirty = false;
            self.message =
                "Challenge draft checkpointed separately; it has not changed manuscript prose"
                    .into();
            return Ok(());
        }
        if self.focused_pane_is_scratch_buffer() {
            return self.save_buffer(false);
        }
        if let Some(draft_id) = self.focused_assembly_draft_id() {
            let draft = self.app.load_assembly_draft(draft_id)?;
            self.ensure_assembly_scenes_clean(&draft)?;
            let buffer_key = format!("assembly-draft:{draft_id}");
            let draft_text = self
                .editor
                .get_buffer(&buffer_key)
                .ok_or("assembly draft buffer is not loaded")?
                .join("\n");
            match parse_assembly_draft(&draft, &draft_text) {
                Ok(items) => match self.app.replace_assembly_draft_items(draft_id, &items) {
                    Ok(()) => match self.app.commit_assembly_draft(draft_id) {
                        Ok(()) => {
                            self.refresh_assembly_scene_buffers(&items)?;
                            self.set_focused_assembly_draft_identity(None);
                            self.editor
                                .get_buffer_mut(&buffer_key)
                                .ok_or("assembly draft buffer was unloaded during save")?
                                .dirty = false;
                            if self.writing_stats_enabled {
                                self.successful_saves = self.successful_saves.saturating_add(1);
                            }
                            self.message =
                                "Saved all assembly scene files through journaled writes".into();
                            self.refresh()?;
                            self.switch(Workspace::Outline);
                        }
                        Err(error) => {
                            self.message =
                                format!("Assembly save can be resumed; draft retained: {error}")
                        }
                    },
                    Err(error) => {
                        self.message = format!("Assembly draft was not replaced: {error}")
                    }
                },
                Err(error) => {
                    self.message = format!(
                        "The assembly draft structure changed; no files were replaced: {error}"
                    )
                }
            }
            return Ok(());
        }
        let (focused_scene, focused_content_unit) = self.focused_manuscript_document_ids();
        let focused_buffer_id = self.focused_registered_buffer_identity().map(str::to_owned);
        let focused_buffer_dirty = focused_buffer_id.as_deref().is_some_and(|buffer_id| {
            self.editor
                .get_buffer(buffer_id)
                .is_some_and(|buffer| buffer.dirty)
        });
        if focused_buffer_dirty && focused_scene.is_none() && focused_content_unit.is_none() {
            return Err(io::Error::other(
                "This edited buffer is not attached to a manuscript document. Its text remains open and unsaved; open or create a document before saving.",
            )
            .into());
        }
        if focused_scene.is_none() && focused_content_unit.is_none() {
            self.message = "No manuscript document is selected; focus one before saving.".into();
            return Ok(());
        }
        if let Some(id) = focused_scene {
            match self.persist_manuscript_buffer(&format!("scene:{id}")) {
                Ok(()) => {
                    self.queue_background_grammar_check(id)?;
                    self.record_tutorial_action("save");
                    if self.writing_stats_enabled {
                        self.successful_saves = self.successful_saves.saturating_add(1);
                    }
                    self.message = manual_save_confirmation();
                    if self.app.should_prompt_for_missing_scene_time(id)? {
                        self.message =
                            "Saved. Story dates are optional; add them in Timeline when useful."
                                .into();
                    }
                }
                Err(e) => self.message = format!("Save conflict/error: {e}"),
            }
        }
        if let Some(id) = focused_content_unit {
            match self.persist_manuscript_buffer(&format!("content-unit:{id}")) {
                Ok(()) => {
                    if self.writing_stats_enabled {
                        self.successful_saves = self.successful_saves.saturating_add(1);
                    }
                    self.message = manual_save_confirmation();
                }
                Err(error) => self.message = format!("Save conflict/error: {error}"),
            }
        }
        let focused_buffer_still_dirty = focused_buffer_id.as_deref().is_some_and(|buffer_id| {
            self.editor
                .get_buffer(buffer_id)
                .is_some_and(|buffer| buffer.dirty)
        });
        if !focused_buffer_still_dirty {
            self.refresh()?;
        }
        Ok(())
    }

    /// Persist a manuscript buffer by its stable document identity rather than
    /// assuming that the focused pane is the document being acted upon. Tool
    /// panes such as Unicode review can retain focus while editing a referenced
    /// manuscript buffer.
    pub(super) fn persist_manuscript_buffer(
        &mut self,
        buffer_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        diagnostics::observe_buffer_persistence(buffer_id, "manuscript-buffer-save", || {
            self.persist_manuscript_buffer_impl(buffer_id)
        })
    }

    pub(super) fn persist_manuscript_buffer_impl(
        &mut self,
        buffer_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let buffer = self
            .editor
            .get_buffer(buffer_id)
            .ok_or_else(|| io::Error::other("manuscript buffer is not loaded"))?;
        let canonical_text = buffer.join("\n");
        let expected_hash = buffer.saved_hash.clone();
        let text = manuscript_storage_text(&canonical_text, &self.editor_preferences.line_ending);
        let (new_hash, saved_scene_words) = if let Some(identity) = buffer_id.strip_prefix("scene:")
        {
            let scene = SceneId(uuid::Uuid::parse_str(identity)?);
            let words = buffer.word_count(self.word_count_policy_for_scene(Some(scene)));
            (
                self.app
                    .save_scene_text(scene, Some(&expected_hash), &text)?,
                Some((scene, words)),
            )
        } else if let Some(identity) = buffer_id.strip_prefix("content-unit:") {
            let document = story_core::ContentUnitId(uuid::Uuid::parse_str(identity)?);
            (
                self.app
                    .save_content_unit_text(document, Some(&expected_hash), &text)?,
                None,
            )
        } else {
            return Err(io::Error::other("buffer identity is not a manuscript document").into());
        };
        self.editor.mark_saved(buffer_id, new_hash);
        if let Some((scene, words)) = saved_scene_words
            && let Some(row) = self
                .scenes
                .iter_mut()
                .chain(self.removed_scene_rows.iter_mut())
                .find(|row| row.0 == scene)
        {
            row.3 = words;
        }
        Ok(())
    }

    pub(super) fn refresh_saved_scene_buffer(
        &mut self,
        scene: SceneId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let buffer_id = format!("scene:{scene}");
        let (text, saved_hash) = self.app.load_scene_text(scene)?;
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("saved scene buffer is not loaded")?;
        buffer.replace_lines(manuscript_editor_lines(&text));
        if buffer.is_empty() {
            buffer.push(String::new());
        }
        buffer.saved_hash = saved_hash;
        buffer.dirty = false;
        Ok(())
    }

    pub(super) fn save_all_dirty_buffers(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let result =
            diagnostics::observe("save-dirty-buffers", || self.save_all_dirty_buffers_impl());
        self.project_persistence_failed = result.is_err();
        result
    }
    pub(super) fn save_all_dirty_buffers_impl(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            self.persist_challenge_draft()?;
        }
        let buffers = self
            .editor
            .dirty_buffer_ids()
            .into_iter()
            .filter(|id| id.starts_with("scene:") || id.starts_with("content-unit:"))
            .collect::<Vec<_>>();
        let mut saved_any = false;
        let mut failures = Vec::new();
        for buffer_id in buffers {
            let result = self.persist_manuscript_buffer(&buffer_id);
            match result {
                Ok(()) => {
                    if let Some(identity) = buffer_id.strip_prefix("scene:")
                        && let Ok(identity) = uuid::Uuid::parse_str(identity)
                    {
                        let _ = self.queue_background_grammar_check(SceneId(identity));
                    }
                    saved_any = true;
                    if self.writing_stats_enabled {
                        self.successful_saves = self.successful_saves.saturating_add(1);
                    }
                }
                Err(error) => failures.push(format!("{buffer_id}: {error}")),
            }
        }
        let dirty_unattached_buffers = self.editor.dirty_unattached_buffer_count();
        if dirty_unattached_buffers > 0 {
            failures.push(format!(
                "{dirty_unattached_buffers} unattached editor buffer(s) remain unsaved; open or create a document before saving"
            ));
        }
        if saved_any {
            self.record_tutorial_action("save");
        }
        if failures.is_empty() {
            self.message = manual_save_confirmation();
            Ok(())
        } else {
            let details = failures.join("; ");
            self.message = format!(
                "Save All saved available documents; {} document(s) still need attention or conflict resolution: {details}",
                failures.len()
            );
            Err(io::Error::other(self.message.clone()).into())
        }
    }

    pub(super) fn save_all_before_transition(
        &mut self,
        operation: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let prior_message = self.message.clone();
        let unresolved_before_save = self
            .editor
            .dirty_buffer_ids()
            .into_iter()
            .filter(|id| {
                !id.starts_with("scene:")
                    && !id.starts_with("content-unit:")
                    && !id.starts_with("scratch-buffer:")
            })
            .count();
        if unresolved_before_save > 0 {
            return Err(io::Error::other(format!(
                "{operation} was not started; {unresolved_before_save} dirty editor buffer(s) remain unresolved"
            ))
            .into());
        }
        self.save_all_dirty_buffers()?;
        let unresolved = self
            .editor
            .dirty_buffer_ids()
            .into_iter()
            .filter(|id| !id.starts_with("scratch-buffer:"))
            .collect::<Vec<_>>();
        if !unresolved.is_empty() {
            return Err(io::Error::other(format!(
                "{operation} was not started; {} dirty editor buffer(s) remain unresolved",
                unresolved.len()
            ))
            .into());
        }

        self.message = prior_message;
        Ok(())
    }

    pub(super) fn project_has_unsaved_changes(&self) -> bool {
        self.editor.has_dirty_project_buffers()
            || self.app.project_has_unsaved_changes().unwrap_or(true)
    }

    pub(super) fn project_replacement_requires_confirmation(
        &self,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        Ok(self.editor.has_dirty_buffers()
            || (self.temporary_project && self.scratch_guard.is_none())
            || self.app.project_has_unsaved_changes_including_files()?)
    }

    pub(super) fn validate_dirty_manuscript_revisions(
        &self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        for id in self.editor.dirty_buffer_ids() {
            let (title, current_hash) =
                if let Some(identity) = id.strip_prefix("scene:") {
                    let record = self
                        .app
                        .get_scene(SceneId(uuid::Uuid::parse_str(identity)?))?;
                    (record.scene.title, record.content_hash)
                } else if let Some(identity) = id.strip_prefix("content-unit:") {
                    let record = self.app.get_content_unit(story_core::ContentUnitId(
                        uuid::Uuid::parse_str(identity)?,
                    ))?;
                    (record.title, record.content_hash)
                } else {
                    continue;
                };
            let buffer = self
                .editor
                .get_buffer(&id)
                .ok_or("dirty manuscript buffer is not loaded")?;
            if buffer.saved_hash != current_hash {
                return Err(io::Error::other(format!(
                    "Cannot save project: '{title}' has a newer saved version. Resolve the document conflict before saving."
                ))
                .into());
            }
        }
        Ok(())
    }

    pub(super) fn persist_project_buffers(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.app.validate_project_save_preconditions()?;
        self.validate_dirty_manuscript_revisions()?;
        let unattached = self.editor.dirty_unattached_buffer_count();
        if unattached > 0 {
            return Err(io::Error::other(format!(
                "{unattached} unattached editor buffer(s) remain unsaved; open or create a document before saving"
            ))
            .into());
        }
        let mut assembly_scenes = std::collections::HashMap::new();
        for id in self.editor.dirty_buffer_ids() {
            if let Some(identity) = id.strip_prefix("assembly-draft:") {
                let draft = self.app.load_assembly_draft(story_core::AssemblyDraftId(
                    uuid::Uuid::parse_str(identity)?,
                ))?;
                self.ensure_assembly_scenes_clean(&draft)?;
                let buffer = self
                    .editor
                    .get_buffer(&id)
                    .ok_or("assembly buffer is unavailable")?;
                let items = parse_assembly_draft(&draft, &buffer.join("\n"))?;
                for (scene, text) in &items {
                    let hash = story_storage::sha256_bytes(text.as_bytes());
                    if let Some(previous) = assembly_scenes.insert(*scene, hash.clone())
                        && previous != hash
                    {
                        return Err(io::Error::other(
                                "Cannot save project: edited assembly drafts include the same scene with different text. Save or resolve the drafts individually.",
                            )
                            .into());
                    }
                }
                self.app.validate_assembly_draft_items(draft.id, &items)?;
            }
        }
        self.save_all_dirty_buffers()?;
        for id in self
            .editor
            .dirty_buffer_ids()
            .into_iter()
            .filter(|id| id.starts_with("assembly-draft:"))
        {
            self.save_assembly_buffer(&id)?;
        }
        Ok(())
    }

    pub(super) fn save_project(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let result = diagnostics::observe("save-project", || {
            self.persist_project_buffers()?;
            self.save_session()?;
            self.app.save_project_state()?;
            self.message = manual_save_confirmation();
            Ok(())
        });
        self.project_persistence_failed = result.is_err();
        result
    }

    pub(super) fn save_assembly_buffer(
        &mut self,
        id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        diagnostics::observe_buffer_persistence(id, "assembly-buffer-save", || {
            let draft_id = story_core::AssemblyDraftId(uuid::Uuid::parse_str(
                id.trim_start_matches("assembly-draft:"),
            )?);
            let draft = self.app.load_assembly_draft(draft_id)?;
            self.ensure_assembly_scenes_clean(&draft)?;
            let text = self
                .editor
                .get_buffer(id)
                .ok_or("assembly buffer is unavailable")?
                .join("\n");
            let items = parse_assembly_draft(&draft, &text)?;
            self.app.replace_assembly_draft_items(draft_id, &items)?;
            self.app.save_assembly_draft(draft_id)?;
            self.refresh_assembly_scene_buffers(&items)?;
            self.editor
                .get_buffer_mut(id)
                .ok_or("assembly buffer is unavailable")?
                .dirty = false;
            Ok(())
        })
    }

    pub(super) fn ensure_assembly_scenes_clean(
        &self,
        draft: &story_core::AssemblyDraft,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if draft.items.iter().any(|item| {
            self.editor
                .get_buffer(&format!("scene:{}", item.scene_id))
                .is_some_and(|buffer| buffer.dirty)
        }) {
            return Err(io::Error::other(
                "Save or resolve the separately open manuscript buffers before saving this assembly; both sets of edits remain open",
            )
            .into());
        }
        Ok(())
    }

    pub(super) fn refresh_assembly_scene_buffers(
        &mut self,
        items: &[(SceneId, String)],
    ) -> Result<(), Box<dyn std::error::Error>> {
        for (scene, text) in items {
            let buffer_id = format!("scene:{scene}");
            if self
                .editor
                .get_buffer(&buffer_id)
                .is_some_and(|buffer| buffer.join("\n") != *text)
            {
                self.push_undo_for_buffer(&buffer_id);
                self.refresh_saved_scene_buffer(*scene)?;
            }
        }
        Ok(())
    }

    pub(super) fn discard_project_changes(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.discard_project_changes_with_scratch(ScratchDiscardPolicy::RequireResolution)
    }

    pub(super) fn discard_project_changes_with_scratch(
        &mut self,
        scratch_policy: ScratchDiscardPolicy,
    ) -> Result<(), Box<dyn std::error::Error>> {
        diagnostics::observe("discard-project", || {
            if self.temporary_project
                && scratch_policy == ScratchDiscardPolicy::RequireResolution
                && self
                    .editor
                    .dirty_buffer_ids()
                    .iter()
                    .any(|id| id.starts_with("scratch-buffer:"))
            {
                return Err("Save or explicitly discard each unsaved scratch buffer before discarding the temporary project".into());
            }
            if scratch_policy == ScratchDiscardPolicy::Discard
                && self.editor.dirty_buffer_ids().iter().any(|id| {
                    id.starts_with("scratch-buffer:")
                        && self
                            .editor
                            .get_buffer(id)
                            .is_some_and(|buffer| buffer.named_path.is_some())
                })
            {
                return Err("A named external text buffer has unsaved edits; save it or cancel before discarding".into());
            }
            let project_root = self.app.project_root().canonicalize()?;
            for id in self.editor.loaded_buffer_ids() {
                if id.starts_with("scratch-buffer:")
                    && let Some(path) = self
                        .editor
                        .get_buffer(&id)
                        .and_then(|buffer| buffer.named_path.as_deref())
                {
                    let parent = path
                        .parent()
                        .ok_or("scratch buffer has no parent directory")?;
                    let parent = match parent.canonicalize() {
                        Ok(parent) => parent,
                        Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                        Err(error) => return Err(error.into()),
                    };
                    if parent.starts_with(&project_root) {
                        return Err("A scratch buffer is saved inside this project; use Save Buffer As to save it outside the project before discarding".into());
                    }
                }
            }
            self.save_session()?;
            self.app.discard_project_changes()?;
            let scenes = self
                .app
                .list_scenes(true)?
                .into_iter()
                .map(|record| record.scene.id)
                .collect::<BTreeSet<_>>();
            let documents = self
                .app
                .list_content_units(true)?
                .into_iter()
                .map(|record| record.id)
                .collect::<BTreeSet<_>>();
            let drafts = self
                .app
                .list_assembly_drafts()?
                .into_iter()
                .map(|draft| (draft.id, draft))
                .collect::<BTreeMap<_, _>>();
            for id in self.editor.loaded_buffer_ids() {
                let restored = if let Some(identity) = id.strip_prefix("scene:") {
                    let identity = SceneId(uuid::Uuid::parse_str(identity)?);
                    scenes
                        .contains(&identity)
                        .then(|| self.app.load_scene_text(identity))
                        .transpose()?
                } else if let Some(identity) = id.strip_prefix("content-unit:") {
                    let identity = story_core::ContentUnitId(uuid::Uuid::parse_str(identity)?);
                    documents
                        .contains(&identity)
                        .then(|| self.app.load_content_unit_text(identity))
                        .transpose()?
                } else if let Some(identity) = id.strip_prefix("assembly-draft:") {
                    let identity = story_core::AssemblyDraftId(uuid::Uuid::parse_str(identity)?);
                    drafts.get(&identity).map(|draft| {
                        let text = format_assembly_draft(draft);
                        let hash = story_storage::sha256_bytes(text.as_bytes());
                        (text, hash)
                    })
                } else {
                    continue;
                };
                if let Some((text, hash)) = restored {
                    let buffer = self
                        .editor
                        .get_buffer_mut(&id)
                        .ok_or("restored buffer is unavailable")?;
                    buffer.replace_lines(manuscript_editor_lines(&text));
                    buffer.saved_hash = hash;
                    buffer.dirty = false;
                    buffer.undo_stack.clear();
                    buffer.redo_stack.clear();
                } else {
                    for pane in &mut self.pane_states.panes {
                        if pane.source_key == id {
                            pane.source_key = String::new();
                            pane.scene_id = None;
                            pane.workspace = Workspace::Outline;
                            pane.title = "Outline".into();
                            pane.content.clear();
                            pane.cursor = (0, 0);
                            pane.scroll = 0;
                            pane.editor_selection = None;
                        }
                    }
                    #[cfg(test)]
                    if self.editor.active_id() == id {
                        self.editor.activate("manuscript-editor");
                    }
                    self.editor.remove_buffer(&id);
                }
            }
            if scratch_policy == ScratchDiscardPolicy::Discard {
                for id in self.editor.dirty_buffer_ids() {
                    if id.starts_with("scratch-buffer:") {
                        self.editor.clear_scratch_buffer(&id);
                    }
                }
            }
            self.refresh()?;
            if let Some(id) = self.focused_registered_buffer_identity().map(str::to_owned) {
                self.clamp_focused_editor_view_after_text_change(&id);
            }
            if let Err(error) = self.save_session() {
                return Err(format!(
                    "Project changes were discarded, but the updated session could not be saved: {error}"
                )
                .into());
            }
            self.project_persistence_failed = false;
            self.message = "Project changes discarded · attachments and templates retained".into();
            Ok(())
        })
    }
}
