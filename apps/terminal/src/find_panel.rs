//! Find and Replace dialogue state, field behavior, and saved query session.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum FindPanelField {
    Pattern,
    Replacement,
    Scope,
}

#[derive(Clone, Debug)]
pub(super) struct FindPanel {
    pub(super) replacing: bool,
    pub(super) mode: story_core::FindMode,
    pub(super) case_sensitive: bool,
    pub(super) whole_word: bool,
    pub(super) accent_sensitive: bool,
    pub(super) format_filter: Option<story_document::InlineFormatting>,
    pub(super) scope: String,
    pub(super) pattern: String,
    pub(super) replacement: String,
    pub(super) pattern_cursor: usize,
    pub(super) replacement_cursor: usize,
    pub(super) scope_cursor: usize,
    pub(super) field: FindPanelField,
    pub(super) history_position: Option<usize>,
    pub(super) history_draft: Option<String>,
    pub(super) last_enter_search_signature: Option<String>,
}

impl FindPanel {
    pub(super) fn search_signature(&self) -> String {
        format!(
            "{}\0{:?}\0{}\0{}\0{}\0{}\0{:?}",
            self.scope,
            self.mode,
            self.pattern,
            self.case_sensitive,
            self.whole_word,
            self.accent_sensitive,
            self.format_filter
        )
    }
}

pub(super) fn find_format_filter_label(
    format: Option<story_document::InlineFormatting>,
) -> &'static str {
    match format {
        None => "Any formatting",
        Some(story_document::InlineFormatting::Bold) => "Bold",
        Some(story_document::InlineFormatting::Italic) => "Italic",
        Some(story_document::InlineFormatting::Underline) => "Underline",
        Some(story_document::InlineFormatting::Strikethrough) => "Strikethrough",
    }
}

fn field_byte_offset(value: &str, grapheme_index: usize) -> usize {
    value
        .grapheme_indices(true)
        .nth(grapheme_index)
        .map(|(offset, _)| offset)
        .unwrap_or(value.len())
}

pub(super) fn find_field_insert(value: &mut String, cursor: &mut usize, character: char) {
    let byte_offset = field_byte_offset(value, *cursor);
    value.insert(byte_offset, character);
    *cursor = value[..byte_offset + character.len_utf8()]
        .graphemes(true)
        .count();
}

pub(super) fn find_field_backspace(value: &mut String, cursor: &mut usize) {
    if *cursor == 0 {
        return;
    }
    let start = field_byte_offset(value, cursor.saturating_sub(1));
    let end = field_byte_offset(value, *cursor);
    value.replace_range(start..end, "");
    *cursor -= 1;
}

pub(super) fn render_find_field(value: &str, cursor: usize, focused: bool) -> String {
    if !focused {
        return value.to_owned();
    }
    let byte_offset = field_byte_offset(value, cursor);
    format!("{}▏{}", &value[..byte_offset], &value[byte_offset..])
}

