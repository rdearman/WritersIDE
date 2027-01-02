//! Crash-safe publication file-set staging, commit and recovery.

use super::{AppError, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};
use story_core::ProjectId;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum CompilePublicationState {
    Prepared,
    Committed,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum CompilePublicationPath {
    ProjectRelative(PathBuf),
    Absolute(PathBuf),
}

impl CompilePublicationPath {
    fn store(path: &Path, project_root: &Path) -> Self {
        match path.strip_prefix(project_root) {
            Ok(relative) => Self::ProjectRelative(relative.to_path_buf()),
            Err(_) => Self::Absolute(path.to_path_buf()),
        }
    }

    fn resolve(&self, project_root: &Path) -> PathBuf {
        match self {
            Self::ProjectRelative(path) => project_root.join(path),
            Self::Absolute(path) => path.clone(),
        }
    }

    fn validate(&self) -> Result<()> {
        match self {
            Self::ProjectRelative(path)
                if path.is_absolute()
                    || path
                        .components()
                        .any(|component| !matches!(component, std::path::Component::Normal(_))) =>
            {
                Err(AppError::Domain(
                    "Compile recovery journal contains an unsafe project-relative path".into(),
                ))
            }
            Self::Absolute(path) if !path.is_absolute() => Err(AppError::Domain(
                "Compile recovery journal contains a non-absolute external path".into(),
            )),
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct CompilePublicationFile {
    destination: CompilePublicationPath,
    staged: CompilePublicationPath,
    backup: CompilePublicationPath,
    previous_sha256: Option<String>,
    proposed_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct CompilePublicationJournal {
    version: u16,
    project_id: String,
    transaction_id: String,
    state: CompilePublicationState,
    files: Vec<CompilePublicationFile>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CompilePublishFailpoint {
    IntentWritten,
    OutputPublished(usize),
    CommitWritten,
}

pub(crate) fn compile_sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn file_sha256(path: &Path) -> Result<Option<String>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(compile_sha256(&bytes))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(AppError::Domain(format!(
            "read Compile recovery file {}: {error}",
            path.display()
        ))),
    }
}

pub(crate) fn sync_output_directory(path: &Path) -> Result<()> {
    fs::File::open(path)
        .and_then(|directory| directory.sync_all())
        .map_err(|error| {
            AppError::Domain(format!(
                "synchronize Compile output directory {}: {error}",
                path.display()
            ))
        })
}

pub(crate) fn compile_publication_journal_path(project_root: &Path) -> PathBuf {
    project_root.join(".writers-ide/recovery/compile-publication.json")
}

fn remove_compile_journal_file(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(AppError::Domain(format!(
                "remove Compile recovery file {}: {error}",
                path.display()
            )));
        }
    }
    Ok(())
}

pub(crate) fn write_project_file_atomically(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| AppError::Domain("project export path has no parent".into()))?;
    fs::create_dir_all(parent)
        .map_err(|error| AppError::Domain(format!("create project output directory: {error}")))?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|error| AppError::Domain(format!("create symbol export temporary: {error}")))?;
    use std::io::Write;
    temporary
        .write_all(bytes)
        .and_then(|()| temporary.as_file().sync_all())
        .map_err(|error| AppError::Domain(format!("write symbol export: {error}")))?;
    temporary
        .persist(path)
        .map_err(|error| AppError::Domain(format!("publish symbol export: {}", error.error)))?;
    fs::File::open(parent)
        .and_then(|directory| directory.sync_all())
        .map_err(|error| AppError::Domain(format!("sync symbol export directory: {error}")))?;
    Ok(())
}

pub(crate) fn create_project_file_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| AppError::Domain("project file path has no parent".into()))?;
    fs::create_dir_all(parent)
        .map_err(|error| AppError::Domain(format!("create project directory: {error}")))?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|error| AppError::Domain(format!("create project file temporary: {error}")))?;
    use std::io::Write;
    temporary
        .write_all(bytes)
        .and_then(|()| temporary.as_file().sync_all())
        .map_err(|error| AppError::Domain(format!("write project file: {error}")))?;
    temporary.persist_noclobber(path).map_err(|error| {
        AppError::Domain(format!(
            "create project file without replacement: {}",
            error.error
        ))
    })?;
    fs::File::open(parent)
        .and_then(|directory| directory.sync_all())
        .map_err(|error| AppError::Domain(format!("sync project directory: {error}")))?;
    Ok(())
}

