//! Managed publication-profile configuration and compile-run records.

use super::{
    AppError, CompileBuildResult, CompileRunRecord, Result, WriterApp, compile_source_map_bytes,
    create_project_file_new, publish_compile_file_set, recover_compile_file_set,
    reject_project_symlink_components, validate_compile_configuration_name,
    validate_managed_compile_output, write_project_file_atomically,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
struct ManagedCompileManifest {
    version: u16,
    configurations: std::collections::BTreeMap<String, Vec<ManagedCompileArtifact>>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ManagedCompileArtifact {
    path: String,
    sha256: String,
}

use story_core::AssemblyId;

impl WriterApp {
    fn compile_configurations_dir(&self) -> PathBuf {
        self.store
            .project_root()
            .join(".writers-ide/compile-configurations")
    }

    fn compile_manifest_path(&self) -> PathBuf {
        self.store
            .project_root()
            .join(".writers-ide/compile-artifacts.json")
    }

    pub fn list_compile_configurations(&self) -> Result<Vec<String>> {
        let directory = self.compile_configurations_dir();
        reject_project_symlink_components(
            self.store.project_root(),
            ".writers-ide/compile-configurations",
        )?;
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(AppError::Domain(format!(
                    "read compile configurations: {error}"
                )));
            }
        };
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| {
                AppError::Domain(format!("read compile configuration entry: {error}"))
            })?;
            if entry.file_type().is_ok_and(|kind| kind.is_file())
                && entry.path().extension().is_some_and(|ext| ext == "toml")
                && let Some(name) = entry.path().file_stem().and_then(|name| name.to_str())
            {
                validate_compile_configuration_name(name)?;
                names.push(name.to_owned());
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn create_compile_configuration(
        &self,
        name: &str,
        recipe: &story_document::EditionRecipe,
    ) -> Result<PathBuf> {
        validate_compile_configuration_name(name)?;
        recipe.validate().map_err(AppError::Domain)?;
        validate_managed_compile_output(name, &recipe.output)?;
        let directory = self.compile_configurations_dir();
        reject_project_symlink_components(
            self.store.project_root(),
            &format!(".writers-ide/compile-configurations/{name}.toml"),
        )?;
        fs::create_dir_all(&directory).map_err(|error| {
            AppError::Domain(format!("create compile configuration directory: {error}"))
        })?;
        let path = directory.join(format!("{name}.toml"));
        let bytes = recipe.to_toml().map_err(AppError::Domain)?;
        create_project_file_new(&path, bytes.as_bytes())?;
        Ok(path)
    }

    pub fn get_compile_configuration(&self, name: &str) -> Result<story_document::EditionRecipe> {
        validate_compile_configuration_name(name)?;
        let path = self
            .compile_configurations_dir()
            .join(format!("{name}.toml"));
        reject_project_symlink_components(
            self.store.project_root(),
            &format!(".writers-ide/compile-configurations/{name}.toml"),
        )?;
        let source = fs::read_to_string(&path).map_err(|error| {
            AppError::Domain(format!("read compile configuration '{name}': {error}"))
        })?;
        story_document::EditionRecipe::from_toml(&source).map_err(AppError::Domain)
    }

    /// Replace an existing named publication profile atomically after full
    /// validation. The profile name remains the filename identity; changing
    /// it requires creating a separate profile explicitly.
    pub fn update_compile_configuration(
        &self,
        name: &str,
        recipe: &story_document::EditionRecipe,
    ) -> Result<PathBuf> {
        validate_compile_configuration_name(name)?;
        recipe.validate().map_err(AppError::Domain)?;
        validate_managed_compile_output(name, &recipe.output)?;
        let path = self
            .compile_configurations_dir()
            .join(format!("{name}.toml"));
        reject_project_symlink_components(
            self.store.project_root(),
            &format!(".writers-ide/compile-configurations/{name}.toml"),
        )?;
        let existing = fs::read_to_string(&path).map_err(|error| {
            AppError::Domain(format!("read compile configuration '{name}': {error}"))
        })?;
        let existing =
            story_document::EditionRecipe::from_toml(&existing).map_err(AppError::Domain)?;
        if existing.name != recipe.name {
            return Err(AppError::Domain(
                "publication profile identity cannot be changed while editing it".into(),
            ));
        }
        let bytes = recipe.to_toml().map_err(AppError::Domain)?;
        write_project_file_atomically(&path, bytes.as_bytes())?;
        Ok(path)
    }

    pub fn create_builtin_compile_configuration(
        &self,
        name: &str,
        preset: &str,
    ) -> Result<PathBuf> {
        let (format, design) = match preset {
            "submission" => (
                story_document::CompileFormat::Docx,
                story_document::BookDesign::Manuscript,
            ),
            "ebook" => (
                story_document::CompileFormat::Epub,
                story_document::BookDesign::TradePaperback,
            ),
            "paperback" => (
                story_document::CompileFormat::Pdf,
                story_document::BookDesign::TradePaperback,
            ),
            "proof" => (
                story_document::CompileFormat::Pdf,
                story_document::BookDesign::Manuscript,
            ),
            "plain" => (
                story_document::CompileFormat::PlainText,
                story_document::BookDesign::Manuscript,
            ),
            "markdown" => (
                story_document::CompileFormat::Markdown,
                story_document::BookDesign::Manuscript,
            ),
            "odt" => (
                story_document::CompileFormat::Odt,
                story_document::BookDesign::Manuscript,
            ),
            "rtf" => (
                story_document::CompileFormat::Rtf,
                story_document::BookDesign::Manuscript,
            ),
            "azw3" => (
                story_document::CompileFormat::Azw3,
                story_document::BookDesign::TradePaperback,
            ),
            "mobi" => (
                story_document::CompileFormat::Mobi,
                story_document::BookDesign::TradePaperback,
            ),
            _ => {
                return Err(AppError::Domain(
                    "preset must be submission, ebook, paperback, proof, plain, markdown, odt, rtf, azw3, or mobi".into(),
                ));
            }
        };
        let recipe = story_document::EditionRecipe {
            version: 1,
            name: name.replace('-', " "),
            format,
            assembly_id: None,
            output: format!("exports/compile/{name}/manuscript.{}", format.extension()),
            metadata_title: None,
            metadata_author: None,
            cover_image: None,
            design,
            expand_transclusions: false,
            spellcheck: false,
            language: None,
            dictionary: None,
            spelling_engine: story_document::SpellcheckEngine::default(),
            diagnostics: story_document::DiagnosticPolicy::default(),
            presentation: story_document::CompilePresentation::default(),
        };
        self.create_compile_configuration(name, &recipe)
    }

    pub fn compile_configuration(
        &self,
        name: &str,
        overwrite_managed_output: bool,
    ) -> Result<CompileBuildResult> {
        self.compile_configuration_with_diagnostic_overrides(
            name,
            overwrite_managed_output,
            &story_document::DiagnosticOverrides::default(),
        )
    }

    pub fn compile_configuration_with_diagnostic_overrides(
        &self,
        name: &str,
        overwrite_managed_output: bool,
        overrides: &story_document::DiagnosticOverrides,
    ) -> Result<CompileBuildResult> {
        use std::time::Instant;
        let timer = Instant::now();
        let result = self.compile_configuration_inner(name, overwrite_managed_output, overrides);
        let elapsed_millis = timer.elapsed().as_millis();
        let created_unix_millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let configured_format = self
            .compile_configurations_dir()
            .join(format!("{name}.toml"));
        let configured_format = fs::read_to_string(configured_format)
            .ok()
            .and_then(|source| story_document::EditionRecipe::from_toml(&source).ok())
            .map(|recipe| recipe.format.extension().to_ascii_uppercase());
        let (succeeded, outputs, warnings, error, format, diagnostics) = match &result {
            Ok(build) => (
                build.status == "success",
                build.outputs.clone(),
                build.warnings.clone(),
                (build.status != "success")
                    .then(|| "configured diagnostics promoted findings to errors".into()),
                Some(build.format.clone()),
                build.diagnostics.clone(),
            ),
            Err(error) => (
                false,
                Vec::new(),
                Vec::new(),
                Some(error.to_string()),
                configured_format,
                Vec::new(),
            ),
        };
        let record = CompileRunRecord {
            version: 6,
            run_id: uuid::Uuid::new_v4().to_string(),
            configuration: name.to_owned(),
            format,
            succeeded,
            created_unix_millis,
            elapsed_millis,
            outputs,
            warnings,
            diagnostics,
            error: error.clone(),
            source_fingerprint: self.compile_source_fingerprint().ok(),
            stale: false,
        };
        let log_relative = self.persist_compile_run_record(&record)?;
        match result {
            Ok(mut build) => {
                build.elapsed_millis = elapsed_millis;
                build.log_path = log_relative;
                Ok(build)
            }
            Err(error) => Err(error),
        }
    }

    fn compile_configuration_inner(
        &self,
        name: &str,
        overwrite_managed_output: bool,
        overrides: &story_document::DiagnosticOverrides,
    ) -> Result<CompileBuildResult> {
        validate_compile_configuration_name(name)?;
        let recipe_path = self
            .compile_configurations_dir()
            .join(format!("{name}.toml"));
        reject_project_symlink_components(
            self.store.project_root(),
            &format!(".writers-ide/compile-configurations/{name}.toml"),
        )?;
        let source = fs::read_to_string(&recipe_path).map_err(|error| {
            AppError::Domain(format!("read compile configuration '{name}': {error}"))
        })?;
        let mut recipe =
            story_document::EditionRecipe::from_toml(&source).map_err(AppError::Domain)?;
        recipe.diagnostics.apply_overrides(overrides);
        validate_managed_compile_output(name, &recipe.output)?;
        let mut manifest = self.load_managed_compile_manifest()?;
        let output = recipe.output.clone();
        let mut output_paths = vec![output.clone()];
        output_paths.push(format!("{output}.source-map.json"));
        let artifact = self.compile_artifact_for_edition(&recipe)?;
        let mut diagnostics = if let Some(assembly_id) = recipe.assembly_id.as_deref() {
            let assembly =
                AssemblyId(uuid::Uuid::parse_str(assembly_id).map_err(|error| {
                    AppError::Domain(format!("invalid assembly UUID: {error}"))
                })?);
            let ir = self.compile_assembly_ir(assembly)?;
            self.compile_diagnostics_for_ir(&ir, &recipe.diagnostics)?
        } else {
            self.compile_diagnostics_with_policy(&recipe.diagnostics)?
        };
        diagnostics.extend(artifact.diagnostics.iter().cloned());
        for diagnostic in &mut diagnostics {
            diagnostic.effective_level = Some(recipe.diagnostics.effective_level(diagnostic));
        }
        diagnostics.retain(|diagnostic| {
            diagnostic.effective_level != Some(story_document::DiagnosticLevel::Off)
        });
        let warnings = diagnostics
            .iter()
            .filter(|diagnostic| {
                matches!(
                    diagnostic.effective_level,
                    Some(
                        story_document::DiagnosticLevel::Information
                            | story_document::DiagnosticLevel::Warning
                    )
                )
            })
            .map(|diagnostic| format!("{}: {}", diagnostic.code, diagnostic.message))
            .collect::<Vec<_>>();
        if diagnostics.iter().any(|diagnostic| {
            diagnostic.effective_level == Some(story_document::DiagnosticLevel::Error)
                && !diagnostic.suppressed
        }) {
            return Ok(CompileBuildResult {
                configuration: name.to_owned(),
                format: recipe.format.extension().to_ascii_uppercase(),
                status: "failed".into(),
                outputs: Vec::new(),
                elapsed_millis: 0,
                warnings,
                diagnostics,
                log_path: String::new(),
            });
        }
        for auxiliary in &artifact.auxiliary_files {
            let extension = Path::new(&auxiliary.name)
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or("log");
            output_paths.push(
                Path::new(&output)
                    .with_extension(extension)
                    .to_string_lossy()
                    .into(),
            );
        }
        output_paths.sort();
        output_paths.dedup();
        let previously_managed = manifest.configurations.get(name);
        for relative in &output_paths {
            let path = self.store.project_root().join(relative);
            reject_project_symlink_components(self.store.project_root(), relative)?;
            if path.exists()
                && !overwrite_managed_output
                && !previously_managed
                    .is_some_and(|items| items.iter().any(|item| item.path == *relative))
            {
                return Err(AppError::Domain(format!(
                    "compile output already exists and is not managed by this configuration: {relative}; use explicit overwrite after review"
                )));
            }
            if path.exists()
                && !overwrite_managed_output
                && let Some(managed) = previously_managed
                    .and_then(|items| items.iter().find(|item| item.path == *relative))
            {
                let current_hash = format!(
                    "{:x}",
                    Sha256::digest(fs::read(&path).map_err(|error| AppError::Domain(format!(
                        "read managed Compile output: {error}"
                    )),)?)
                );
                if current_hash != managed.sha256 {
                    return Err(AppError::Domain(format!(
                        "managed Compile output was modified outside Writer's IDE: {relative}; use Rebuild only after reviewing the changed file"
                    )));
                }
            }
        }
        let destination = self.store.project_root().join(&output);
        let mut generated = std::collections::BTreeMap::new();
        generated.insert(output.clone(), artifact.bytes.clone());
        generated.insert(
            format!("{output}.source-map.json"),
            compile_source_map_bytes(&destination, recipe.format, &artifact.source_map)?,
        );
        for auxiliary in &artifact.auxiliary_files {
            let extension = Path::new(&auxiliary.name)
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or("log");
            let auxiliary_path = Path::new(&output)
                .with_extension(extension)
                .to_string_lossy()
                .into_owned();
            generated.insert(auxiliary_path, auxiliary.bytes.clone());
        }
        manifest.version = 1;
        let managed_files = output_paths
            .iter()
            .map(|path| {
                let bytes = generated.get(path).ok_or_else(|| {
                    AppError::Domain(format!("Compile artifact set is missing {path}"))
                })?;
                Ok(ManagedCompileArtifact {
                    path: path.clone(),
                    sha256: format!("{:x}", Sha256::digest(bytes)),
                })
            })
            .collect::<Result<Vec<_>>>()?;
        manifest
            .configurations
            .insert(name.to_owned(), managed_files);
        let mut complete_file_set = generated;
        complete_file_set.insert(
            ".writers-ide/compile-artifacts.json".into(),
            serde_json::to_vec_pretty(&manifest).map_err(|error| {
                AppError::Domain(format!("serialize compile manifest: {error}"))
            })?,
        );
        let publish_files = complete_file_set
            .into_iter()
            .map(|(relative, bytes)| {
                reject_project_symlink_components(self.store.project_root(), &relative)?;
                Ok((self.store.project_root().join(relative), bytes))
            })
            .collect::<Result<Vec<_>>>()?;
        let project = self.get_project()?;
        let project_root = self
            .store
            .project_root()
            .canonicalize()
            .map_err(|error| AppError::Domain(format!("resolve project root: {error}")))?;
        if let Some(notice) = recover_compile_file_set(&project_root, project.id)? {
            *self.compile_recovery_notice.borrow_mut() = Some(notice.clone());
            return Err(AppError::Domain(notice));
        }
        *self.compile_recovery_notice.borrow_mut() = None;
        publish_compile_file_set(&project_root, project.id, &publish_files)?;
        Ok(CompileBuildResult {
            configuration: name.to_owned(),
            format: recipe.format.extension().to_ascii_uppercase(),
            status: "success".into(),
            outputs: output_paths,
            elapsed_millis: 0,
            warnings,
            diagnostics,
            log_path: String::new(),
        })
    }

    pub fn list_compile_results(&self) -> Result<Vec<CompileRunRecord>> {
        let directory = self
            .store
            .project_root()
            .join(".writers-ide/compile-results");
        reject_project_symlink_components(
            self.store.project_root(),
            ".writers-ide/compile-results",
        )?;
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(AppError::Domain(format!("read Compile results: {error}"))),
        };
        let mut records = Vec::new();
        let current_fingerprint = self.compile_source_fingerprint().ok();
        for entry in entries {
            let entry = entry
                .map_err(|error| AppError::Domain(format!("read Compile result entry: {error}")))?;
            if entry.file_type().is_ok_and(|kind| kind.is_file())
                && entry
                    .path()
                    .extension()
                    .is_some_and(|extension| extension == "json")
            {
                let mut record: CompileRunRecord =
                    serde_json::from_slice(&fs::read(entry.path()).map_err(|error| {
                        AppError::Domain(format!("read Compile result file: {error}"))
                    })?)
                    .map_err(|error| {
                        AppError::Domain(format!("invalid Compile result file: {error}"))
                    })?;
                if !matches!(record.version, 1..=6) {
                    return Err(AppError::Domain(format!(
                        "unsupported Compile result version {}",
                        record.version
                    )));
                }
                record.stale =
                    record.source_fingerprint.as_deref() != current_fingerprint.as_deref();
                records.push(record);
            }
        }
        records.sort_by_key(|record| record.created_unix_millis);
        records.reverse();
        Ok(records)
    }

    pub(super) fn persist_compile_run_record(&self, record: &CompileRunRecord) -> Result<String> {
        let log_relative = format!(
            ".writers-ide/compile-results/{}-{}.json",
            record.created_unix_millis,
            uuid::Uuid::new_v4()
        );
        reject_project_symlink_components(self.store.project_root(), &log_relative)?;
        let log_path = self.store.project_root().join(&log_relative);
        let log_bytes = serde_json::to_vec_pretty(record)
            .map_err(|error| AppError::Domain(format!("serialize Compile result: {error}")))?;
        create_project_file_new(&log_path, &log_bytes)?;
        Ok(log_relative)
    }

    pub fn clean_compile_configuration(&self, name: &str) -> Result<Vec<String>> {
        validate_compile_configuration_name(name)?;
        let mut manifest = self.load_managed_compile_manifest()?;
        let Some(outputs) = manifest.configurations.remove(name) else {
            return Ok(Vec::new());
        };
        for artifact in &outputs {
            validate_managed_compile_output(name, &artifact.path)?;
            reject_project_symlink_components(self.store.project_root(), &artifact.path)?;
            let path = self.store.project_root().join(&artifact.path);
            match fs::symlink_metadata(&path) {
                Ok(metadata) if metadata.is_file() => {
                    let current_hash = format!(
                        "{:x}",
                        Sha256::digest(fs::read(&path).map_err(|error| {
                            AppError::Domain(format!(
                                "read managed compile output {}: {error}",
                                artifact.path
                            ))
                        })?)
                    );
                    if current_hash != artifact.sha256 {
                        return Err(AppError::Domain(format!(
                            "refusing to clean modified Compile output: {}",
                            artifact.path
                        )));
                    }
                }
                Ok(_) => {
                    return Err(AppError::Domain(format!(
                        "refusing to clean non-file compile output: {}",
                        artifact.path
                    )));
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(AppError::Domain(format!(
                        "inspect managed compile output {}: {error}",
                        artifact.path
                    )));
                }
            }
        }
        for artifact in &outputs {
            let path = self.store.project_root().join(&artifact.path);
            match fs::symlink_metadata(&path) {
                Ok(_) => fs::remove_file(&path).map_err(|error| {
                    AppError::Domain(format!(
                        "remove managed compile output {}: {error}",
                        artifact.path
                    ))
                })?,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(AppError::Domain(format!(
                        "inspect managed compile output {}: {error}",
                        artifact.path
                    )));
                }
            }
        }
        write_project_file_atomically(
            &self.compile_manifest_path(),
            &serde_json::to_vec_pretty(&manifest).map_err(|error| {
                AppError::Domain(format!("serialize compile manifest: {error}"))
            })?,
        )?;
        Ok(outputs.into_iter().map(|artifact| artifact.path).collect())
    }

    fn load_managed_compile_manifest(&self) -> Result<ManagedCompileManifest> {
        reject_project_symlink_components(
            self.store.project_root(),
            ".writers-ide/compile-artifacts.json",
        )?;
        match fs::read(self.compile_manifest_path()) {
            Ok(bytes) => {
                let manifest: ManagedCompileManifest =
                    serde_json::from_slice(&bytes).map_err(|error| {
                        AppError::Domain(format!("invalid compile manifest: {error}"))
                    })?;
                if manifest.version != 1 {
                    return Err(AppError::Domain(format!(
                        "unsupported compile manifest version {}",
                        manifest.version
                    )));
                }
                for (name, paths) in &manifest.configurations {
                    validate_compile_configuration_name(name)?;
                    for artifact in paths {
                        validate_managed_compile_output(name, &artifact.path)?;
                    }
                }
                Ok(manifest)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Ok(ManagedCompileManifest {
                    version: 1,
                    configurations: Default::default(),
                })
            }
            Err(error) => Err(AppError::Domain(format!("read compile manifest: {error}"))),
        }
    }
}
