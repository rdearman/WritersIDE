//! Small, conservative helpers for scheduled whole-project backups.
//! Only files matching WIDE's generated archive name are retention candidates.

use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub(crate) struct AutomaticBackupState {
    pub last_fingerprint: Option<String>,
    pub last_archive: Option<PathBuf>,
    pub last_success_unix: Option<u64>,
}

pub(crate) fn state_path(destination_dir: &Path, project_id: &str) -> PathBuf {
    destination_dir.join(format!(".wide-auto-{project_id}-state.json"))
}

pub(crate) fn load_state(
    destination_dir: &Path,
    project_id: &str,
) -> io::Result<AutomaticBackupState> {
    let path = state_path(destination_dir, project_id);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(AutomaticBackupState::default());
        }
        Err(error) => return Err(error),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "automatic backup state must be a regular file",
        ));
    }
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|error| io::Error::other(format!("invalid backup state: {error}"))),
        Err(error) => Err(error),
    }
}

#[derive(Debug)]
pub(crate) enum BackupTaskResult {
    Unchanged {
        fingerprint: String,
    },
    Created {
        fingerprint: String,
        archive: PathBuf,
        cleanup_notice: Option<String>,
    },
}

pub(crate) struct BackupWorkerCompletion {
    pub state_file: PathBuf,
    pub previous_state: AutomaticBackupState,
    pub result: Result<BackupTaskResult, String>,
}

pub(crate) fn run_backup_task(
    project_root: &Path,
    destination_dir: &Path,
    project_id: &str,
    retention: usize,
    previous_fingerprint: Option<&str>,
) -> Result<BackupTaskResult, String> {
    validate_backup_directory(project_root, destination_dir).map_err(|error| error.to_string())?;
    let fingerprint = project_fingerprint(project_root).map_err(|error| error.to_string())?;
    if previous_fingerprint == Some(fingerprint.as_str()) {
        return Ok(BackupTaskResult::Unchanged { fingerprint });
    }
    fs::create_dir_all(destination_dir).map_err(|error| error.to_string())?;
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let archive =
        destination_dir.join(managed_backup_name(project_id, &format!("{timestamp:039}")));
    story_storage::ProjectStore::backup_archive_from_open_project(project_root, &archive)
        .map_err(|error| error.to_string())?;
    let cleanup_notice = match prune_managed_backups(destination_dir, project_id, retention) {
        Ok(deferred) if deferred.is_empty() => None,
        Ok(deferred) => Some(format!(
            "retention cleanup deferred for {} archive(s): {}",
            deferred.len(),
            deferred
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )),
        Err(error) => Some(format!("retention cleanup failed: {error}")),
    };
    Ok(BackupTaskResult::Created {
        fingerprint,
        archive,
        cleanup_notice,
    })
}

fn validate_backup_directory(project_root: &Path, destination: &Path) -> io::Result<()> {
    if !destination.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "automatic backup destination must be absolute",
        ));
    }
    let project = project_root.canonicalize()?;
    let mut existing = destination;
    while !existing.exists() {
        existing = existing
            .parent()
            .ok_or_else(|| io::Error::other("backup destination has no existing ancestor"))?;
    }
    if existing.canonicalize()?.starts_with(&project) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "automatic backups must be outside the project folder",
        ));
    }
    fs::create_dir_all(destination)?;
    let canonical_destination = destination.canonicalize()?;
    if canonical_destination.starts_with(project) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "automatic backup destination resolves inside the project folder",
        ));
    }
    Ok(())
}

pub(crate) fn default_destination(project_id: &str) -> io::Result<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from));
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support"));
    #[cfg(all(unix, not(target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    base.map(|path| path.join("writers-ide/backups").join(project_id))
        .ok_or_else(|| io::Error::other("no application data directory is available; set a backup destination in File → Automatic Backup Preferences"))
}

pub(crate) fn project_fingerprint(root: &Path) -> io::Result<String> {
    let root = root.canonicalize()?;
    let mut files = Vec::new();
    let mut directories = Vec::new();
    collect_files(&root, &root, &mut files, &mut directories)?;
    files.sort();
    directories.sort();
    let mut inventory = String::new();
    for relative in directories {
        inventory.push('d');
        inventory.push_str(&relative.to_string_lossy());
        inventory.push('\n');
    }
    for relative in files {
        let relative_text = relative.to_string_lossy();
        let bytes = fs::read(root.join(&relative))?;
        let digest = story_storage::sha256_bytes(&bytes);
        inventory.push_str(&relative_text);
        inventory.push('\0');
        inventory.push_str(&digest);
        inventory.push('\n');
    }
    Ok(story_storage::sha256_bytes(inventory.as_bytes()))
}

