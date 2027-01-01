//! User/project keyboard configuration, validation and durable persistence.
//! This module contains no terminal rendering or `AppState` operations.

use super::command_registry::command_by_id;
use super::key_sequence::{
    is_reserved_command_shortcut, key_sequence_starts_with, key_sequences_equal,
    parse_key_sequence, parse_shortcut,
};
use crossterm::event::KeyEvent;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct KeymapFile {
    #[serde(default)]
    pub(super) profile: Option<EditorKeymapProfile>,
    #[serde(default)]
    pub(super) bindings: BTreeMap<String, String>,
    #[serde(default)]
    pub(super) commands: BTreeMap<String, String>,
    #[serde(default)]
    pub(super) contexts: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum EditorKeymapProfile {
    #[default]
    Standard,
    WordStar,
    Custom,
}

impl EditorKeymapProfile {
    pub(super) fn next(self) -> Self {
        match self {
            Self::Standard => Self::WordStar,
            Self::WordStar => Self::Custom,
            Self::Custom => Self::Standard,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct ContextCommandBinding {
    pub(super) context: String,
    pub(super) sequence: Vec<KeyEvent>,
    pub(super) command_id: String,
}

pub(super) const KEYBINDING_CONTEXTS: [&str; 5] =
    ["global", "editor", "navigation", "dialog", "menu"];

pub(super) type CommandBindings = Vec<(KeyEvent, String)>;

pub(super) fn user_keymap_path() -> PathBuf {
    let config_root = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    config_root.join("writers-ide/keybindings.toml")
}

pub(super) fn read_keymap_file(
    path: &Path,
) -> Result<Option<KeymapFile>, Box<dyn std::error::Error>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(toml::from_str(&text)?)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn load_keymap_scopes(
    project: &Path,
) -> Result<Vec<KeymapFile>, Box<dyn std::error::Error>> {
    load_keymap_scopes_from(&user_keymap_path(), project)
}

pub(super) fn load_keymap_scopes_from(
    user_path: &Path,
    project: &Path,
) -> Result<Vec<KeymapFile>, Box<dyn std::error::Error>> {
    let mut configs = Vec::new();
    if let Some(config) = read_keymap_file(user_path)? {
        configs.push(config);
    }
    if let Some(config) = read_keymap_file(&project.join(".writers-ide/keybindings.toml"))? {
        configs.push(config);
    }
    Ok(configs)
}

pub(super) fn load_command_bindings(
    project: &Path,
) -> Result<CommandBindings, Box<dyn std::error::Error>> {
    load_command_bindings_from(&user_keymap_path(), project)
}

pub(super) fn load_command_bindings_from(
    user_path: &Path,
    project: &Path,
) -> Result<CommandBindings, Box<dyn std::error::Error>> {
    let mut result = Vec::new();
    for config in load_keymap_scopes_from(user_path, project)? {
        for (event, id) in validate_command_binding_config(&config)? {
            result.retain(|(existing, _): &(KeyEvent, String)| {
                existing.code != event.code || existing.modifiers != event.modifiers
            });
            result.push((event, id));
        }
    }
    Ok(result)
}

pub(super) fn load_command_bindings_or_default(
    project: &Path,
) -> (CommandBindings, Option<String>) {
    match load_command_bindings(project) {
        Ok(bindings) => (bindings, None),
        Err(error) => (
            Vec::new(),
            Some(format!("Keybinding configuration ignored: {error}")),
        ),
    }
}

#[cfg(test)]
pub(super) fn load_command_bindings_or_default_from(
    user_path: &Path,
    project: &Path,
) -> (CommandBindings, Option<String>) {
    match load_command_bindings_from(user_path, project) {
        Ok(bindings) => (bindings, None),
        Err(error) => (
            Vec::new(),
            Some(format!("Keybinding configuration ignored: {error}")),
        ),
    }
}

pub(super) fn validate_command_binding_config(
    config: &KeymapFile,
) -> Result<CommandBindings, Box<dyn std::error::Error>> {
    let mut result = Vec::new();
    for (chord, id) in &config.commands {
        let event = parse_shortcut(chord)?;
        if is_reserved_command_shortcut(event) {
            return Err(format!("{chord} conflicts with a reserved application shortcut").into());
        }
        if result.iter().any(|(existing, _): &(KeyEvent, String)| {
            existing.code == event.code && existing.modifiers == event.modifiers
        }) {
            return Err(format!("duplicate command shortcut: {chord}").into());
        }
        let _command = command_by_id(id).ok_or_else(|| format!("unknown command ID: {id}"))?;
        result.push((event, id.clone()));
    }
    for (context, bindings) in &config.contexts {
        if !matches!(
            context.as_str(),
            "editor" | "navigation" | "dialog" | "menu"
        ) {
            return Err(format!("unknown keybinding context: {context}").into());
        }
        let mut sequences = Vec::<(String, Vec<KeyEvent>)>::new();
        for (source, id) in bindings {
            let sequence = parse_key_sequence(source)?;
            if sequence
                .first()
                .is_some_and(|event| is_reserved_command_shortcut(*event))
            {
                return Err(format!("{source} contains a reserved application shortcut").into());
            }
            if command_by_id(id).is_none() {
                return Err(format!("unknown command ID: {id}").into());
            }
            if sequences
                .iter()
                .any(|(_, other)| key_sequences_equal(other, &sequence))
            {
                return Err(
                    format!("duplicate key sequence in {context} context: {source}").into(),
                );
            }
            if sequences.iter().any(|(_, other)| {
                key_sequence_starts_with(other, &sequence)
                    || key_sequence_starts_with(&sequence, other)
            }) {
                return Err(format!(
                    "key sequence prefixes conflict in {context} context: {source}"
                )
                .into());
            }
            sequences.push((source.clone(), sequence));
        }
    }
    Ok(result)
}

pub(super) fn load_context_command_bindings(
    project: &Path,
) -> Result<Vec<ContextCommandBinding>, Box<dyn std::error::Error>> {
    load_context_command_bindings_from(&user_keymap_path(), project)
}

pub(super) fn load_context_command_bindings_from(
    user_path: &Path,
    project: &Path,
) -> Result<Vec<ContextCommandBinding>, Box<dyn std::error::Error>> {
    merge_context_keymap_configs(load_keymap_scopes_from(user_path, project)?)
}

pub(super) fn merge_context_keymap_configs(
    configs: Vec<KeymapFile>,
) -> Result<Vec<ContextCommandBinding>, Box<dyn std::error::Error>> {
    let mut result = Vec::new();
    for config in configs {
        validate_command_binding_config(&config)?;
        for (context, bindings) in config.contexts {
            for (source, command_id) in bindings {
                let sequence = parse_key_sequence(&source)?;
                result.retain(|existing: &ContextCommandBinding| {
                    existing.context != context
                        || !key_sequences_equal(&existing.sequence, &sequence)
                });
                result.push(ContextCommandBinding {
                    context: context.clone(),
                    sequence,
                    command_id,
                });
            }
        }
    }
    for context in KEYBINDING_CONTEXTS
        .iter()
        .copied()
        .filter(|name| *name != "global")
    {
        let sequences = result
            .iter()
            .filter(|binding| binding.context == context)
            .collect::<Vec<_>>();
        for (index, left) in sequences.iter().enumerate() {
            for right in sequences.iter().skip(index + 1) {
                if key_sequence_starts_with(&left.sequence, &right.sequence)
                    || key_sequence_starts_with(&right.sequence, &left.sequence)
                {
                    return Err(format!(
                        "effective key sequences conflict in {context} context: {} and {}",
                        left.command_id, right.command_id
                    )
                    .into());
                }
            }
        }
    }
    Ok(result)
}

pub(super) fn load_context_command_bindings_or_default(
    project: &Path,
) -> (Vec<ContextCommandBinding>, Option<String>) {
    match load_context_command_bindings(project) {
        Ok(bindings) => (bindings, None),
        Err(error) => (
            Vec::new(),
            Some(format!("Context keybinding configuration ignored: {error}")),
        ),
    }
}

pub(super) fn upsert_context_keybinding(
    config: &mut KeymapFile,
    context: &str,
    sequence_text: &str,
    command_id: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if !matches!(context, "editor" | "navigation" | "dialog" | "menu") {
        return Err(format!("unknown keybinding context: {context}").into());
    }
    let sequence = parse_key_sequence(sequence_text)?;
    if sequence
        .first()
        .is_some_and(|event| is_reserved_command_shortcut(*event))
    {
        return Err("key sequence starts with a reserved application shortcut".into());
    }
    let command =
        command_by_id(command_id).ok_or_else(|| format!("unknown command ID: {command_id}"))?;
    let bindings = config.contexts.entry(context.to_owned()).or_default();
    let existing = bindings
        .keys()
        .find(|existing| {
            parse_key_sequence(existing)
                .is_ok_and(|candidate| key_sequences_equal(&candidate, &sequence))
        })
        .cloned();
    if let Some(existing) = existing {
        bindings.remove(&existing);
    }
    bindings.insert(sequence_text.to_owned(), command.id.to_owned());
    validate_command_binding_config(config)?;
    Ok(())
}

pub(super) fn save_keymap(
    project: &Path,
    config: &KeymapFile,
) -> Result<(), Box<dyn std::error::Error>> {
    save_keymap_to_path(&project.join(".writers-ide/keybindings.toml"), config)
}

pub(super) fn save_user_keymap(config: &KeymapFile) -> Result<(), Box<dyn std::error::Error>> {
    save_keymap_to_path(&user_keymap_path(), config)
}

pub(super) fn save_keymap_to_path(
    path: &Path,
    config: &KeymapFile,
) -> Result<(), Box<dyn std::error::Error>> {
    validate_command_binding_config(config)?;
    let directory = path.parent().ok_or("keymap path has no parent")?;
    fs::create_dir_all(directory)?;
    let bytes = toml::to_string_pretty(config)?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    use std::io::Write;
    temporary.write_all(bytes.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary.persist(path)?;
    fs::File::open(directory)?.sync_all()?;
    Ok(())
}

pub(super) fn read_keymap(project: &Path) -> Result<KeymapFile, Box<dyn std::error::Error>> {
    let path = project.join(".writers-ide/keybindings.toml");
    match fs::read_to_string(path) {
        Ok(text) => Ok(toml::from_str(&text)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(KeymapFile {
            profile: None,
            bindings: BTreeMap::new(),
            commands: BTreeMap::new(),
            contexts: BTreeMap::new(),
        }),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn read_user_keymap() -> Result<KeymapFile, Box<dyn std::error::Error>> {
    match read_keymap_file(&user_keymap_path())? {
        Some(config) => Ok(config),
        None => Ok(KeymapFile {
            profile: None,
            bindings: BTreeMap::new(),
            commands: BTreeMap::new(),
            contexts: BTreeMap::new(),
        }),
    }
}

pub(super) fn effective_editor_keymap_profile(project: &Path) -> EditorKeymapProfile {
    [read_user_keymap().ok(), read_keymap(project).ok()]
        .into_iter()
        .flatten()
        .filter_map(|config| config.profile)
        .next_back()
        .unwrap_or_default()
}
