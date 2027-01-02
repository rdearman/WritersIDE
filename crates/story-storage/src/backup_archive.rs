//! Consistent project backup, archive verification and safe restoration.

use super::{
    BackupManifest, ProjectStore, Result, StorageError, archive_relative_name,
    collect_project_directories, collect_regular_files, copy_project_root_entries, copy_synced,
    hash_file, prepare_backup_destination, publish_backup_archive, publish_project_directory,
    safe_archive_path, sync_dir, verify_backup_archive, verify_copied_project_files,
};
use rusqlite::{Connection, OpenFlags, backup::Backup};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
};
use uuid::Uuid;

impl ProjectStore {
    pub fn backup_to(&mut self, destination: impl AsRef<Path>) -> Result<()> {
        let destination = destination.as_ref();
        prepare_backup_destination(&self.root, destination)?;
        self.validate()?;
        let parent = destination.parent().ok_or_else(|| {
            StorageError::Invalid("backup destination needs a parent directory".into())
        })?;
        let name = destination
            .file_name()
            .ok_or_else(|| StorageError::Invalid("invalid backup destination".into()))?
            .to_string_lossy();
        let stage = parent.join(format!(".{name}.backup-{}", Uuid::new_v4()));
        fs::create_dir(&stage)?;
        let result = (|| -> Result<()> {
            copy_synced(&self.root.join("project.toml"), &stage.join("project.toml"))?;
            let mut target_db = Connection::open(stage.join("story.db"))?;
            {
                let backup = Backup::new(&self.conn, &mut target_db)?;
                backup.run_to_completion(128, std::time::Duration::from_millis(5), None)?;
            }
            target_db.close().map_err(|(_, e)| StorageError::Sql(e))?;
            File::open(stage.join("story.db"))?.sync_all()?;
            copy_project_root_entries(&self.root, &stage)?;
            verify_copied_project_files(&self.root, &stage)?;
            sync_dir(&stage)?;
            Ok(())
        })();
        if let Err(e) = result {
            let _ = fs::remove_dir_all(&stage);
            return Err(e);
        }
        let validate_result = (|| -> Result<()> {
            let backup = ProjectStore::open(&stage)?;
            backup.validate()?;
            Ok(())
        })();
        if let Err(error) = validate_result {
            let _ = fs::remove_dir_all(&stage);
            return Err(error);
        }
        if let Err(error) = publish_project_directory(&stage, destination) {
            let _ = fs::remove_dir_all(&stage);
            return Err(error);
        }
        sync_dir(parent)?;
        Ok(())
    }

    pub fn backup_archive_to(&mut self, destination: impl AsRef<Path>) -> Result<()> {
        let destination = destination.as_ref();
        prepare_backup_destination(&self.root, destination)?;
        self.validate()?;
        let parent = destination.parent().ok_or_else(|| {
            StorageError::Invalid("backup archive needs a parent directory".into())
        })?;
        let stage = parent.join(format!(".writers-ide-backup-{}", Uuid::new_v4()));
        fs::create_dir(&stage)?;
        let result = (|| -> Result<()> {
            let payload = stage.join("project");
            self.backup_to(&payload)?;
            let mut files = Vec::new();
            collect_regular_files(&payload, &payload, &mut files)?;
            files.sort();
            let mut directories = Vec::new();
            collect_project_directories(&payload, &payload, &mut directories)?;
            directories.sort();
            let mut hashes = std::collections::BTreeMap::new();
            for relative in &files {
                hashes.insert(
                    archive_relative_name(relative)?,
                    hash_file(&payload.join(relative))?,
                );
            }
            let project_id = self.get_project()?.id.to_string();
            let mut directory_names = directories
                .iter()
                .map(|path| archive_relative_name(path))
                .collect::<Result<Vec<_>>>()?;
            directory_names.sort();
            let manifest = BackupManifest {
                format_version: 2,
                project_id,
                files: hashes,
                directories: directory_names,
            };
            let archive_file = File::create(stage.join("archive.zip"))?;
            let mut archive = zip::ZipWriter::new(archive_file);
            let options = zip::write::FileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            for relative in &directories {
                let name = archive_relative_name(relative)?;
                archive.add_directory(format!("{name}/"), options)?;
            }
            for relative in &files {
                let name = archive_relative_name(relative)?;
                archive.start_file(name, options)?;
                std::io::copy(&mut File::open(payload.join(relative))?, &mut archive)?;
            }
            archive.start_file("manifest.json", options)?;
            archive.write_all(&serde_json::to_vec_pretty(&manifest).map_err(|error| {
                StorageError::Invalid(format!("serialize backup manifest: {error}"))
            })?)?;
            let archive_file = archive.finish()?;
            archive_file.sync_all()?;
            verify_backup_archive(&stage.join("archive.zip"))?;
            publish_backup_archive(&stage.join("archive.zip"), destination)?;
            sync_dir(parent)?;
            Ok(())
        })();
        let _ = fs::remove_dir_all(&stage);
        result
    }

