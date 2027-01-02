//! Project creation, opening, metadata and save-state use cases.

use super::{
    AppError, ProjectStore, Result, UserPreferences, WriterApp, plugin_transactions,
    read_user_preferences_at, recover_compile_file_set, scene_merge, user_preferences_path,
    write_user_preferences_at,
};
use std::cell::RefCell;
use std::fs;
use std::path::Path;
use story_core::{
    BookType, BuiltinTemplate, CustomFieldDefinition, FieldId, Project, ProjectId, ProjectTemplate,
    WordCountPolicy, is_valid_language_tag,
};
use story_storage::ExternalManuscriptTextVersion;

impl WriterApp {
    pub fn external_manuscript_text_versions(&self) -> Result<Vec<ExternalManuscriptTextVersion>> {
        Ok(self.store.list_external_manuscript_text_versions()?)
    }
    pub fn user_preferences() -> Result<UserPreferences> {
        match user_preferences_path() {
            Some(path) => read_user_preferences_at(&path),
            None => Ok(UserPreferences::default()),
        }
    }
    pub fn save_user_preferences(preferences: &UserPreferences) -> Result<()> {
        let path = user_preferences_path().ok_or_else(|| {
            AppError::Preferences("HOME and XDG_CONFIG_HOME are both unset".into())
        })?;
        write_user_preferences_at(&path, preferences)
    }
    pub fn set_default_writing_language(language_code: &str) -> Result<()> {
        let mut preferences = Self::user_preferences()?;
        preferences.default_writing_language = language_code.into();
        Self::save_user_preferences(&preferences)
    }
    pub fn project_root(&self) -> &Path {
        self.store.project_root()
    }
    pub fn cache_revision(&self) -> (uuid::Uuid, u64) {
        self.store.cache_revision()
    }
    pub fn ensure_explicit_save(&mut self) -> Result<()> {
        Ok(self.store.ensure_explicit_save()?)
    }
    pub fn save_project_state(&mut self) -> Result<()> {
        Ok(self.store.save_project_state()?)
    }
    pub fn validate_project_save_preconditions(&self) -> Result<()> {
        Ok(self.store.validate_project_save_preconditions()?)
    }
    pub fn project_has_unsaved_changes(&self) -> Result<bool> {
        Ok(self.store.project_has_unsaved_changes()?)
    }
    pub fn project_has_unsaved_changes_including_files(&self) -> Result<bool> {
        Ok(self.store.project_has_unsaved_changes_including_files()?)
    }
    /// Inspect project save divergence from a separate read-only connection.
    ///
    /// This is intended for a background close/open preflight so filesystem or
    /// SQLite latency cannot block the interactive authoring loop. It never
    /// migrates, recovers or writes the inspected project.
    pub fn inspect_project_unsaved_changes_read_only(root: impl AsRef<Path>) -> Result<bool> {
        let store = ProjectStore::open_read_only_for_inspection(root)?;
        Ok(store.project_has_unsaved_changes_including_files()?)
    }
    pub fn project_has_external_file_divergence(&self) -> Result<bool> {
        Ok(self.store.project_has_external_file_divergence()?)
    }
    pub fn discard_project_changes(&mut self) -> Result<()> {
        Ok(self.store.discard_project_changes()?)
    }
    pub fn create_project(path: impl AsRef<Path>, title: &str) -> Result<Self> {
        let preferences = Self::user_preferences()?;
        Self::create_project_with_preferences(path, title, &preferences)
    }
    pub fn create_project_with_preferences(
        path: impl AsRef<Path>,
        title: &str,
        preferences: &UserPreferences,
    ) -> Result<Self> {
        if !is_valid_language_tag(&preferences.default_writing_language) {
            return Err(AppError::Domain(
                "default writing language must be a valid BCP 47 language tag".into(),
            ));
        }
        let project = Project {
            id: ProjectId::new(),
            title: title.into(),
            author: String::new(),
            genre: String::new(),
            synopsis: String::new(),
            book_type: BookType::Fiction,
            template_id: None,
            target_words: None,
            story_epoch_label: "Day 0".into(),
            story_calendar_id: None,
            language_code: preferences.default_writing_language.clone(),
            word_count_policy: WordCountPolicy::default(),
        };
        Self::create_project_with_metadata(path, &project)
    }
    pub fn create_project_with_type(
        path: impl AsRef<Path>,
        title: &str,
        book_type: BookType,
    ) -> Result<Self> {
        let project = Project {
            id: ProjectId::new(),
            title: title.into(),
            author: String::new(),
            genre: String::new(),
            synopsis: String::new(),
            book_type,
            template_id: None,
            target_words: None,
            story_epoch_label: "Day 0".into(),
            story_calendar_id: None,
            language_code: Self::user_preferences()?.default_writing_language,
            word_count_policy: WordCountPolicy::default(),
        };
        Self::create_project_with_metadata(path, &project)
    }