pub(crate) fn validate_compile_configuration_name(name: &str) -> Result<()> {
    if name.is_empty()
        || name.len() > 48
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        || name.starts_with('-')
        || name.ends_with('-')
    {
        return Err(AppError::Domain(
            "compile configuration name must be a lowercase slug (letters, digits, hyphens)".into(),
        ));
    }
    Ok(())
}

pub(crate) fn validate_managed_compile_output(name: &str, path: &str) -> Result<()> {
    let required_prefix = format!("exports/compile/{name}/");
    let candidate = Path::new(path);
    if !path.starts_with(&required_prefix)
        || candidate
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        return Err(AppError::Domain(format!(
            "compile output must be inside {required_prefix}"
        )));
    }
    Ok(())
}

pub(crate) fn reject_project_symlink_components(root: &Path, relative: &str) -> Result<()> {
    let mut current = root.to_path_buf();
    for component in Path::new(relative).components() {
        let std::path::Component::Normal(part) = component else {
            return Err(AppError::Domain(
                "invalid project-relative compile path".into(),
            ));
        };
        current.push(part);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(AppError::Domain(format!(
                    "compile output path contains a symlink: {relative}"
                )));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(AppError::Domain(format!(
                    "inspect compile output path {relative}: {error}"
                )));
            }
        }
    }
    Ok(())
}

pub(crate) fn reject_absolute_symlink_components(path: &Path) -> Result<()> {
    if !path.is_absolute() {
        return Err(AppError::Domain(
            "Compile output path must be absolute".into(),
        ));
    }
    let mut current = PathBuf::new();
    for component in path.components() {
        current.push(component.as_os_str());
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(AppError::Domain(format!(
                    "Compile output path contains a symlink: {}",
                    path.display()
                )));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(AppError::Domain(format!(
                    "inspect Compile output path {}: {error}",
                    path.display()
                )));
            }
        }
    }
    Ok(())
}

pub(crate) fn compile_source_map_bytes(
    destination: &Path,
    format: story_document::CompileFormat,
    entries: &[story_document::CompileSourceMapEntry],
) -> Result<Vec<u8>> {
    serde_json::to_vec_pretty(&serde_json::json!({
        "schema_version": 1,
        "output": destination.file_name().and_then(|name| name.to_str()).unwrap_or("compiled"),
        "output_format": format,
        "offset_space": "compile-ir-markdown-utf8",
        "visual_layout_mapping": false,
        "entries": entries,
    }))
    .map_err(|error| AppError::Domain(format!("serialize compile source map: {error}")))
}

pub(crate) fn publish_compile_file_set(
    project_root: &Path,
    project_id: ProjectId,
    files: &[(PathBuf, Vec<u8>)],
) -> Result<()> {
    publish_compile_file_set_with_failpoint(project_root, project_id, files, None)
}

