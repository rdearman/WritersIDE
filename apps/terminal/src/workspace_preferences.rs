use super::*;

pub(super) fn validate_window_layout_name(
    value: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let name = value.trim();
    if name.is_empty()
        || name.chars().count() > 64
        || name.chars().any(char::is_control)
        || name.contains('/')
        || name.contains('\\')
    {
        return Err(
            "layout names must be 1–64 characters and cannot contain path separators".into(),
        );
    }
    Ok(name.to_owned())
}

pub(super) fn validate_outliner_view_name(
    value: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let name = value.trim();
    if name.is_empty()
        || name.chars().count() > 64
        || name.chars().any(char::is_control)
        || name.contains('/')
        || name.contains('\\')
    {
        return Err("view names must be 1–64 characters and cannot contain path separators".into());
    }
    Ok(name.to_owned())
}

pub(super) fn read_named_outliner_views(
    path: &Path,
) -> Result<NamedOutlinerViewsFile, Box<dyn std::error::Error>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(NamedOutlinerViewsFile::default());
        }
        Err(error) => return Err(error.into()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("saved Outliner views must be a regular project file".into());
    }
    if metadata.len() > 1_048_576 {
        return Err("saved Outliner view file exceeds the 1 MiB safety limit".into());
    }
    let saved: NamedOutlinerViewsFile = serde_json::from_slice(&fs::read(path)?)?;
    if saved.version != 1 {
        return Err(format!("unsupported saved Outliner view version {}", saved.version).into());
    }
    let mut names = BTreeSet::new();
    for view in &saved.views {
        if !names.insert(validate_outliner_view_name(&view.name)?.to_lowercase()) {
            return Err("saved Outliner views contain duplicate names".into());
        }
        let mut columns = BTreeSet::new();
        if view.columns.is_empty()
            || view.columns.iter().any(|column| !columns.insert(*column))
            || !columns.contains(&OutlinerColumn::Inclusion)
        {
            return Err("saved Outliner view has invalid or duplicate columns".into());
        }
        let mut widths = BTreeSet::new();
        if view
            .widths
            .iter()
            .any(|(column, width)| !widths.insert(*column) || !(12..=120).contains(width))
        {
            return Err("saved Outliner view has invalid or duplicate column widths".into());
        }
    }
    Ok(saved)
}

pub(super) fn read_named_window_layouts(
    path: &Path,
) -> Result<NamedWindowLayoutsFile, Box<dyn std::error::Error>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(NamedWindowLayoutsFile::default());
        }
        Err(error) => return Err(error.into()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("saved window layouts must be a regular project file".into());
    }
    if metadata.len() > 1_048_576 {
        return Err("saved window layout file exceeds the 1 MiB safety limit".into());
    }
    let mut layouts: NamedWindowLayoutsFile = serde_json::from_slice(&fs::read(path)?)?;
    if layouts.version != 1 {
        return Err(format!(
            "unsupported named window layout version {}",
            layouts.version
        )
        .into());
    }
    let mut names = BTreeSet::new();
    for saved in &layouts.layouts {
        let normalized = validate_window_layout_name(&saved.name)?.to_lowercase();
        if !names.insert(normalized) {
            return Err("saved window layouts contain duplicate names".into());
        }
        let mut stored_ids = saved
            .panes
            .iter()
            .map(|pane| pane.pane_id)
            .collect::<Vec<_>>();
        let mut layout_ids = saved.layout.panes();
        stored_ids.sort_unstable();
        layout_ids.sort_unstable();
        if stored_ids != layout_ids
            || saved
                .panes
                .iter()
                .any(|pane| pane.source_key.trim().is_empty())
        {
            return Err(format!(
                "saved window layout “{}” has inconsistent pane identities",
                saved.name
            )
            .into());
        }
    }
    layouts
        .layouts
        .sort_by_key(|layout| layout.name.to_lowercase());
    Ok(layouts)
}

