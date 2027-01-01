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