pub(crate) fn publish_compile_file_set_with_failpoint(
    project_root: &Path,
    project_id: ProjectId,
    files: &[(PathBuf, Vec<u8>)],
    failpoint: Option<CompilePublishFailpoint>,
) -> Result<()> {
    let project_root = project_root
        .canonicalize()
        .map_err(|error| AppError::Domain(format!("resolve project root: {error}")))?;
    let transaction_id = uuid::Uuid::new_v4().to_string();
    let mut journal_files = Vec::with_capacity(files.len());
    let mut touched_directories = std::collections::BTreeSet::new();

    for (index, (destination, bytes)) in files.iter().enumerate() {
        let parent = destination
            .parent()
            .ok_or_else(|| AppError::Domain("Compile output has no parent directory".into()))?;
        fs::create_dir_all(parent).map_err(|error| {
            AppError::Domain(format!("create Compile output directory: {error}"))
        })?;
        let parent = parent.canonicalize().map_err(|error| {
            AppError::Domain(format!("resolve Compile output directory: {error}"))
        })?;
        let file_name = destination
            .file_name()
            .ok_or_else(|| AppError::Domain("Compile output has no file name".into()))?;
        let destination = parent.join(file_name);
        let (previous_sha256, previous_exists) = match fs::symlink_metadata(&destination) {
            Ok(metadata) if metadata.is_file() => (
                Some(compile_sha256(&fs::read(&destination).map_err(
                    |error| {
                        AppError::Domain(format!("read prior Compile output for recovery: {error}"))
                    },
                )?)),
                true,
            ),
            Ok(_) => {
                return Err(AppError::Domain(format!(
                    "Compile output is not a regular file: {}",
                    destination.display()
                )));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (None, false),
            Err(error) => {
                return Err(AppError::Domain(format!(
                    "inspect prior Compile output: {error}"
                )));
            }
        };
        let stage_path = parent.join(format!(".writers-ide-compile-{transaction_id}-{index}.new"));
        let backup_path = parent.join(format!(".writers-ide-compile-{transaction_id}-{index}.old"));
        use std::io::Write;
        let mut staged = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&stage_path)
            .map_err(|error| AppError::Domain(format!("stage Compile output: {error}")))?;
        staged
            .write_all(bytes)
            .and_then(|()| staged.sync_all())
            .map_err(|error| AppError::Domain(format!("write staged Compile output: {error}")))?;
        if previous_exists {
            fs::copy(&destination, &backup_path).map_err(|error| {
                AppError::Domain(format!("stage Compile rollback copy: {error}"))
            })?;
            fs::File::open(&backup_path)
                .and_then(|backup| backup.sync_all())
                .map_err(|error| {
                    AppError::Domain(format!("sync Compile rollback copy: {error}"))
                })?;
        }
        sync_output_directory(&parent)?;
        touched_directories.insert(parent.clone());
        journal_files.push(CompilePublicationFile {
            destination: CompilePublicationPath::store(&destination, &project_root),
            staged: CompilePublicationPath::store(&stage_path, &project_root),
            backup: CompilePublicationPath::store(&backup_path, &project_root),
            previous_sha256,
            proposed_sha256: compile_sha256(bytes),
        });
    }

    let journal_path = compile_publication_journal_path(&project_root);
    reject_project_symlink_components(
        &project_root,
        ".writers-ide/recovery/compile-publication.json",
    )?;
    if journal_path.exists() {
        return Err(AppError::Domain(
            "a Compile output recovery journal already exists; inspect it before publishing".into(),
        ));
    }
    let mut journal = CompilePublicationJournal {
        version: 1,
        project_id: project_id.to_string(),
        transaction_id: transaction_id.clone(),
        state: CompilePublicationState::Prepared,
        files: journal_files,
    };
    let serialized = serde_json::to_vec_pretty(&journal)
        .map_err(|error| AppError::Domain(format!("serialize Compile recovery intent: {error}")))?;
    write_project_file_atomically(&journal_path, &serialized)?;
    if failpoint == Some(CompilePublishFailpoint::IntentWritten) {
        return Err(AppError::Domain(
            "injected failure after Compile recovery intent".into(),
        ));
    }

    for (index, file) in journal.files.iter().enumerate() {
        let destination = file.destination.resolve(&project_root);
        let staged = file.staged.resolve(&project_root);
        fs::rename(&staged, &destination).map_err(|error| {
            AppError::Domain(format!(
                "publish Compile output {} with recovery journal retained: {error}",
                destination.display()
            ))
        })?;
        let parent = destination
            .parent()
            .ok_or_else(|| AppError::Domain("Compile output has no parent directory".into()))?;
        sync_output_directory(parent)?;
        if failpoint == Some(CompilePublishFailpoint::OutputPublished(index)) {
            return Err(AppError::Domain(format!(
                "injected failure after Compile output {index}; recovery journal retained"
            )));
        }
    }

    journal.state = CompilePublicationState::Committed;
    let serialized = serde_json::to_vec_pretty(&journal)
        .map_err(|error| AppError::Domain(format!("serialize Compile commit record: {error}")))?;
    write_project_file_atomically(&journal_path, &serialized)?;
    if failpoint == Some(CompilePublishFailpoint::CommitWritten) {
        return Err(AppError::Domain(
            "injected failure after Compile commit record; cleanup journal retained".into(),
        ));
    }
    for file in &journal.files {
        remove_compile_journal_file(&file.backup.resolve(&project_root))?;
        remove_compile_journal_file(&file.staged.resolve(&project_root))?;
    }
    for directory in touched_directories {
        sync_output_directory(&directory)?;
    }
    remove_compile_journal_file(&journal_path)?;
    sync_output_directory(journal_path.parent().unwrap())?;
    Ok(())
}

