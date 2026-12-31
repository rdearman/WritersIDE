//! Dependency-aware, local processing of a manuscript snapshot.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use story_analysis::{
    CharacterChronologyStatus, CharacterOnScene, PlotlineOnScene, ProofreadingConfig,
    SceneAnalysisInput,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PipelineError {
    #[error("processing I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("processing cache: {0}")]
    Cache(#[from] serde_json::Error),
    #[error("invalid processing recipe: {0}")]
    Invalid(String),
}

#[derive(Clone, Debug)]
pub struct PipelineCharacter {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct PipelineScene {
    pub id: String,
    pub chapter_id: Option<String>,
    /// Scene parent for recursive outline placement. `chapter_id` remains the
    /// legacy structural-container parent field.
    pub parent_scene_id: Option<String>,
    pub position: Option<u32>,
    pub title: String,
    pub language_code: Option<String>,
    pub language_spans: Vec<story_document::CompileLanguageSpan>,
    pub text: String,
    /// Resolved inclusion text. This is a derived compilation view; `text` remains canonical.
    pub expanded_text: Option<String>,
    /// Ordered source documents used to build an inclusion-aware semantic IR.
    pub expanded_passages: Option<Vec<PipelinePassage>>,
    pub target_words: Option<u64>,
    pub word_count_policy: Option<story_core::WordCountPolicy>,
    pub characters: Vec<PipelineCharacter>,
    pub plotlines: Vec<String>,
    pub start: story_core::StoryTime,
    pub end: story_core::StoryTime,
    pub start_boundary: story_core::IntervalBoundary,
    pub end_boundary: story_core::IntervalBoundary,
}

#[derive(Clone, Debug)]
pub struct PipelineGroup {
    pub id: String,
    pub parent_id: Option<String>,
    /// Scene parent for structural containers placed beneath a Scene.
    pub parent_scene_id: Option<String>,
    pub position: u32,
    pub kind: story_document::StructuralKind,
    pub title: String,
}

#[derive(Clone, Debug)]
pub struct PipelineContentUnit {
    pub id: String,
    pub parent_id: Option<String>,
    pub parent_scene_id: Option<String>,
    pub kind: story_document::ContentUnitKind,
    pub title: String,
    pub language_code: Option<String>,
    pub text: String,
    /// Global manuscript inclusion state. Explicit publication assemblies may
    /// include excluded documents through their own item selection.
    pub included: bool,
}

#[derive(Clone, Debug)]
pub struct PipelineEvent {
    pub id: String,
    pub title: String,
    pub start: story_core::StoryTime,
    pub end: story_core::StoryTime,
    pub start_boundary: story_core::IntervalBoundary,
    pub end_boundary: story_core::IntervalBoundary,
}

#[derive(Clone, Debug)]
pub struct PipelineEventDependency {
    pub predecessor: String,
    pub successor: String,
    pub kind: String,
}

#[derive(Clone, Debug)]
pub struct PipelinePassage {
    pub source_entity_id: String,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct PipelineInput {
    pub title: String,
    pub author: Option<String>,
    pub language_code: Option<String>,
    pub target_words: Option<u64>,
    pub word_count_policy: story_core::WordCountPolicy,
    pub expand_transclusions: bool,
    /// Chronology checks are opt-in per book; story-time values remain part of
    /// the input even when this flag is false.
    pub chronology_enabled: bool,
    pub groups: Vec<PipelineGroup>,
    pub content_units: Vec<PipelineContentUnit>,
    /// Ordered in manuscript order; chronology remains on each scene independently.
    pub scenes: Vec<PipelineScene>,
    /// All non-deleted Scene IDs in the source project, including globally or
    /// profile-excluded Scenes, for accurate generated-reference diagnostics.
    pub known_scene_ids: Vec<String>,
    pub events: Vec<PipelineEvent>,
    pub event_dependencies: Vec<PipelineEventDependency>,
    pub index_entries: Vec<story_document::CompileIndexEntry>,
    pub cross_references: Vec<story_document::CompileCrossReference>,
    pub revision_summary: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
    Compile,
    WordCount,
    PlotlineAnalysis,
    CharacterAnalysis,
    Continuity,
    Proofread,
    Export,
    RevisionReport,
}

impl Stage {
    pub const ALL: [Self; 8] = [
        Self::Compile,
        Self::WordCount,
        Self::PlotlineAnalysis,
        Self::CharacterAnalysis,
        Self::Continuity,
        Self::Proofread,
        Self::Export,
        Self::RevisionReport,
    ];

    pub fn parse_name(name: &str) -> Option<Self> {
        match name {
            "compile" => Some(Self::Compile),
            "word-count" => Some(Self::WordCount),
            "plotline-analysis" => Some(Self::PlotlineAnalysis),
            "character-analysis" => Some(Self::CharacterAnalysis),
            "continuity" => Some(Self::Continuity),
            "proofread" => Some(Self::Proofread),
            "export" => Some(Self::Export),
            "revision-report" => Some(Self::RevisionReport),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Compile => "compile",
            Self::WordCount => "word-count",
            Self::PlotlineAnalysis => "plotline-analysis",
            Self::CharacterAnalysis => "character-analysis",
            Self::Continuity => "continuity",
            Self::Proofread => "proofread",
            Self::Export => "export",
            Self::RevisionReport => "revision-report",
        }
    }

    fn dependencies(self) -> &'static [Stage] {
        use Stage::*;
        match self {
            Compile => &[],
            WordCount | Export => &[Compile],
            PlotlineAnalysis | CharacterAnalysis | Continuity | RevisionReport => &[],
            Proofread => &[Compile],
        }
    }
}

/// Portable project-local selection of processing stages for repeatable automation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProcessingRecipe {
    pub version: u16,
    pub stages: Vec<Stage>,
    #[serde(default)]
    pub exports: Vec<ProcessingExport>,
    #[serde(default)]
    pub expand_transclusions: bool,
    #[serde(default = "default_processing_debounce_ms")]
    pub debounce_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProcessingExport {
    pub format: story_document::CompileFormat,
    /// Project-relative destination. Processing exports are confined to `exports/`.
    pub output: String,
    #[serde(default)]
    pub design: story_document::BookDesign,
}

fn default_processing_debounce_ms() -> u64 {
    300
}

impl ProcessingRecipe {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!(
                "unsupported processing recipe version {}",
                self.version
            ));
        }
        if self.stages.is_empty() {
            return Err("processing recipe must select at least one stage".into());
        }
        if self.debounce_ms > 60_000 {
            return Err("processing recipe debounce_ms cannot exceed 60000".into());
        }
        let mut stages = self.stages.clone();
        stages.sort_unstable();
        stages.dedup();
        if stages.len() != self.stages.len() {
            return Err("processing recipe contains duplicate stages".into());
        }
        if self.exports.len() > 16 {
            return Err("processing recipe may define at most 16 exports".into());
        }
        let mut outputs = std::collections::BTreeSet::new();
        for export in &self.exports {
            validate_export_path(&export.output, export.format)?;
            if !outputs.insert(&export.output) {
                return Err(format!(
                    "duplicate processing export path: {}",
                    export.output
                ));
            }
        }
        Ok(())
    }
    pub fn from_toml(source: &str) -> Result<Self, String> {
        let recipe: Self = toml::from_str(source).map_err(|error| error.to_string())?;
        recipe.validate()?;
        Ok(recipe)
    }
    pub fn to_toml(&self) -> Result<String, String> {
        self.validate()?;
        toml::to_string_pretty(self).map_err(|error| error.to_string())
    }
}

