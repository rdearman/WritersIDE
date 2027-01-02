use super::*;

pub(super) fn handle_dialog_key(
    s: &mut AppState,
    k: crossterm::event::KeyEvent,
) -> Result<bool, Box<dyn std::error::Error>> {
    if s.writing_challenge.draft_picker().is_some() {
        match k.code {
            KeyCode::Esc => {
                s.writing_challenge.close_draft_picker();
                s.message = "Recovered drafts left unchanged".into();
            }
            KeyCode::Up | KeyCode::Down => {
                if let Some(picker) = s.writing_challenge.draft_picker_mut() {
                    if picker.confirming_discard {
                        picker.confirming_discard = false;
                    } else if !picker.drafts.is_empty() {
                        picker.selected = if k.code == KeyCode::Up {
                            picker.selected.saturating_sub(1)
                        } else {
                            (picker.selected + 1).min(picker.drafts.len() - 1)
                        };
                    }
                }
            }
            KeyCode::Char('s' | 'S')
                if !s
                    .writing_challenge
                    .draft_picker()
                    .is_some_and(|p| p.confirming_discard) =>
            {
                s.start_challenge_draft_save()?;
            }
            KeyCode::Char('a' | 'A')
                if !s
                    .writing_challenge
                    .draft_picker()
                    .is_some_and(|p| p.confirming_discard) =>
            {
                let draft = s
                    .writing_challenge
                    .draft_picker()
                    .and_then(|picker| picker.drafts.get(picker.selected))
                    .cloned();
                if let Some(draft) = draft {
                    s.append_challenge_draft_to_scene(&draft)?;
                    if draft.destination_scene.is_some() {
                        s.writing_challenge.close_draft_picker();
                    }
                }
            }
            KeyCode::Char('d' | 'D') => {
                if let Some(picker) = s.writing_challenge.draft_picker_mut() {
                    picker.confirming_discard = true;
                }
            }
            KeyCode::Char('y' | 'Y')
                if s.writing_challenge
                    .draft_picker()
                    .is_some_and(|p| p.confirming_discard) =>
            {
                let id = s
                    .writing_challenge
                    .draft_picker()
                    .and_then(|picker| picker.drafts.get(picker.selected))
                    .map(|draft| draft.challenge_id.clone());
                if let Some(id) = id {
                    remove_challenge_draft(s.app.project_root(), &id)?;
                    if let Some(picker) = s.writing_challenge.draft_picker_mut() {
                        picker.drafts.remove(picker.selected);
                        picker.confirming_discard = false;
                        if picker.selected >= picker.drafts.len() {
                            picker.selected = picker.drafts.len().saturating_sub(1);
                        }
                        if picker.drafts.is_empty() {
                            s.writing_challenge.close_draft_picker();
                            s.message = "Recovered challenge draft discarded".into();
                        }
                    }
                }
            }
            KeyCode::Char('n' | 'N')
                if s.writing_challenge
                    .draft_picker()
                    .is_some_and(|p| p.confirming_discard) =>
            {
                if let Some(picker) = s.writing_challenge.draft_picker_mut() {
                    picker.confirming_discard = false;
                }
            }
            _ => {}
        }
        return Ok(true);
    }
    if s.writing_challenge.draft_save().is_some() {
        let editing_title = s
            .writing_challenge
            .draft_save()
            .is_some_and(|d| d.editing_title);
        match k.code {
            KeyCode::Esc => {
                s.writing_challenge.close_draft_save();
                s.open_challenge_draft_picker()?;
            }
            KeyCode::Tab | KeyCode::BackTab => {
                if let Some(dialog) = s.writing_challenge.draft_save_mut() {
                    dialog.editing_title = !dialog.editing_title;
                }
            }
            KeyCode::Up | KeyCode::Down if !editing_title => {
                if let Some(dialog) = s.writing_challenge.draft_save_mut()
                    && !dialog.chapters.is_empty()
                {
                    dialog.selected_chapter = if k.code == KeyCode::Up {
                        dialog.selected_chapter.saturating_sub(1)
                    } else {
                        (dialog.selected_chapter + 1).min(dialog.chapters.len() - 1)
                    };
                }
            }
            KeyCode::Enter if editing_title => s.save_challenge_draft_as_scene()?,
            KeyCode::Enter => {
                if let Some(dialog) = s.writing_challenge.draft_save_mut() {
                    dialog.editing_title = true;
                }
            }
            _ if editing_title => {
                if let Some(dialog) = s.writing_challenge.draft_save_mut() {
                    let _ = edit_single_line(
                        &mut dialog.title,
                        &mut dialog.title_cursor,
                        &mut dialog.title_selection_anchor,
                        k,
                        s.clipboard_state.text_mut(),
                    );
                }
            }
            _ => {}
        }
        return Ok(true);
    }
    if s.writing_challenge.setup().is_some() {
        match k.code {
            KeyCode::Esc => {
                s.writing_challenge.close_setup();
                s.message = "Write or Die setup cancelled · no challenge started".into();
            }
            KeyCode::Tab | KeyCode::BackTab => {
                if let Some(dialog) = s.writing_challenge.setup_mut() {
                    dialog.focus = if k.code == KeyCode::BackTab
                        || k.modifiers.contains(KeyModifiers::SHIFT)
                    {
                        (dialog.focus + 8) % 9
                    } else {
                        (dialog.focus + 1) % 9
                    };
                }
            }
            KeyCode::Up | KeyCode::Down | KeyCode::Char(' ')
                if s.writing_challenge
                    .setup()
                    .as_ref()
                    .is_some_and(|dialog| matches!(dialog.focus, 2 | 6)) =>
            {
                if let Some(dialog) = s.writing_challenge.setup_mut() {
                    if dialog.focus == 2 {
                        dialog.mode = if dialog.mode == "pressure" {
                            "kamikaze"
                        } else {
                            "pressure"
                        }
                        .into();
                    } else {
                        let count = dialog.destinations.len() + 1;
                        if count > 1 {
                            let current = dialog
                                .destination
                                .and_then(|id| {
                                    dialog
                                        .destinations
                                        .iter()
                                        .position(|(candidate, _)| *candidate == id)
                                })
                                .map(|index| index + 1)
                                .unwrap_or(0);
                            let selected = if k.code == KeyCode::Up {
                                (current + count - 1) % count
                            } else {
                                (current + 1) % count
                            };
                            dialog.destination = selected.checked_sub(1).and_then(|index| {
                                dialog.destinations.get(index).map(|(id, _)| *id)
                            });
                        }
                    }
                }
            }
            KeyCode::Backspace => {
                if let Some(dialog) = s.writing_challenge.setup_mut() {
                    match dialog.focus {
                        0 => {
                            dialog.target_words.pop();
                        }
                        1 => {
                            dialog.duration_minutes.pop();
                        }
                        3 => {
                            dialog.inactivity_seconds.pop();
                        }
                        4 => {
                            dialog.grace_pauses.pop();
                        }
                        5 => {
                            dialog.deletion_words.pop();
                        }
                        _ => {}
                    }
                }
            }
            KeyCode::Char('a') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                if let Some(dialog) = s.writing_challenge.setup_mut() {
                    match dialog.focus {
                        0 => dialog.target_words.clear(),
                        1 => dialog.duration_minutes.clear(),
                        3 => dialog.inactivity_seconds.clear(),
                        4 => dialog.grace_pauses.clear(),
                        5 => dialog.deletion_words.clear(),
                        _ => {}
                    }
                }
            }
            KeyCode::Enter => match s.writing_challenge.setup().map(|dialog| dialog.focus) {
                Some(7) => s.finish_challenge_setup()?,
                Some(8) => {
                    s.writing_challenge.close_setup();
                    s.message = "Write or Die setup cancelled · no challenge started".into();
                }
                Some(2 | 6) => {}
                _ => {
                    if let Some(dialog) = s.writing_challenge.setup_mut() {
                        dialog.focus = (dialog.focus + 1) % 9;
                    }
                }
            },
            KeyCode::Char(character) if !k.modifiers.contains(KeyModifiers::CONTROL) => {
                if let Some(dialog) = s.writing_challenge.setup_mut() {
                    match dialog.focus {
                        0 if character.is_ascii_digit() => dialog.target_words.push(character),
                        1 if character.is_ascii_digit() => dialog.duration_minutes.push(character),
                        3 if character.is_ascii_digit() => {
                            dialog.inactivity_seconds.push(character)
                        }
                        4 if character.is_ascii_digit() => dialog.grace_pauses.push(character),
                        5 if character.is_ascii_digit() => dialog.deletion_words.push(character),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        return Ok(true);
    }
    Ok(false)
}

impl AppState {
    pub(super) fn open_challenge_setup(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.writing_challenge.is_active() {
            self.message = "Finish the active Write or Die session before starting another".into();
            return Ok(());
        }
        let config = load_challenge_config(self.app.project_root())?;
        let destinations = self
            .scene_projection
            .scenes()
            .iter()
            .map(|(id, title, _, _)| (*id, title.clone()))
            .collect();
        self.menu_state.close();
        self.command_palette_state.close();
        self.writing_challenge.open_setup(ChallengeSetupDialog {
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
        if self.writing_challenge.is_active() {
            self.message =
                "Finish the active Write or Die session before reviewing saved drafts".into();
            return Ok(());
        }
        let drafts = load_challenge_draft_files(self.app.project_root())?;
        if drafts.is_empty() {
            self.message = "No recoverable challenge drafts".into();
            return Ok(());
        }
        self.menu_state.close();
        self.command_palette_state.close();
        self.writing_challenge
            .open_draft_picker(ChallengeDraftPicker {
                drafts,
                selected: 0,
                confirming_discard: false,
            });
        Ok(())
    }

    pub(super) fn start_challenge_draft_save(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(draft) = self
            .writing_challenge
            .draft_picker()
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
        self.writing_challenge
            .open_draft_save(ChallengeDraftSaveDialog {
                draft,
                chapters,
                selected_chapter: 0,
                title: "Recovered Challenge Draft".into(),
                title_cursor: grapheme_count("Recovered Challenge Draft"),
                title_selection_anchor: None,
                editing_title: false,
            });
        self.writing_challenge.close_draft_picker();
        Ok(())
    }

    pub(super) fn save_challenge_draft_as_scene(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(dialog) = self.writing_challenge.draft_save().cloned() else {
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
        self.writing_challenge.close_draft_save();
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
        let Some(dialog) = self.writing_challenge.take_setup() else {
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
            self.writing_challenge.open_setup(dialog);
            self.message = "Enter positive target, duration, inactivity and deletion values; grace pauses may be 0–255".into();
            return Ok(());
        };
        let Some(seconds) = minutes.checked_mul(60) else {
            self.writing_challenge.open_setup(dialog);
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
            self.writing_challenge.open_setup(dialog);
            self.message = format!("Write or Die could not start: {error}");
        }
        Ok(())
    }

    pub(super) fn persist_challenge_draft(&self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(challenge) = self.writing_challenge.active() else {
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
            .writing_challenge
            .active()
            .cloned()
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
        self.writing_challenge.finish();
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
        let Some(challenge) = self.writing_challenge.active().cloned() else {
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
            || self.menu_state.is_open()
            || self.pane_states.focused_id() != challenge.previous_pane_id
        {
            self.writing_challenge
                .active_mut()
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
                .writing_challenge
                .active_mut()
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
            .writing_challenge
            .active()
            .and_then(|challenge| challenge.previous_scene);
        let after = remove_last_words(&before, deleted, self.word_count_policy_for_scene(scene_id));
        if after != before {
            let before_count = self.count_words_for_project(&before);
            let after_count = self.count_words_for_project(&after);
            let removed = before_count.saturating_sub(after_count);
            self.writing_challenge
                .active_mut()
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
        let Some(challenge) = self.writing_challenge.active() else {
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
        if let Some(challenge) = self.writing_challenge.active_mut() {
            challenge.last_activity = Instant::now();
        }
    }
}

// Terminal renderers for the challenge setup and recovery workflows.
pub(super) fn draw_challenge_setup_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = s.writing_challenge.setup() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(74);
    let height = area.height.saturating_sub(2).min(15);
    if width < 40 || height < 12 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(" Write or Die · Challenge Setup ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(inner);
    let destination = dialog
        .destination
        .and_then(|id| {
            dialog
                .destinations
                .iter()
                .find(|(candidate, _)| *candidate == id)
        })
        .map(|(_, title)| title.as_str())
        .unwrap_or("No destination scene");
    let labels = [
        format!("Word target: {} words", dialog.target_words),
        format!("Session duration: {} minutes", dialog.duration_minutes),
        format!(
            "Mode: {}",
            if dialog.mode == "kamikaze" {
                "Kamikaze (inactivity deletion)"
            } else {
                "Pressure (timed target)"
            }
        ),
        format!(
            "Inactivity threshold: {} seconds",
            dialog.inactivity_seconds
        ),
        format!("Grace pauses: {}", dialog.grace_pauses),
        format!("Words deleted per penalty tick: {}", dialog.deletion_words),
        format!("Draft destination: {destination}"),
    ];
    for (index, label) in labels.iter().enumerate() {
        let style = if dialog.focus == index {
            Style::default().fg(Color::White).bg(Color::Blue)
        } else {
            Style::default()
        };
        f.render_widget(Paragraph::new(label.as_str()).style(style), rows[index]);
    }
    let button_style = |focus| {
        if dialog.focus == focus {
            Style::default().fg(Color::White).bg(Color::Blue)
        } else {
            Style::default()
        }
    };
    f.render_widget(
        Paragraph::new("  [ Start ]    [ Cancel ]").style(Style::default().fg(Color::Green)),
        rows[7],
    );
    f.render_widget(
        Paragraph::new(if dialog.focus == 7 {
            "▶ Start"
        } else if dialog.focus == 8 {
            "▶ Cancel"
        } else {
            ""
        })
        .style(button_style(dialog.focus)),
        rows[8],
    );
    f.render_widget(
        Paragraph::new(
            "Tab fields · ↑/↓ or Space changes mode/destination · Enter selects · Esc cancels",
        ),
        rows[9],
    );
}

pub(super) fn draw_challenge_draft_picker_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(picker) = s.writing_challenge.draft_picker() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(76);
    let height = area.height.saturating_sub(2).min(18);
    if width < 36 || height < 8 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(" Review Recovered Writing Drafts ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(2)])
        .split(inner);
    let items = picker
        .drafts
        .iter()
        .map(|draft| {
            let words = story_core::count_words(&draft.text);
            ListItem::new(format!(
                "{} · {words} words · {} · {} deleted · {} pauses",
                time::OffsetDateTime::from_unix_timestamp(draft.started_at)
                    .map(|stamp| format!(
                        "{:04}-{:02}-{:02} {:02}:{:02}",
                        stamp.year(),
                        u8::from(stamp.month()),
                        stamp.day(),
                        stamp.hour(),
                        stamp.minute()
                    ))
                    .unwrap_or_else(|_| "Recovered session".into()),
                draft.mode,
                draft.words_deleted,
                draft.pauses_consumed,
            ))
        })
        .collect::<Vec<_>>();
    let list = List::new(items)
        .highlight_symbol("▸ ")
        .highlight_style(Style::default().fg(Color::White).bg(Color::Blue));
    let mut state = ListState::default().with_selected(Some(
        picker.selected.min(picker.drafts.len().saturating_sub(1)),
    ));
    f.render_stateful_widget(list, rows[0], &mut state);
    let instructions = if picker.confirming_discard {
        "Discard this recovered draft permanently? Y confirms · N/Esc cancels"
    } else {
        "↑/↓ choose · S save as new Scene · A append to associated Scene · D discard · Esc close"
    };
    f.render_widget(
        Paragraph::new(instructions).wrap(Wrap { trim: false }),
        rows[1],
    );
}

pub(super) fn draw_challenge_draft_save_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = s.writing_challenge.draft_save() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(68);
    let height = area.height.saturating_sub(2).min(10);
    if width < 34 || height < 7 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(" Save Challenge Draft as a New Scene ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner);
    let chapter = dialog
        .chapters
        .get(dialog.selected_chapter)
        .map(|(_, title)| title.as_str())
        .unwrap_or("No Chapter selected");
    let chapter_style = if dialog.editing_title {
        Style::default()
    } else {
        Style::default().fg(Color::White).bg(Color::Blue)
    };
    let title_style = if dialog.editing_title {
        Style::default().fg(Color::White).bg(Color::Blue)
    } else {
        Style::default()
    };
    f.render_widget(
        Paragraph::new(format!("Chapter: {chapter}")).style(chapter_style),
        rows[0],
    );
    f.render_widget(
        Paragraph::new(format!("Scene title: {}", dialog.title)).style(title_style),
        rows[1],
    );
    f.render_widget(
        Paragraph::new("↑/↓ choose Chapter · Tab title · Enter saves recovered text · Esc returns"),
        rows[2],
    );
    if dialog.editing_title && rows[1].width > 12 {
        let cursor = single_line_cursor(&dialog.title, dialog.title_cursor);
        let cursor_cells = dialog.title[..grapheme_byte_offset(&dialog.title, cursor)].width();
        let x = rows[1]
            .x
            .saturating_add(12)
            .saturating_add(cursor_cells.min(rows[1].width.saturating_sub(13) as usize) as u16);
        f.set_cursor_position((x.min(rows[1].right().saturating_sub(1)), rows[1].y));
    }
}

// Durable challenge configuration and recovery records.

pub(super) fn challenge_config_path(root: &Path) -> std::path::PathBuf {
    root.join(".writers-ide/challenge.toml")
}

pub(super) fn challenge_draft_path(directory: &Path, id: &str) -> std::path::PathBuf {
    directory.join(format!("challenge-{id}.json"))
}

pub(super) fn remove_challenge_draft(
    root: &Path,
    id: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let root = root.canonicalize()?;
    let directory = root.join(".writers-ide/recovery");
    ensure_project_managed_directory(&root, &directory)?;
    let path = challenge_draft_path(&directory, id);
    let metadata = fs::symlink_metadata(&path)?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("challenge recovery record must be a regular project file".into());
    }
    fs::remove_file(path)?;
    fs::File::open(directory)?.sync_all()?;
    Ok(())
}

pub(super) fn read_challenge_draft(
    root: &Path,
    id: &str,
) -> Result<ChallengeDraftFile, Box<dyn std::error::Error>> {
    let id = uuid::Uuid::parse_str(id)?.to_string();
    let root = root.canonicalize()?;
    let directory = root.join(".writers-ide/recovery");
    ensure_project_managed_directory(&root, &directory)?;
    let path = challenge_draft_path(&directory, &id);
    let metadata = fs::symlink_metadata(&path)?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("challenge recovery record must be a regular project file".into());
    }
    let draft: ChallengeDraftFile = serde_json::from_slice(&fs::read(path)?)?;
    if draft.version != 1
        || draft.challenge_id != id
        || draft.target_words == 0
        || draft.duration_seconds == 0
        || !matches!(draft.mode.as_str(), "steady" | "pressure" | "kamikaze")
    {
        return Err("challenge recovery record identity or version mismatch".into());
    }
    Ok(draft)
}

pub(super) fn list_challenge_drafts(
    root: &Path,
    policy_for_scene: impl Fn(Option<SceneId>) -> story_core::WordCountPolicy,
) -> Result<String, Box<dyn std::error::Error>> {
    let drafts = load_challenge_draft_files(root)?;
    if drafts.is_empty() {
        return Ok("No recoverable challenge drafts".into());
    }
    Ok(drafts
        .iter()
        .map(|draft| {
            format!(
                "Recovered challenge · {} words · {} · {} words lost · {} pauses · open Tools → Review Challenge Drafts… to save or discard",
                story_core::count_words_with_policy(
                    &draft.text,
                    policy_for_scene(draft.destination_scene),
                ),
                draft.mode,
                draft.words_deleted,
                draft.pauses_consumed,
            )
        })
        .collect::<Vec<_>>()
        .join("\n"))
}

pub(super) fn load_challenge_draft_files(
    root: &Path,
) -> Result<Vec<ChallengeDraftFile>, Box<dyn std::error::Error>> {
    let root = root.canonicalize()?;
    let directory = root.join(".writers-ide/recovery");
    if fs::symlink_metadata(&directory).is_ok() {
        ensure_project_managed_directory(&root, &directory)?;
    }
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut drafts = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(id) = name
            .strip_prefix("challenge-")
            .and_then(|name| name.strip_suffix(".json"))
        else {
            continue;
        };
        match read_challenge_draft(&root, id) {
            Ok(draft) => drafts.push(draft),
            Err(error) => {
                return Err(format!("challenge recovery record {id} is invalid: {error}").into());
            }
        }
    }
    drafts.sort_by_key(|draft| (draft.started_at, draft.updated_at));
    Ok(drafts)
}

pub(super) fn load_challenge_config(
    root: &Path,
) -> Result<ChallengeConfig, Box<dyn std::error::Error>> {
    match fs::read_to_string(challenge_config_path(root)) {
        Ok(source) => {
            let config: ChallengeConfig = toml::from_str(&source)?;
            if config.version != 1
                || !(1..=3600).contains(&config.kamikaze_idle_seconds)
                || config.grace_pauses > 20
                || !(1..=100).contains(&config.deletion_words_per_penalty)
                || !valid_challenge_taunt(&config.failure_taunt)
            {
                return Err("invalid challenge configuration version or idle threshold".into());
            }
            Ok(config)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(ChallengeConfig::default()),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn save_challenge_config(
    root: &Path,
    config: &ChallengeConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    if config.version != 1
        || !(1..=3600).contains(&config.kamikaze_idle_seconds)
        || config.grace_pauses > 20
        || !(1..=100).contains(&config.deletion_words_per_penalty)
        || !valid_challenge_taunt(&config.failure_taunt)
    {
        return Err("invalid challenge configuration version or idle threshold".into());
    }
    let directory = root.join(".writers-ide");
    fs::create_dir_all(&directory)?;
    let bytes = toml::to_string_pretty(config)?;
    let mut temporary = tempfile::NamedTempFile::new_in(&directory)?;
    use std::io::Write;
    temporary.write_all(bytes.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary.persist(challenge_config_path(root))?;
    fs::File::open(directory)?.sync_all()?;
    Ok(())
}

pub(super) fn valid_challenge_taunt(taunt: &str) -> bool {
    !taunt.trim().is_empty()
        && taunt.len() <= 200
        && !taunt.chars().any(char::is_control)
        && taunt.contains("{words}")
}

pub(super) fn challenge_footer(
    challenge: &ActiveWritingChallenge,
    text: &str,
    policy: story_core::WordCountPolicy,
) -> String {
    let current_words = story_core::count_words_with_policy(text, policy);
    let written = current_words.saturating_sub(challenge.initial_words);
    let remaining = challenge
        .deadline
        .saturating_duration_since(Instant::now())
        .as_secs();
    if challenge.mode == "kamikaze" {
        let idle_remaining = challenge
            .kamikaze_idle_seconds
            .saturating_sub(challenge.last_activity.elapsed().as_secs());
        let progress = challenge_idle_progress_percent(challenge, Instant::now());
        let warning = challenge_warning_bar(progress);
        let next_action = if challenge.grace_pauses_remaining > 0 {
            "pause"
        } else {
            "delete"
        };
        format!(
            "Write or Die {remaining}s · {written}/{} · grace {} · {next_action} in {idle_remaining}s {warning}",
            challenge.target_words, challenge.grace_pauses_remaining,
        )
    } else {
        format!(
            "Challenge {remaining}s · {written}/{} words · {} mode",
            challenge.target_words, challenge.mode
        )
    }
}

pub(super) fn challenge_idle_progress_percent(
    challenge: &ActiveWritingChallenge,
    now: Instant,
) -> u8 {
    if challenge.mode != "kamikaze" || challenge.kamikaze_idle_seconds == 0 {
        return 0;
    }
    let threshold_ms = challenge.kamikaze_idle_seconds.saturating_mul(1_000);
    let elapsed_ms = now
        .saturating_duration_since(challenge.last_activity)
        .as_millis()
        .min(u128::from(u64::MAX)) as u64;
    ((elapsed_ms.saturating_mul(100) / threshold_ms).min(100)) as u8
}

pub(super) fn challenge_warning_background(
    challenge: &ActiveWritingChallenge,
    now: Instant,
) -> Color {
    match challenge_idle_progress_percent(challenge, now) {
        0..=4 => Color::Reset,
        5..=50 => Color::Red,
        51..=100 => Color::LightRed,
        _ => Color::LightRed,
    }
}

pub(super) fn challenge_warning_bar(progress: u8) -> String {
    let filled = usize::from(progress.min(100)) / 20;
    format!("[{}{}]", "█".repeat(filled), "·".repeat(5 - filled))
}

pub(super) fn remove_last_words(
    source: &str,
    count: u32,
    policy: story_core::WordCountPolicy,
) -> String {
    let projection = story_document::SemanticDocument::parse(source).editable_projection();
    let visible = projection.text.as_str();
    let mut starts = Vec::new();
    match policy {
        story_core::WordCountPolicy::UnicodeWords => {
            let graphemes = visible.graphemes(true).collect::<Vec<_>>();
            let mut start = graphemes.len();
            for _ in 0..count {
                while start > 0 && graphemes[start - 1].chars().all(char::is_whitespace) {
                    start -= 1;
                }
                let end = start;
                while start > 0 && !graphemes[start - 1].chars().all(char::is_whitespace) {
                    start -= 1;
                }
                if start == end {
                    break;
                }
            }
            let byte_start = graphemes.iter().take(start).map(|g| g.len()).sum::<usize>();
            return truncate_challenge_source(source, &projection, byte_start);
        }
        story_core::WordCountPolicy::UnspacedScriptGraphemes => {
            let mut other_run = String::new();
            let mut other_start = 0;
            for (byte, grapheme) in visible.grapheme_indices(true) {
                if story_core::is_unspaced_script_grapheme(grapheme) {
                    starts.extend(
                        other_run
                            .unicode_word_indices()
                            .filter(|(_, segment)| segment.chars().any(char::is_alphanumeric))
                            .map(|(start, _)| other_start + start),
                    );
                    other_run.clear();
                    starts.push(byte);
                } else {
                    if other_run.is_empty() {
                        other_start = byte;
                    }
                    other_run.push_str(grapheme);
                }
            }
            starts.extend(
                other_run
                    .unicode_word_indices()
                    .filter(|(_, segment)| segment.chars().any(char::is_alphanumeric))
                    .map(|(start, _)| other_start + start),
            );
        }
    }
    let retained = starts.len().saturating_sub(count as usize);
    let cut = starts.get(retained).copied().unwrap_or(visible.len());
    truncate_challenge_source(source, &projection, cut)
}

pub(super) fn truncate_challenge_source(
    source: &str,
    projection: &story_document::RenderedProjection,
    display_cut: usize,
) -> String {
    if display_cut >= projection.text.len() {
        return source.to_owned();
    }
    if display_cut == 0 {
        return String::new();
    }
    let Some(source_cut) =
        projection.display_to_source(display_cut, story_document::ProjectionBias::Before)
    else {
        return source.to_owned();
    };
    let mut kept = source[..source_cut].to_owned();
    let style = projection
        .graphemes
        .iter()
        .rev()
        .find(|item| item.display.end <= display_cut)
        .map(|item| item.style)
        .unwrap_or_default();
    if style.strikethrough {
        kept.push_str("</del>");
    }
    if style.underline {
        kept.push_str("</u>");
    }
    if style.italic {
        kept.push_str("</em>");
    }
    if style.bold {
        kept.push_str("</strong>");
    }
    kept
}

pub(super) fn challenge_text_ends_at_word_boundary(
    text: &str,
    policy: story_core::WordCountPolicy,
) -> bool {
    let visible = story_document::SemanticDocument::parse(text)
        .editable_projection()
        .text;
    let Some(last_grapheme) = visible.graphemes(true).next_back() else {
        return false;
    };
    last_grapheme.chars().all(char::is_whitespace)
        || last_grapheme
            .chars()
            .all(|character| !character.is_alphanumeric())
        || (policy == story_core::WordCountPolicy::UnspacedScriptGraphemes
            && story_core::is_unspaced_script_grapheme(last_grapheme))
}

pub(super) fn render_challenge_taunt(template: &str, words: u32, deleted: u32) -> String {
    template
        .replace("{words}", &words.to_string())
        .replace("{deleted}", &deleted.to_string())
}

pub(super) fn parse_challenge_command(
    command: &str,
) -> Result<Option<ChallengeStart>, Box<dyn std::error::Error>> {
    let parsed = if let Some(rest) = command.strip_prefix("challenge-start ") {
        let mut parts = rest.split_whitespace();
        let target = parts
            .next()
            .ok_or("use challenge-start TARGET_WORDS DURATION_SECONDS [pressure|kamikaze]")?
            .parse::<u32>()?;
        let seconds = parts
            .next()
            .ok_or("missing challenge duration")?
            .parse::<u32>()?;
        let tail = parts.collect::<Vec<_>>();
        let (mode, destination) = parse_challenge_tail(&tail)?;
        (target, seconds, mode, destination)
    } else if let Some(rest) = command.strip_prefix("challenge-preset ") {
        let mut parts = rest.split_whitespace();
        let preset = parts
            .next()
            .ok_or("use challenge-preset short|standard|long [pressure|kamikaze]")?;
        let tail = parts.collect::<Vec<_>>();
        let (mode, destination) = parse_challenge_tail(&tail)?;
        let (target, seconds) = match preset {
            "short" => (250, 5 * 60),
            "standard" => (500, 10 * 60),
            "long" => (1_000, 30 * 60),
            _ => return Err("unknown challenge preset".into()),
        };
        (target, seconds, mode, destination)
    } else {
        return Ok(None);
    };
    if parsed.0 == 0 || parsed.1 == 0 {
        return Err(
            "challenge requires positive target/duration and mode pressure|kamikaze".into(),
        );
    }
    Ok(Some(ChallengeStart {
        target_words: parsed.0,
        duration_seconds: parsed.1,
        mode: parsed.2,
        destination_scene: parsed.3,
    }))
}

pub(super) fn parse_challenge_tail(
    tail: &[&str],
) -> Result<(String, Option<SceneId>), Box<dyn std::error::Error>> {
    let mut index = 0;
    let mode = if tail
        .first()
        .is_some_and(|mode| matches!(*mode, "pressure" | "steady" | "kamikaze"))
    {
        index = 1;
        tail[0]
    } else {
        "pressure"
    };
    let destination_argument = tail.get(index);
    if tail.len() > index + usize::from(destination_argument.is_some()) {
        return Err("too many challenge options".into());
    }
    let destination = destination_argument
        .map(|item| {
            let id = item
                .strip_prefix("scene=")
                .ok_or("challenge option must use scene=UUID")?;
            Ok::<SceneId, Box<dyn std::error::Error>>(SceneId(uuid::Uuid::parse_str(id)?))
        })
        .transpose()?;
    Ok((mode.to_owned(), destination))
}