pub(super) fn is_find_panel_control_key(key: KeyEvent) -> bool {
    matches!(
        key.code,
        KeyCode::F(2..=9) | KeyCode::Enter | KeyCode::Esc | KeyCode::Tab | KeyCode::BackTab
    ) || (key.code == KeyCode::F(11) || key.code == KeyCode::F(12))
        || (key.code == KeyCode::Char('h') && key.modifiers == KeyModifiers::CONTROL)
        || (key.modifiers == KeyModifiers::ALT && matches!(key.code, KeyCode::Char('a'..='z')))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct FindPanelSession {
    pub(super) pattern: String,
    pub(super) replacement: String,
    pub(super) case_sensitive: bool,
    pub(super) whole_word: bool,
    pub(super) accent_sensitive: bool,
    pub(super) history: Vec<String>,
}

impl Default for FindPanelSession {
    fn default() -> Self {
        Self {
            pattern: String::new(),
            replacement: String::new(),
            case_sensitive: true,
            whole_word: false,
            accent_sensitive: false,
            history: Vec::new(),
        }
    }
}

pub(super) fn load_find_panel_session(root: &Path) -> FindPanelSession {
    let path = root.join(".writers-ide/find-session.json");
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub(super) fn save_find_panel_session(
    root: &Path,
    session: &FindPanelSession,
) -> Result<(), Box<dyn std::error::Error>> {
    let directory = root.join(".writers-ide");
    fs::create_dir_all(&directory)?;
    let path = directory.join("find-session.json");
    let bytes = serde_json::to_vec_pretty(session)?;
    let mut temporary = tempfile::NamedTempFile::new_in(&directory)?;
    temporary.write_all(&bytes)?;
    temporary.as_file().sync_all()?;
    temporary.persist(&path)?;
    fs::File::open(directory)?.sync_all()?;
    Ok(())
}

use super::*;

pub(super) fn handle_find_panel_key(
    s: &mut AppState,
    key: KeyEvent,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some((_, command_id)) = s
        .command_bindings
        .iter()
        .find(|(event, _)| same_keycode(event.code, key.code) && event.modifiers == key.modifiers)
        && matches!(
            command_id.as_str(),
            "search.history-older" | "search.history-newer"
        )
    {
        let command = command_by_id(command_id).ok_or("search history command is unavailable")?;
        s.dispatch_registered_with_args(command.action, command.palette_prefix)?;
        return Ok(());
    }
    if key.code == KeyCode::F(11) || key.code == KeyCode::F(12) {
        step_find_query_history(s, key.code == KeyCode::F(11))?;
        return Ok(());
    }
    if key.code == KeyCode::Esc {
        if s.find_replace_state.take_pending_targets().is_some() {
            s.message =
                "Review cancelled; Find and Replace values kept, manuscript unchanged".into();
            return Ok(());
        }
        if let Err(error) = s.persist_find_panel_session() {
            s.message = format!("Find preferences could not be saved: {error}");
        }
        s.find_replace_state.close_panel();
        if s.message.is_empty() || !s.message.starts_with("Find preferences could not be saved") {
            s.message = "Find panel closed".into();
        }
        return Ok(());
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('h') {
        if let Some(panel) = s.find_replace_state.panel_mut() {
            panel.replacing = true;
            panel.field = FindPanelField::Pattern;
        }
        return Ok(());
    }
    if key.code == KeyCode::F(4)
        || (key.code == KeyCode::Char('s') && key.modifiers == KeyModifiers::ALT)
    {
        let invalidate_preview = s.find_replace_state.has_pending_targets();
        let mut scopes = vec!["current".to_owned()];
        scopes.push("open".into());
        if !s.selected_scenes.is_empty() {
            scopes.push("selected".into());
        }
        if let Some(scene) = s.focused_scene_id().or_else(|| s.active_scene())
            && let Ok(record) = s.app.get_scene(scene)
            && let Some(chapter) = record.chapter_id
        {
            scopes.push(format!("chapter:{chapter}"));
        }
        scopes.push("all".into());
        scopes.extend(
            s.app
                .list_assemblies()?
                .into_iter()
                .map(|assembly| format!("assembly:{}", assembly.id)),
        );
        if let Some(panel) = s.find_replace_state.panel_mut() {
            let index = scopes
                .iter()
                .position(|scope| scope == &panel.scope)
                .unwrap_or(scopes.len() - 1);
            panel.scope = scopes[(index + 1) % scopes.len()].clone();
            panel.scope_cursor = panel.scope.graphemes(true).count();
        }
        if invalidate_preview {
            s.find_replace_state.set_pending_targets(None);
            s.message = "Replacement preview cancelled because its scope changed".into();
        }
        if s.find_replace_state.panel().is_some_and(|panel| {
            !panel.replacing && (!panel.pattern.is_empty() || panel.format_filter.is_some())
        }) && let Err(error) = s.run_find_panel_search()
        {
            s.message = error.to_string();
        }
        return Ok(());
    }
    if key.code == KeyCode::F(3)
        || (key.code == KeyCode::Char('n') && key.modifiers == KeyModifiers::ALT)
    {
        if s.find_replace_state.has_pending_targets() {
            s.step_replace_preview_match(!key.modifiers.contains(KeyModifiers::SHIFT));
        } else {
            s.navigate_search_match(!key.modifiers.contains(KeyModifiers::SHIFT))?;
        }
        return Ok(());
    }
    if (key.code == KeyCode::F(6)
        || (key.code == KeyCode::Char('i') && key.modifiers == KeyModifiers::ALT))
        && s.find_replace_state.has_pending_targets()
    {
        s.toggle_replace_preview_match();
        return Ok(());
    }
    if (key.code == KeyCode::F(8)
        || (key.code == KeyCode::Char('p') && key.modifiers == KeyModifiers::ALT))
        && s.find_replace_state.has_pending_targets()
    {
        s.toggle_replace_preview_file();
        return Ok(());
    }
    if (key.code == KeyCode::F(9)
        || (key.code == KeyCode::Char('r') && key.modifiers == KeyModifiers::ALT))
        && s.find_replace_state
            .panel()
            .is_some_and(|panel| panel.replacing)
        && !s.find_replace_state.has_pending_targets()
    {
        if let Err(error) = s.replace_next_in_current_scene() {
            s.message = error.to_string();
        } else if s.message.starts_with("Replaced the next match in scene") {
            let result = "Replaced one match · Find and Replace closed · Ctrl+S to save";
            if let Err(error) = s.persist_find_panel_session() {
                s.message = format!("{result} · Find preferences could not be saved: {error}");
            } else {
                s.message = result.into();
            }
            s.find_replace_state.close_panel();
        }
        return Ok(());
    }
    if (key.code == KeyCode::F(5)
        || (key.code == KeyCode::Enter && s.find_replace_state.has_pending_targets()))
        && s.find_replace_state
            .panel()
            .is_some_and(|panel| panel.replacing)
    {
        match s.execute_legacy_palette_command("replace-apply") {
            Ok(()) if !s.find_replace_state.has_pending_targets() => {
                let result = s.message.clone();
                if let Err(error) = s.persist_find_panel_session() {
                    s.message = format!("{result} · Find preferences could not be saved: {error}");
                }
                s.find_replace_state.close_panel();
            }
            Ok(()) => {}
            Err(error) => s.message = error.to_string(),
        }
        return Ok(());
    }
    if key.code == KeyCode::Enter {
        let panel = s
            .find_replace_state
            .panel()
            .ok_or("find panel is closed")?
            .clone();
        if panel.replacing {
            if let Err(error) = s.stage_replace_preview_with_format(
                &panel.scope,
                &panel.pattern,
                &panel.replacement,
                story_core::FindOptions {
                    mode: panel.mode,
                    case_sensitive: panel.case_sensitive,
                    whole_word: panel.whole_word,
                },
                panel.accent_sensitive,
                panel.format_filter,
            ) {
                s.message = error.to_string();
            }
        } else {
            let signature = panel.search_signature();
            if panel.last_enter_search_signature.as_deref() == Some(signature.as_str())
                && s.has_active_search_results()
            {
                s.navigate_search_match(true)?;
                return Ok(());
            }
            if let Err(error) = s.remember_find_panel_query() {
                s.message = error.to_string();
            } else if let Err(error) = s.run_find_panel_search() {
                s.message = error.to_string();
            } else if let Some(panel) = s.find_replace_state.panel_mut() {
                panel.last_enter_search_signature = Some(signature);
            }
        }
        return Ok(());
    }
    if key.code == KeyCode::Char('f') && key.modifiers == KeyModifiers::ALT {
        let invalidated_replace = s.find_replace_state.take_pending_targets().is_some();
        let Some(panel) = s.find_replace_state.panel_mut() else {
            return Ok(());
        };
        panel.format_filter = match panel.format_filter {
            None => Some(story_document::InlineFormatting::Bold),
            Some(story_document::InlineFormatting::Bold) => {
                Some(story_document::InlineFormatting::Italic)
            }
            Some(story_document::InlineFormatting::Italic) => {
                Some(story_document::InlineFormatting::Underline)
            }
            Some(story_document::InlineFormatting::Underline) => {
                Some(story_document::InlineFormatting::Strikethrough)
            }
            Some(story_document::InlineFormatting::Strikethrough) => None,
        };
        if invalidated_replace {
            s.message =
                "Replacement preview cancelled because its formatting filter changed".into();
        }
        if s.find_replace_state.panel().is_some_and(|panel| {
            !panel.replacing && (!panel.pattern.is_empty() || panel.format_filter.is_some())
        }) && let Err(error) = s.run_find_panel_search()
        {
            s.message = error.to_string();
        }
        return Ok(());
    }
    let panel = s
        .find_replace_state
        .panel_mut()
        .ok_or("find panel is closed")?;
    match key.code {
        KeyCode::F(2) | KeyCode::Char('t')
            if key.code == KeyCode::F(2) || key.modifiers == KeyModifiers::ALT =>
        {
            panel.mode = match panel.mode {
                story_core::FindMode::Normal => story_core::FindMode::Wildcard,
                story_core::FindMode::Wildcard => story_core::FindMode::Regex,
                story_core::FindMode::Regex => story_core::FindMode::Extended,
                story_core::FindMode::Extended => story_core::FindMode::Normal,
            };
        }
        KeyCode::F(6) | KeyCode::Char('c')
            if key.code == KeyCode::F(6) || key.modifiers == KeyModifiers::ALT =>
        {
            panel.case_sensitive = !panel.case_sensitive
        }
        KeyCode::F(7) | KeyCode::Char('w')
            if key.code == KeyCode::F(7) || key.modifiers == KeyModifiers::ALT =>
        {
            panel.whole_word = !panel.whole_word
        }
        KeyCode::F(8) | KeyCode::Char('a')
            if key.code == KeyCode::F(8) || key.modifiers == KeyModifiers::ALT =>
        {
            panel.accent_sensitive = !panel.accent_sensitive
        }
        KeyCode::Tab | KeyCode::BackTab => {
            let forward = key.code == KeyCode::Tab;
            panel.field = if panel.replacing {
                match (forward, panel.field) {
                    (true, FindPanelField::Pattern | FindPanelField::Scope) => {
                        FindPanelField::Replacement
                    }
                    (true, FindPanelField::Replacement) => FindPanelField::Pattern,
                    (false, FindPanelField::Replacement) => FindPanelField::Pattern,
                    (_, FindPanelField::Pattern) => FindPanelField::Replacement,
                    (_, FindPanelField::Scope) => FindPanelField::Pattern,
                }
            } else {
                match (forward, panel.field) {
                    (true, FindPanelField::Pattern) | (false, FindPanelField::Scope) => {
                        FindPanelField::Scope
                    }
                    _ => FindPanelField::Pattern,
                }
            };
        }
        KeyCode::Left => match panel.field {
            FindPanelField::Pattern => {
                panel.pattern_cursor = panel.pattern_cursor.saturating_sub(1)
            }
            FindPanelField::Replacement => {
                panel.replacement_cursor = panel.replacement_cursor.saturating_sub(1)
            }
            FindPanelField::Scope => panel.scope_cursor = panel.scope_cursor.saturating_sub(1),
        },
        KeyCode::Right => match panel.field {
            FindPanelField::Pattern => {
                panel.pattern_cursor =
                    (panel.pattern_cursor + 1).min(panel.pattern.graphemes(true).count())
            }
            FindPanelField::Replacement => {
                panel.replacement_cursor =
                    (panel.replacement_cursor + 1).min(panel.replacement.graphemes(true).count())
            }
            FindPanelField::Scope => {
                panel.scope_cursor =
                    (panel.scope_cursor + 1).min(panel.scope.graphemes(true).count())
            }
        },
        KeyCode::Home => match panel.field {
            FindPanelField::Pattern => panel.pattern_cursor = 0,
            FindPanelField::Replacement => panel.replacement_cursor = 0,
            FindPanelField::Scope => panel.scope_cursor = 0,
        },
        KeyCode::End => match panel.field {
            FindPanelField::Pattern => panel.pattern_cursor = panel.pattern.graphemes(true).count(),
            FindPanelField::Replacement => {
                panel.replacement_cursor = panel.replacement.graphemes(true).count()
            }
            FindPanelField::Scope => panel.scope_cursor = panel.scope.graphemes(true).count(),
        },
        KeyCode::Backspace => match panel.field {
            FindPanelField::Pattern => {
                find_field_backspace(&mut panel.pattern, &mut panel.pattern_cursor);
            }
            FindPanelField::Replacement => {
                find_field_backspace(&mut panel.replacement, &mut panel.replacement_cursor);
            }
            FindPanelField::Scope => {
                find_field_backspace(&mut panel.scope, &mut panel.scope_cursor);
            }
        },
        KeyCode::Char(character)
            if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
        {
            match panel.field {
                FindPanelField::Pattern => {
                    find_field_insert(&mut panel.pattern, &mut panel.pattern_cursor, character)
                }
                FindPanelField::Replacement => find_field_insert(
                    &mut panel.replacement,
                    &mut panel.replacement_cursor,
                    character,
                ),
                FindPanelField::Scope => {
                    find_field_insert(&mut panel.scope, &mut panel.scope_cursor, character)
                }
            }
        }
        _ => {}
    }
    if matches!(key.code, KeyCode::Backspace | KeyCode::Char(_))
        && panel.field == FindPanelField::Pattern
    {
        panel.history_position = None;
        panel.history_draft = None;
    }
    let edits_preview_inputs = matches!(
        key.code,
        KeyCode::F(2) | KeyCode::F(7) | KeyCode::F(8) | KeyCode::Backspace | KeyCode::Char(_)
    );
    if edits_preview_inputs && s.find_replace_state.take_pending_targets().is_some() {
        s.message = "Replacement preview cancelled because its settings changed".into();
    }
    if let Err(error) = s.persist_find_panel_session() {
        s.message = format!("Find preferences could not be saved: {error}");
    }
    let incremental = s.find_replace_state.panel().is_some_and(|panel| {
        !panel.replacing
            && !panel.pattern.is_empty()
            && matches!(
                key.code,
                KeyCode::Char(_)
                    | KeyCode::Backspace
                    | KeyCode::F(2)
                    | KeyCode::F(6)
                    | KeyCode::F(7)
                    | KeyCode::F(8)
            )
    });
    if incremental && let Err(error) = s.run_find_panel_search() {
        s.message = error.to_string();
    }
    Ok(())
}

pub(super) fn step_find_query_history(
    s: &mut AppState,
    older: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let session = load_find_panel_session(s.app.project_root());
    if session.history.is_empty() {
        s.message = "Search history is empty".into();
        return Ok(());
    }
    let panel = s
        .find_replace_state
        .panel_mut()
        .ok_or("find panel is closed")?;
    let next_position = if older {
        match panel.history_position {
            Some(position) => Some((position + 1).min(session.history.len() - 1)),
            None => {
                panel.history_draft = Some(panel.pattern.clone());
                Some(usize::from(
                    session.history.first() == Some(&panel.pattern) && session.history.len() > 1,
                ))
            }
        }
    } else {
        match panel.history_position {
            Some(0) => None,
            Some(position) => Some(position - 1),
            None => return Ok(()),
        }
    };
    panel.history_position = next_position;
    panel.pattern = match next_position {
        Some(position) => session.history[position].clone(),
        None => panel
            .history_draft
            .take()
            .unwrap_or_else(|| session.pattern.clone()),
    };
    panel.pattern_cursor = panel.pattern.graphemes(true).count();
    if s.find_replace_state.take_pending_targets().is_some() {
        s.message = "Replacement preview cancelled because the query changed".into();
    }
    s.persist_find_panel_session()?;
    let should_search = s
        .find_replace_state
        .panel()
        .is_some_and(|panel| !panel.replacing && !panel.pattern.is_empty());
    if should_search && let Err(error) = s.run_find_panel_search() {
        s.message = error.to_string();
    }
    Ok(())
}
