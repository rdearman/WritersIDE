//! AppState editor operations grouped by author-facing responsibility.

use crate::editor_preferences::DateTimeInsertion;
use crate::*;

impl AppState {
    pub(crate) fn copy_formatting(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let continuous_selection = self
            .focused_registered_pane()
            .filter(|pane| pane.continuous_edit.is_some())
            .and_then(|pane| continuous_selected_text(&self.editor, pane, self.cursor));
        let format = if let Some(selected) = continuous_selection {
            inline_format_state_at_range_start(&selected, 0..selected.len())?
        } else if let Some((start, end)) = self.selection_bounds() {
            let buffer = self
                .focused_registered_buffer()
                .ok_or("focus an editable manuscript buffer before copying formatting")?;
            let source = buffer.lines().join("\n");
            let range = editor_position_byte(buffer.lines(), start.0, start.1)
                ..editor_position_byte(buffer.lines(), end.0, end.1);
            inline_format_state_at_range_start(&source, range)?
        } else {
            self.inline_format_at_cursor()
        };
        self.clipboard_state
            .set_formatting(pane_registry::InlineFormatState {
                armed: false,
                ..format
            });
        self.message = format!(
            "Copied formatting [{}] · select text and use Paste Formatting, or paste at the caret for subsequent typing",
            inline_format_label(format)
        );
        Ok(())
    }

    pub(crate) fn paste_formatting(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(format) = self.clipboard_state.formatting() else {
            self.message = "Formatting clipboard is empty · use Copy Formatting first".into();
            return Ok(());
        };
        if !self.focused_pane_is_editable_manuscript_buffer() {
            self.message = "Focus an editable manuscript buffer before pasting formatting".into();
            return Ok(());
        }
        if let Some(ranges) = self
            .focused_registered_pane()
            .and_then(|pane| continuous_selection_source_ranges(&self.editor, pane, self.cursor))
        {
            return self.paste_formatting_continuous(format, ranges);
        }
        let Some((start, end)) = self.selection_bounds() else {
            let pane_id = self.focused_pane_id();
            let Some(pane) = self.pane_states.get_mut(pane_id) else {
                self.message = "Focused manuscript pane is unavailable".into();
                return Ok(());
            };
            pane.insertion_format = pane_registry::InlineFormatState {
                armed: true,
                ..format
            };
            self.message = format!(
                "Pasted formatting [{}] for subsequent typing",
                inline_format_label(format)
            );
            return Ok(());
        };
        if self
            .focused_registered_pane()
            .is_some_and(|pane| pane.continuous_edit.is_some())
        {
            self.message =
                "Paste Formatting currently requires a selection in one manuscript document".into();
            return Ok(());
        }
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("focused manuscript buffer is unavailable")?
            .to_owned();
        let source = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("focused manuscript buffer is unavailable")?
            .lines()
            .join("\n");
        let selected_text_range = editor_position_byte(
            self.editor
                .get_buffer(&buffer_id)
                .ok_or("focused manuscript buffer is unavailable")?
                .lines(),
            start.0,
            start.1,
        )
            ..editor_position_byte(
                self.editor
                    .get_buffer(&buffer_id)
                    .ok_or("focused manuscript buffer is unavailable")?
                    .lines(),
                end.0,
                end.1,
            );
        let mut operations: Vec<(std::ops::Range<usize>, Vec<(&str, &str, &str)>)> = Vec::new();
        for (enabled, opening, closing, label) in [
            (format.bold, "**", "**", "bold"),
            (format.italic, "*", "*", "italic"),
            (format.underline, "[", "]{.underline}", "underline"),
            (format.strikethrough, "~~", "~~", "strikethrough"),
        ] {
            let ranges = inline_format_ranges_needing_state(
                &source,
                selected_text_range.clone(),
                label,
                enabled,
            );
            for range in ranges {
                if let Some((_, styles)) = operations
                    .iter_mut()
                    .find(|(existing, _)| *existing == range)
                {
                    styles.push((opening, closing, label));
                } else {
                    operations.push((range, vec![(opening, closing, label)]));
                }
            }
        }
        if operations.is_empty() {
            self.message = "Selected text already has the copied formatting".into();
            return Ok(());
        }

        // Apply from right to left so source offsets for earlier runs remain
        // stable. Every run still belongs to one manuscript Undo snapshot.
        self.push_undo();
        operations.sort_by_key(|(range, _)| std::cmp::Reverse(range.start));
        for (range, styles) in operations {
            let run_text = source
                .get(range.clone())
                .ok_or("formatting run is no longer a text boundary")?
                .to_owned();
            let mut expected_offset = range.start;
            for (opening, closing, label) in styles {
                let current_source = self
                    .editor
                    .get_buffer(&buffer_id)
                    .ok_or("focused manuscript buffer is unavailable")?
                    .lines()
                    .join("\n");
                let current_range = current_source
                    .match_indices(&run_text)
                    .map(|(offset, text)| offset..offset + text.len())
                    .min_by_key(|range| range.start.abs_diff(expected_offset))
                    .ok_or("formatting run could not be located after applying a style")?;
                expected_offset = current_range.start;
                self.editor_selection = Some(
                    editor_position_from_byte(&current_source, current_range.start)
                        .ok_or("formatting selection start is no longer a text boundary")?,
                );
                self.cursor = editor_position_from_byte(&current_source, current_range.end)
                    .ok_or("formatting selection end is no longer a text boundary")?;
                self.toggle_inline_format_with_delimiters_and_undo(opening, closing, label, false)?;
            }
        }
        self.message = format!(
            "Pasted formatting [{}] · one Undo reverses all copied format changes",
            inline_format_label(format)
        );
        Ok(())
    }