fn collect_files(
    root: &Path,
    directory: &Path,
    files: &mut Vec<PathBuf>,
    directories: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .map_err(|_| io::Error::other("project traversal escaped its root"))?;
        let metadata = fs::symlink_metadata(&path)?;
        if metadata.file_type().is_symlink() {
            return Err(io::Error::other(format!(
                "automatic backup fingerprint refuses symbolic link {}",
                relative.display()
            )));
        }
        if metadata.is_dir() {
            if !relative.as_os_str().is_empty() {
                directories.push(relative.to_path_buf());
            }
            collect_files(root, &path, files, directories)?;
        } else if metadata.is_file() && !excluded_fingerprint_path(relative) {
            files.push(relative.to_path_buf());
        } else if !metadata.is_file() {
            return Err(io::Error::other(format!(
                "automatic backup fingerprint refuses special file {}",
                relative.display()
            )));
        }
    }
    Ok(())
}

fn excluded_fingerprint_path(path: &Path) -> bool {
    matches!(
        path.to_str(),
        Some(
            ".writers-ide/wide-project.lock"
                | ".writers-ide/session.json"
                | ".writers-ide/backup-state.json"
                | ".writers-ide/pipeline-cache.json"
                | ".writers-ide/staging.json"
                | ".writers-ide/promotion.json"
                | ".writers-ide/discard-on-exit"
        )
    ) || path.starts_with(Path::new(".writers-ide/processing"))
}

pub(crate) fn managed_backup_name(project_id: &str, timestamp: &str) -> String {
    format!("wide-auto-{project_id}-{timestamp}.wide.zip")
}

pub(crate) fn prune_managed_backups(
    directory: &Path,
    project_id: &str,
    keep: usize,
) -> io::Result<Vec<PathBuf>> {
    if keep == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "automatic backup retention must keep at least one archive",
        ));
    }
    let root = directory.canonicalize()?;
    let prefix = format!("wide-auto-{project_id}-");
    let mut candidates = Vec::new();
    for entry in fs::read_dir(&root)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Some(timestamp) = name
            .strip_prefix(&prefix)
            .and_then(|name| name.strip_suffix(".wide.zip"))
        else {
            continue;
        };
        if timestamp.len() != 39 || !timestamp.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }
        let metadata = fs::symlink_metadata(entry.path())?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            continue;
        }
        candidates.push((name.to_owned(), entry.path()));
    }
    candidates.sort_by(|left, right| left.0.cmp(&right.0));
    let remove_count = candidates.len().saturating_sub(keep);
    let mut deferred = Vec::new();
    for (_, path) in candidates.into_iter().take(remove_count) {
        let canonical_parent = path
            .parent()
            .ok_or_else(|| io::Error::other("backup archive has no parent"))?
            .canonicalize()?;
        if canonical_parent != root {
            return Err(io::Error::other(
                "backup retention target escaped its directory",
            ));
        }
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::PermissionDenied | io::ErrorKind::WouldBlock
                ) =>
            {
                deferred.push(path)
            }
            Err(error) => return Err(error),
        }
    }
    Ok(deferred)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_fingerprint_ignores_session_only_changes_but_tracks_documents() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join(".writers-ide")).unwrap();
        fs::write(root.path().join("story.md"), "first").unwrap();
        fs::write(root.path().join(".writers-ide/session.json"), "one").unwrap();
        let first = project_fingerprint(root.path()).unwrap();
        fs::write(root.path().join(".writers-ide/session.json"), "two").unwrap();
        assert_eq!(first, project_fingerprint(root.path()).unwrap());
        fs::write(root.path().join("story.md"), "second").unwrap();
        assert_ne!(first, project_fingerprint(root.path()).unwrap());
    }

    #[test]
    fn retention_removes_only_old_recognized_archives() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join(managed_backup_name(
            "book-id",
            "000000000000000000000000000000000000001",
        ));
        let newer = root.path().join(managed_backup_name(
            "book-id",
            "000000000000000000000000000000000000002",
        ));
        let other = root.path().join("author-project.wide.zip");
        fs::write(&old, b"managed").unwrap();
        fs::write(&newer, b"managed").unwrap();
        fs::write(&other, b"author data").unwrap();
        assert!(
            prune_managed_backups(root.path(), "book-id", 1)
                .unwrap()
                .is_empty()
        );
        assert!(!old.exists());
        assert!(newer.exists());
        assert_eq!(fs::read(other).unwrap(), b"author data");
    }

    #[cfg(unix)]
    #[test]
    fn retention_never_follows_managed_symlinks() {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let target = outside.path().join("author-data");
        fs::write(&target, b"keep").unwrap();
        let link = root.path().join(managed_backup_name(
            "book-id",
            "000000000000000000000000000000000000001",
        ));
        symlink(&target, &link).unwrap();
        assert!(
            prune_managed_backups(root.path(), "book-id", 1)
                .unwrap()
                .is_empty()
        );
        assert_eq!(fs::read(target).unwrap(), b"keep");
        assert!(link.symlink_metadata().unwrap().file_type().is_symlink());
    }

    #[cfg(unix)]
    #[test]
    fn backup_state_refuses_symlink_targets() {
        use std::os::unix::fs::symlink;

        let destination = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let target = outside.path().join("author-data.json");
        fs::write(&target, br#"{"last_fingerprint":"private"}"#).unwrap();
        symlink(&target, state_path(destination.path(), "book-id")).unwrap();

        let error = load_state(destination.path(), "book-id").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(
            fs::read(target).unwrap(),
            br#"{"last_fingerprint":"private"}"#
        );
    }

    #[test]
    fn scheduled_backup_skips_unchanged_projects_and_rotates_only_its_own_verified_archives() {
        let temp = tempfile::tempdir().unwrap();
        let project_path = temp.path().join("Novel");
        let project = story_storage::ProjectStore::create(&project_path, "Novel").unwrap();
        let project_id = project.get_project().unwrap().id.to_string();
        let backups = temp.path().join("backups");
        fs::create_dir_all(&backups).unwrap();
        let author_data = backups.join("keep-me.wide.zip");
        fs::write(&author_data, b"not generated by automatic retention").unwrap();

        let first = run_backup_task(&project_path, &backups, &project_id, 1, None).unwrap();
        let BackupTaskResult::Created {
            fingerprint,
            archive,
            ..
        } = first
        else {
            panic!("first automatic backup must create a verified archive")
        };
        assert!(archive.is_file());
        let unchanged =
            run_backup_task(&project_path, &backups, &project_id, 1, Some(&fingerprint)).unwrap();
        assert!(matches!(unchanged, BackupTaskResult::Unchanged { .. }));

        fs::create_dir_all(project_path.join("attachments")).unwrap();
        fs::write(project_path.join("attachments/map.txt"), b"changed asset").unwrap();
        let second =
            run_backup_task(&project_path, &backups, &project_id, 1, Some(&fingerprint)).unwrap();
        assert!(matches!(second, BackupTaskResult::Created { .. }));
        let managed = fs::read_dir(&backups)
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with(&format!("wide-auto-{project_id}-"))
            })
            .collect::<Vec<_>>();
        assert_eq!(managed.len(), 1);
        assert_eq!(
            fs::read(author_data).unwrap(),
            b"not generated by automatic retention"
        );
        drop(project);
    }

    #[test]
    fn scheduled_backup_refuses_project_internal_destinations_without_creating_them() {
        let temp = tempfile::tempdir().unwrap();
        let project_path = temp.path().join("Novel");
        let project = story_storage::ProjectStore::create(&project_path, "Novel").unwrap();
        let project_id = project.get_project().unwrap().id.to_string();
        let unsafe_destination = project_path.join("automatic-backups");
        let error =
            run_backup_task(&project_path, &unsafe_destination, &project_id, 24, None).unwrap_err();
        assert!(error.contains("outside the project"));
        assert!(!unsafe_destination.exists());
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PendingBackupTransition {
    CloseProject,
    OpenProject,
    QuitApplication { discard_temporary: bool },
}

pub(crate) fn transition_failure_prompt(transition: PendingBackupTransition) -> &'static str {
    match transition {
        PendingBackupTransition::CloseProject => {
            "Retry Backup (r) · Close Anyway (x) · Cancel Close (Esc)"
        }
        PendingBackupTransition::OpenProject => {
            "Retry Backup (r) · Open Anyway (x) · Cancel Open (Esc)"
        }
        PendingBackupTransition::QuitApplication { .. } => {
            "Retry Backup (r) · Exit Anyway (x) · Cancel Exit (Esc)"
        }
    }
}

