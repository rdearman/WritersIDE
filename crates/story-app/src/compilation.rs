//! Compilation input preparation, artifact generation and output publication.

use super::{
    AppError, CompileRunRecord, Result, WriterApp, publish_compile_file_set,
    recover_compile_file_set, reject_absolute_symlink_components, validate_generated_unicode,
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use story_core::{AssemblyId, CustomFieldOwner, FieldValue};

impl WriterApp {
    pub fn processing_input(&self) -> Result<story_pipeline::PipelineInput> {
        self.processing_input_mode(false)
    }
    pub fn processing_input_with_transclusions(&self) -> Result<story_pipeline::PipelineInput> {
        self.processing_input_mode(true)
    }
    fn book_compile_metadata(
        &self,
        title: Option<String>,
        author: Option<String>,
        cover_image: Option<String>,
    ) -> Result<story_document::CompileMetadata> {
        let project = self.get_project()?;
        let custom_fields = self
            .store
            .custom_field_values_for_owner(CustomFieldOwner::Book(project.id))?
            .into_iter()
            .filter_map(|(definition, value)| {
                value.map(|value| {
                    let rendered = match value {
                        FieldValue::Text(value)
                        | FieldValue::Decimal(value)
                        | FieldValue::DateTime(value)
                        | FieldValue::Enum(value)
                        | FieldValue::EntityRef(value) => value,
                        FieldValue::Integer(value) => value.to_string(),
                        FieldValue::Boolean(value) => value.to_string(),
                        FieldValue::EntityRefs(values) => values.join(", "),
                    };
                    (definition.name.to_ascii_lowercase(), rendered)
                })
            })
            .collect::<BTreeMap<_, _>>();
        Ok(story_document::CompileMetadata {
            title,
            author,
            genre: Some(project.genre),
            cover_image,
            custom_fields,
        })
    }

    /// Render the current manuscript snapshot through the shared Compile IR.
    /// Non-Markdown formats require a local Pandoc installation; PDF also
    /// requires LuaLaTeX. No network access or source-file mutation occurs.
    pub fn compile_artifact(
        &self,
        format: story_document::CompileFormat,
        expand_transclusions: bool,
    ) -> Result<story_document::CompileArtifact> {
        self.compile_artifact_with_design(
            format,
            expand_transclusions,
            story_document::BookDesign::default(),
        )
    }
    pub fn compile_artifact_with_design(
        &self,
        format: story_document::CompileFormat,
        expand_transclusions: bool,
        design: story_document::BookDesign,
    ) -> Result<story_document::CompileArtifact> {
        self.compile_artifact_with_profile(format, expand_transclusions, design.profile())
    }
    pub fn compile_artifact_with_profile(
        &self,
        format: story_document::CompileFormat,
        expand_transclusions: bool,
        design: story_document::BookDesignProfile,
    ) -> Result<story_document::CompileArtifact> {
        let metadata = self.book_compile_metadata(None, None, None)?;
        self.compile_artifact_with_profile_and_metadata(
            format,
            expand_transclusions,
            design,
            &metadata,
        )
    }

    pub fn compile_artifact_with_profile_and_metadata(
        &self,
        format: story_document::CompileFormat,
        expand_transclusions: bool,
        design: story_document::BookDesignProfile,
        metadata: &story_document::CompileMetadata,
    ) -> Result<story_document::CompileArtifact> {
        let input = self.processing_input_mode(expand_transclusions)?;
        let ir = story_pipeline::compile_ir(&input);
        self.compile_artifact_from_ir(format, ir, design, metadata)
    }

    /// Compile a temporary publication projection containing only the
    /// requested manuscript documents. Source buffers and project ordering
    /// remain untouched. Document IDs are stable Scene or Content Unit IDs.
    pub fn compile_artifact_for_source_ids(
        &self,
        format: story_document::CompileFormat,
        expand_transclusions: bool,
        design: story_document::BookDesignProfile,
        source_ids: &std::collections::BTreeSet<String>,
    ) -> Result<story_document::CompileArtifact> {
        if source_ids.is_empty() {
            return Err(AppError::Domain(
                "the selected print scope contains no manuscript documents".into(),
            ));
        }
        let input = self.processing_input_mode(expand_transclusions)?;
        let mut ir = story_pipeline::compile_ir(&input);
        ir.units.retain(|unit| source_ids.contains(&unit.id));
        if ir.units.is_empty() {
            return Err(AppError::Domain(
                "none of the selected documents are included in the manuscript".into(),
            ));
        }
        let groups_by_id = ir
            .groups
            .iter()
            .map(|group| (group.id.as_str(), group.parent_id.as_deref()))
            .collect::<std::collections::BTreeMap<_, _>>();
        let mut retained_groups = std::collections::BTreeSet::new();
        for unit in &ir.units {
            let mut parent = unit.parent_id.as_deref();
            while let Some(id) = parent {
                if !retained_groups.insert(id.to_owned()) {
                    break;
                }
                parent = groups_by_id.get(id).copied().flatten();
            }
        }
        ir.groups
            .retain(|group| retained_groups.contains(&group.id));
        let retained_scene_ids = ir
            .units
            .iter()
            .filter(|unit| unit.kind == story_document::ContentUnitKind::Scene)
            .map(|unit| unit.id.clone())
            .collect::<std::collections::BTreeSet<_>>();
        ir.index_entries
            .retain(|entry| retained_scene_ids.contains(&entry.scene_id));
        ir.cross_references
            .retain(|reference| retained_scene_ids.contains(&reference.source_scene_id));
        let metadata = self.book_compile_metadata(None, None, None)?;
        self.compile_artifact_from_ir(format, ir, design, &metadata)
    }

    /// Compile a captured editor selection without inserting it into a
    /// manuscript buffer. The captured source remains an ephemeral render
    /// segment and no project record or document is created.
    pub fn compile_artifact_from_selection(
        &self,
        format: story_document::CompileFormat,
        source_id: &str,
        title: &str,
        selected_source: &str,
        design: story_document::BookDesignProfile,
    ) -> Result<story_document::CompileArtifact> {
        if selected_source.trim().is_empty() {
            return Err(AppError::Domain(
                "select manuscript text before printing the selection".into(),
            ));
        }
        let project = self.get_project()?;
        let mut ir = story_document::CompileIr::new(project.title);
        ir.push(story_document::CompileUnit {
            id: format!("print-selection:{source_id}"),
            parent_id: None,
            kind: story_document::ContentUnitKind::Scene,
            title: title.to_owned(),
            language_code: Some(project.language_code),
            segments: vec![story_document::CompileSegment::new(
                source_id.to_owned(),
                selected_source,
            )],
        });
        let metadata = self.book_compile_metadata(None, None, None)?;
        self.compile_artifact_from_ir(format, ir, design, &metadata)
    }

    /// Render a caller-built, ephemeral Compile IR through canonical project
    /// metadata and the same renderer as full-manuscript publication.
    pub fn compile_artifact_from_ir(
        &self,
        format: story_document::CompileFormat,
        ir: story_document::CompileIr,
        design: story_document::BookDesignProfile,
        metadata: &story_document::CompileMetadata,
    ) -> Result<story_document::CompileArtifact> {
        let mut canonical_metadata = self.book_compile_metadata(
            metadata.title.clone(),
            metadata.author.clone(),
            metadata.cover_image.clone(),
        )?;
        canonical_metadata
            .custom_fields
            .extend(metadata.custom_fields.clone());
        let renderer = story_document::PandocRenderer::default();
        let mut artifact = renderer
            .render_with_profile_and_metadata(
                &ir,
                format,
                Some(self.store.project_root()),
                &design,
                &canonical_metadata,
            )
            .map_err(AppError::Domain)?;
        validate_generated_unicode(&mut artifact, ir.language_code.as_deref())?;
        Ok(artifact)
    }

    /// Render a one-off Compile request and persist a result if rendering
    /// fails before an artifact exists. Successful publication is recorded by
    /// `publish_compile_artifact_with_sidecars`.
    pub fn compile_artifact_recording_failure(
        &self,
        format: story_document::CompileFormat,
        expand_transclusions: bool,
        design: story_document::BookDesignProfile,
    ) -> Result<story_document::CompileArtifact> {
        self.render_artifact_recording_failure("One-off Compile", format, || {
            self.compile_artifact_with_profile(format, expand_transclusions, design)
        })
    }

    /// Render an edition recipe and persist a result if validation or rendering
    /// fails before an artifact exists. Publication is recorded separately.
    pub fn compile_edition_artifact_recording_failure(
        &self,
        recipe: &story_document::EditionRecipe,
    ) -> Result<story_document::CompileArtifact> {
        self.render_artifact_recording_failure(&recipe.name, recipe.format, || {
            self.compile_artifact_for_edition(recipe)
        })
    }

    pub(super) fn render_artifact_recording_failure<F>(
        &self,
        configuration: &str,
        format: story_document::CompileFormat,
        render: F,
    ) -> Result<story_document::CompileArtifact>
    where
        F: FnOnce() -> Result<story_document::CompileArtifact>,
    {
        use std::time::Instant;

        let timer = Instant::now();
        let result = render();
        if let Err(error) = &result {
            let diagnostics = self.compile_diagnostics().unwrap_or_default();
            let warnings = diagnostics
                .iter()
                .filter(|diagnostic| {
                    diagnostic.severity != story_document::DiagnosticSeverity::Error
                })
                .map(|diagnostic| format!("{}: {}", diagnostic.code, diagnostic.message))
                .collect();
            let record = CompileRunRecord {
                version: 6,
                run_id: uuid::Uuid::new_v4().to_string(),
                configuration: configuration.to_owned(),
                format: Some(format.extension().to_ascii_uppercase()),
                succeeded: false,
                created_unix_millis: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis(),
                elapsed_millis: timer.elapsed().as_millis(),
                outputs: Vec::new(),
                warnings,
                diagnostics,
                error: Some(error.to_string()),
                source_fingerprint: self.compile_source_fingerprint().ok(),
                stale: false,
            };
            self.persist_compile_run_record(&record)?;
        }
        result
    }

    pub fn compile_artifact_for_assembly(
        &self,
        assembly: AssemblyId,
        format: story_document::CompileFormat,
        design: story_document::BookDesignProfile,
    ) -> Result<story_document::CompileArtifact> {
        let metadata = self.book_compile_metadata(None, None, None)?;
        self.compile_artifact_for_assembly_with_metadata(assembly, format, design, &metadata)
    }

    pub fn compile_artifact_for_assembly_with_metadata(
        &self,
        assembly: AssemblyId,
        format: story_document::CompileFormat,
        design: story_document::BookDesignProfile,
        metadata: &story_document::CompileMetadata,
    ) -> Result<story_document::CompileArtifact> {
        let mut canonical_metadata = self.book_compile_metadata(
            metadata.title.clone(),
            metadata.author.clone(),
            metadata.cover_image.clone(),
        )?;
        canonical_metadata
            .custom_fields
            .extend(metadata.custom_fields.clone());
        let ir = self.compile_assembly_ir(assembly)?;
        let renderer = story_document::PandocRenderer::default();
        let mut artifact = renderer
            .render_with_profile_and_metadata(
                &ir,
                format,
                Some(self.store.project_root()),
                &design,
                &canonical_metadata,
            )
            .map_err(AppError::Domain)?;
        validate_generated_unicode(&mut artifact, ir.language_code.as_deref())?;
        Ok(artifact)
    }

    /// Render a complete project-local edition recipe through the same path
    /// used by managed builds and the CLI.
    pub fn compile_artifact_for_edition(
        &self,
        recipe: &story_document::EditionRecipe,
    ) -> Result<story_document::CompileArtifact> {
        recipe.validate().map_err(AppError::Domain)?;
        let metadata = self.book_compile_metadata(
            recipe.metadata_title.clone(),
            recipe.metadata_author.clone(),
            recipe.cover_image.clone(),
        )?;
        let design = recipe.design.profile();
        let mut ir = if let Some(assembly) = recipe.assembly_id.as_deref() {
            let assembly =
                AssemblyId(uuid::Uuid::parse_str(assembly).map_err(|error| {
                    AppError::Domain(format!("invalid assembly UUID: {error}"))
                })?);
            self.compile_assembly_ir(assembly)?
        } else {
            story_pipeline::compile_ir(&self.processing_input_mode_with_publication_overrides(
                recipe.expand_transclusions,
                &recipe.presentation.item_inclusion_overrides,
            )?)
        };
        if recipe.assembly_id.is_some() {
            // Assembly membership remains the source of inclusion. A profile
            // may conditionally omit an assembled document, but cannot add a
            // document that is outside the selected assembly.
            let parents = ir
                .groups
                .iter()
                .map(|group| (group.id.as_str(), group.parent_id.as_deref()))
                .collect::<std::collections::BTreeMap<_, _>>();
            ir.units.retain(|unit| {
                if let Some(included) = recipe
                    .presentation
                    .item_inclusion_overrides
                    .get(&format!("unit:{}", unit.id))
                {
                    return *included;
                }
                let mut parent = unit.parent_id.as_deref();
                let mut visited = std::collections::BTreeSet::new();
                while let Some(id) = parent {
                    if !visited.insert(id) {
                        break;
                    }
                    if let Some(included) = recipe
                        .presentation
                        .item_inclusion_overrides
                        .get(&format!("group:{id}"))
                    {
                        return *included;
                    }
                    parent = parents.get(id).copied().flatten();
                }
                true
            });
        }
        ir.presentation = recipe.presentation.clone();
        let mut artifact = story_document::PandocRenderer::default()
            .render_with_profile_and_metadata(
                &ir,
                recipe.format,
                Some(self.store.project_root()),
                &design,
                &metadata,
            )
            .map_err(AppError::Domain)?;
        validate_generated_unicode(&mut artifact, ir.language_code.as_deref())?;
        Ok(artifact)
    }

    /// Publish a one-off Compile result without touching canonical project files.
    /// Replacement is refused unless the caller makes it explicit.
    pub fn publish_compile_artifact(
        &self,
        destination: impl AsRef<Path>,
        artifact: &story_document::CompileArtifact,
        overwrite: bool,
    ) -> Result<Vec<PathBuf>> {
        self.publish_compile_artifact_with_sidecars(destination, artifact, overwrite, &[])
    }

    /// Publish a Compile artifact and additional named sidecars as one staged
    /// file set. Sidecar names are restricted to filenames beside the artifact.
    pub fn publish_compile_artifact_with_sidecars(
        &self,
        destination: impl AsRef<Path>,
        artifact: &story_document::CompileArtifact,
        overwrite: bool,
        sidecars: &[(String, Vec<u8>)],
    ) -> Result<Vec<PathBuf>> {
        use std::time::Instant;
        let timer = Instant::now();
        let result = self.publish_compile_artifact_with_sidecars_inner(
            destination,
            artifact,
            overwrite,
            sidecars,
        );
        let elapsed_millis = timer.elapsed().as_millis();
        let (succeeded, outputs, error) = match &result {
            Ok(paths) => (
                true,
                paths
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect(),
                None,
            ),
            Err(error) => (false, Vec::new(), Some(error.to_string())),
        };
        let mut diagnostics = self.compile_diagnostics().unwrap_or_default();
        diagnostics.extend(artifact.diagnostics.iter().cloned());
        let warnings = diagnostics
            .iter()
            .filter(|item| item.severity != story_document::DiagnosticSeverity::Error)
            .map(|item| format!("{}: {}", item.code, item.message))
            .collect();
        let record = CompileRunRecord {
            version: 6,
            run_id: uuid::Uuid::new_v4().to_string(),
            configuration: "One-off Compile".into(),
            format: Some(artifact.format.extension().to_ascii_uppercase()),
            succeeded,
            created_unix_millis: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis(),
            elapsed_millis,
            outputs,
            warnings,
            diagnostics,
            error,
            source_fingerprint: self.compile_source_fingerprint().ok(),
            stale: false,
        };
        self.persist_compile_run_record(&record)?;
        result
    }

    fn publish_compile_artifact_with_sidecars_inner(
        &self,
        destination: impl AsRef<Path>,
        artifact: &story_document::CompileArtifact,
        overwrite: bool,
        sidecars: &[(String, Vec<u8>)],
    ) -> Result<Vec<PathBuf>> {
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
        let destination = destination.as_ref();
        let destination = if destination.is_absolute() {
            destination.to_path_buf()
        } else {
            // `project_root` is already canonical and absolute. Joining the
            // output to the original user-supplied project path can leave a
            // relative destination when the CLI opened a relative path, which
            // then fails the absolute-path/symlink safety validation below.
            project_root.join(destination)
        };
        reject_absolute_symlink_components(&destination)?;
        let file_name = destination
            .file_name()
            .ok_or_else(|| AppError::Domain("Compile output path has no file name".into()))?;
        let parent = destination
            .parent()
            .ok_or_else(|| AppError::Domain("Compile output path has no parent".into()))?;
        fs::create_dir_all(parent).map_err(|error| {
            AppError::Domain(format!("create Compile output directory: {error}"))
        })?;
        let parent = parent.canonicalize().map_err(|error| {
            AppError::Domain(format!("resolve Compile output directory: {error}"))
        })?;
        let destination = parent.join(file_name);
        if fs::symlink_metadata(&destination)
            .is_ok_and(|metadata| metadata.file_type().is_symlink())
        {
            return Err(AppError::Domain(
                "refusing to replace a symlink with Compile output".into(),
            ));
        }
        let project_root = self
            .store
            .project_root()
            .canonicalize()
            .map_err(|error| AppError::Domain(format!("resolve project root: {error}")))?;
        if destination.starts_with(&project_root) {
            let relative = destination
                .strip_prefix(&project_root)
                .map_err(|error| AppError::Domain(error.to_string()))?;
            if relative.starts_with("manuscript")
                || relative.starts_with(".writers-ide")
                || relative == Path::new("project.toml")
                || relative == Path::new("story.db")
            {
                return Err(AppError::Domain(format!(
                    "Compile output cannot replace project source or metadata: {}",
                    destination.display()
                )));
            }
        }
        let mut files = vec![(destination.clone(), artifact.bytes.clone())];
        let source_map = PathBuf::from(format!("{}.source-map.json", destination.display()));
        let relative_label = destination
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        let source_map_bytes = serde_json::to_vec_pretty(&serde_json::json!({
            "schema_version": 1,
            "output": relative_label,
            "output_format": artifact.format,
            "offset_space": "compile-ir-markdown-utf8",
            "visual_layout_mapping": false,
            "entries": artifact.source_map,
        }))
        .map_err(|error| AppError::Domain(format!("serialize Compile source map: {error}")))?;
        files.push((source_map, source_map_bytes));
        for auxiliary in &artifact.auxiliary_files {
            let extension = Path::new(&auxiliary.name)
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or("log");
            files.push((
                destination.with_extension(extension),
                auxiliary.bytes.clone(),
            ));
        }
        for (name, bytes) in sidecars {
            let sidecar_name = Path::new(name);
            if sidecar_name.components().count() != 1
                || !matches!(
                    sidecar_name.components().next(),
                    Some(std::path::Component::Normal(_))
                )
            {
                return Err(AppError::Domain(format!(
                    "Compile sidecar must be a filename: {name}"
                )));
            }
            files.push((parent.join(sidecar_name), bytes.clone()));
        }
        let mut unique = std::collections::BTreeSet::new();
        for (path, _) in &files {
            if !unique.insert(path.clone()) {
                return Err(AppError::Domain(format!(
                    "Compile output set contains a path collision: {}",
                    path.display()
                )));
            }
            if !overwrite && path.exists() {
                return Err(AppError::Domain(format!(
                    "Compile output already exists: {}; pass --overwrite after review",
                    path.display()
                )));
            }
        }
        publish_compile_file_set(&project_root, project.id, &files)?;
        Ok(files.into_iter().map(|(path, _)| path).collect())
    }
}