    /// Create a consistent archive from a project that is open in another
    /// WIDE process. The SQLite online-backup API captures a transactional
    /// snapshot without acquiring the application writer lock; all other
    /// project files are copied and rechecked before the verified archive is
    /// published. This is intended for background automatic backups only.
    pub fn backup_archive_from_open_project(
        project_root: impl AsRef<Path>,
        destination: impl AsRef<Path>,
    ) -> Result<()> {
        let root = project_root.as_ref().canonicalize()?;
        let destination = destination.as_ref();
        prepare_backup_destination(&root, destination)?;
        let parent = destination.parent().ok_or_else(|| {
            StorageError::Invalid("backup archive needs a parent directory".into())
        })?;
        let stage = parent.join(format!(".writers-ide-backup-{}", Uuid::new_v4()));
        fs::create_dir(&stage)?;
        let result = (|| -> Result<()> {
            let payload = stage.join("project");
            fs::create_dir(&payload)?;
            copy_synced(&root.join("project.toml"), &payload.join("project.toml"))?;
            let source = Connection::open_with_flags(
                root.join("story.db"),
                OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )?;
            let mut target = Connection::open(payload.join("story.db"))?;
            {
                let backup = Backup::new(&source, &mut target)?;
                backup.run_to_completion(128, std::time::Duration::from_millis(5), None)?;
            }
            target
                .close()
                .map_err(|(_, error)| StorageError::Sql(error))?;
            File::open(payload.join("story.db"))?.sync_all()?;
            let project_id: String = Connection::open_with_flags(
                payload.join("story.db"),
                OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )?
            .query_row("SELECT id FROM project WHERE singleton=1", [], |row| {
                row.get(0)
            })?;
            copy_project_root_entries(&root, &payload)?;
            verify_copied_project_files(&root, &payload)?;
            sync_dir(&payload)?;
            {
                let validation = ProjectStore::open(&payload)?;
                validation.validate()?;
            }
            let mut files = Vec::new();
            collect_regular_files(&payload, &payload, &mut files)?;
            files.sort();
            let mut directories = Vec::new();
            collect_project_directories(&payload, &payload, &mut directories)?;
            directories.sort();
            let mut hashes = std::collections::BTreeMap::new();
            for relative in &files {
                hashes.insert(
                    archive_relative_name(relative)?,
                    hash_file(&payload.join(relative))?,
                );
            }
            let directory_names = directories
                .iter()
                .map(|path| archive_relative_name(path))
                .collect::<Result<Vec<_>>>()?;
            let manifest = BackupManifest {
                format_version: 2,
                project_id,
                files: hashes,
                directories: directory_names,
            };
            let archive_file = File::create(stage.join("archive.zip"))?;
            let mut archive = zip::ZipWriter::new(archive_file);
            let options = zip::write::FileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            for relative in &directories {
                archive.add_directory(format!("{}/", archive_relative_name(relative)?), options)?;
            }
            for relative in &files {
                archive.start_file(archive_relative_name(relative)?, options)?;
                std::io::copy(&mut File::open(payload.join(relative))?, &mut archive)?;
            }
            archive.start_file("manifest.json", options)?;
            archive.write_all(&serde_json::to_vec_pretty(&manifest).map_err(|error| {
                StorageError::Invalid(format!("serialize backup manifest: {error}"))
            })?)?;
            archive.finish()?.sync_all()?;
            verify_backup_archive(&stage.join("archive.zip"))?;
            publish_backup_archive(&stage.join("archive.zip"), destination)?;
            sync_dir(parent)?;
            Ok(())
        })();
        let _ = fs::remove_dir_all(&stage);
        result
    }