    pub(crate) fn paste_formatting_continuous(
        &mut self,
        format: pane_registry::InlineFormatState,
        ranges: Vec<(String, std::ops::Range<usize>)>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let styles = [
            (format.bold, "**", "**", "bold"),
            (format.italic, "*", "*", "italic"),
            (format.underline, "[", "]{.underline}", "underline"),
            (format.strikethrough, "~~", "~~", "strikethrough"),
        ];
        let mut changed_buffers = std::collections::BTreeSet::new();
        let mut styles_to_apply = Vec::new();
        for (desired, opening, closing, label) in styles {
            let mut style_changes = false;
            for (buffer_id, range) in &ranges {
                let buffer = self
                    .editor
                    .get_buffer(buffer_id)
                    .ok_or("a selected continuous document buffer is unavailable")?;
                let source = buffer.lines().join("\n");
                let Some(current) =
                    uniform_inline_format_state_for_range(&source, range.clone(), label)
                else {
                    self.message = format!(
                        "Paste Formatting cannot safely change mixed {label} styles inside one continuous document selection"
                    );
                    return Ok(());
                };
                if current != desired {
                    changed_buffers.insert(buffer_id.clone());
                    style_changes = true;
                }
            }
            if style_changes {
                styles_to_apply.push((desired, opening, closing, label));
            }
        }
        if changed_buffers.is_empty() {
            self.message = "Selected continuous text already has the copied formatting".into();
            return Ok(());
        }

        let history_group = uuid::Uuid::new_v4();
        let group_size = changed_buffers.len();
        for buffer_id in &changed_buffers {
            let buffer = self
                .editor
                .get_buffer_mut(buffer_id)
                .ok_or("a selected continuous document buffer is unavailable")?;
            buffer.undo_stack.push(EditorSnapshot {
                lines: buffer.lines().to_vec(),
                group_id: Some(history_group),
                group_size: Some(group_size),
            });
            if buffer.undo_stack.len() > 100 {
                buffer.undo_stack.remove(0);
            }
            buffer.redo_stack.clear();
        }
        for (desired, opening, closing, label) in styles_to_apply {
            self.apply_continuous_inline_format_state(
                opening,
                closing,
                label,
                Some(desired),
                false,
            )?;
        }
        self.message = format!(
            "Pasted formatting [{}] across continuous documents · one Undo reverses all changes",
            inline_format_label(format)
        );
        Ok(())
    }
    pub(crate) fn active_editor_language(&self) -> Option<String> {
        let project = self.app.get_project().ok()?;
        if let Some(scene) = self.focused_scene_id() {
            return self
                .app
                .get_scene(scene)
                .ok()
                .map(|record| record.scene.effective_language_code(&project).to_owned());
        }
        if let Some(unit) = self.focused_content_unit_id() {
            return self
                .app
                .get_content_unit(unit)
                .ok()
                .map(|record| record.effective_language_code(&project).to_owned());
        }
        Some(project.language_code)
    }
    pub(crate) fn insert_text_undoably(&mut self, text: &str, success: &str) -> bool {
        if text.is_empty() {
            self.message = "The selected file is empty; manuscript text was unchanged".into();
            return false;
        }
        let language = self.active_editor_language();
        let findings = story_core::unicode_hygiene::inspect(text, language.as_deref());
        if findings.is_empty() {
            return self.insert_text_direct_undoably(text, success);
        }
        let policy = match self.app.unicode_hygiene_policy() {
            Ok(policy) => policy,
            Err(error) => {
                self.message = format!("Could not read Unicode input policy: {error}");
                return false;
            }
        };
        match policy.policy_for_language(language.as_deref()) {
            story_core::unicode_hygiene::UnicodeInputPolicy::Preserve => {
                return self.insert_text_direct_undoably(
                    text,
                    &format!("{success} · unusual text preserved"),
                );
            }
            story_core::unicode_hygiene::UnicodeInputPolicy::Normalise
                if findings
                    .iter()
                    .all(|finding| finding.suggested_replacement.is_some()) =>
            {
                let ranges = findings
                    .iter()
                    .map(|finding| finding.byte_range.clone())
                    .collect::<Vec<_>>();
                match story_core::unicode_hygiene::apply_selected(text, &findings, &ranges) {
                    Ok(normalised) => {
                        return self.insert_text_direct_undoably(
                            &normalised,
                            &format!("{success} · safe whitespace normalised by project policy"),
                        );
                    }
                    Err(error) => {
                        self.message =
                            format!("Unicode text could not be safely normalised: {error}");
                        return false;
                    }
                }
            }
            story_core::unicode_hygiene::UnicodeInputPolicy::Review
            | story_core::unicode_hygiene::UnicodeInputPolicy::Normalise => {}
        }
        if !findings.is_empty() {
            let safe_ranges = findings
                .iter()
                .filter(|finding| finding.suggested_replacement.is_some())
                .map(|finding| finding.byte_range.clone())
                .collect::<Vec<_>>();
            let safe_text = if safe_ranges.is_empty() {
                None
            } else {
                story_core::unicode_hygiene::apply_selected(text, &findings, &safe_ranges)
                    .ok()
                    .filter(|normalised| normalised != text)
            };
            let summary = findings
                .iter()
                .take(4)
                .map(|finding| format!("{} {}", finding.code_point, finding.name))
                .collect::<Vec<_>>()
                .join(", ");
            let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned)
            else {
                self.message = "Focused document buffer is unavailable".into();
                return false;
            };
            let Some(source_editor) = self
                .editor
                .get_buffer(&buffer_id)
                .map(|buffer| buffer.lines().join("\n"))
            else {
                self.message = "Focused document buffer is unavailable".into();
                return false;
            };
            self.unicode_dialog_state
                .set_paste_review(UnicodePasteReview {
                    source_text: text.to_owned(),
                    safe_text,
                    findings,
                    selected: 0,
                    success_message: success.to_owned(),
                    source_editor,
                    buffer_id,
                    cursor: self.cursor,
                });
            self.message = format!(
                "Text contains unusual spacing or invisible characters ({summary}) · review before inserting"
            );
            return false;
        }
        self.insert_text_direct_undoably(text, success)
    }
    pub(crate) fn import_and_insert_picture(
        &mut self,
        source: &Path,
        alt_text: &str,
        title: Option<&str>,
    ) -> bool {
        let fail = |state: &mut AppState, message: String| {
            state.message = message;
            false
        };
        let metadata = match fs::symlink_metadata(source) {
            Ok(metadata) if metadata.file_type().is_file() => metadata,
            Ok(_) => {
                return fail(
                    self,
                    "Choose a regular image file, not a symbolic link".into(),
                );
            }
            Err(error) => return fail(self, format!("Could not inspect image file: {error}")),
        };
        if metadata.len() > 50 * 1024 * 1024 {
            return fail(self, "Images larger than 50 MiB are not supported".into());
        }
        let extension = source
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let extension = match extension.as_str() {
            "png" => "png",
            "jpg" | "jpeg" => "jpg",
            _ => return fail(self, "Only PNG and JPEG image files can be inserted".into()),
        };
        let bytes = match fs::read(source) {
            Ok(bytes) => bytes,
            Err(error) => return fail(self, format!("Could not read image file: {error}")),
        };
        let valid_signature = if extension == "png" {
            bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        } else {
            bytes.starts_with(&[0xff, 0xd8, 0xff])
        };
        if !valid_signature {
            return fail(
                self,
                "The selected file extension does not match a valid PNG or JPEG image".into(),
            );
        }
        if alt_text.trim().is_empty() {
            return fail(self, "Enter alternative text describing the image".into());
        }

        let root = self.app.project_root().to_owned();
        let attachments = root.join("attachments");
        match fs::symlink_metadata(&attachments) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return fail(
                    self,
                    "Project attachments folder is a symbolic link; image was not imported".into(),
                );
            }
            Ok(metadata) if !metadata.is_dir() => {
                return fail(
                    self,
                    "Project attachments path is not a folder; image was not imported".into(),
                );
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if let Err(error) = fs::create_dir(&attachments) {
                    return fail(
                        self,
                        format!("Could not create project attachments folder: {error}"),
                    );
                }
            }
            Err(error) => {
                return fail(
                    self,
                    format!("Could not inspect project attachments folder: {error}"),
                );
            }
        }
        let file_name = format!("illustration-{}.{}", uuid::Uuid::new_v4(), extension);
        let relative = format!("attachments/{file_name}");
        let target = attachments.join(file_name);
        let mut output = match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
        {
            Ok(file) => file,
            Err(error) => {
                return fail(
                    self,
                    format!("Could not create managed image attachment: {error}"),
                );
            }
        };
        use std::io::Write;
        if let Err(error) = output.write_all(&bytes).and_then(|()| output.sync_all()) {
            let _ = fs::remove_file(&target);
            return fail(
                self,
                format!("Could not save managed image attachment: {error}"),
            );
        }
        let escaped_alt = alt_text
            .trim()
            .replace('\\', "\\\\")
            .replace('[', "\\[")
            .replace(']', "\\]");
        let markdown = if let Some(title) = title.filter(|title| !title.is_empty()) {
            let escaped_title = title.replace('\\', "\\\\").replace('"', "\\\"");
            format!("![{escaped_alt}]({relative} \"{escaped_title}\")")
        } else {
            format!("![{escaped_alt}]({relative})")
        };
        if self.insert_text_undoably(&markdown, "Picture inserted · Undo available") {
            true
        } else {
            let _ = fs::remove_file(&target);
            false
        }
    }
    pub(crate) fn insert_text_direct_undoably(&mut self, text: &str, success: &str) -> bool {
        let continuous_selection = self
            .focused_registered_pane()
            .and_then(|pane| pane.continuous_edit.as_ref())
            .is_some_and(|context| context.selection_anchor.is_some());
        if continuous_selection {
            return match self.replace_continuous_selection(text) {
                Ok(true) => true,
                Ok(false) => false,
                Err(error) => {
                    self.message = format!("Could not replace the continuous selection: {error}");
                    false
                }
            };
        }
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return false;
        };
        let Some(before) = self
            .editor
            .get_buffer(&buffer_id)
            .map(|buffer| buffer.lines().join("\n"))
        else {
            self.message = "Focused document buffer is unavailable".into();
            return false;
        };
        self.push_undo();
        self.paste_text(text);
        let after = self
            .editor
            .get_buffer(&buffer_id)
            .map(|buffer| buffer.lines().join("\n"));
        if after.as_deref() == Some(&before) {
            if let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) {
                buffer.undo_stack.pop();
            }
            self.message = "Text could not be inserted at the current editing position".into();
            false
        } else {
            self.message = format!("{success} · Undo available");
            true
        }
    }
    pub(crate) fn handle_unicode_paste_review_key(&mut self, key: KeyEvent) {
        let Some(mut review) = self.unicode_dialog_state.take_paste_review() else {
            return;
        };
        let choices = 1 + usize::from(review.safe_text.is_some());
        match key.code {
            KeyCode::Esc => self.message = "Text insertion cancelled; manuscript unchanged".into(),
            KeyCode::Up | KeyCode::Down => {
                review.selected = if choices == 1 {
                    0
                } else if key.code == KeyCode::Up {
                    review.selected.saturating_sub(1)
                } else {
                    (review.selected + 1).min(choices - 1)
                };
                self.unicode_dialog_state.set_paste_review(review);
            }
            KeyCode::Enter => {
                let current_buffer_id = self.focused_registered_buffer_identity();
                let current_text = current_buffer_id
                    .and_then(|id| self.editor.get_buffer(id))
                    .map(|buffer| buffer.lines().join("\n"));
                if current_buffer_id != Some(review.buffer_id.as_str())
                    || current_text.as_deref() != Some(review.source_editor.as_str())
                    || self.cursor != review.cursor
                {
                    self.message = "Insertion review expired because the manuscript location changed; review the text again".into();
                    return;
                }
                let selected_text = if review.selected == 0 {
                    Some(review.source_text.as_str())
                } else {
                    review.safe_text.as_deref()
                };
                let Some(selected_text) = selected_text else {
                    self.message = "No safe spacing-only changes are available; choose Insert unchanged or cancel".into();
                    self.unicode_dialog_state.set_paste_review(review);
                    return;
                };
                let applied_safe_changes = review.selected != 0;
                if self.insert_text_direct_undoably(selected_text, &review.success_message) {
                    if applied_safe_changes {
                        let changes = review
                            .findings
                            .iter()
                            .filter(|finding| finding.suggested_replacement.is_some())
                            .count();
                        self.message = format!(
                            "{} · applied {changes} safe whitespace change(s) · Undo available",
                            review.success_message
                        );
                    }
                    self.file_browser = None;
                }
            }
            _ => self.unicode_dialog_state.set_paste_review(review),
        }
    }
    pub(crate) fn insert_current_date(&mut self) {
        self.insert_formatted_date_time(DateTimeInsertion::Date);
    }

    pub(crate) fn insert_current_time(&mut self) {
        self.insert_formatted_date_time(DateTimeInsertion::Time);
    }

    pub(crate) fn insert_current_datetime(&mut self) {
        self.insert_formatted_date_time(DateTimeInsertion::DateAndTime);
    }

    pub(crate) fn insert_formatted_date_time(&mut self, kind: DateTimeInsertion) {
        if self.focused_scene_id().is_none() && self.focused_content_unit_id().is_none() {
            self.message =
                "Date and time can only be inserted into an open manuscript document".into();
            return;
        }
        let now = time::OffsetDateTime::now_utc();
        let local_offset = time::UtcOffset::current_local_offset().ok();
        let locale = system_date_locale();
        match format_insert_date_time(now, &self.editor_preferences, locale, local_offset, kind) {
            Ok(value) => {
                let label = match kind {
                    DateTimeInsertion::Date => "Inserted date",
                    DateTimeInsertion::Time => "Inserted time",
                    DateTimeInsertion::DateAndTime => "Inserted date and time",
                };
                let inserted = self.insert_text_undoably(&value, label);
                if inserted
                    && self.editor_preferences.time_zone == "local"
                    && local_offset.is_none()
                {
                    self.message
                        .push_str(" · local timezone unavailable; used UTC");
                }
            }
            Err(error) => self.message = format!("Date/time could not be formatted: {error}"),
        }
    }
}