pub(crate) fn recover_compile_file_set(
    project_root: &Path,
    project_id: ProjectId,
) -> Result<Option<String>> {
    let project_root = project_root
        .canonicalize()
        .map_err(|error| AppError::Domain(format!("resolve project root: {error}")))?;
    let journal_path = compile_publication_journal_path(&project_root);
    reject_project_symlink_components(
        &project_root,
        ".writers-ide/recovery/compile-publication.json",
    )?;
    let journal = match fs::read(&journal_path) {
        Ok(bytes) => {
            serde_json::from_slice::<CompilePublicationJournal>(&bytes).map_err(|error| {
                AppError::Domain(format!("invalid Compile recovery journal: {error}"))
            })?
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(AppError::Domain(format!(
                "read Compile recovery journal: {error}"
            )));
        }
    };
    if journal.version != 1 || journal.files.is_empty() {
        return Err(AppError::Domain(
            "unsupported or empty Compile recovery journal".into(),
        ));
    }
    if journal.project_id != project_id.to_string() {
        return Err(AppError::Domain(
            "Compile recovery journal belongs to a different project identity".into(),
        ));
    }
    let transaction = uuid::Uuid::parse_str(&journal.transaction_id)
        .map_err(|_| AppError::Domain("invalid Compile recovery transaction ID".into()))?;
    let transaction = transaction.to_string();
    let mut resolved = Vec::with_capacity(journal.files.len());
    for (index, file) in journal.files.iter().enumerate() {
        file.destination.validate()?;
        file.staged.validate()?;
        file.backup.validate()?;
        if let CompilePublicationPath::ProjectRelative(relative) = &file.destination
            && (relative.starts_with("manuscript")
                || relative.starts_with(".writers-ide")
                || relative == Path::new("project.toml")
                || relative == Path::new("story.db"))
        {
            return Err(AppError::Domain(
                "Compile recovery journal targets protected project data".into(),
            ));
        }
        let destination = file.destination.resolve(&project_root);
        let staged = file.staged.resolve(&project_root);
        let backup = file.backup.resolve(&project_root);
        let parent = destination
            .parent()
            .ok_or_else(|| AppError::Domain("Compile recovery target has no parent".into()))?;
        if staged.parent() != Some(parent)
            || backup.parent() != Some(parent)
            || staged.file_name().and_then(|name| name.to_str())
                != Some(format!(".writers-ide-compile-{transaction}-{index}.new").as_str())
            || backup.file_name().and_then(|name| name.to_str())
                != Some(format!(".writers-ide-compile-{transaction}-{index}.old").as_str())
        {
            return Err(AppError::Domain(
                "Compile recovery journal paths are invalid".into(),
            ));
        }
        reject_absolute_symlink_components(&destination)?;
        resolved.push((file, destination, staged, backup));
    }

    let mut conflicts = Vec::new();
    for (index, (file, destination, _, backup)) in resolved.iter().enumerate() {
        let current = file_sha256(destination)?;
        match journal.state {
            CompilePublicationState::Prepared => {
                let is_previous = current == file.previous_sha256;
                let is_proposed = current.as_deref() == Some(file.proposed_sha256.as_str());
                if !is_previous && !is_proposed {
                    conflicts.push(format!("output {index}: {}", destination.display()));
                } else if is_proposed
                    && file.previous_sha256.is_some()
                    && file_sha256(backup)?.as_deref() != file.previous_sha256.as_deref()
                {
                    conflicts.push(format!(
                        "missing or changed rollback copy {index}: {}",
                        backup.display()
                    ));
                }
            }
            CompilePublicationState::Committed => {
                if current.as_deref() != Some(file.proposed_sha256.as_str()) {
                    conflicts.push(format!(
                        "committed output changed {index}: {}",
                        destination.display()
                    ));
                }
            }
        }
    }
    if !conflicts.is_empty() {
        return Ok(Some(format!(
            "Compile output recovery found external or conflicting versions; all versions were preserved. Review {0} and targets: {1}",
            journal_path.display(),
            conflicts.join(", ")
        )));
    }

    match journal.state {
        CompilePublicationState::Prepared => {
            for (file, destination, _, backup) in &resolved {
                let current = file_sha256(destination)?;
                if current == file.previous_sha256 {
                    continue;
                }
                if file.previous_sha256.is_some() {
                    let previous = fs::read(backup).map_err(|error| {
                        AppError::Domain(format!("read previous Compile output: {error}"))
                    })?;
                    write_project_file_atomically(destination, &previous)?;
                } else {
                    remove_compile_journal_file(destination)?;
                }
                sync_output_directory(destination.parent().unwrap())?;
            }
        }
        CompilePublicationState::Committed => {}
    }
    let mut cleanup_directories = std::collections::BTreeSet::new();
    for (_, _, staged, backup) in &resolved {
        remove_compile_journal_file(staged)?;
        remove_compile_journal_file(backup)?;
        if let Some(parent) = staged.parent() {
            cleanup_directories.insert(parent.to_path_buf());
        }
    }
    for directory in cleanup_directories {
        sync_output_directory(&directory)?;
    }
    remove_compile_journal_file(&journal_path)?;
    sync_output_directory(journal_path.parent().unwrap())?;
    Ok(None)
}
