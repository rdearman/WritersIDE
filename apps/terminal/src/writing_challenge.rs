use super::*;

impl AppState {
    pub(super) fn open_challenge_setup(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            self.message = "Finish the active Write or Die session before starting another".into();
            return Ok(());
        }
        let config = load_challenge_config(self.app.project_root())?;
        let destinations = self
            .scenes
            .iter()
            .map(|(id, title, _, _)| (*id, title.clone()))
            .collect();
        self.menu = None;
        self.command_palette = None;
        self.challenge_setup = Some(ChallengeSetupDialog {
            target_words: "500".into(),
            duration_minutes: "10".into(),
            mode: "pressure".into(),
            inactivity_seconds: config.kamikaze_idle_seconds.to_string(),
            grace_pauses: config.grace_pauses.to_string(),
            deletion_words: config.deletion_words_per_penalty.to_string(),
            destinations,
            destination: None,
            focus: 0,
        });
        Ok(())
    }

    pub(super) fn open_challenge_draft_picker(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            self.message =
                "Finish the active Write or Die session before reviewing saved drafts".into();
            return Ok(());
        }
        let drafts = load_challenge_draft_files(self.app.project_root())?;
        if drafts.is_empty() {
            self.message = "No recoverable challenge drafts".into();
            return Ok(());
        }
        self.menu = None;
        self.command_palette = None;
        self.challenge_draft_picker = Some(ChallengeDraftPicker {
            drafts,
            selected: 0,
            confirming_discard: false,
        });
        Ok(())
    }

    pub(super) fn start_challenge_draft_save(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(draft) = self
            .challenge_draft_picker
            .as_ref()
            .and_then(|picker| picker.drafts.get(picker.selected))
            .cloned()
        else {
            self.message = "Select a recovered draft first".into();
            return Ok(());
        };
        let chapters = self
            .app
            .list_structural_nodes()?
            .into_iter()
            .filter(|node| node.kind == "chapter" && !node.archived)
            .map(|node| (node.id, node.title))
            .collect::<Vec<_>>();
        if chapters.is_empty() {
            self.message = "Create a Chapter before saving this draft as a new Scene".into();
            return Ok(());
        }
        self.challenge_draft_save = Some(ChallengeDraftSaveDialog {
            draft,
            chapters,
            selected_chapter: 0,
            title: "Recovered Challenge Draft".into(),
            title_cursor: grapheme_count("Recovered Challenge Draft"),
            title_selection_anchor: None,
            editing_title: false,
        });
        self.challenge_draft_picker = None;
        Ok(())
    }

    pub(super) fn save_challenge_draft_as_scene(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(dialog) = self.challenge_draft_save.as_ref().cloned() else {
            return Ok(());
        };
        let Some((chapter, _)) = dialog.chapters.get(dialog.selected_chapter) else {
            self.message = "Choose a Chapter for the recovered draft".into();
            return Ok(());
        };
        let title = dialog.title.trim();
        if title.is_empty() {
            self.message = "Enter a Scene title before saving the recovered draft".into();
            return Ok(());
        }
        let draft = read_challenge_draft(self.app.project_root(), &dialog.draft.challenge_id)?;
        let position = self
            .app
            .list_structural_nodes()?
            .iter()
            .filter(|node| {
                node.kind == "scene" && node.parent_id == Some(*chapter) && !node.archived
            })
            .count() as u32;
        let scene = self.app.create_scene(*chapter, title, position)?;
        let (_, hash) = self.app.load_scene_text(scene)?;
        if let Err(error) = self.app.save_scene_text(scene, Some(&hash), &draft.text) {
            let _ = self.app.archive_scene(scene);
            return Err(error.into());
        }
        remove_challenge_draft(self.app.project_root(), &draft.challenge_id)?;
        self.challenge_draft_save = None;
        self.refresh()?;
        self.message = format!(
            "Recovered draft saved as ‘{}’ in Chapter ‘{}’",
            title, dialog.chapters[dialog.selected_chapter].1
        );
        Ok(())
    }

    pub(super) fn append_challenge_draft_to_scene(
        &mut self,
        draft: &ChallengeDraftFile,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(scene) = draft.destination_scene else {
            self.message =
                "This draft has no associated destination Scene; use Save as New Scene".into();
            return Ok(());
        };
        let draft = read_challenge_draft(self.app.project_root(), &draft.challenge_id)?;
        let (existing, expected_hash) = self.app.load_scene_text(scene)?;
        let combined = if existing.is_empty() {
            draft.text.clone()
        } else if draft.text.is_empty() {
            existing
        } else {
            format!("{existing}\n\n{}", draft.text)
        };
        self.app
            .save_scene_text(scene, Some(&expected_hash), &combined)?;
        remove_challenge_draft(self.app.project_root(), &draft.challenge_id)?;
        self.refresh()?;
        self.message =
            "Recovered draft appended to its associated Scene; existing prose was preserved".into();
        Ok(())
    }

    pub(super) fn finish_challenge_setup(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(dialog) = self.challenge_setup.take() else {
            return Ok(());
        };
        let target = dialog
            .target_words
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|value| *value > 0);
        let duration_minutes = dialog
            .duration_minutes
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|value| *value > 0);
        let idle_seconds = dialog
            .inactivity_seconds
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|value| *value > 0);
        let grace_pauses = dialog.grace_pauses.trim().parse::<u8>().ok();
        let deletion_words = dialog
            .deletion_words
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|value| *value > 0);
        let (Some(target), Some(minutes), Some(idle), Some(grace), Some(deletion)) = (
            target,
            duration_minutes,
            idle_seconds,
            grace_pauses,
            deletion_words,
        ) else {
            self.challenge_setup = Some(dialog);
            self.message = "Enter positive target, duration, inactivity and deletion values; grace pauses may be 0–255".into();
            return Ok(());
        };
        let Some(seconds) = minutes.checked_mul(60) else {
            self.challenge_setup = Some(dialog);
            self.message = "Challenge duration is too large".into();
            return Ok(());
        };
        let mut config = load_challenge_config(self.app.project_root())?;
        config.kamikaze_idle_seconds = idle;
        config.grace_pauses = grace;
        config.deletion_words_per_penalty = deletion;
        save_challenge_config(self.app.project_root(), &config)?;
        let destination = dialog
            .destination
            .map(|scene| format!(" scene={scene}"))
            .unwrap_or_default();
        self.prompt = format!(
            "challenge-start {target} {seconds} {}{destination}",
            dialog.mode
        );
        if let Err(error) = self.command() {
            self.challenge_setup = Some(dialog);
            self.message = format!("Write or Die could not start: {error}");
        }
        Ok(())
    }

    pub(super) fn persist_challenge_draft(&self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(challenge) = &self.active_challenge else {
            return Ok(());
        };
        let directory = self.app.project_root().join(".writers-ide/recovery");
        fs::create_dir_all(&directory)?;
        let path = challenge_draft_path(&directory, &challenge.id);
        let draft = ChallengeDraftFile {
            version: 1,
            challenge_id: challenge.id.clone(),
            text: self
                .editor
                .get_buffer(&challenge.buffer_id)
                .ok_or("challenge buffer is not loaded")?
                .join("\n"),
            target_words: challenge.target_words,
            mode: challenge.mode.clone(),
            duration_seconds: challenge.duration_seconds,
            words_deleted: challenge.words_deleted,
            pauses_consumed: challenge.pauses_consumed,
            destination_scene: challenge.destination_scene,
            started_at: challenge.started_at,
            updated_at: time::OffsetDateTime::now_utc().unix_timestamp(),
        };
        let bytes = serde_json::to_vec_pretty(&draft)?;
        let mut temporary = tempfile::NamedTempFile::new_in(&directory)?;
        use std::io::Write;
        temporary.write_all(&bytes)?;
        temporary.as_file().sync_all()?;
        temporary.persist(path)?;
        fs::File::open(directory)?.sync_all()?;
        Ok(())
    }
    pub(super) fn finish_active_challenge(
        &mut self,
        requested_outcome: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let challenge = self
            .active_challenge
            .clone()
            .ok_or("no active writing challenge")?;
        let challenge_text = self
            .editor
            .get_buffer(&challenge.buffer_id)
            .ok_or("challenge buffer is not loaded")?
            .join("\n");
        let current = self.count_words_for_project(&challenge_text);
        let written = current.saturating_sub(challenge.initial_words);
        self.persist_challenge_draft()?;
        let outcome = if written >= challenge.target_words {
            "success"
        } else {
            requested_outcome
        };
        self.app.finish_writing_challenge_with_activity(
            &challenge.id,
            written,
            challenge.words_deleted,
            challenge.pauses_consumed,
            outcome,
            challenge.destination_scene,
        )?;
        self.active_challenge = None;
        self.editor
            .ensure_buffer(challenge.previous_buffer_id.clone());
        #[cfg(test)]
        self.editor.activate(challenge.previous_buffer_id.clone());
        self.editor
            .remove_buffer(&challenge.buffer_id)
            .ok_or("challenge buffer could not be retired")?;
        if let Some(pane) = self.pane_states.get_mut(challenge.previous_pane_id) {
            pane.source_key = challenge.previous_buffer_id;
            pane.scene_id = challenge.previous_scene;
            pane.workspace = challenge.previous_workspace;
            pane.title = challenge.previous_pane_title;
            pane.display = challenge.previous_display;
            pane.insertion_format = challenge.previous_insertion_format;
        }
        self.pane_states.focus(challenge.previous_pane_id)?;
        self.cursor = challenge.previous_cursor;
        self.editor_selection = challenge.previous_selection;
        self.workspace = challenge.previous_workspace;
        let success = outcome == "success";
        let seconds_remaining = challenge
            .deadline
            .saturating_duration_since(Instant::now())
            .as_secs();
        let elapsed_seconds =
            u64::from(challenge.duration_seconds).saturating_sub(seconds_remaining);
        self.message = if success {
            format!(
                "Success: {written}/{} words in {elapsed_seconds}s; {} lost and {} pauses used. Draft kept separately · Tools → Review Challenge Drafts… to save or discard.",
                challenge.target_words, challenge.words_deleted, challenge.pauses_consumed
            )
        } else if outcome == "quit" {
            format!(
                "YOU HAVE FAILED. {} {} words lost in {elapsed_seconds}s. The draft is recoverable · Tools → Review Challenge Drafts… to save or discard.",
                render_challenge_taunt(&challenge.failure_taunt, written, challenge.words_deleted,),
                challenge.words_deleted,
            )
        } else {
            format!(
                "YOU HAVE FAILED: {} {written}/{} words in {elapsed_seconds}s; {} lost and {} pauses used. Draft preserved · Tools → Review Challenge Drafts… to save or discard.",
                render_challenge_taunt(&challenge.failure_taunt, written, challenge.words_deleted,),
                challenge.target_words,
                challenge.words_deleted,
                challenge.pauses_consumed,
            )
        };
        Ok(())
    }
    pub(super) fn tick_challenge(&mut self) -> Result<bool, Box<dyn std::error::Error>> {
        let Some(challenge) = self.active_challenge.clone() else {
            return Ok(false);
        };
        let challenge_buffer_id = challenge.buffer_id.clone();
        let now = Instant::now();
        if now >= challenge.deadline {
            self.finish_active_challenge("timeout")?;
            return Ok(false);
        }
        if self.workspace != Workspace::Editor
            || self.mode.is_some()
            || self.menu.is_some()
            || self.pane_states.focused_id() != challenge.previous_pane_id
        {
            self.active_challenge
                .as_mut()
                .expect("challenge remains active")
                .last_activity = now;
            return Ok(false);
        }
        if self.active_challenge_reached_target()? {
            let text = self
                .editor
                .get_buffer(&challenge_buffer_id)
                .ok_or("challenge buffer is not loaded")?
                .join("\n");
            let policy = self.word_count_policy_for_scene(challenge.previous_scene);
            if challenge_text_ends_at_word_boundary(&text, policy)
                && now.duration_since(challenge.last_activity) >= CHALLENGE_SUCCESS_IDLE_GRACE
            {
                self.finish_active_challenge("success")?;
                return Ok(false);
            }
            if !self.message.starts_with("Word target reached ·") {
                self.message =
                    "Word target reached · finish this word; your isolated draft is safe".into();
            }
            return Ok(false);
        }
        if challenge.mode != "kamikaze"
            || now.duration_since(challenge.last_activity)
                < Duration::from_secs(challenge.kamikaze_idle_seconds)
        {
            return Ok(false);
        }
        let (deleted, idle_seconds, previous_deleted) = {
            let challenge = self
                .active_challenge
                .as_mut()
                .expect("challenge remains active");
            challenge.last_activity = now;
            if challenge.grace_pauses_remaining > 0 {
                challenge.grace_pauses_remaining -= 1;
                challenge.pauses_consumed = challenge.pauses_consumed.saturating_add(1);
                self.message = format!(
                    "Kamikaze grace pause used; {} automatic pause(s) remain",
                    challenge.grace_pauses_remaining
                );
                return Ok(false);
            }
            challenge.penalties_applied = challenge.penalties_applied.saturating_add(1);
            (
                challenge.deletion_words_per_penalty,
                challenge.kamikaze_idle_seconds,
                challenge.words_deleted,
            )
        };
        if deleted == 0 {
            self.message = "Kamikaze is armed; the isolated draft is empty".into();
            return Ok(false);
        }
        let before = self
            .editor
            .get_buffer(&challenge_buffer_id)
            .ok_or("challenge buffer is not loaded")?
            .lines()
            .join("\n");
        let scene_id = self
            .active_challenge
            .as_ref()
            .and_then(|challenge| challenge.previous_scene);
        let after = remove_last_words(&before, deleted, self.word_count_policy_for_scene(scene_id));
        if after != before {
            let before_count = self.count_words_for_project(&before);
            let after_count = self.count_words_for_project(&after);
            let removed = before_count.saturating_sub(after_count);
            self.active_challenge
                .as_mut()
                .expect("challenge remains active")
                .words_deleted = previous_deleted.saturating_add(removed);
            let lines = after.split('\n').map(str::to_owned).collect::<Vec<_>>();
            self.cursor = editor_position_from_byte(&after, after.len()).unwrap_or((0, 0));
            let buffer = self
                .editor
                .get_buffer_mut(&challenge_buffer_id)
                .ok_or("challenge buffer is not loaded")?;
            buffer.replace_lines(lines);
            buffer.dirty = true;
            buffer.undo_stack.clear();
            buffer.redo_stack.clear();
            self.message = format!(
                "Kamikaze removed {deleted} word(s) after {idle_seconds}s idle. Penalties cannot be undone during the challenge."
            );
        } else {
            self.message = "Kamikaze is armed; the isolated draft is empty".into();
        }
        Ok(self
            .editor
            .get_buffer(&challenge_buffer_id)
            .is_some_and(|buffer| buffer.dirty))
    }
    pub(super) fn active_challenge_reached_target(
        &mut self,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let Some(challenge) = self.active_challenge.as_ref() else {
            return Ok(false);
        };
        let buffer_id = challenge.buffer_id.clone();
        let target_words = challenge.target_words;
        let text = self
            .editor
            .get_buffer(&buffer_id)
            .map(|buffer| buffer.lines().join("\n"))
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "active challenge buffer is not loaded",
                )
            })?;
        Ok(self.count_words_for_project(&text) >= target_words)
    }

    pub(super) fn pause_challenge_inactivity(&mut self) {
        if let Some(challenge) = &mut self.active_challenge {
            challenge.last_activity = Instant::now();
        }
    }
}
