//! External spelling-provider adapters and their document-level result types.
//!
//! This module owns the boundary between document text and local Aspell or
//! Hunspell executables. Terminal review presentation and project-wide scope
//! selection remain in their respective application layers.

use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use super::SpellcheckEngine;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpellingFinding {
    pub entity_kind: String,
    pub title: String,
    pub candidates: BTreeMap<String, u32>,
}

/// Ask the selected local spelling executable for misspelled words in one
/// document and return a count by normalized word.
pub fn check_text(
    text: &str,
    title: &str,
    language: &str,
    allowed: &std::collections::BTreeSet<String>,
    executable: &str,
    engine: SpellcheckEngine,
) -> Result<Option<SpellingFinding>, Box<dyn std::error::Error>> {
    let mut child = Command::new(executable)
        .args(engine.command_arguments(language))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("spell checker stdin unavailable")?
        .write_all(text.as_bytes())?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(format!(
            "{} failed for {title}: {}",
            match engine {
                SpellcheckEngine::Aspell => "Aspell",
                SpellcheckEngine::Hunspell => "Hunspell",
            },
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let mut candidates = BTreeMap::new();
    for word in String::from_utf8(output.stdout)?
        .lines()
        .map(str::trim)
        .filter(|word| !word.is_empty())
    {
        let normalized = word.to_lowercase();
        if !allowed.contains(&normalized) {
            *candidates.entry(normalized).or_insert(0) += 1;
        }
    }
    Ok((!candidates.is_empty()).then(|| SpellingFinding {
        entity_kind: "document".to_owned(),
        title: title.to_owned(),
        candidates,
    }))
}

/// Request Aspell suggestions for one word through its line-oriented pipe
/// interface. The caller owns selection, display and manuscript mutation.
pub fn suggestions(
    word: &str,
    language: &str,
    executable: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut child = Command::new(executable)
        .arg(format!("--lang={language}"))
        .arg("pipe")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("spell checker stdin unavailable")?
        .write_all(format!("^{word}\n").as_bytes())?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(format!(
            "Aspell could not suggest a correction: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let response = String::from_utf8(output.stdout)?;
    let Some((_, list)) = response
        .lines()
        .find(|line| line.starts_with('&'))
        .and_then(|line| line.split_once(':'))
    else {
        return Ok(Vec::new());
    };
    Ok(list
        .split(", ")
        .map(str::trim)
        .filter(|candidate| !candidate.is_empty())
        .take(10)
        .map(str::to_owned)
        .collect())
}

pub fn project_dictionary_path(
    project_root: &Path,
    language: &str,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if language.is_empty()
        || !language
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err("invalid spelling dictionary language tag".into());
    }
    let root = project_root.canonicalize()?;
    let metadata_dir = root.join(".writers-ide");
    let dictionaries_dir = metadata_dir.join("dictionaries");
    for directory in [&metadata_dir, &dictionaries_dir] {
        match fs::symlink_metadata(directory) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err("project dictionary directory must not be a symlink".into());
            }
            Ok(metadata) if !metadata.is_dir() => {
                return Err("project dictionary path is not a directory".into());
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(dictionaries_dir.join(format!("{language}.txt")))
}

pub fn load_project_dictionary(
    project_root: &Path,
    language: &str,
) -> Result<std::collections::BTreeSet<String>, Box<dyn std::error::Error>> {
    let path = project_dictionary_path(project_root, language)?;
    if fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err("project dictionary file must not be a symlink".into());
    }
    match fs::read_to_string(path) {
        Ok(source) => Ok(super::parse_personal_dictionary(&source)?
            .into_iter()
            .map(|word| word.to_lowercase())
            .collect()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(std::collections::BTreeSet::new())
        }
        Err(error) => Err(error.into()),
    }
}

pub fn add_word_to_project_dictionary(
    project_root: &Path,
    language: &str,
    word: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    if word.is_empty()
        || word.chars().any(|character| {
            character.is_whitespace() || character.is_control() || matches!(character, '/' | '\\')
        })
    {
        return Err("select a single word to add to the project dictionary".into());
    }
    let path = project_dictionary_path(project_root, language)?;
    let words = load_project_dictionary(project_root, language)?;
    if words.iter().any(|known| known.eq_ignore_ascii_case(word)) {
        return Ok(false);
    }
    let directory = path
        .parent()
        .ok_or("project dictionary has no parent directory")?;
    fs::create_dir_all(directory)?;
    let existing = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error.into()),
    };
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    temporary.write_all(existing.as_bytes())?;
    if !existing.is_empty() && !existing.ends_with('\n') {
        temporary.write_all(b"\n")?;
    }
    temporary.write_all(word.as_bytes())?;
    temporary.write_all(b"\n")?;
    temporary.as_file().sync_all()?;
    temporary.persist(&path)?;
    if let Ok(directory_handle) = fs::File::open(directory) {
        directory_handle.sync_all()?;
    }
    Ok(true)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};

    fn fake_provider(directory: &Path, name: &str, body: &str) -> PathBuf {
        let executable = directory.join(name);
        fs::write(&executable, format!("#!/bin/sh\n{body}\n")).unwrap();
        let mut permissions = fs::metadata(&executable).unwrap().permissions();
        permissions.set_mode(0o700);
        fs::set_permissions(&executable, permissions).unwrap();
        executable
    }

    #[test]
    fn provider_counts_normalized_words_and_excludes_project_vocabulary() {
        let directory = tempfile::tempdir().unwrap();
        let executable = fake_provider(
            directory.path(),
            "aspell-fixture",
            "cat >/dev/null; printf 'Baad\\nbaad\\nKnown\\n'",
        );
        let allowed = std::collections::BTreeSet::from(["known".to_owned()]);

        let finding = check_text(
            "synthetic manuscript text",
            "Synthetic scene",
            "en-GB",
            &allowed,
            executable.to_str().unwrap(),
            SpellcheckEngine::Aspell,
        )
        .unwrap()
        .unwrap();

        assert_eq!(finding.entity_kind, "document");
        assert_eq!(finding.title, "Synthetic scene");
        assert_eq!(finding.candidates, BTreeMap::from([("baad".to_owned(), 2)]));
    }

    #[test]
    fn provider_failure_keeps_engine_and_document_context() {
        let directory = tempfile::tempdir().unwrap();
        let executable = fake_provider(
            directory.path(),
            "hunspell-fixture",
            "echo unavailable >&2; exit 3",
        );

        let error = check_text(
            "synthetic text",
            "Synthetic chapter",
            "en-GB",
            &std::collections::BTreeSet::new(),
            executable.to_str().unwrap(),
            SpellcheckEngine::Hunspell,
        )
        .unwrap_err()
        .to_string();

        assert!(error.contains("Hunspell failed for Synthetic chapter"));
        assert!(error.contains("unavailable"));
    }

    #[test]
    fn suggestion_provider_parses_and_limits_candidates() {
        let directory = tempfile::tempdir().unwrap();
        let executable = fake_provider(
            directory.path(),
            "aspell-suggestion-fixture",
            "cat >/dev/null; printf '& word 10 10: one, two, three, four, five, six, seven, eight, nine, ten\\n'",
        );

        let result = suggestions("wrod", "en-GB", executable.to_str().unwrap()).unwrap();

        assert_eq!(result.len(), 10);
        assert_eq!(result.first().map(String::as_str), Some("one"));
        assert_eq!(result.last().map(String::as_str), Some("ten"));
    }
}