    /// Create a standalone project from inspected Scrivener publication
    /// metadata. Only explicitly present source values are carried over;
    /// absent author or language fields remain unset/defaulted.
    pub fn create_project_from_scrivener_inventory(
        path: impl AsRef<Path>,
        title: &str,
        book_type: BookType,
        inventory: &story_import::ScrivenerProjectInventory,
    ) -> Result<Self> {
        let preferences = Self::user_preferences()?;
        let metadata_value = |names: &[&str]| inventory.metadata_value(names).map(str::to_owned);
        let language_code = metadata_value(&["EbookLanguage", "Language"])
            .filter(|value| is_valid_language_tag(value))
            .unwrap_or(preferences.default_writing_language);
        let project = Project {
            id: ProjectId::new(),
            title: title.to_owned(),
            author: metadata_value(&["Author", "Authors", "FullName"]).unwrap_or_default(),
            genre: metadata_value(&["Genre"]).unwrap_or_default(),
            synopsis: metadata_value(&["Synopsis", "Description"]).unwrap_or_default(),
            book_type,
            template_id: None,
            target_words: None,
            story_epoch_label: "Day 0".into(),
            story_calendar_id: None,
            language_code,
            word_count_policy: WordCountPolicy::default(),
        };
        Self::create_project_with_metadata(path, &project)
    }
    pub fn create_project_from_template(
        path: impl AsRef<Path>,
        title: &str,
        template: BuiltinTemplate,
    ) -> Result<Self> {
        Self::create_project_from_definition(path, title, &template.definition())
    }
    /// Create a project from a validated declarative template in a sibling
    /// staging directory, then publish it with one directory rename.
    pub fn create_project_from_definition(
        path: impl AsRef<Path>,
        title: &str,
        template: &ProjectTemplate,
    ) -> Result<Self> {
        template.validate().map_err(AppError::Domain)?;
        let path = path.as_ref();
        if path.exists() {
            return Err(AppError::Domain(
                "project destination already exists".into(),
            ));
        }
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)
            .map_err(|error| AppError::Domain(format!("create project parent: {error}")))?;
        let staging_root = tempfile::tempdir_in(parent).map_err(|error| {
            AppError::Domain(format!("create project staging directory: {error}"))
        })?;
        let staged = staging_root.path().join("project");
        let project = Project {
            id: ProjectId::new(),
            title: title.into(),
            author: String::new(),
            genre: String::new(),
            synopsis: String::new(),
            book_type: template.book_type,
            template_id: Some(template.id.clone()),
            target_words: template.target_words,
            story_epoch_label: "Day 0".into(),
            story_calendar_id: None,
            language_code: Self::user_preferences()?.default_writing_language,
            word_count_policy: WordCountPolicy::default(),
        };
        let mut app = Self::create_project_with_metadata(&staged, &project)?;
        let mut node_ids = std::collections::BTreeMap::new();
        let mut pending = template.nodes.clone();
        while !pending.is_empty() {
            let before = pending.len();
            let mut next = Vec::new();
            for node in pending {
                let parent = node
                    .parent_key
                    .as_deref()
                    .and_then(|key| node_ids.get(key).copied());
                if node.parent_key.is_some() && parent.is_none() {
                    next.push(node);
                    continue;
                }
                let id =
                    app.create_structural_node(parent, node.kind, &node.title, node.position)?;
                node_ids.insert(node.key, id);
            }
            if next.len() == before {
                return Err(AppError::Domain(
                    "template structural nodes cannot be ordered".into(),
                ));
            }
            pending = next;
        }
        for unit in &template.content_units {
            let parent = unit
                .parent_key
                .as_deref()
                .and_then(|key| node_ids.get(key).copied());
            app.create_content_unit(
                unit.kind,
                &unit.title,
                parent,
                unit.position,
                unit.target_words,
            )?;
        }
        for scene in &template.scenes {
            let chapter = node_ids.get(&scene.chapter_key).copied().ok_or_else(|| {
                AppError::Domain(format!(
                    "template scene parent {} is missing",
                    scene.chapter_key
                ))
            })?;
            let id = app.create_scene(chapter, &scene.title, scene.position)?;
            if let Some(words) = scene.target_words {
                let mut metadata = app.get_scene(id)?.scene;
                metadata.target_words = Some(words);
                app.update_scene_metadata(&metadata)?;
            }
        }
        for field in &template.custom_fields {
            app.define_custom_field(&CustomFieldDefinition {
                id: FieldId::new(),
                name: field.name.clone(),
                field_type: field.field_type,
                required: field.required,
                default_value: field.default_value.clone(),
                enum_values: field.enum_values.clone(),
                reference_kind: field.reference_kind.clone(),
            })?;
        }
        app.validate_project()?;
        drop(app);
        fs::rename(&staged, path)
            .map_err(|error| AppError::Domain(format!("publish created project: {error}")))?;
        Self::open_project(path)
    }

    pub fn create_project_with_metadata(path: impl AsRef<Path>, project: &Project) -> Result<Self> {
        Ok(Self {
            store: ProjectStore::create_for(path, project)?,
            compile_recovery_notice: RefCell::new(None),
            scene_merge: scene_merge::SceneMergeHistory::default(),
            plugin_transactions: plugin_transactions::PluginTransactionState::default(),
        })
    }
    pub fn get_project(&self) -> Result<Project> {
        Ok(self.store.get_project()?)
    }
    pub fn get_project_setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self.store.get_project_setting(key)?)
    }
    pub fn set_project_setting(&mut self, key: &str, value: &str) -> Result<()> {
        Ok(self.store.set_project_setting(key, value)?)
    }
    pub fn update_project_publication_details(
        &mut self,
        title: &str,
        author: &str,
        genre: &str,
    ) -> Result<()> {
        Ok(self
            .store
            .update_project_publication_details(title, author, genre)?)
    }
    pub fn set_project_book_type(&mut self, book_type: BookType) -> Result<()> {
        Ok(self.store.set_project_book_type(book_type)?)
    }
    pub fn open_project(path: impl AsRef<Path>) -> Result<Self> {
        let store = ProjectStore::open(path)?;
        let mut recovery_notice =
            recover_compile_file_set(store.project_root(), store.get_project()?.id)?;
        if let Some(backup) = store.pre_upgrade_backup_path() {
            let upgrade_notice = format!(
                "Project schema was upgraded after creating and verifying a pre-upgrade backup at {}",
                backup.display()
            );
            recovery_notice = Some(match recovery_notice {
                Some(existing) => format!("{upgrade_notice}; {existing}"),
                None => upgrade_notice,
            });
        }
        Ok(Self {
            store,
            compile_recovery_notice: RefCell::new(recovery_notice),
            scene_merge: scene_merge::SceneMergeHistory::default(),
            plugin_transactions: plugin_transactions::PluginTransactionState::default(),
        })
    }

    pub fn compile_recovery_notice(&self) -> Option<String> {
        self.compile_recovery_notice.borrow().clone()
    }

    /// Recheck the durable compile-output journal after the author resolves a
    /// reported conflict in the preserved target or recovery files.
    pub fn retry_compile_publication_recovery(&self) -> Result<Option<String>> {
        let notice = recover_compile_file_set(self.store.project_root(), self.get_project()?.id)?;
        *self.compile_recovery_notice.borrow_mut() = notice.clone();
        Ok(notice)
    }
}