impl AppState {
    pub(super) fn open_editor_preferences_dialog(&mut self) {
        let mut staged = self.editor_preferences.clone();
        let display = self.editor_display();
        staged.show_formatting_marks = display.show_formatting_marks;
        staged.rendered_markdown = display.rendered_markdown;
        self.settings_dialogs
            .set_editor_preferences(EditorPreferencesDialog {
                backup_destination_cursor: grapheme_count(&staged.backup_destination),
                staged,
                selected: 0,
                editing_custom_date: false,
                editing_backup_destination: false,
            });
        self.menu_state.close();
        self.message =
            "Editor Preferences · arrows change a choice · Enter saves · Esc cancels".into();
    }
    pub(super) fn open_backup_preferences_dialog(&mut self) {
        self.open_editor_preferences_dialog();
        if let Some(dialog) = self.settings_dialogs.editor_preferences_mut() {
            dialog.selected = 10;
        }
        self.message = "Automatic Backup Preferences · periodic backups default to every 15 minutes · Enter saves".into();
    }
    pub(super) fn handle_editor_preferences_dialog_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(mut dialog) = self.settings_dialogs.take_editor_preferences() else {
            return Ok(());
        };
        if dialog.editing_backup_destination {
            match key.code {
                KeyCode::Esc => dialog.editing_backup_destination = false,
                KeyCode::Enter => dialog.editing_backup_destination = false,
                KeyCode::Left => {
                    dialog.backup_destination_cursor =
                        dialog.backup_destination_cursor.saturating_sub(1)
                }
                KeyCode::Right => {
                    dialog.backup_destination_cursor = (dialog.backup_destination_cursor + 1)
                        .min(grapheme_count(&dialog.staged.backup_destination))
                }
                KeyCode::Home => dialog.backup_destination_cursor = 0,
                KeyCode::End => {
                    dialog.backup_destination_cursor =
                        grapheme_count(&dialog.staged.backup_destination)
                }
                KeyCode::Backspace => {
                    if dialog.backup_destination_cursor > 0 {
                        let index = dialog.backup_destination_cursor - 1;
                        let byte = dialog
                            .staged
                            .backup_destination
                            .grapheme_indices(true)
                            .nth(index)
                            .map(|(byte, _)| byte);
                        if let Some(byte) = byte {
                            let end = dialog
                                .staged
                                .backup_destination
                                .grapheme_indices(true)
                                .nth(index + 1)
                                .map(|(byte, _)| byte)
                                .unwrap_or(dialog.staged.backup_destination.len());
                            dialog
                                .staged
                                .backup_destination
                                .replace_range(byte..end, "");
                            dialog.backup_destination_cursor -= 1;
                        }
                    }
                }
                KeyCode::Delete => {
                    if let Some((byte, _)) = dialog
                        .staged
                        .backup_destination
                        .grapheme_indices(true)
                        .nth(dialog.backup_destination_cursor)
                    {
                        let end = dialog
                            .staged
                            .backup_destination
                            .grapheme_indices(true)
                            .nth(dialog.backup_destination_cursor + 1)
                            .map(|(byte, _)| byte)
                            .unwrap_or(dialog.staged.backup_destination.len());
                        dialog
                            .staged
                            .backup_destination
                            .replace_range(byte..end, "");
                    }
                }
                KeyCode::Char(character)
                    if !character.is_control()
                        && !key
                            .modifiers
                            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    let byte = dialog
                        .staged
                        .backup_destination
                        .grapheme_indices(true)
                        .nth(dialog.backup_destination_cursor)
                        .map(|(byte, _)| byte)
                        .unwrap_or(dialog.staged.backup_destination.len());
                    dialog.staged.backup_destination.insert(byte, character);
                    dialog.backup_destination_cursor += 1;
                }
                _ => {}
            }
            self.settings_dialogs.set_editor_preferences(dialog);
            return Ok(());
        }
        if dialog.editing_custom_date {
            match key.code {
                KeyCode::Esc => {
                    dialog.editing_custom_date = false;
                }
                KeyCode::Enter => {
                    match validate_custom_date_format(&dialog.staged.custom_date_format) {
                        Ok(()) => {
                            dialog.staged.date_format = "custom".into();
                            dialog.editing_custom_date = false;
                        }
                        Err(error) => {
                            self.message = format!("Custom date format was not changed: {error}");
                        }
                    }
                }
                KeyCode::Backspace => {
                    dialog.staged.custom_date_format.pop();
                }
                KeyCode::Char(ch) if !ch.is_control() => dialog.staged.custom_date_format.push(ch),
                _ => {}
            }
            self.settings_dialogs.set_editor_preferences(dialog);
            return Ok(());
        }
        match key.code {
            KeyCode::Esc => {
                self.message = "Editor preferences unchanged".into();
                return Ok(());
            }
            KeyCode::Up | KeyCode::BackTab => dialog.selected = dialog.selected.saturating_sub(1),
            KeyCode::Down | KeyCode::Tab => dialog.selected = (dialog.selected + 1).min(16),
            KeyCode::Enter if dialog.selected == 6 => dialog.editing_custom_date = true,
            KeyCode::Enter if dialog.selected == 13 => {
                dialog.backup_destination_cursor =
                    grapheme_count(&dialog.staged.backup_destination);
                dialog.editing_backup_destination = true;
            }
            KeyCode::Enter => {
                validate_editor_preferences(&dialog.staged)?;
                validate_backup_destination(
                    self.app.project_root(),
                    &dialog.staged.backup_destination,
                )?;
                save_editor_preferences(self.app.project_root(), &dialog.staged)?;
                let display = EditorDisplay::from(&dialog.staged);
                self.focused_registered_pane_mut()
                    .ok_or("the focused pane is no longer available")?
                    .display = display;
                self.editor_preferences = dialog.staged;
                self.message = "Saved editor preferences for this project".into();
                return Ok(());
            }
            KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') => {
                let forward = !matches!(key.code, KeyCode::Left);
                match dialog.selected {
                    0 => {
                        dialog.staged.line_ending = if dialog.staged.line_ending == "lf" {
                            "crlf"
                        } else {
                            "lf"
                        }
                        .into()
                    }
                    1 => {
                        dialog.staged.indentation = if dialog.staged.indentation == "tabs" {
                            "spaces"
                        } else {
                            "tabs"
                        }
                        .into()
                    }
                    2 => {
                        dialog.staged.indent_width = if forward {
                            dialog.staged.indent_width % 8 + 1
                        } else {
                            (dialog.staged.indent_width + 6) % 8 + 1
                        }
                    }
                    3 => dialog.staged.show_formatting_marks = !dialog.staged.show_formatting_marks,
                    4 => dialog.staged.rendered_markdown = !dialog.staged.rendered_markdown,
                    5 => {
                        const FORMATS: [&str; 8] = [
                            "auto", "en-GB", "en-US", "european", "korean", "iso", "long", "custom",
                        ];
                        let index = FORMATS
                            .iter()
                            .position(|value| *value == dialog.staged.date_format)
                            .unwrap_or(0);
                        let next = if forward {
                            (index + 1) % FORMATS.len()
                        } else {
                            (index + FORMATS.len() - 1) % FORMATS.len()
                        };
                        dialog.staged.date_format = FORMATS[next].into();
                    }
                    6 => dialog.editing_custom_date = true,
                    7 => {
                        dialog.staged.time_format = match dialog.staged.time_format.as_str() {
                            "auto" => "12-hour",
                            "12-hour" => "24-hour",
                            _ => "auto",
                        }
                        .into()
                    }
                    8 => {
                        dialog.staged.time_zone = if dialog.staged.time_zone == "local" {
                            "utc"
                        } else {
                            "local"
                        }
                        .into()
                    }
                    9 => dialog.staged.contextual_help = !dialog.staged.contextual_help,
                    10 => dialog.staged.automatic_backups = !dialog.staged.automatic_backups,
                    11 => {
                        const MINUTES: [u16; 7] = [5, 10, 15, 30, 60, 180, 720];
                        let current = MINUTES
                            .iter()
                            .position(|value| *value == dialog.staged.backup_interval_minutes)
                            .unwrap_or(2);
                        let next = if forward {
                            (current + 1) % MINUTES.len()
                        } else {
                            (current + MINUTES.len() - 1) % MINUTES.len()
                        };
                        dialog.staged.backup_interval_minutes = MINUTES[next];
                    }
                    12 => {
                        const RETENTION: [usize; 6] = [4, 8, 12, 24, 48, 96];
                        let current = RETENTION
                            .iter()
                            .position(|value| *value == dialog.staged.backup_retention)
                            .unwrap_or(3);
                        let next = if forward {
                            (current + 1) % RETENTION.len()
                        } else {
                            (current + RETENTION.len() - 1) % RETENTION.len()
                        };
                        dialog.staged.backup_retention = RETENTION[next];
                    }
                    13 => {
                        dialog.backup_destination_cursor =
                            grapheme_count(&dialog.staged.backup_destination);
                        dialog.editing_backup_destination = true;
                    }
                    14 => dialog.staged.backup_on_exit = !dialog.staged.backup_on_exit,
                    15 => dialog.staged.backup_on_close = !dialog.staged.backup_on_close,
                    16 => dialog.staged.backup_changed_only = !dialog.staged.backup_changed_only,
                    _ => {}
                }
            }
            _ => {}
        }
        self.settings_dialogs.set_editor_preferences(dialog);
        Ok(())
    }
}