pub(crate) fn transition_progress_prompt(transition: PendingBackupTransition) -> &'static str {
    match transition {
        PendingBackupTransition::CloseProject => {
            "Creating required project-close backup; Esc cancels close (backup continues)"
        }
        PendingBackupTransition::OpenProject => {
            "Creating required project-switch backup; Esc cancels open (backup continues)"
        }
        PendingBackupTransition::QuitApplication { .. } => {
            "Creating required exit backup; Esc cancels exit (backup continues)"
        }
    }
}

pub(crate) fn transition_stalled_prompt(transition: PendingBackupTransition) -> &'static str {
    match transition {
        PendingBackupTransition::CloseProject => {
            "Backup is still running · Close Anyway (x) · Cancel Close (Esc)"
        }
        PendingBackupTransition::OpenProject => {
            "Backup is still running · Open Anyway (x) · Cancel Open (Esc)"
        }
        PendingBackupTransition::QuitApplication { .. } => {
            "Backup is still running · Exit Anyway (x) · Cancel Exit (Esc)"
        }
    }
}

pub(crate) fn transition_wait_limit() -> Duration {
    #[cfg(debug_assertions)]
    if let Ok(milliseconds) = std::env::var("WIDE_TEST_BACKUP_TRANSITION_TIMEOUT_MS")
        && let Ok(milliseconds) = milliseconds.parse::<u64>()
    {
        return Duration::from_millis(milliseconds);
    }
    Duration::from_secs(30)
}