    pub fn restore_archive_to(
        archive_path: impl AsRef<Path>,
        destination: impl AsRef<Path>,
    ) -> Result<()> {
        let archive_path = archive_path.as_ref();
        let destination = destination.as_ref();
        if fs::symlink_metadata(destination).is_ok() {
            return Err(StorageError::Invalid(
                "restore destination already exists".into(),
            ));
        }
        let parent = destination.parent().ok_or_else(|| {
            StorageError::Invalid("restore destination needs a parent directory".into())
        })?;
        fs::create_dir_all(parent)?;
        let stage = parent.join(format!(".writers-ide-restore-{}", Uuid::new_v4()));
        fs::create_dir(&stage)?;
        let result = (|| -> Result<()> {
            let file = File::open(archive_path)?;
            let mut archive = zip::ZipArchive::new(file)?;
            let manifest: BackupManifest = {
                let mut entry = archive.by_name("manifest.json")?;
                let mut bytes = Vec::new();
                entry.read_to_end(&mut bytes)?;
                serde_json::from_slice(&bytes).map_err(|error| {
                    StorageError::Invalid(format!("invalid backup manifest: {error}"))
                })?
            };
            if !matches!(manifest.format_version, 1 | 2) {
                return Err(StorageError::Invalid(
                    "unsupported project backup format version".into(),
                ));
            }
            let mut observed = std::collections::BTreeMap::new();
            let mut observed_directories = std::collections::BTreeSet::new();
            for index in 0..archive.len() {
                let mut entry = archive.by_index(index)?;
                let name = entry.name().to_owned();
                if name == "manifest.json" {
                    continue;
                }
                let archive_name = name.trim_end_matches('/').to_owned();
                let relative = safe_archive_path(&archive_name, manifest.format_version == 2)?;
                let is_directory = entry.is_dir();
                if let Some(mode) = entry.unix_mode() {
                    let kind = mode & 0o170000;
                    if kind != 0
                        && ((is_directory && kind != 0o040000)
                            || (!is_directory && kind != 0o100000))
                    {
                        return Err(StorageError::Invalid(
                            "backup archive contains a mismatched filesystem entry type".into(),
                        ));
                    }
                }
                let output = stage.join(&relative);
                if is_directory {
                    let normalized = archive_name.clone();
                    if !observed_directories.insert(normalized.clone()) {
                        return Err(StorageError::Invalid(
                            "backup archive contains a duplicate directory after path encoding"
                                .into(),
                        ));
                    }
                    fs::create_dir_all(&output)?;
                    continue;
                }
                let output_parent = output
                    .parent()
                    .ok_or_else(|| StorageError::Invalid("invalid archive file path".into()))?;
                fs::create_dir_all(output_parent)?;
                let mut target = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&output)?;
                std::io::copy(&mut entry, &mut target)?;
                target.sync_all()?;
                observed.insert(archive_name, hash_file(&output)?);
            }
            if observed != manifest.files
                || observed_directories.into_iter().collect::<Vec<_>>() != manifest.directories
            {
                return Err(StorageError::Invalid(
                    "backup manifest contents or hashes do not match the archive".into(),
                ));
            }
            fs::create_dir_all(stage.join(".writers-ide/recovery"))?;
            let project = ProjectStore::open(&stage)?;
            if project.get_project()?.id.to_string() != manifest.project_id {
                return Err(StorageError::IdentityMismatch {
                    config: manifest.project_id,
                    database: project.get_project()?.id.to_string(),
                });
            }
            project.validate()?;
            publish_project_directory(&stage, destination)?;
            sync_dir(parent)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_dir_all(&stage);
        }
        result
    }
}