fn validate_export_path(output: &str, format: story_document::CompileFormat) -> Result<(), String> {
    let path = Path::new(output);
    let components = path.components().collect::<Vec<_>>();
    if path.is_absolute()
        || output.contains('\\')
        || components.len() < 2
        || components
            .first()
            .and_then(|component| component.as_os_str().to_str())
            != Some("exports")
        || components
            .iter()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
        || path.extension().and_then(|extension| extension.to_str()) != Some(format.extension())
    {
        return Err(format!(
            "processing export must use a safe exports/ path with .{} extension: {output}",
            format.extension()
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum StageStatus {
    Complete,
    Cached,
    Failed,
    Skipped,
    NotSelected,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StageReport {
    pub stage: Stage,
    pub status: StageStatus,
    pub fingerprint: Option<String>,
    pub message: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Cache {
    stages: BTreeMap<Stage, CacheEntry>,
    #[serde(default)]
    exports: BTreeMap<String, ExportCacheEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CacheEntry {
    fingerprint: String,
    artifact_hash: String,
    relative_path: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ExportCacheEntry {
    fingerprint: String,
    relative_path: String,
    artifact_hash: String,
    #[serde(default)]
    auxiliary_files: BTreeMap<String, String>,
}

pub struct PipelineRunner {
    root: PathBuf,
    cache_path: PathBuf,
}

impl PipelineRunner {
    pub fn new(project_root: impl AsRef<Path>) -> Self {
        let root = project_root.as_ref().to_path_buf();
        let cache_path = root.join(".writers-ide").join("pipeline-cache.json");
        Self { root, cache_path }
    }

    pub fn run(&self, input: &PipelineInput) -> Result<Vec<StageReport>, PipelineError> {
        self.run_selected(input, &Stage::ALL)
    }

    /// Runs the requested stages plus their transitive dependencies. Other stages are reported
    /// as NotSelected, making partial processing explicit to CLI and UI callers.
    pub fn run_selected(
        &self,
        input: &PipelineInput,
        requested: &[Stage],
    ) -> Result<Vec<StageReport>, PipelineError> {
        let selected = dependency_closure(requested);
        fs::create_dir_all(self.cache_path.parent().expect("cache has parent"))?;
        let mut cache: Cache = match fs::read(&self.cache_path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Cache::default(),
            Err(error) => return Err(error.into()),
        };
        let mut outputs = BTreeMap::<Stage, String>::new();
        let mut reports = Vec::new();
        for stage in Stage::ALL {
            if !selected.contains(&stage) {
                reports.push(StageReport {
                    stage,
                    status: StageStatus::NotSelected,
                    fingerprint: None,
                    message: "not requested or required by a requested stage".into(),
                });
                continue;
            }
            if stage
                .dependencies()
                .iter()
                .any(|dependency| !outputs.contains_key(dependency))
            {
                reports.push(StageReport {
                    stage,
                    status: StageStatus::Skipped,
                    fingerprint: None,
                    message: "dependency stage did not complete".into(),
                });
                continue;
            }
            let proofreading_config = if stage == Stage::Proofread {
                match read_proofreading_config(&self.root) {
                    Ok(config) => Some(config),
                    Err(message) => {
                        cache.stages.remove(&stage);
                        reports.push(StageReport {
                            stage,
                            status: StageStatus::Failed,
                            fingerprint: None,
                            message,
                        });
                        continue;
                    }
                }
            } else {
                None
            };
            let fingerprint = stage_fingerprint(stage, input, &outputs);
            let fingerprint = if let Some(config) = &proofreading_config {
                hash(
                    format!(
                        "{fingerprint}\0{}",
                        config.to_toml().map_err(PipelineError::Invalid)?
                    )
                    .as_bytes(),
                )
            } else {
                fingerprint
            };
            let relative_path = artifact_path(stage).to_owned();
            let output_path = self.root.join(&relative_path);
            if let Some(entry) = cache
                .stages
                .get(&stage)
                .filter(|e| e.fingerprint == fingerprint && e.relative_path == relative_path)
                && let Ok(bytes) = fs::read(&output_path)
                && hash(&bytes) == entry.artifact_hash
            {
                outputs.insert(stage, String::from_utf8_lossy(&bytes).into_owned());
                reports.push(StageReport {
                    stage,
                    status: StageStatus::Cached,
                    fingerprint: Some(fingerprint),
                    message: if stage == Stage::Compile && input.expand_transclusions {
                        "inputs unchanged; verified cached artifact with inclusions expanded".into()
                    } else {
                        "inputs unchanged; verified cached artifact".into()
                    },
                });
                continue;
            }
            match render_stage(stage, input, &outputs, proofreading_config.as_ref()) {
                Ok(text) => {
                    let bytes = text.as_bytes();
                    if let Err(error) = atomic_write(&output_path, bytes) {
                        cache.stages.remove(&stage);
                        reports.push(StageReport {
                            stage,
                            status: StageStatus::Failed,
                            fingerprint: Some(fingerprint),
                            message: format!("could not persist artifact: {error}"),
                        });
                        continue;
                    }
                    let artifact_hash = hash(bytes);
                    cache.stages.insert(
                        stage,
                        CacheEntry {
                            fingerprint: fingerprint.clone(),
                            artifact_hash,
                            relative_path,
                        },
                    );
                    outputs.insert(stage, text);
                    reports.push(StageReport {
                        stage,
                        status: StageStatus::Complete,
                        fingerprint: Some(fingerprint),
                        message: if stage == Stage::Compile && input.expand_transclusions {
                            "completed with scene inclusions expanded".into()
                        } else {
                            "completed".into()
                        },
                    });
                    atomic_write(&self.cache_path, &serde_json::to_vec_pretty(&cache)?)?;
                }
                Err(message) => reports.push(StageReport {
                    stage,
                    status: StageStatus::Failed,
                    fingerprint: Some(fingerprint),
                    message,
                }),
            }
        }
        Ok(reports)
    }

    /// Runs a recipe's ordinary stages, then each format-specific export target. Export targets
    /// share the semantic Compile IR but have independent fingerprints, artifacts and cache rows.
    pub fn run_recipe(
        &self,
        input: &PipelineInput,
        recipe: &ProcessingRecipe,
    ) -> Result<Vec<StageReport>, PipelineError> {
        recipe.validate().map_err(PipelineError::Invalid)?;
        let mut requested = recipe.stages.clone();
        if !recipe.exports.is_empty() && !requested.contains(&Stage::Compile) {
            requested.push(Stage::Compile);
        }
        let mut reports = self.run_selected(input, &requested)?;
        if recipe.exports.is_empty() {
            return Ok(reports);
        }
        let mut cache: Cache = match fs::read(&self.cache_path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Cache::default(),
            Err(error) => return Err(error.into()),
        };
        let ir = compile_ir(input);
        for target in &recipe.exports {
            let relative_path = target.output.clone();
            let fingerprint = hash(
                format!(
                    "{:?}\0{:?}\0{:?}\0{}",
                    ir, target.format, target.design, input.expand_transclusions
                )
                .as_bytes(),
            );
            let output_path = match safe_export_path(&self.root, &relative_path) {
                Ok(path) => path,
                Err(message) => {
                    cache.exports.remove(&relative_path);
                    reports.push(export_report(
                        StageStatus::Failed,
                        &relative_path,
                        Some(fingerprint),
                        message,
                    ));
                    continue;
                }
            };
            let entry = cache.exports.get(&relative_path).filter(|entry| {
                entry.fingerprint == fingerprint && entry.relative_path == relative_path
            });
            let cached = entry.is_some_and(|entry| {
                fs::read(&output_path).is_ok_and(|bytes| hash(&bytes) == entry.artifact_hash)
                    && entry.auxiliary_files.iter().all(|(path, expected)| {
                        safe_export_path(&self.root, path)
                            .ok()
                            .and_then(|path| fs::read(path).ok())
                            .is_some_and(|bytes| hash(&bytes) == *expected)
                    })
            });
            if cached {
                reports.push(export_report(
                    StageStatus::Cached,
                    &relative_path,
                    Some(fingerprint),
                    "verified cached export",
                ));
                continue;
            }
            let artifact = match story_document::PandocRenderer::default().render_with_design(
                &ir,
                target.format,
                Some(&self.root),
                target.design,
            ) {
                Ok(artifact) => artifact,
                Err(message) => {
                    cache.exports.remove(&relative_path);
                    reports.push(export_report(
                        StageStatus::Failed,
                        &relative_path,
                        Some(fingerprint),
                        message,
                    ));
                    continue;
                }
            };
            let mut auxiliary_files = BTreeMap::new();
            let sidecar_path = format!("{relative_path}.source-map.json");
            let source_map = match serde_json::to_vec_pretty(&artifact.source_map) {
                Ok(bytes) => bytes,
                Err(error) => {
                    reports.push(export_report(
                        StageStatus::Failed,
                        &relative_path,
                        Some(fingerprint),
                        error.to_string(),
                    ));
                    continue;
                }
            };
            let mut files = vec![(sidecar_path, source_map)];
            for auxiliary in artifact.auxiliary_files {
                if auxiliary.name.contains('/') || auxiliary.name.contains('\\') {
                    reports.push(export_report(
                        StageStatus::Failed,
                        &relative_path,
                        Some(fingerprint.clone()),
                        "renderer returned an unsafe auxiliary filename",
                    ));
                    files.clear();
                    break;
                }
                files.push((
                    format!("{relative_path}.{}", auxiliary.name),
                    auxiliary.bytes,
                ));
            }
            if files.is_empty() {
                continue;
            }
            let mut write_error = atomic_write(&output_path, &artifact.bytes).err();
            if write_error.is_none() {
                for (path, bytes) in files {
                    let destination = match safe_export_path(&self.root, &path) {
                        Ok(path) => path,
                        Err(message) => {
                            write_error = Some(std::io::Error::other(message));
                            break;
                        }
                    };
                    if let Err(error) = atomic_write(&destination, &bytes) {
                        write_error = Some(error);
                        break;
                    }
                    auxiliary_files.insert(path, hash(&bytes));
                }
            }
            if let Some(error) = write_error {
                cache.exports.remove(&relative_path);
                reports.push(export_report(
                    StageStatus::Failed,
                    &relative_path,
                    Some(fingerprint),
                    format!("could not persist export: {error}"),
                ));
                continue;
            }
            cache.exports.insert(
                relative_path.clone(),
                ExportCacheEntry {
                    fingerprint: fingerprint.clone(),
                    relative_path: relative_path.clone(),
                    artifact_hash: hash(&artifact.bytes),
                    auxiliary_files,
                },
            );
            atomic_write(&self.cache_path, &serde_json::to_vec_pretty(&cache)?)?;
            reports.push(export_report(
                StageStatus::Complete,
                &relative_path,
                Some(fingerprint),
                "exported format-specific Compile IR artifact and source map",
            ));
        }
        Ok(reports)
    }
}

fn export_report(
    status: StageStatus,
    path: &str,
    fingerprint: Option<String>,
    message: impl Into<String>,
) -> StageReport {
    StageReport {
        stage: Stage::Export,
        status,
        fingerprint,
        message: format!("{path}: {}", message.into()),
    }
}

fn safe_export_path(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let relative_path = Path::new(relative);
    if relative_path.is_absolute()
        || relative.contains('\\')
        || relative_path
            .components()
            .next()
            .and_then(|component| component.as_os_str().to_str())
            != Some("exports")
        || relative_path
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        return Err(format!("unsafe processing export path: {relative}"));
    }
    let mut current = root.to_path_buf();
    let mut components = relative_path.components().peekable();
    while let Some(component) = components.next() {
        let std::path::Component::Normal(name) = component else {
            return Err(format!("unsafe processing export path: {relative}"));
        };
        current.push(name);
        let is_last = components.peek().is_none();
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "processing export path contains a symlink: {relative}"
                ));
            }
            Ok(metadata) if !is_last && !metadata.is_dir() => {
                return Err(format!(
                    "processing export parent is not a directory: {relative}"
                ));
            }
            Ok(metadata) if is_last && !metadata.is_file() => {
                return Err(format!(
                    "processing export destination is not a file: {relative}"
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && !is_last => {
                fs::create_dir(&current).map_err(|error| error.to_string())?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(root.join(relative_path))
}

fn dependency_closure(requested: &[Stage]) -> std::collections::BTreeSet<Stage> {
    fn include(stage: Stage, selected: &mut std::collections::BTreeSet<Stage>) {
        if selected.insert(stage) {
            for dependency in stage.dependencies() {
                include(*dependency, selected);
            }
        }
    }
    let mut selected = std::collections::BTreeSet::new();
    for stage in requested {
        include(*stage, &mut selected);
    }
    selected
}

fn artifact_path(stage: Stage) -> &'static str {
    match stage {
        Stage::Export => "exports/compiled.md",
        _ => match stage {
            Stage::Compile => ".writers-ide/processing/compiled.md",
            Stage::WordCount => ".writers-ide/processing/word-count.txt",
            Stage::PlotlineAnalysis => ".writers-ide/processing/plotlines.txt",
            Stage::CharacterAnalysis => ".writers-ide/processing/characters.txt",
            Stage::Continuity => ".writers-ide/processing/continuity.txt",
            Stage::Proofread => ".writers-ide/processing/proofread.json",
            Stage::RevisionReport => ".writers-ide/processing/revisions.txt",
            Stage::Export => unreachable!(),
        },
    }
}

fn stage_fingerprint(
    stage: Stage,
    input: &PipelineInput,
    outputs: &BTreeMap<Stage, String>,
) -> String {
    let source = match stage {
        Stage::Compile => format!(
            "semantic-schema={}\ncompile-ir={:?}",
            story_document::SEMANTIC_SCHEMA_VERSION,
            compile_ir(input)
        ),
        Stage::WordCount | Stage::Export => {
            outputs.get(&Stage::Compile).cloned().unwrap_or_default()
        }
        Stage::PlotlineAnalysis => input
            .scenes
            .iter()
            .map(|s| format!("{}:{:?}", s.id, s.plotlines))
            .collect(),
        Stage::CharacterAnalysis => input
            .scenes
            .iter()
            .map(|s| format!("{}:{:?}", s.id, s.characters))
            .collect(),
        Stage::Continuity => format!(
            "enabled={}\n{:?}\n{:?}",
            input.chronology_enabled,
            input
                .scenes
                .iter()
                .map(|s| (&s.id, s.start, s.end, s.start_boundary, s.end_boundary,))
                .collect::<Vec<_>>(),
            (&input.events, &input.event_dependencies)
        ),
        Stage::Proofread => outputs.get(&Stage::Compile).cloned().unwrap_or_default(),
        Stage::RevisionReport => input.revision_summary.clone(),
    };
    let extra = if stage == Stage::Compile {
        format!("expand_transclusions={}", input.expand_transclusions)
    } else if stage == Stage::WordCount {
        format!(
            "{:?}:{:?}:{:?}",
            input.target_words,
            input.word_count_policy,
            input
                .scenes
                .iter()
                .map(|scene| (&scene.id, scene.word_count_policy))
                .collect::<Vec<_>>()
        )
    } else if stage == Stage::Export {
        format!("{:?}", input.target_words)
    } else {
        String::new()
    };
    hash(format!("{:?}\0{source}\0{extra}", stage).as_bytes())
}

fn render_stage(
    stage: Stage,
    input: &PipelineInput,
    outputs: &BTreeMap<Stage, String>,
    proofreading_config: Option<&ProofreadingConfig>,
) -> Result<String, String> {
    match stage {
        Stage::Compile => {
            let ir = compile_ir(input);
            if !ir.validate() {
                return Err(
                    "compile IR contains duplicate IDs, missing parents, or a cycle".into(),
                );
            }
            Ok(ir.render_markdown().0)
        }
        Stage::WordCount => {
            let text = outputs
                .get(&Stage::Compile)
                .ok_or("compiled manuscript unavailable")?;
            let mut words = i64::from(story_core::count_words_with_policy(
                text,
                input.word_count_policy,
            ));
            for scene in &input.scenes {
                if let Some(policy) = scene.word_count_policy {
                    words += i64::from(story_core::count_words_with_policy(&scene.text, policy))
                        - i64::from(story_core::count_words_with_policy(
                            &scene.text,
                            input.word_count_policy,
                        ));
                }
            }
            let words = words.max(0) as usize;
            let mut output = format!(
                "{} words\nTarget: {}\n",
                words,
                input
                    .target_words
                    .map(|x| x.to_string())
                    .unwrap_or_else(|| "unset".into())
            );
            if let Some(target) = input.target_words {
                let preview =
                    story_analysis::preview_budget_redistribution(target, &analysis_input(input));
                output.push_str(&format!(
                    "Budget preview: {} fixed, {} unallocated\n",
                    preview.fixed_words, preview.unallocated_words
                ));
            }
            Ok(output)
        }
        Stage::PlotlineAnalysis => {
            let mut counts = BTreeMap::<String, usize>::new();
            for scene in &input.scenes {
                for plot in &scene.plotlines {
                    *counts.entry(plot.clone()).or_default() += 1;
                }
            }
            let mut output = counts
                .into_iter()
                .map(|(plot, count)| format!("{plot}\t{count} scenes\n"))
                .collect::<String>();
            for gap in story_analysis::subplot_gaps(&analysis_input(input), 3) {
                output.push_str(&format!(
                    "gap\t{}\t{} scenes\t{} → {}\n",
                    gap.plotline_name, gap.intervening_scenes, gap.from_scene_id, gap.to_scene_id
                ));
            }
            Ok(output)
        }
        Stage::CharacterAnalysis => {
            let mut counts = BTreeMap::<String, usize>::new();
            for scene in &input.scenes {
                for character in &scene.characters {
                    *counts.entry(character.name.clone()).or_default() += 1;
                }
            }
            let mut output = counts
                .into_iter()
                .map(|(character, count)| format!("{character}\t{count} appearances\n"))
                .collect::<String>();
            for pair in story_analysis::character_interactions(&analysis_input(input)) {
                output.push_str(&format!(
                    "interaction\t{}\t{}\t{} scenes\n",
                    pair.first_character, pair.second_character, pair.shared_scenes
                ));
            }
            Ok(output)
        }
        Stage::Continuity => {
            let mut output = String::new();
            if input.chronology_enabled {
                for finding in story_analysis::character_chronology_findings(&analysis_input(input))
                {
                    let label = match finding.status {
                        CharacterChronologyStatus::DefiniteOverlap => "definite-overlap",
                        CharacterChronologyStatus::PossibleOverlap => "possible-overlap",
                        CharacterChronologyStatus::Unverified => "unverified-overlap",
                    };
                    output.push_str(&format!(
                        "{label}\t{}\t{}\t{}\n",
                        finding.first_scene_id,
                        finding.second_scene_id,
                        finding.shared_character_ids.join(",")
                    ));
                }
                let events = input
                    .events
                    .iter()
                    .map(|event| (event.id.as_str(), event))
                    .collect::<BTreeMap<_, _>>();
                for dependency in &input.event_dependencies {
                    let earlier = events.get(dependency.predecessor.as_str());
                    let later = events.get(dependency.successor.as_str());
                    let comparison = earlier.zip(later).map(|(a, b)| {
                        story_core::StoryInterval {
                            start: a.end,
                            end: a.end,
                            start_boundary: a.end_boundary,
                            end_boundary: a.end_boundary,
                        }
                        .compare(story_core::StoryInterval {
                            start: b.start,
                            end: b.start,
                            start_boundary: b.start_boundary,
                            end_boundary: b.start_boundary,
                        })
                    });
                    let finding = story_analysis::evaluate_event_precedence(
                        &dependency.predecessor,
                        &dependency.successor,
                        comparison,
                    );
                    output.push_str(&format!(
                        "event-{}\t{}\t{}\t{}\t{}\n",
                        match finding.status {
                            story_analysis::InspectionStatus::Pass => "pass",
                            story_analysis::InspectionStatus::Fail => "fail",
                            story_analysis::InspectionStatus::Unknown => "unknown",
                            story_analysis::InspectionStatus::Skip => "skip",
                        },
                        dependency.kind,
                        dependency.predecessor,
                        dependency.successor,
                        finding.evidence.join("; ")
                    ));
                }
            } else {
                output.push_str("Chronology is disabled for this book.\n");
            }
            Ok(output)
        }
        Stage::Proofread => {
            let text = outputs
                .get(&Stage::Compile)
                .ok_or("compiled manuscript unavailable")?;
            let config = proofreading_config.ok_or("proofreading configuration was not loaded")?;
            let items = story_analysis::proofread_with_config(text, config)?
                .into_iter()
                .map(|finding| {
                    serde_json::json!({
                        "start_byte": finding.byte_range.start,
                        "end_byte": finding.byte_range.end,
                        "category": finding.category,
                        "severity": finding.severity,
                        "message": finding.message,
                    })
                })
                .collect::<Vec<_>>();
            serde_json::to_string_pretty(&items).map_err(|error| error.to_string())
        }
        Stage::Export => outputs
            .get(&Stage::Compile)
            .cloned()
            .ok_or_else(|| "compiled manuscript unavailable".into()),
        Stage::RevisionReport => Ok(input.revision_summary.clone()),
    }
}

fn read_proofreading_config(root: &Path) -> Result<ProofreadingConfig, String> {
    let path = root.join(".writers-ide/diagnostics.toml");
    match fs::read_to_string(path) {
        Ok(source) => ProofreadingConfig::from_toml(&source),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(ProofreadingConfig::default())
        }
        Err(error) => Err(format!(
            "could not read proofreading configuration: {error}"
        )),
    }
}

pub fn compile_ir(input: &PipelineInput) -> story_document::CompileIr {
    let mut ir = story_document::CompileIr::new(input.title.clone());
    ir.author = input.author.clone();
    ir.language_code = input.language_code.clone();
    ir.index_entries = input.index_entries.clone();
    ir.cross_references = input.cross_references.clone();
    ir.known_scene_ids = input.known_scene_ids.clone();
    for group in &input.groups {
        ir.push_group(story_document::CompileGroup {
            id: group.id.clone(),
            parent_id: group
                .parent_id
                .clone()
                .or_else(|| group.parent_scene_id.clone()),
            kind: group.kind,
            title: group.title.clone(),
        });
    }
    let mut scenes = Vec::new();
    // Unplaced scenes are valid planning documents, but are not yet in the
    // ordered manuscript and therefore must not leak into published output.
    for scene in input.scenes.iter().filter(|scene| scene.position.is_some()) {
        let segments = if input.expand_transclusions {
            scene
                .expanded_passages
                .as_ref()
                .map(|passages| {
                    passages
                        .iter()
                        .map(|passage| {
                            story_document::CompileSegment::new(
                                passage.source_entity_id.clone(),
                                passage.text.clone(),
                            )
                        })
                        .collect()
                })
                .unwrap_or_else(|| {
                    vec![story_document::CompileSegment::new(
                        scene.id.clone(),
                        scene
                            .expanded_text
                            .as_deref()
                            .unwrap_or(scene.text.as_str()),
                    )]
                })
        } else {
            vec![story_document::CompileSegment::new(
                scene.id.clone(),
                scene.text.clone(),
            )]
        };
        let segments = segments
            .into_iter()
            .map(|segment| {
                if segment.source_entity_id == scene.id {
                    segment.with_language_spans(scene.language_spans.clone())
                } else {
                    segment
                }
            })
            .collect();
        scenes.push((
            scene.position.unwrap_or(u32::MAX),
            story_document::CompileUnit {
                id: scene.id.clone(),
                parent_id: scene
                    .chapter_id
                    .clone()
                    .or_else(|| scene.parent_scene_id.clone()),
                kind: story_document::ContentUnitKind::Scene,
                title: scene.title.clone(),
                language_code: scene.language_code.clone(),
                segments,
            },
        ));
    }
    let mut used_content = std::collections::BTreeSet::new();
    for content in input
        .content_units
        .iter()
        .filter(|unit| unit.included && unit.kind == story_document::ContentUnitKind::FrontMatter)
    {
        push_content(&mut ir, content);
        used_content.insert(content.id.clone());
    }
    #[derive(Clone, Copy)]
    enum OutlineChild {
        Scene(usize),
        Group,
    }
    type OrderedChild = (u32, u8, String, OutlineChild);
    type OutlineChildren = std::collections::BTreeMap<Option<String>, Vec<OrderedChild>>;
    fn emit_content_owned_by(
        parent: Option<&str>,
        input: &PipelineInput,
        ir: &mut story_document::CompileIr,
        used_content: &mut std::collections::BTreeSet<String>,
    ) {
        for content in input.content_units.iter().filter(|unit| {
            unit.included
                && unit.kind != story_document::ContentUnitKind::FrontMatter
                && unit.kind != story_document::ContentUnitKind::BackMatter
                && unit
                    .parent_id
                    .as_deref()
                    .or(unit.parent_scene_id.as_deref())
                    == parent
        }) {
            push_content(ir, content);
            used_content.insert(content.id.clone());
        }
    }
    fn emit_children(
        parent: Option<&str>,
        input: &PipelineInput,
        scenes: &[(u32, story_document::CompileUnit)],
        children: &OutlineChildren,
        ir: &mut story_document::CompileIr,
        used_content: &mut std::collections::BTreeSet<String>,
        active: &mut std::collections::BTreeSet<String>,
    ) {
        let parent_key = parent.map(str::to_owned);
        let Some(items) = children.get(&parent_key) else {
            return;
        };
        for (_, _, id, child) in items {
            if !active.insert(id.clone()) {
                // Invalid cyclic input is not allowed to recurse indefinitely.
                continue;
            }
            match *child {
                OutlineChild::Group => {
                    emit_content_owned_by(Some(id), input, ir, used_content);
                    emit_children(Some(id), input, scenes, children, ir, used_content, active);
                }
                OutlineChild::Scene(index) => {
                    let Some((_, scene)) = scenes.get(index) else {
                        active.remove(id);
                        continue;
                    };
                    ir.push(scene.clone());
                    emit_content_owned_by(Some(id), input, ir, used_content);
                    emit_children(Some(id), input, scenes, children, ir, used_content, active);
                }
            }
            active.remove(id);
        }
    }
    let mut children = OutlineChildren::new();
    for group in &input.groups {
        let parent = group
            .parent_id
            .clone()
            .or_else(|| group.parent_scene_id.clone());
        children.entry(parent).or_default().push((
            group.position,
            1,
            group.id.clone(),
            OutlineChild::Group,
        ));
    }
    for (index, (position, scene)) in scenes.iter().enumerate() {
        let source = input.scenes.iter().find(|item| item.id == scene.id);
        let parent = source.and_then(|item| {
            item.chapter_id
                .clone()
                .or_else(|| item.parent_scene_id.clone())
        });
        children.entry(parent).or_default().push((
            *position,
            0,
            scene.id.clone(),
            OutlineChild::Scene(index),
        ));
    }
    for items in children.values_mut() {
        items.sort_by(|left, right| {
            (&left.0, &left.1, &left.2).cmp(&(&right.0, &right.1, &right.2))
        });
    }
    // Root-owned non-matter prose precedes manuscript children, matching the
    // same container-prose-first rule used for nested Sections and Chapters.
    emit_content_owned_by(None, input, &mut ir, &mut used_content);
    let mut active = std::collections::BTreeSet::new();
    emit_children(
        None,
        input,
        &scenes,
        &children,
        &mut ir,
        &mut used_content,
        &mut active,
    );
    for content in input
        .content_units
        .iter()
        .filter(|unit| unit.included && unit.kind == story_document::ContentUnitKind::BackMatter)
    {
        push_content(&mut ir, content);
        used_content.insert(content.id.clone());
    }
    for content in &input.content_units {
        if content.included && !used_content.contains(&content.id) {
            push_content(&mut ir, content);
        }
    }
    ir
}

fn push_content(ir: &mut story_document::CompileIr, content: &PipelineContentUnit) {
    ir.push(story_document::CompileUnit {
        id: content.id.clone(),
        parent_id: content
            .parent_id
            .clone()
            .or_else(|| content.parent_scene_id.clone()),
        kind: content.kind,
        title: content.title.clone(),
        language_code: content.language_code.clone(),
        segments: vec![story_document::CompileSegment::new(
            content.id.clone(),
            content.text.clone(),
        )],
    });
}

fn analysis_input(input: &PipelineInput) -> Vec<SceneAnalysisInput> {
    input
        .scenes
        .iter()
        .map(|scene| SceneAnalysisInput {
            scene_id: scene.id.clone(),
            title: scene.title.clone(),
            chapter_id: None,
            structural_path: Vec::new(),
            actual_words: story_core::count_words_with_policy(
                &scene.text,
                scene.word_count_policy.unwrap_or(input.word_count_policy),
            ),
            target_words: scene.target_words,
            start_time: scene.start,
            end_time: scene.end,
            start_boundary: scene.start_boundary,
            end_boundary: scene.end_boundary,
            characters: scene
                .characters
                .iter()
                .map(|character| CharacterOnScene {
                    id: character.id.clone(),
                    name: character.name.clone(),
                    role: story_core::ParticipationRole::Major,
                })
                .collect(),
            plotlines: scene
                .plotlines
                .iter()
                .map(|name| PlotlineOnScene {
                    id: name.clone(),
                    name: name.clone(),
                })
                .collect(),
            locations: Vec::new(),
            events: Vec::new(),
        })
        .collect()
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
    let parent = path
        .parent()
        .ok_or_else(|| std::io::Error::other("artifact has no parent"))?;
    fs::create_dir_all(parent)?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&temp)?;
    use std::io::Write;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&temp, path)?;
    fs::File::open(parent)?.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use story_core::StoryTime;

    fn input(text: &str) -> PipelineInput {
        PipelineInput {
            title: "Novel".into(),
            author: None,
            language_code: None,
            target_words: Some(100),
            word_count_policy: story_core::WordCountPolicy::UnicodeWords,
            expand_transclusions: false,
            chronology_enabled: true,
            groups: vec![PipelineGroup {
                id: "chapter-1".into(),
                parent_id: None,
                parent_scene_id: None,
                position: 0,
                kind: story_document::StructuralKind::Chapter,
                title: "Opening".into(),
            }],
            content_units: vec![],
            scenes: vec![PipelineScene {
                id: "scene-1".into(),
                chapter_id: Some("chapter-1".into()),
                parent_scene_id: None,
                position: Some(0),
                title: "Opening".into(),
                language_code: None,
                language_spans: vec![],
                text: text.into(),
                expanded_text: None,
                expanded_passages: None,
                target_words: Some(100),
                word_count_policy: None,
                characters: vec![PipelineCharacter {
                    id: "character-1".into(),
                    name: "Mara".into(),
                }],
                plotlines: vec!["Main".into()],
                start: StoryTime::unknown(),
                end: StoryTime::unknown(),
                start_boundary: story_core::IntervalBoundary::Inclusive,
                end_boundary: story_core::IntervalBoundary::Inclusive,
            }],
            known_scene_ids: vec!["scene-1".into()],
            events: vec![],
            event_dependencies: vec![],
            index_entries: vec![],
            cross_references: vec![],
            revision_summary: "one snapshot".into(),
        }
    }

    #[test]
    fn compile_ir_carries_project_and_scene_language_metadata() {
        let mut manuscript = input("Bonjour.");
        manuscript.author = Some("Project Author".into());
        manuscript.language_code = Some("en-GB".into());
        manuscript.scenes[0].language_code = Some("fr-FR".into());
        let ir = compile_ir(&manuscript);
        assert_eq!(ir.language_code.as_deref(), Some("en-GB"));
        assert_eq!(ir.author.as_deref(), Some("Project Author"));
        assert_eq!(ir.units[0].language_code.as_deref(), Some("fr-FR"));
        let (markdown, source_map) = ir.render_markdown();
        assert!(markdown.starts_with("---\nlang: en-GB\n---"));
        assert!(markdown.contains("::: {lang=fr-FR}"));
        assert_eq!(
            &markdown[source_map[0].output.start..source_map[0].output.end],
            "Bonjour."
        );
    }

    #[test]
    fn compile_ir_interleaves_book_scenes_and_structural_children_by_position() {
        let mut manuscript = input("Nested scene prose.");
        manuscript.groups[0].position = 1;
        let mut book_scene = manuscript.scenes[0].clone();
        book_scene.id = "book-scene".into();
        book_scene.chapter_id = None;
        book_scene.position = Some(0);
        book_scene.title = "Book opening".into();
        book_scene.text = "Book opening prose.".into();
        manuscript.scenes.insert(0, book_scene);

        let ir = compile_ir(&manuscript);
        let ids = ir
            .units
            .iter()
            .map(|unit| unit.id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(ids, ["book-scene", "scene-1"]);
    }

    #[test]
    fn compile_ir_omits_unplaced_scenes_until_they_join_a_chapter() {
        let mut manuscript = input("Placed prose.");
        let mut unplaced = manuscript.scenes[0].clone();
        unplaced.id = "scene-unplaced".into();
        unplaced.chapter_id = None;
        unplaced.position = None;
        unplaced.title = "Planning note".into();
        unplaced.text = "This is not in manuscript order yet.".into();
        manuscript.scenes.push(unplaced);
        manuscript.known_scene_ids.push("scene-unplaced".into());

        let ir = compile_ir(&manuscript);
        assert_eq!(ir.units.len(), 1);
        assert_eq!(ir.units[0].id, "scene-1");
        assert_eq!(ir.known_scene_ids, ["scene-1", "scene-unplaced"]);

        manuscript.scenes[1].chapter_id = Some("chapter-1".into());
        manuscript.scenes[1].position = Some(1);
        let ir = compile_ir(&manuscript);
        assert_eq!(ir.units.len(), 2);
        assert_eq!(ir.units[1].id, "scene-unplaced");
    }

    #[test]
    fn compile_ir_carries_valid_passage_language_spans() {
        let mut manuscript = input("Bonjour.");
        manuscript.language_code = Some("en-GB".into());
        manuscript.scenes[0].language_spans = vec![story_document::CompileLanguageSpan {
            start_byte: 0,
            end_byte: 7,
            language_code: "fr-FR".into(),
        }];
        let ir = compile_ir(&manuscript);
        assert!(ir.validate());
        assert!(ir.render_markdown().0.contains("[Bonjour]{lang=fr-FR}."));
    }

    #[test]
    fn pipeline_compiles_exports_and_caches_only_matching_inputs() {
        let dir = tempfile::tempdir().unwrap();
        let runner = PipelineRunner::new(dir.path());
        let first = runner.run(&input("First draft.")).unwrap();
        assert!(first.iter().all(|r| r.status == StageStatus::Complete));
        assert_eq!(
            fs::read_to_string(dir.path().join("exports/compiled.md")).unwrap(),
            "## Opening\n\nFirst draft.\n\n"
        );
        let cached = runner.run(&input("First draft.")).unwrap();
        assert!(cached.iter().all(|r| r.status == StageStatus::Cached));
        let changed = runner.run(&input("Revised draft.")).unwrap();
        assert_eq!(changed[0].status, StageStatus::Complete);
        assert_eq!(changed[1].status, StageStatus::Complete);
        assert_eq!(changed[2].status, StageStatus::Cached);
        assert_eq!(changed[3].status, StageStatus::Cached);
        assert_eq!(changed[5].status, StageStatus::Complete);
    }

    #[test]
    fn word_count_stage_uses_policy_and_invalidates_when_policy_changes() {
        let dir = tempfile::tempdir().unwrap();
        let runner = PipelineRunner::new(dir.path());
        let mut manuscript = input("한국어");
        manuscript.word_count_policy = story_core::WordCountPolicy::UnspacedScriptGraphemes;
        let first = runner
            .run_selected(&manuscript, &[Stage::WordCount])
            .unwrap();
        assert_eq!(
            first
                .iter()
                .find(|report| report.stage == Stage::WordCount)
                .unwrap()
                .status,
            StageStatus::Complete
        );
        let report =
            fs::read_to_string(dir.path().join(".writers-ide/processing/word-count.txt")).unwrap();
        // The default publication shows Chapter headings but hides Scene
        // headings, so the compiled-word count includes one structural title.
        assert!(report.contains("4 words"), "{report}");
        manuscript.word_count_policy = story_core::WordCountPolicy::UnicodeWords;
        let changed = runner
            .run_selected(&manuscript, &[Stage::WordCount])
            .unwrap();
        assert_eq!(
            changed
                .iter()
                .find(|report| report.stage == Stage::WordCount)
                .unwrap()
                .status,
            StageStatus::Complete
        );
        let report =
            fs::read_to_string(dir.path().join(".writers-ide/processing/word-count.txt")).unwrap();
        assert!(report.contains("2 words"), "{report}");
        assert_eq!(analysis_input(&manuscript)[0].actual_words, 1);
        manuscript.scenes[0].word_count_policy =
            Some(story_core::WordCountPolicy::UnspacedScriptGraphemes);
        let scene_override = runner
            .run_selected(&manuscript, &[Stage::WordCount])
            .unwrap();
        assert_eq!(
            scene_override
                .iter()
                .find(|report| report.stage == Stage::WordCount)
                .unwrap()
                .status,
            StageStatus::Complete
        );
        let report =
            fs::read_to_string(dir.path().join(".writers-ide/processing/word-count.txt")).unwrap();
        assert!(report.contains("4 words"), "{report}");
        assert_eq!(analysis_input(&manuscript)[0].actual_words, 3);
    }

    #[test]
    fn chapter_level_prose_compiles_without_a_fake_scene_and_before_scene_units() {
        let mut novel = input("Scene prose.");
        novel.content_units.push(PipelineContentUnit {
            id: "chapter-body".into(),
            parent_id: Some("chapter-1".into()),
            parent_scene_id: None,
            kind: story_document::ContentUnitKind::ChapterBody,
            title: "Chapter".into(),
            language_code: None,
            text: "Chapter-level introduction.".into(),
            included: true,
        });
        let (compiled, _) = compile_ir(&novel).render_markdown();
        assert!(compiled.starts_with("## Opening\n\nChapter-level introduction.\n\nScene prose."));
        let mut nonfiction = novel;
        nonfiction.scenes.clear();
        let (compiled, _) = compile_ir(&nonfiction).render_markdown();
        assert_eq!(compiled, "## Opening\n\nChapter-level introduction.\n\n");
    }

    #[test]
    fn recursive_scene_and_structural_children_compile_in_outline_order() {
        let mut novel = input("Parent scene prose.");
        novel.groups.push(PipelineGroup {
            id: "section-under-scene".into(),
            parent_id: None,
            parent_scene_id: Some("scene-1".into()),
            position: 0,
            kind: story_document::StructuralKind::Section,
            title: "Nested section".into(),
        });
        novel.content_units.push(PipelineContentUnit {
            id: "section-prose".into(),
            parent_id: Some("section-under-scene".into()),
            parent_scene_id: None,
            kind: story_document::ContentUnitKind::SectionBody,
            title: "Nested section".into(),
            language_code: None,
            text: "Section introduction.".into(),
            included: true,
        });
        let mut child_scene = novel.scenes[0].clone();
        child_scene.id = "scene-child".into();
        child_scene.chapter_id = None;
        child_scene.parent_scene_id = Some("scene-1".into());
        child_scene.position = Some(1);
        child_scene.title = "Nested scene".into();
        child_scene.text = "Nested scene prose.".into();
        novel.scenes.push(child_scene);

        let ir = compile_ir(&novel);
        assert!(
            ir.validate(),
            "recursive compile IR must retain valid parent identities"
        );
        let (compiled, _) = ir.render_markdown();
        let expected = [
            "## Opening",
            "Parent scene prose.",
            "Section introduction.",
            "Nested scene prose.",
        ];
        let mut prior = 0;
        for fragment in expected {
            let offset = compiled[prior..]
                .find(fragment)
                .unwrap_or_else(|| panic!("missing or misordered `{fragment}` in:\n{compiled}"));
            prior += offset + fragment.len();
        }
    }

    #[test]
    fn continuity_report_distinguishes_definite_and_unverified_character_overlap() {
        let dir = tempfile::tempdir().unwrap();
        let mut novel = input("Draft.");
        let mut second = novel.scenes[0].clone();
        novel.scenes[0].start = StoryTime::exact(0);
        novel.scenes[0].end = StoryTime::exact(10);
        novel.scenes[0].characters[0].id = "character-1".into();
        second.id = "scene-2".into();
        second.title = "Second".into();
        second.start = StoryTime::exact(5);
        second.end = StoryTime::exact(20);
        second.characters[0].id = "character-1".into();
        let mut unknown = second.clone();
        unknown.id = "scene-3".into();
        unknown.title = "Unknown time".into();
        unknown.start = StoryTime::unknown();
        unknown.end = StoryTime::unknown();
        novel.scenes.extend([second, unknown]);

        PipelineRunner::new(dir.path())
            .run_selected(&novel, &[Stage::Continuity])
            .unwrap();
        let report =
            fs::read_to_string(dir.path().join(".writers-ide/processing/continuity.txt")).unwrap();
        assert!(report.contains("definite-overlap\tscene-1\tscene-2\tcharacter-1"));
        assert!(report.contains("unverified-overlap\tscene-1\tscene-3\tcharacter-1"));
        assert!(report.contains("unverified-overlap\tscene-2\tscene-3\tcharacter-1"));
    }

    #[test]
    fn chronology_disabled_suppresses_scene_and_event_time_diagnostics() {
        let dir = tempfile::tempdir().unwrap();
        let mut novel = input("Draft.");
        novel.chronology_enabled = false;
        novel.scenes[0].start = StoryTime::exact(0);
        novel.scenes[0].end = StoryTime::exact(10);
        novel.events = vec![
            PipelineEvent {
                id: "event-a".into(),
                title: "Arrival".into(),
                start: StoryTime::exact(1),
                end: StoryTime::exact(5),
                start_boundary: story_core::IntervalBoundary::Inclusive,
                end_boundary: story_core::IntervalBoundary::Inclusive,
            },
            PipelineEvent {
                id: "event-b".into(),
                title: "Departure".into(),
                start: StoryTime::exact(2),
                end: StoryTime::exact(3),
                start_boundary: story_core::IntervalBoundary::Inclusive,
                end_boundary: story_core::IntervalBoundary::Inclusive,
            },
        ];
        novel.event_dependencies.push(PipelineEventDependency {
            predecessor: "event-a".into(),
            successor: "event-b".into(),
            kind: "precedes".into(),
        });
        PipelineRunner::new(&dir)
            .run_selected(&novel, &[Stage::Continuity])
            .unwrap();
        let report =
            fs::read_to_string(dir.path().join(".writers-ide/processing/continuity.txt")).unwrap();
        assert_eq!(report, "Chronology is disabled for this book.\n");
    }

    #[test]
    fn continuity_pipeline_evaluates_event_dependencies_with_uncertainty() {
        let dir = tempfile::tempdir().unwrap();
        let mut novel = input("Draft.");
        novel.events = vec![
            PipelineEvent {
                id: "event-a".into(),
                title: "Arrival".into(),
                start: StoryTime::exact(1),
                end: StoryTime::exact(5),
                start_boundary: story_core::IntervalBoundary::Inclusive,
                end_boundary: story_core::IntervalBoundary::Inclusive,
            },
            PipelineEvent {
                id: "event-b".into(),
                title: "Departure".into(),
                start: StoryTime::new(None, Some(4), Some(8), story_core::TimePrecision::Bounded)
                    .unwrap(),
                end: StoryTime::exact(9),
                start_boundary: story_core::IntervalBoundary::Inclusive,
                end_boundary: story_core::IntervalBoundary::Inclusive,
            },
        ];
        novel.event_dependencies.push(PipelineEventDependency {
            predecessor: "event-a".into(),
            successor: "event-b".into(),
            kind: "precedes".into(),
        });
        PipelineRunner::new(&dir)
            .run_selected(&novel, &[Stage::Continuity])
            .unwrap();
        let report =
            fs::read_to_string(dir.path().join(".writers-ide/processing/continuity.txt")).unwrap();
        assert!(report.contains("event-unknown\tprecedes\tevent-a\tevent-b"));
        assert!(report.contains("Ambiguous"));
    }

    #[test]
    fn event_dependency_order_respects_explicit_endpoint_boundaries() {
        let dir = tempfile::tempdir().unwrap();
        let mut novel = input("Draft.");
        novel.events = vec![
            PipelineEvent {
                id: "event-a".into(),
                title: "Arrival".into(),
                start: StoryTime::exact(1),
                end: StoryTime::exact(5),
                start_boundary: story_core::IntervalBoundary::Inclusive,
                end_boundary: story_core::IntervalBoundary::Inclusive,
            },
            PipelineEvent {
                id: "event-b".into(),
                title: "Departure".into(),
                start: StoryTime::exact(5),
                end: StoryTime::exact(9),
                start_boundary: story_core::IntervalBoundary::Exclusive,
                end_boundary: story_core::IntervalBoundary::Inclusive,
            },
        ];
        novel.event_dependencies.push(PipelineEventDependency {
            predecessor: "event-a".into(),
            successor: "event-b".into(),
            kind: "precedes".into(),
        });
        PipelineRunner::new(&dir)
            .run_selected(&novel, &[Stage::Continuity])
            .unwrap();
        let report =
            fs::read_to_string(dir.path().join(".writers-ide/processing/continuity.txt")).unwrap();
        assert!(report.contains("event-pass\tprecedes\tevent-a\tevent-b"));
        assert!(report.contains("Before"));
    }

    #[test]
    fn transclusion_compilation_uses_derived_text_without_replacing_canonical_text() {
        let dir = tempfile::tempdir().unwrap();
        let runner = PipelineRunner::new(dir.path());
        let mut source = input("Canonical source.");
        source.expand_transclusions = true;
        source.scenes[0].expanded_text =
            Some("Canonical source.\n\n---\n\nIncluded canonical target.".into());
        source.scenes[0].expanded_passages = Some(vec![
            PipelinePassage {
                source_entity_id: "scene:scene-1".into(),
                text: "Canonical source.".into(),
            },
            PipelinePassage {
                source_entity_id: "research:reference-2".into(),
                text: "Included canonical target.".into(),
            },
        ]);
        let ir = compile_ir(&source);
        let (_, map) = ir.render_markdown();
        assert!(ir.validate());
        assert_eq!(ir.units[0].id, "scene-1");
        assert_eq!(map.len(), 2);
        assert_eq!(map[1].source_entity_id, "research:reference-2");
        runner.run(&source).unwrap();
        let compiled = fs::read_to_string(dir.path().join("exports/compiled.md")).unwrap();
        assert!(compiled.contains("Canonical source.\n\n---\n\nIncluded canonical target."));
        assert!(source.scenes[0].text == "Canonical source.");
        assert!(
            runner
                .run(&source)
                .unwrap()
                .iter()
                .all(|report| report.status == StageStatus::Cached)
        );
        source.expand_transclusions = false;
        runner.run(&source).unwrap();
        let plain = fs::read_to_string(dir.path().join("exports/compiled.md")).unwrap();
        assert!(!plain.contains("Included canonical target."));
    }

    #[test]
    fn missing_or_corrupt_artifacts_are_rebuilt() {
        let dir = tempfile::tempdir().unwrap();
        let runner = PipelineRunner::new(dir.path());
        runner.run(&input("A.")).unwrap();
        fs::write(dir.path().join("exports/compiled.md"), "corrupt").unwrap();
        let result = runner.run(&input("A.")).unwrap();
        assert_eq!(result[6].status, StageStatus::Complete);
    }

    #[test]
    fn failed_stage_is_reported_and_dependents_are_skipped() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join(".writers-ide/processing/compiled.md")).unwrap();
        let result = PipelineRunner::new(dir.path()).run(&input("A.")).unwrap();
        assert_eq!(result[0].status, StageStatus::Failed);
        assert_eq!(result[1].status, StageStatus::Skipped);
        assert!(result[0].message.contains("persist artifact"));
    }

    #[test]
    fn selected_stages_run_dependency_closure_and_report_exclusions() {
        let dir = tempfile::tempdir().unwrap();
        let runner = PipelineRunner::new(dir.path());
        let selected = runner.run_selected(&input("A."), &[Stage::Export]).unwrap();
        assert_eq!(selected.len(), Stage::ALL.len());
        assert_eq!(selected[0].stage, Stage::Compile);
        assert_eq!(selected[0].status, StageStatus::Complete);
        assert_eq!(selected[1].status, StageStatus::NotSelected);
        assert_eq!(selected[2].status, StageStatus::NotSelected);
        assert_eq!(selected[3].status, StageStatus::NotSelected);
        assert_eq!(selected[4].status, StageStatus::NotSelected);
        assert_eq!(selected[5].status, StageStatus::NotSelected);
        assert_eq!(selected[6].status, StageStatus::Complete);
        assert_eq!(selected[7].status, StageStatus::NotSelected);

        let cached = runner.run_selected(&input("A."), &[Stage::Export]).unwrap();
        assert_eq!(cached[0].status, StageStatus::Cached);
        assert_eq!(cached[6].status, StageStatus::Cached);
        assert_eq!(cached[1].status, StageStatus::NotSelected);

        let failed_dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(
            failed_dir
                .path()
                .join(".writers-ide/processing/compiled.md"),
        )
        .unwrap();
        let failed = PipelineRunner::new(failed_dir.path())
            .run_selected(&input("A."), &[Stage::Export])
            .unwrap();
        assert_eq!(failed[0].status, StageStatus::Failed);
        assert_eq!(failed[6].status, StageStatus::Skipped);
        assert!(failed[6].message.contains("dependency"));
    }

    #[test]
    fn proofread_stage_uses_project_rules_and_invalid_config_fails_visibly() {
        let dir = tempfile::tempdir().unwrap();
        let runner = PipelineRunner::new(dir.path());
        let report = runner
            .run_selected(&input("A word  repeated repeated."), &[Stage::Proofread])
            .unwrap();
        assert_eq!(report[5].status, StageStatus::Complete);
        let artifact = dir.path().join(".writers-ide/processing/proofread.json");
        let default_findings = fs::read_to_string(&artifact).unwrap();
        assert!(default_findings.contains("double-space"));
        assert!(default_findings.contains("repeated-word"));

        let config_path = dir.path().join(".writers-ide/diagnostics.toml");
        fs::write(&config_path, "version = 1\nrules = []\n").unwrap();
        let custom = runner
            .run_selected(&input("A word  repeated repeated."), &[Stage::Proofread])
            .unwrap();
        assert_eq!(custom[5].status, StageStatus::Complete);
        assert_eq!(fs::read_to_string(&artifact).unwrap(), "[]");

        fs::write(
            &config_path,
            "version = 1\n[[rules]]\nid='bad'\nenabled=true\nkind='regex'\npattern='['\nseverity='warning'\nmessage='bad regex'\n",
        )
        .unwrap();
        let invalid = runner
            .run_selected(&input("A word."), &[Stage::Proofread])
            .unwrap();
        assert_eq!(invalid[5].status, StageStatus::Failed);
        assert!(invalid[5].message.contains("invalid regex"));
    }

    #[test]
    fn stage_names_are_stable_and_parseable() {
        for stage in Stage::ALL {
            assert_eq!(Stage::parse_name(stage.name()), Some(stage));
        }
        assert_eq!(Stage::parse_name("unknown"), None);
    }

    #[test]
    fn processing_recipes_validate_unique_stages_and_round_trip() {
        let recipe = ProcessingRecipe {
            version: 1,
            stages: vec![Stage::WordCount, Stage::Continuity],
            exports: Vec::new(),
            expand_transclusions: true,
            debounce_ms: 150,
        };
        let source = recipe.to_toml().unwrap();
        assert!(source.contains("\"word-count\""));
        assert_eq!(ProcessingRecipe::from_toml(&source).unwrap(), recipe);
        assert_eq!(
            ProcessingRecipe::from_toml("version=1\nstages=[\"compile\"]")
                .unwrap()
                .debounce_ms,
            300
        );
        assert!(
            ProcessingRecipe {
                debounce_ms: 60_001,
                ..recipe.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            ProcessingRecipe {
                stages: vec![Stage::Compile, Stage::Compile],
                ..recipe.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            ProcessingRecipe {
                stages: vec![],
                ..recipe
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn recipe_exports_have_independent_formats_caches_and_safe_paths() {
        let directory = tempfile::tempdir().unwrap();
        let runner = PipelineRunner::new(directory.path());
        let recipe = ProcessingRecipe {
            version: 1,
            stages: vec![Stage::Continuity],
            exports: vec![ProcessingExport {
                format: story_document::CompileFormat::Markdown,
                output: "exports/reader.md".into(),
                design: story_document::BookDesign::Manuscript,
            }],
            expand_transclusions: false,
            debounce_ms: 0,
        };
        recipe.validate().unwrap();
        assert_eq!(
            ProcessingRecipe::from_toml(&recipe.to_toml().unwrap()).unwrap(),
            recipe
        );
        let reports = runner.run_recipe(&input("Reader copy."), &recipe).unwrap();
        let export = reports
            .iter()
            .find(|report| report.stage == Stage::Export && report.message.contains("reader.md"))
            .unwrap();
        assert_eq!(export.status, StageStatus::Complete);
        assert_eq!(
            fs::read_to_string(directory.path().join("exports/reader.md")).unwrap(),
            "## Opening\n\nReader copy.\n\n"
        );
        assert!(
            directory
                .path()
                .join("exports/reader.md.source-map.json")
                .is_file()
        );
        let cached = runner.run_recipe(&input("Reader copy."), &recipe).unwrap();
        assert!(cached
            .iter()
            .find(|report| report.stage == Stage::Export && report.message.contains("reader.md"))
            .unwrap()
            .status
            == StageStatus::Cached);

        fs::write(directory.path().join("exports/reader.md"), "tampered").unwrap();
        let repaired = runner.run_recipe(&input("Reader copy."), &recipe).unwrap();
        assert_eq!(
            repaired
                .iter()
                .find(|report| report.stage == Stage::Export && report.message.contains("reader.md"))
                .unwrap()
                .status,
            StageStatus::Complete
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let outside = directory.path().join("outside");
            fs::create_dir_all(&outside).unwrap();
            symlink(&outside, directory.path().join("exports/linked")).unwrap();
            let linked_recipe = ProcessingRecipe {
                exports: vec![ProcessingExport {
                    format: story_document::CompileFormat::Markdown,
                    output: "exports/linked/story.md".into(),
                    design: story_document::BookDesign::default(),
                }],
                ..recipe.clone()
            };
            let reports = runner
                .run_recipe(&input("Reader copy."), &linked_recipe)
                .unwrap();
            assert!(reports.iter().any(|report| {
                report.stage == Stage::Export
                    && report.status == StageStatus::Failed
                    && report.message.contains("symlink")
            }));
            assert!(!outside.join("story.md").exists());
        }
        assert!(
            ProcessingRecipe {
                exports: vec![ProcessingExport {
                    format: story_document::CompileFormat::Markdown,
                    output: "exports/../escape.md".into(),
                    design: story_document::BookDesign::default(),
                }],
                ..recipe.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            ProcessingRecipe {
                exports: vec![ProcessingExport {
                    format: story_document::CompileFormat::Html,
                    output: "exports/reader.md".into(),
                    design: story_document::BookDesign::default(),
                }],
                ..recipe
            }
            .validate()
            .is_err()
        );
    }
}
