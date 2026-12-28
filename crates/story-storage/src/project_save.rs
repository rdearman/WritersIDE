use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

#[derive(Serialize, Deserialize)]
struct ExplicitSave {
    version: u32,
    generation: Uuid,
    project_id: ProjectId,
    database_hash: String,
    database_file_hash: String,
    files: BTreeMap<String, String>,
}

impl ProjectStore {
    pub fn cache_revision(&self) -> (Uuid, u64) {
        (self.instance_id, self.conn.total_changes())
    }

    fn explicit_manifest(&self) -> Result<Option<ExplicitSave>> {
        let path = self.safe_path(Path::new(".writers-ide/explicit-save.json"))?;
        match fs::read(path) {
            Ok(bytes) => {
                let manifest: ExplicitSave = serde_json::from_slice(&bytes).map_err(|error| {
                    StorageError::Config(format!("invalid explicit save: {error}"))
                })?;
                if manifest.version != 1
                    || manifest.project_id != self.get_project()?.id
                    || manifest.files.keys().any(|path| {
                        !is_git_restore_path_allowed(path)
                            || Path::new(path).components().any(|component| {
                                !matches!(component, std::path::Component::Normal(_))
                            })
                    })
                {
                    return Err(StorageError::Invalid(
                        "explicit save identity mismatch".into(),
                    ));
                }
                Ok(Some(manifest))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub fn ensure_explicit_save(&mut self) -> Result<()> {
        if self.explicit_manifest()?.is_none() {
            self.save_project_state()?;
        }
        Ok(())
    }

    pub fn validate_project_save_preconditions(&self) -> Result<()> {
        self.validate_external_database_revision()?;
        self.validate_project_save_inputs()?;
        let manifest = self.explicit_manifest()?.ok_or_else(|| {
            StorageError::Invalid("explicit project baseline is unavailable".into())
        })?;
        self.validate_explicit_generation(&manifest)?;
        Ok(())
    }

    fn validate_explicit_generation(&self, manifest: &ExplicitSave) -> Result<()> {
        let base = self.safe_path(Path::new(&format!(
            ".writers-ide/explicit/{}",
            manifest.generation
        )))?;
        for (path, expected) in &manifest.files {
            let actual = hash_file(&base.join(path)).map_err(|error| {
                StorageError::RecoveryConflict(format!(
                    "saved baseline file {path:?} is missing or unreadable; preserve the project and recover the baseline: {error}"
                ))
            })?;
            if actual != *expected {
                return Err(StorageError::RecoveryConflict(format!(
                    "explicit save file checksum mismatch for {path:?}; preserve the project and recover the baseline"
                )));
            }
        }
        let database_hash = hash_file(&base.join("story.db")).map_err(|error| {
            StorageError::RecoveryConflict(format!(
                "saved baseline database is missing or unreadable; preserve the project and recover the baseline: {error}"
            ))
        })?;
        if database_hash != manifest.database_file_hash {
            return Err(StorageError::RecoveryConflict(
                "explicit database checksum mismatch; preserve the project and recover the baseline".into(),
            ));
        }
        Ok(())
    }

    fn validate_project_save_inputs(&self) -> Result<()> {
        self.validate()?;
        self.validate_reading_sources()?;
        Ok(())
    }

    /// Canonical records/files are the working state; this immutable generation
    /// is advanced only by explicit Save, never by recovery checkpoints.
    pub fn save_project_state(&mut self) -> Result<()> {
        self.save_project_state_with_pre_publish(|_| Ok(()))
    }

    fn save_project_state_with_pre_publish(
        &mut self,
        before_publish: impl FnOnce(&ProjectStore) -> Result<()>,
    ) -> Result<()> {
        self.validate_external_database_revision()?;
        self.validate_project_save_inputs()?;
        let prior = self.explicit_manifest()?;
        if prior.is_none() {
            let generations = self.safe_path(Path::new(".writers-ide/explicit"))?;
            match fs::read_dir(generations) {
                Ok(entries) => {
                    for entry in entries {
                        let name = entry?.file_name();
                        if name
                            .to_str()
                            .and_then(|name| Uuid::parse_str(name).ok())
                            .is_some()
                        {
                            return Err(StorageError::RecoveryConflict(
                                "explicit save manifest is missing but saved generations remain; preserve the project and recover the baseline before saving".into(),
                            ));
                        }
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
        if let Some(prior) = &prior {
            self.validate_explicit_generation(prior)?;
        }
        let previous = prior.as_ref().map(|manifest| manifest.generation);
        if let Some(prior) = &prior
            && !self.project_has_unsaved_changes()?
            && self.owned_files_match_explicit_save(prior)?
        {
            self.explicit_file_divergence.set(Some(false));
            return Ok(());
        }
        let generations = self.safe_path(Path::new(".writers-ide/explicit"))?;
        if generations.is_dir() {
            for entry in fs::read_dir(&generations)? {
                let entry = entry?;
                let name = entry.file_name();
                if let Some(id) = name.to_str().and_then(|name| Uuid::parse_str(name).ok())
                    && Some(id) != previous
                    && entry.file_type()?.is_dir()
                {
                    fs::remove_dir_all(entry.path())?;
                }
            }
        }
        let generation = Uuid::new_v4();
        let relative = format!(".writers-ide/explicit/{generation}");
        let directory = self.safe_path(Path::new(&relative))?;
        fs::create_dir_all(&directory)?;
        let mut files = BTreeMap::new();
        let mut directories = BTreeSet::new();
        for path in self.explicit_owned_files()? {
            let source = self.safe_path(Path::new(&path))?;
            let target = directory.join(&path);
            fs::create_dir_all(
                target
                    .parent()
                    .ok_or_else(|| StorageError::Invalid("save parent missing".into()))?,
            )?;
            let bytes = fs::read(source)?;
            let hash = sha256_bytes(&bytes);
            if let Some(prior) = &prior
                && prior.files.get(&path) == Some(&hash)
            {
                // Only immutable snapshot files share inodes, never writable
                // manuscript files that external editors can change in place.
                let immutable = self.safe_path(Path::new(&format!(
                    ".writers-ide/explicit/{}/{}",
                    prior.generation, path
                )))?;
                if sha256_bytes(&fs::read(&immutable)?) != hash {
                    return Err(StorageError::RecoveryConflict(
                        "previous explicit save file checksum mismatch".into(),
                    ));
                }
                fs::hard_link(immutable, &target)?;
            } else {
                write_synced(&target, &bytes)?;
            }
            let mut parent = target.parent();
            while let Some(path) = parent.filter(|path| path.starts_with(&directory)) {
                directories.insert(path.to_owned());
                parent = path.parent();
            }
            files.insert(path, hash);
        }
        for directory in directories.iter().rev() {
            sync_dir(directory)?;
        }
        let mut database = Connection::open(directory.join("story.db"))?;
        Backup::new(&self.conn, &mut database)?.run_to_completion(
            128,
            std::time::Duration::ZERO,
            None,
        )?;
        database
            .close()
            .map_err(|(_, error)| StorageError::Sql(error))?;
        File::open(directory.join("story.db"))?.sync_all()?;
        let sql = sql_dump(&self.conn, true)?;
        let manifest = ExplicitSave {
            version: 1,
            generation,
            project_id: self.get_project()?.id,
            database_hash: sha256_bytes(sql.as_bytes()),
            database_file_hash: sha256_bytes(&fs::read(directory.join("story.db"))?),
            files,
        };
        let metadata = self.root.join(".writers-ide");
        sync_dir(&directory)?;
        sync_dir(directory.parent().unwrap())?;
        let staged = metadata.join(format!("explicit-save-{generation}.tmp"));
        write_synced(
            &staged,
            &serde_json::to_vec(&manifest)
                .map_err(|error| StorageError::Config(error.to_string()))?,
        )?;
        // The project may be edited outside WIDE while the immutable snapshot
        // is being assembled. Validate its exact source set again as late as
        // possible, before publishing the manifest that makes this generation
        // the new explicit baseline.
        if let Err(error) = before_publish(self)
            .and_then(|()| self.validate_explicit_snapshot_sources(&manifest.files))
        {
            if let Err(cleanup_error) = fs::remove_file(&staged)
                && cleanup_error.kind() != std::io::ErrorKind::NotFound
            {
                tracing::warn!(target: "wide::diagnostics::storage",
                    event = "explicit_save_candidate_cleanup_failed",
                    path = %staged.display(),
                    error_category = "io",
                    io_error_kind = ?cleanup_error.kind(),
                    os_error_code = cleanup_error.raw_os_error().unwrap_or_default(),
                );
            }
            if let Err(cleanup_error) = fs::remove_dir_all(&directory)
                && cleanup_error.kind() != std::io::ErrorKind::NotFound
            {
                tracing::warn!(target: "wide::diagnostics::storage",
                    event = "explicit_save_candidate_cleanup_failed",
                    path = %directory.display(),
                    error_category = "io",
                    io_error_kind = ?cleanup_error.kind(),
                    os_error_code = cleanup_error.raw_os_error().unwrap_or_default(),
                );
            }
            if let Some(generations) = directory.parent()
                && let Err(cleanup_error) = sync_dir(generations)
            {
                tracing::warn!(target: "wide::diagnostics::storage",
                    event = "explicit_save_candidate_cleanup_sync_failed",
                    path = %generations.display(),
                    error = %cleanup_error,
                );
            }
            return Err(error);
        }
        fs::rename(staged, metadata.join("explicit-save.json"))?;
        sync_dir(&metadata)?;
        self.explicit_revision.set(Some((
            self.conn.total_changes(),
            self.explicit_config_revision()?,
            false,
        )));
        self.explicit_file_divergence.set(Some(false));
        Ok(())
    }

    fn validate_explicit_snapshot_sources(
        &self,
        expected: &BTreeMap<String, String>,
    ) -> Result<()> {
        self.validate_external_database_revision()?;
        let current = self.explicit_owned_files()?;
        if current.len() != expected.len() {
            return Err(StorageError::Conflict(
                "project files changed while explicit Save was being prepared; the previous saved baseline was preserved".into(),
            ));
        }
        for path in current {
            let Some(expected_hash) = expected.get(&path) else {
                return Err(StorageError::Conflict(
                    "project files changed while explicit Save was being prepared; the previous saved baseline was preserved".into(),
                ));
            };
            let actual_hash = hash_file(&self.safe_path(Path::new(&path))?).map_err(|error| {
                StorageError::Conflict(format!(
                    "project file {path:?} changed or became unavailable while explicit Save was being prepared; the previous saved baseline was preserved: {error}"
                ))
            })?;
            if &actual_hash != expected_hash {
                return Err(StorageError::Conflict(format!(
                    "project file {path:?} changed while explicit Save was being prepared; the previous saved baseline was preserved"
                )));
            }
        }
        Ok(())
    }

    pub fn project_has_unsaved_changes(&self) -> Result<bool> {
        let revision = self.conn.total_changes();
        let config_revision = self.explicit_config_revision()?;
        let external_change = self.database_data_version()? != self.observed_database_version
            || project_database_identity(&self.root)? != self.observed_database_identity;
        if let Some((saved, config, dirty)) = self.explicit_revision.get() {
            return Ok(dirty || revision != saved || config_revision != config || external_change);
        }
        let manifest = self.explicit_manifest()?.ok_or_else(|| {
            StorageError::Invalid("explicit project baseline is unavailable".into())
        })?;
        let current = self.explicit_config_files()?;
        let mut dirty = external_change
            || sha256_bytes(sql_dump(&self.conn, true)?.as_bytes()) != manifest.database_hash;
        let saved_configs = manifest
            .files
            .keys()
            .filter(|path| {
                explicit_config(path)
                    || path.as_str() == "project.toml"
                    || path.as_str() == ".gitignore"
            })
            .collect::<BTreeSet<_>>();
        dirty |= current.iter().collect::<BTreeSet<_>>() != saved_configs;
        for path in &current {
            dirty |= manifest.files.get(path)
                != Some(&sha256_bytes(&fs::read(self.safe_path(Path::new(path))?)?));
        }
        self.explicit_revision
            .set(Some((revision, config_revision, dirty)));
        Ok(dirty)
    }

    pub fn project_has_unsaved_changes_including_files(&self) -> Result<bool> {
        if self.project_has_unsaved_changes()? {
            return Ok(true);
        }
        let manifest = self.explicit_manifest()?.ok_or_else(|| {
            StorageError::Invalid("explicit project baseline is unavailable".into())
        })?;
        let diverged = !self.owned_files_match_explicit_save(&manifest)?;
        self.explicit_file_divergence.set(Some(diverged));
        Ok(diverged)
    }

    /// Whether project-owned files outside the database/config working state
    /// differ from the last explicit Save. The result is cached so it is safe
    /// to consult from the terminal status renderer; callers that need a fresh
    /// filesystem check should use `project_has_unsaved_changes_including_files`.
    pub fn project_has_external_file_divergence(&self) -> Result<bool> {
        if let Some(diverged) = self.explicit_file_divergence.get() {
            return Ok(diverged);
        }
        let manifest = self.explicit_manifest()?.ok_or_else(|| {
            StorageError::Invalid("explicit project baseline is unavailable".into())
        })?;
        let diverged = !self.owned_files_match_explicit_save(&manifest)?;
        self.explicit_file_divergence.set(Some(diverged));
        Ok(diverged)
    }

    fn owned_files_match_explicit_save(&self, manifest: &ExplicitSave) -> Result<bool> {
        let current = self.explicit_owned_files()?;
        if current.len() != manifest.files.len() {
            return Ok(false);
        }
        for path in current {
            if manifest.files.get(&path) != Some(&hash_file(&self.safe_path(Path::new(&path))?)?) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn discard_project_changes(&mut self) -> Result<()> {
        self.validate_external_database_revision()?;
        let manifest = self
            .explicit_manifest()?
            .ok_or_else(|| StorageError::Invalid("no explicit project save exists".into()))?;
        // Never overwrite manuscript versions changed outside WIDE.
        self.validate()?;
        self.validate_reading_sources()?;
        let base = self.safe_path(Path::new(&format!(
            ".writers-ide/explicit/{}",
            manifest.generation
        )))?;
        let mut paths = self
            .explicit_owned_files()?
            .into_iter()
            .collect::<BTreeSet<_>>();
        paths.extend(manifest.files.keys().cloned());
        let mut changes = Vec::new();
        for relative_path in paths {
            // Attachments and project templates are author-owned files without
            // a storage-level working revision. A Discard must not silently
            // replace externally edited files or remove additions. Leaving
            // these paths intact may leave the explicit-save baseline dirty;
            // the next project status/save reports that divergence.
            if relative_path.starts_with("attachments/") || relative_path.starts_with("templates/")
            {
                continue;
            }
            let contents = if let Some(expected) = manifest.files.get(&relative_path) {
                let bytes = fs::read(base.join(&relative_path))?;
                if sha256_bytes(&bytes) != *expected {
                    return Err(StorageError::RecoveryConflict(
                        "explicit save file checksum mismatch".into(),
                    ));
                }
                Some(bytes)
            } else {
                None
            };
            changes.push(GitRestoreFile {
                relative_path,
                contents,
            });
        }
        let database = fs::read(base.join("story.db"))?;
        if sha256_bytes(&database) != manifest.database_file_hash {
            return Err(StorageError::RecoveryConflict(
                "explicit database checksum mismatch".into(),
            ));
        }
        changes.push(GitRestoreFile {
            relative_path: "story.db".into(),
            contents: Some(database),
        });
        self.restore_git_files(&changes)?;
        self.instance_id = Uuid::new_v4();
        self.explicit_file_divergence
            .set(Some(!self.owned_files_match_explicit_save(&manifest)?));
        self.explicit_revision.set(Some((
            self.conn.total_changes(),
            self.explicit_config_revision()?,
            false,
        )));
        Ok(())
    }

    pub(super) fn database_data_version(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("PRAGMA data_version", [], |row| row.get(0))?)
    }

    pub(super) fn validate_external_database_revision(&self) -> Result<()> {
        if project_database_identity(&self.root)? != self.observed_database_identity {
            return Err(StorageError::Conflict(
                "project database file was replaced while open; preserve the project before saving or discarding".into(),
            ));
        }
        if self.database_data_version()? != self.observed_database_version {
            return Err(StorageError::Conflict(
                "project database changed through another connection; preserve the project and resolve the external changes before saving or discarding".into(),
            ));
        }
        Ok(())
    }

    fn validate_reading_sources(&self) -> Result<()> {
        let mut query = self
            .conn
            .prepare("SELECT title, relative_path, source_sha256 FROM reading_document")?;
        let sources = query.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        for source in sources {
            let (title, relative, expected) = source?;
            let path = self.safe_path(Path::new(&relative))?;
            let actual = hash_file(&path).map_err(|error| {
                StorageError::Conflict(format!(
                    "reference '{title}' is missing or unreadable: {error}"
                ))
            })?;
            if actual != expected {
                return Err(StorageError::Conflict(format!(
                    "reference '{title}' was modified externally"
                )));
            }
        }
        Ok(())
    }

    fn explicit_config_files(&self) -> Result<Vec<String>> {
        let mut paths = vec!["project.toml".to_owned()];
        if self.root.join(".gitignore").exists() {
            paths.push(".gitignore".into());
        }
        let directory = self.root.join(".writers-ide");
        if directory.is_dir() {
            for entry in fs::read_dir(&directory)? {
                let entry = entry?;
                let path = format!(".writers-ide/{}", entry.file_name().to_string_lossy());
                if entry.file_type()?.is_file() && explicit_config(&path) {
                    paths.push(path);
                }
            }
            for child in ["dictionaries", "assembly-drafts"] {
                let path = directory.join(child);
                if !path.is_dir() {
                    continue;
                }
                for entry in fs::read_dir(path)? {
                    let entry = entry?;
                    let relative = format!(
                        ".writers-ide/{child}/{}",
                        entry.file_name().to_string_lossy()
                    );
                    if entry.file_type()?.is_file() && explicit_config(&relative) {
                        paths.push(relative);
                    }
                }
            }
        }
        paths.sort();
        Ok(paths)
    }

    fn explicit_config_revision(&self) -> Result<u64> {
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        let manifest = self.safe_path(Path::new(".writers-ide/explicit-save.json"))?;
        match fs::metadata(manifest) {
            Ok(metadata) => {
                true.hash(&mut hash);
                metadata.len().hash(&mut hash);
                metadata.modified()?.hash(&mut hash);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false.hash(&mut hash),
            Err(error) => return Err(error.into()),
        }
        for path in self.explicit_config_files()? {
            let metadata = fs::metadata(self.safe_path(Path::new(&path))?)?;
            path.hash(&mut hash);
            metadata.len().hash(&mut hash);
            metadata.modified()?.hash(&mut hash);
        }
        Ok(hash.finish())
    }

    fn explicit_owned_files(&self) -> Result<Vec<String>> {
        let mut files = Vec::new();
        fn visit(root: &Path, directory: &Path, files: &mut Vec<String>) -> Result<()> {
            for entry in fs::read_dir(directory)? {
                let entry = entry?;
                let path = entry.path();
                let relative = path
                    .strip_prefix(root)
                    .map_err(|_| StorageError::Invalid("save path escaped project".into()))?;
                let name = relative.to_str().ok_or_else(|| {
                    StorageError::Invalid("non-UTF8 project-owned path cannot be saved".into())
                })?;
                let kind = entry.file_type()?;
                let descend = matches!(
                    name,
                    "manuscript"
                        | "research"
                        | "attachments"
                        | "templates"
                        | ".writers-ide"
                        | ".writers-ide/dictionaries"
                        | ".writers-ide/assembly-drafts"
                ) || [
                    "manuscript/",
                    "research/",
                    "attachments/",
                    "templates/",
                    ".writers-ide/dictionaries/",
                    ".writers-ide/assembly-drafts/",
                ]
                .iter()
                .any(|prefix| name.starts_with(prefix));
                if kind.is_symlink() && (descend || explicit_config(name)) {
                    return Err(StorageError::Invalid(
                        "explicit save refuses project symlinks".into(),
                    ));
                }
                if kind.is_dir() && descend {
                    visit(root, &path, files)?;
                } else if kind.is_file() && name != "story.db" && is_git_restore_path_allowed(name)
                {
                    files.push(name.into());
                }
            }
            Ok(())
        }
        visit(&self.root, &self.root, &mut files)?;
        Ok(files)
    }
}

pub(super) fn explicit_config(path: &str) -> bool {
    matches!(
        path,
        ".writers-ide/editor-tools.json"
            | ".writers-ide/text-expansion.toml"
            | ".writers-ide/editor-preferences.toml"
            | ".writers-ide/keybindings.toml"
            | ".writers-ide/coverage.toml"
            | ".writers-ide/challenge.toml"
            | ".writers-ide/chronology.toml"
            | ".writers-ide/window-layouts.json"
    ) || path.starts_with(".writers-ide/dictionaries/")
        || (path.starts_with(".writers-ide/assembly-drafts/") && path.ends_with(".json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(unix)]
    fn replaced_database_file_invalidates_clean_state_and_blocks_restore_and_save() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        store.save_project_state().unwrap();
        assert!(!store.project_has_unsaved_changes().unwrap());
        let baseline = fs::read(root.join(".writers-ide/explicit-save.json")).unwrap();
        let database = root.join("story.db");
        let replacement = root.join("replacement.db");
        fs::copy(&database, &replacement).unwrap();
        let replacement_bytes = fs::read(&replacement).unwrap();
        fs::rename(&replacement, &database).unwrap();

        assert!(store.project_has_unsaved_changes().unwrap());
        for error in [
            store.save_project_state().unwrap_err().to_string(),
            store.discard_project_changes().unwrap_err().to_string(),
            store
                .restore_git_files(&[GitRestoreFile {
                    relative_path: "attachments/reference.txt".into(),
                    contents: Some(b"Historical asset".to_vec()),
                }])
                .unwrap_err()
                .to_string(),
        ] {
            assert!(error.contains("database file was replaced"), "{error}");
        }
        assert_eq!(fs::read(database).unwrap(), replacement_bytes);
        assert_eq!(
            fs::read(root.join(".writers-ide/explicit-save.json")).unwrap(),
            baseline
        );
    }

    #[test]
    #[cfg(unix)]
    fn missing_database_path_blocks_save_without_creating_a_new_file() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        store.save_project_state().unwrap();
        let database = root.join("story.db");
        fs::remove_file(&database).unwrap();
        let error = store.save_project_state().unwrap_err().to_string();
        assert!(error.contains("project database is missing or unreadable"));
        assert!(!database.exists());
    }

    #[test]
    fn external_database_commit_invalidates_clean_state_and_blocks_save_and_discard() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        store.save_project_state().unwrap();
        assert!(!store.project_has_unsaved_changes().unwrap());
        let baseline = fs::read(root.join(".writers-ide/explicit-save.json")).unwrap();
        let attachment = root.join("attachments/reference.txt");
        fs::write(&attachment, "Original asset").unwrap();
        let external = Connection::open(root.join("story.db")).unwrap();
        external
            .execute("UPDATE project SET title = 'External title'", [])
            .unwrap();
        assert!(store.project_has_unsaved_changes().unwrap());
        for error in [
            store.save_project_state().unwrap_err().to_string(),
            store.discard_project_changes().unwrap_err().to_string(),
            store
                .restore_git_files(&[GitRestoreFile {
                    relative_path: "attachments/reference.txt".into(),
                    contents: Some(b"Historical asset".to_vec()),
                }])
                .unwrap_err()
                .to_string(),
        ] {
            assert!(error.contains("another connection"), "{error}");
        }
        assert_eq!(store.get_project().unwrap().title, "External title");
        assert_eq!(fs::read_to_string(attachment).unwrap(), "Original asset");
        assert_eq!(
            fs::read(root.join(".writers-ide/explicit-save.json")).unwrap(),
            baseline
        );
    }

    #[test]
    fn external_database_commit_is_detected_before_first_dirty_state_query() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        store.save_project_state().unwrap();
        drop(store);
        let mut store = ProjectStore::open(&root).unwrap();
        let external = Connection::open(root.join("story.db")).unwrap();
        external
            .execute("UPDATE project SET title = 'External title'", [])
            .unwrap();
        assert!(
            store
                .save_project_state()
                .unwrap_err()
                .to_string()
                .contains("another connection")
        );
        assert!(
            store
                .discard_project_changes()
                .unwrap_err()
                .to_string()
                .contains("another connection")
        );
        assert_eq!(store.get_project().unwrap().title, "External title");
    }

    #[test]
    fn explicit_save_rechecks_managed_assets_before_publishing_new_baseline() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        fs::create_dir_all(root.join("attachments")).unwrap();
        let asset = root.join("attachments/reference.txt");
        fs::write(&asset, "Original asset").unwrap();
        store.save_project_state().unwrap();
        store.create_unplaced_scene("Working scene").unwrap();
        let manifest_path = root.join(".writers-ide/explicit-save.json");
        let previous_manifest = fs::read(&manifest_path).unwrap();

        let error = store
            .save_project_state_with_pre_publish(|store| {
                fs::write(
                    store.root.join("attachments/reference.txt"),
                    "External edit",
                )?;
                Ok(())
            })
            .unwrap_err()
            .to_string();

        assert!(
            error.contains("changed while explicit Save was being prepared"),
            "{error}"
        );
        assert_eq!(fs::read_to_string(asset).unwrap(), "External edit");
        assert_eq!(fs::read(manifest_path).unwrap(), previous_manifest);
        assert_eq!(
            fs::read_dir(root.join(".writers-ide/explicit"))
                .unwrap()
                .count(),
            1,
            "rejected save left an unpublished generation behind"
        );
        assert!(
            fs::read_dir(root.join(".writers-ide"))
                .unwrap()
                .all(|entry| !entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with("explicit-save-")),
            "rejected save left a staged manifest behind"
        );
        assert!(store.project_has_unsaved_changes().unwrap());
    }

    #[test]
    fn explicit_save_rechecks_external_database_revision_before_publishing_baseline() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        store.save_project_state().unwrap();
        store.create_unplaced_scene("Working scene").unwrap();
        let manifest_path = root.join(".writers-ide/explicit-save.json");
        let previous_manifest = fs::read(&manifest_path).unwrap();

        let error = store
            .save_project_state_with_pre_publish(|store| {
                let external = Connection::open(store.root.join("story.db"))?;
                external.execute("UPDATE project SET title = 'External title'", [])?;
                Ok(())
            })
            .unwrap_err()
            .to_string();

        assert!(error.contains("another connection"), "{error}");
        assert_eq!(store.get_project().unwrap().title, "External title");
        assert_eq!(fs::read(manifest_path).unwrap(), previous_manifest);
        assert_eq!(
            fs::read_dir(root.join(".writers-ide/explicit"))
                .unwrap()
                .count(),
            1,
            "rejected save left an unpublished generation behind"
        );
        assert!(
            fs::read_dir(root.join(".writers-ide"))
                .unwrap()
                .all(|entry| !entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with("explicit-save-")),
            "rejected save left a staged manifest behind"
        );
        assert!(store.project_has_unsaved_changes().unwrap());
    }

    #[test]
    fn external_manifest_changes_invalidate_cached_clean_state() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        store.save_project_state().unwrap();
        assert!(!store.project_has_unsaved_changes().unwrap());
        let manifest = root.join(".writers-ide/explicit-save.json");
        fs::write(&manifest, b"broken baseline").unwrap();
        assert!(store.project_has_unsaved_changes().unwrap());
        fs::remove_file(manifest).unwrap();
        assert!(store.project_has_unsaved_changes().unwrap());
    }

    #[test]
    fn save_preserves_a_corrupt_previous_generation_and_manifest() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        store.save_project_state().unwrap();
        let manifest_path = root.join(".writers-ide/explicit-save.json");
        let baseline = fs::read(&manifest_path).unwrap();
        let manifest = store.explicit_manifest().unwrap().unwrap();
        let file = root
            .join(".writers-ide/explicit")
            .join(manifest.generation.to_string())
            .join("story.db");
        fs::write(&file, b"damaged database").unwrap();
        store.create_unplaced_scene("Working scene").unwrap();

        assert!(
            store
                .save_project_state()
                .unwrap_err()
                .to_string()
                .contains("checksum mismatch")
        );
        assert_eq!(fs::read(manifest_path).unwrap(), baseline);
        assert_eq!(fs::read(file).unwrap(), b"damaged database");
        assert!(store.project_has_unsaved_changes().unwrap());
    }

    #[test]
    fn missing_manifest_preserves_existing_generations_instead_of_reinitializing() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        store.ensure_explicit_save().unwrap();
        let generations = root.join(".writers-ide/explicit");
        let generation = fs::read_dir(&generations)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let database = fs::read(generation.join("story.db")).unwrap();
        let manifest = root.join(".writers-ide/explicit-save.json");
        fs::remove_file(&manifest).unwrap();
        for error in [
            store.ensure_explicit_save().unwrap_err().to_string(),
            store.save_project_state().unwrap_err().to_string(),
        ] {
            assert!(error.contains("saved generations remain"), "{error}");
        }
        assert!(!manifest.exists());
        assert_eq!(fs::read(generation.join("story.db")).unwrap(), database);
    }

    #[test]
    fn discard_restores_explicit_project_after_working_checkpoints_and_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        let scene = store.create_unplaced_scene("Saved scene").unwrap();
        let (_, hash) = store.load_text(scene).unwrap();
        store
            .save_text(scene, Some(&hash), "Explicit text\n\n")
            .unwrap();
        store.save_project_state().unwrap();
        let (_, hash) = store.load_text(scene).unwrap();
        store
            .save_text(scene, Some(&hash), "Recovery working text\n")
            .unwrap();
        store.set_project_book_type(BookType::Nonfiction).unwrap();
        let extra = store.create_unplaced_scene("Working scene").unwrap();
        assert!(store.project_has_unsaved_changes().unwrap());
        drop(store);
        let mut store = ProjectStore::open(&root).unwrap();
        assert!(store.project_has_unsaved_changes().unwrap());
        assert_eq!(store.load_text(scene).unwrap().0, "Recovery working text\n");
        store.discard_project_changes().unwrap();
        assert_eq!(store.load_text(scene).unwrap().0, "Explicit text\n\n");
        assert_eq!(store.get_project().unwrap().book_type, BookType::Fiction);
        assert!(store.get_scene(extra).is_err());
        assert!(!store.project_has_unsaved_changes().unwrap());
        drop(store);
        let store = ProjectStore::open(&root).unwrap();
        assert_eq!(store.load_text(scene).unwrap().0, "Explicit text\n\n");
        assert!(!store.project_has_unsaved_changes().unwrap());
    }

    #[test]
    fn failed_save_or_discard_never_replaces_external_manuscript_or_baseline() {
        let directory = tempfile::tempdir().unwrap();
        let mut store = ProjectStore::create(directory.path().join("project"), "Baseline").unwrap();
        let scene = store.create_unplaced_scene("Scene").unwrap();
        store.save_project_state().unwrap();
        store.create_unplaced_scene("Another scene").unwrap();
        store.save_project_state().unwrap();
        let baseline = fs::read(store.root.join(".writers-ide/explicit-save.json")).unwrap();
        let path = store.root.join(store.content_path(scene).unwrap());
        let manifest = store.explicit_manifest().unwrap().unwrap();
        let immutable = store
            .root
            .join(format!(".writers-ide/explicit/{}", manifest.generation))
            .join(store.content_path(scene).unwrap());
        let immutable_before = fs::read(&immutable).unwrap();
        fs::write(&path, "External author version").unwrap();
        assert!(store.save_project_state().is_err());
        assert!(store.discard_project_changes().is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "External author version");
        assert_eq!(
            fs::read(store.root.join(".writers-ide/explicit-save.json")).unwrap(),
            baseline
        );
        assert_eq!(fs::read(immutable).unwrap(), immutable_before);
    }

    #[test]
    fn discard_restores_manuscript_but_preserves_external_attachment_changes() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        fs::create_dir_all(root.join("attachments")).unwrap();
        fs::create_dir_all(root.join("templates")).unwrap();
        fs::write(root.join("attachments/cover.png"), b"saved cover").unwrap();
        fs::write(root.join("attachments/removed.png"), b"saved image").unwrap();
        fs::write(root.join("templates/letter.md"), b"saved template").unwrap();
        let saved_scene = store.create_unplaced_scene("Saved scene").unwrap();
        store.save_project_state().unwrap();

        let working_scene = store.create_unplaced_scene("Working scene").unwrap();
        fs::write(root.join("attachments/cover.png"), b"external cover edit").unwrap();
        fs::remove_file(root.join("attachments/removed.png")).unwrap();
        fs::write(root.join("attachments/external.png"), b"external addition").unwrap();
        fs::write(root.join("templates/letter.md"), b"external template edit").unwrap();

        store.discard_project_changes().unwrap();

        assert_eq!(store.load_text(saved_scene).unwrap().0, "");
        assert!(store.get_scene(working_scene).is_err());
        assert_eq!(
            fs::read(root.join("attachments/cover.png")).unwrap(),
            b"external cover edit"
        );
        assert!(!root.join("attachments/removed.png").exists());
        assert_eq!(
            fs::read(root.join("attachments/external.png")).unwrap(),
            b"external addition"
        );
        assert_eq!(
            fs::read(root.join("templates/letter.md")).unwrap(),
            b"external template edit"
        );
        assert!(!store.project_has_unsaved_changes().unwrap());
        assert!(store.project_has_external_file_divergence().unwrap());
        assert!(store.project_has_unsaved_changes_including_files().unwrap());
        assert!(store.project_has_external_file_divergence().unwrap());
        store.save_project_state().unwrap();
        assert!(!store.project_has_external_file_divergence().unwrap());
    }

