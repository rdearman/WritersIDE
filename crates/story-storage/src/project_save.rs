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

    /// Canonical records/files are the working state; this immutable generation
    /// is advanced only by explicit Save, never by recovery checkpoints.
    pub fn save_project_state(&mut self) -> Result<()> {
        self.validate()?;
        let config_revision = self.explicit_config_revision()?;
        let previous = self
            .explicit_manifest()?
            .map(|manifest| manifest.generation);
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
        for path in self.explicit_owned_files()? {
            let source = self.safe_path(Path::new(&path))?;
            let target = directory.join(&path);
            fs::create_dir_all(
                target
                    .parent()
                    .ok_or_else(|| StorageError::Invalid("save parent missing".into()))?,
            )?;
            let bytes = fs::read(source)?;
            write_synced(&target, &bytes)?;
            sync_dir(target.parent().unwrap())?;
            files.insert(path, sha256_bytes(&bytes));
        }
        let mut database = Connection::open(directory.join("story.db"))?;
        Backup::new(&self.conn, &mut database)?.run_to_completion(
            128,
            std::time::Duration::from_millis(5),
            None,
        )?;
        database
            .close()
            .map_err(|(_, error)| StorageError::Sql(error))?;
        File::open(directory.join("story.db"))?.sync_all()?;
        let sql = deterministic_sql_dump(&self.conn)?;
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
        fs::rename(staged, metadata.join("explicit-save.json"))?;
        sync_dir(&metadata)?;
        self.explicit_revision
            .set(Some((self.conn.total_changes(), config_revision, false)));
        Ok(())
    }

    pub fn project_has_unsaved_changes(&self) -> Result<bool> {
        let revision = self.conn.total_changes();
        let config_revision = self.explicit_config_revision()?;
        if let Some((saved, config, dirty)) = self.explicit_revision.get() {
            return Ok(dirty || revision != saved || config_revision != config);
        }
        let manifest = self.explicit_manifest()?.ok_or_else(|| {
            StorageError::Invalid("explicit project baseline is unavailable".into())
        })?;
        let current = self.explicit_config_files()?;
        let mut dirty =
            sha256_bytes(deterministic_sql_dump(&self.conn)?.as_bytes()) != manifest.database_hash;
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

    pub fn discard_project_changes(&mut self) -> Result<()> {
        let manifest = self
            .explicit_manifest()?
            .ok_or_else(|| StorageError::Invalid("no explicit project save exists".into()))?;
        // Never overwrite manuscript versions changed outside WIDE.
        self.validate()?;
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
        self.explicit_revision.set(Some((
            self.conn.total_changes(),
            self.explicit_config_revision()?,
            false,
        )));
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
            let dictionaries = directory.join("dictionaries");
            if dictionaries.is_dir() {
                for entry in fs::read_dir(dictionaries)? {
                    let entry = entry?;
                    if entry.file_type()?.is_file() {
                        paths.push(format!(
                            ".writers-ide/dictionaries/{}",
                            entry.file_name().to_string_lossy()
                        ));
                    }
                }
            }
        }
        paths.sort();
        Ok(paths)
    }

    fn explicit_config_revision(&self) -> Result<u64> {
        let mut hash = std::collections::hash_map::DefaultHasher::new();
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
                ) || [
                    "manuscript/",
                    "research/",
                    "attachments/",
                    "templates/",
                    ".writers-ide/dictionaries/",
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
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let baseline = fs::read(store.root.join(".writers-ide/explicit-save.json")).unwrap();
        let path = store.root.join(store.content_path(scene).unwrap());
        fs::write(&path, "External author version").unwrap();
        assert!(store.save_project_state().is_err());
        assert!(store.discard_project_changes().is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "External author version");
        assert_eq!(
            fs::read(store.root.join(".writers-ide/explicit-save.json")).unwrap(),
            baseline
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
}