    #[test]
    fn external_reading_source_changes_block_save_and_discard() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let source = directory.path().join("reference.txt");
        fs::write(&source, "Imported reference").unwrap();
        let document = story_reading::import_reference(&source).unwrap();
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        let reading = store.import_reading_document(&document, "fixture").unwrap();
        store.save_project_state().unwrap();
        let baseline = fs::read(root.join(".writers-ide/explicit-save.json")).unwrap();
        let relative = store.get_reading_document(reading).unwrap().relative_path;
        store.create_unplaced_scene("Working scene").unwrap();
        fs::write(root.join(&relative), "External revision").unwrap();
        drop(store);

        let mut store = ProjectStore::open(&root).unwrap();
        assert!(
            store
                .save_project_state()
                .unwrap_err()
                .to_string()
                .contains("modified externally")
        );
        assert!(
            store
                .discard_project_changes()
                .unwrap_err()
                .to_string()
                .contains("modified externally")
        );
        assert_eq!(
            fs::read_to_string(root.join(&relative)).unwrap(),
            "External revision"
        );
        assert_eq!(
            fs::read(root.join(".writers-ide/explicit-save.json")).unwrap(),
            baseline
        );
        assert!(store.project_has_unsaved_changes().unwrap());
        fs::remove_file(root.join(relative)).unwrap();
        assert!(
            store
                .save_project_state()
                .unwrap_err()
                .to_string()
                .contains("missing or unreadable")
        );
        assert!(
            store
                .discard_project_changes()
                .unwrap_err()
                .to_string()
                .contains("missing or unreadable")
        );
    }

    #[test]
    fn project_configuration_is_dirty_and_discardable_and_generations_are_bounded() {
        let directory = tempfile::tempdir().unwrap();
        let mut store = ProjectStore::create(directory.path().join("project"), "Baseline").unwrap();
        let config = store.root.join(".writers-ide/chronology.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "version = 1\n").unwrap();
        store.save_project_state().unwrap();
        fs::write(&config, "version = 2\n").unwrap();
        assert!(store.project_has_unsaved_changes().unwrap());
        drop(store);
        let mut store = ProjectStore::open(directory.path().join("project")).unwrap();
        assert!(store.project_has_unsaved_changes().unwrap());
        store.discard_project_changes().unwrap();
        assert_eq!(fs::read_to_string(config).unwrap(), "version = 1\n");
        for _ in 0..4 {
            store.create_unplaced_scene("Working scene").unwrap();
            store.save_project_state().unwrap();
        }
        assert!(
            fs::read_dir(store.root.join(".writers-ide/explicit"))
                .unwrap()
                .count()
                <= 2
        );
    }

    #[test]
    fn corrupted_baseline_database_cannot_replace_working_state() {
        let directory = tempfile::tempdir().unwrap();
        let mut store = ProjectStore::create(directory.path().join("project"), "Baseline").unwrap();
        store.save_project_state().unwrap();
        let manifest = store.explicit_manifest().unwrap().unwrap();
        fs::write(
            store.root.join(format!(
                ".writers-ide/explicit/{}/story.db",
                manifest.generation
            )),
            b"corrupt",
        )
        .unwrap();
        assert!(store.discard_project_changes().is_err());
        assert_eq!(store.get_project().unwrap().title, "Baseline");
    }

    #[test]
    fn snapshot_history_changes_remain_unsaved_after_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut store = ProjectStore::create(&root, "Baseline").unwrap();
        let scene = store.create_unplaced_scene("Scene").unwrap();
        store.save_project_state().unwrap();
        store.create_snapshot(scene, "Working revision").unwrap();
        drop(store);
        let mut store = ProjectStore::open(root).unwrap();
        assert!(store.project_has_unsaved_changes().unwrap());
        store.discard_project_changes().unwrap();
        assert!(store.list_snapshots(scene).unwrap().is_empty());
    }

    #[test]
    fn read_only_inspection_detects_project_changes_without_taking_writer_lock() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut writer = ProjectStore::create(&root, "Inspection").unwrap();
        writer.save_project_state().unwrap();

        let clean = ProjectStore::open_read_only_for_inspection(&root).unwrap();
        assert!(!clean.project_has_unsaved_changes_including_files().unwrap());
        assert!(
            clean
                .conn
                .execute("UPDATE project SET title='forbidden' WHERE singleton=1", [])
                .is_err()
        );
        drop(clean);

        writer.create_unplaced_scene("Unsaved scene").unwrap();
        let changed = ProjectStore::open_read_only_for_inspection(&root).unwrap();
        assert!(
            changed
                .project_has_unsaved_changes_including_files()
                .unwrap()
        );
        assert_eq!(writer.get_project().unwrap().title, "Inspection");
    }
}
